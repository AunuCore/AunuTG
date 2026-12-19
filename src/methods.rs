//! Builder-style Bot API method calls.
//!
//! This module is generated from the official Bot API specification by
//! `tools/generate.py` — it covers every Bot API method. Every builder is
//! created from [`Bot`] (for example `bot.send_message(chat_id, text)`) and
//! executed with `.send().await`. Methods without parameters are direct
//! async calls on [`Bot`] (for example `bot.get_me().await`).
//!
//! Files referenced as `attach://name` inside media parameters can be
//! uploaded with the builder's `.attach("name", file)` method.

use crate::client::{send_params, Bot};
use crate::error::Result;
use crate::types::*;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct AddStickerToSetParams {
    user_id: i64,
    name: String,
    sticker: InputSticker,
}

/// Use this method to add a new sticker to a set created by the bot. Emoji sticker sets can have up to
/// 200 stickers. Other sticker sets can have up to 120 stickers. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct AddStickerToSet<'a> {
    bot: &'a Bot,
    params: AddStickerToSetParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> AddStickerToSet<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        user_id: i64,
        name: impl Into<String>,
        sticker: InputSticker,
    ) -> Self {
        Self {
            bot,
            params: AddStickerToSetParams {
                user_id: user_id,
                name: name.into(),
                sticker: sticker,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "addStickerToSet",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct AnswerCallbackQueryParams {
    callback_query_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show_alert: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cache_time: Option<i64>,
}

/// Use this method to send answers to callback queries sent from inline keyboards or rich messages. The
/// answer will be displayed to the user as a notification at the top of the chat screen or as an alert.
/// On success, True is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct AnswerCallbackQuery<'a> {
    bot: &'a Bot,
    params: AnswerCallbackQueryParams,
    attachments: Vec<(String, InputFile)>,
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
            attachments: Vec::new(),
        }
    }

    /// Text of the notification. If not specified, nothing will be shown to the user, 0-200 characters.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.params.text = Some(text.into());
        self
    }

    /// If True, an alert will be shown by the client instead of a notification at the top of the chat
    /// screen. Defaults to False.
    pub fn show_alert(mut self, show_alert: bool) -> Self {
        self.params.show_alert = Some(show_alert);
        self
    }

    /// URL that will be opened by the user's client. If you have created a Game and accepted the conditions
    /// via @BotFather, specify the URL that opens your game - note that this will only work if the query
    /// comes from a callback_game button. Otherwise, you may use links like t.me/your_bot?start=XXXX that
    /// open your bot with a parameter.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.params.url = Some(url.into());
        self
    }

    /// The maximum amount of time in seconds that the result of the callback query may be cached
    /// client-side. Defaults to 0.
    pub fn cache_time(mut self, cache_time: i64) -> Self {
        self.params.cache_time = Some(cache_time);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "answerCallbackQuery",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct AnswerChatJoinRequestQueryParams {
    chat_join_request_query_id: String,
    result: String,
}

/// Use this method to process a received chat join request query. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct AnswerChatJoinRequestQuery<'a> {
    bot: &'a Bot,
    params: AnswerChatJoinRequestQueryParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> AnswerChatJoinRequestQuery<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_join_request_query_id: impl Into<String>,
        result: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: AnswerChatJoinRequestQueryParams {
                chat_join_request_query_id: chat_join_request_query_id.into(),
                result: result.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "answerChatJoinRequestQuery",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct AnswerGuestQueryParams {
    guest_query_id: String,
    result: InlineQueryResult,
}

/// Use this method to reply to a received guest message. On success, a SentGuestMessage object is
/// returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct AnswerGuestQuery<'a> {
    bot: &'a Bot,
    params: AnswerGuestQueryParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> AnswerGuestQuery<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        guest_query_id: impl Into<String>,
        result: InlineQueryResult,
    ) -> Self {
        Self {
            bot,
            params: AnswerGuestQueryParams {
                guest_query_id: guest_query_id.into(),
                result: result,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<SentGuestMessage> {
        send_params(
            self.bot,
            "answerGuestQuery",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct AnswerInlineQueryParams {
    inline_query_id: String,
    results: Vec<InlineQueryResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cache_time: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_personal: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    next_offset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    button: Option<InlineQueryResultsButton>,
}

/// Use this method to send answers to an inline query. On success, True is returned. No more than 50
/// results per query are allowed.
#[must_use = "builders do nothing until .send().await is called"]
pub struct AnswerInlineQuery<'a> {
    bot: &'a Bot,
    params: AnswerInlineQueryParams,
    attachments: Vec<(String, InputFile)>,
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
                results: results,
                cache_time: None,
                is_personal: None,
                next_offset: None,
                button: None,
            },
            attachments: Vec::new(),
        }
    }

    /// The maximum amount of time in seconds that the result of the inline query may be cached on the
    /// server. Defaults to 300.
    pub fn cache_time(mut self, cache_time: i64) -> Self {
        self.params.cache_time = Some(cache_time);
        self
    }

    /// Pass True if results may be cached on the server side only for the user that sent the query. By
    /// default, results may be returned to any user who sends the same query.
    pub fn is_personal(mut self, is_personal: bool) -> Self {
        self.params.is_personal = Some(is_personal);
        self
    }

    /// Pass the offset that a client should send in the next query with the same text to receive more
    /// results. Pass an empty string if there are no more results or if you don't support pagination.
    /// Offset length can't exceed 64 bytes.
    pub fn next_offset(mut self, next_offset: impl Into<String>) -> Self {
        self.params.next_offset = Some(next_offset.into());
        self
    }

    /// A JSON-serialized object describing a button to be shown above inline query results
    pub fn button(mut self, button: InlineQueryResultsButton) -> Self {
        self.params.button = Some(button);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "answerInlineQuery",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct AnswerPreCheckoutQueryParams {
    pre_checkout_query_id: String,
    ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    error_message: Option<String>,
}

/// Once the user has confirmed their payment and shipping details, the Bot API sends the final
/// confirmation in the form of an Update with the field pre_checkout_query. Use this method to respond
/// to such pre-checkout queries. On success, True is returned. Note: The Bot API must receive an answer
/// within 10 seconds after the pre-checkout query was sent.
#[must_use = "builders do nothing until .send().await is called"]
pub struct AnswerPreCheckoutQuery<'a> {
    bot: &'a Bot,
    params: AnswerPreCheckoutQueryParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> AnswerPreCheckoutQuery<'a> {
    pub(crate) fn new(bot: &'a Bot, pre_checkout_query_id: impl Into<String>, ok: bool) -> Self {
        Self {
            bot,
            params: AnswerPreCheckoutQueryParams {
                pre_checkout_query_id: pre_checkout_query_id.into(),
                ok: ok,
                error_message: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Required if ok is False. Error message in human readable form that explains the reason for failure
    /// to proceed with the checkout (e.g. "Sorry, somebody just bought the last of our amazing black
    /// T-shirts while you were busy filling out your payment details. Please choose a different color or
    /// garment!"). Telegram will display this message to the user.
    pub fn error_message(mut self, error_message: impl Into<String>) -> Self {
        self.params.error_message = Some(error_message.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "answerPreCheckoutQuery",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct AnswerShippingQueryParams {
    shipping_query_id: String,
    ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shipping_options: Option<Vec<ShippingOption>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    error_message: Option<String>,
}

/// If you sent an invoice requesting a shipping address and the parameter is_flexible was specified,
/// the Bot API will send an Update with a shipping_query field to the bot. Use this method to reply to
/// shipping queries. On success, True is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct AnswerShippingQuery<'a> {
    bot: &'a Bot,
    params: AnswerShippingQueryParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> AnswerShippingQuery<'a> {
    pub(crate) fn new(bot: &'a Bot, shipping_query_id: impl Into<String>, ok: bool) -> Self {
        Self {
            bot,
            params: AnswerShippingQueryParams {
                shipping_query_id: shipping_query_id.into(),
                ok: ok,
                shipping_options: None,
                error_message: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Required if ok is True. A JSON-serialized Array of available shipping options.
    pub fn shipping_options(mut self, shipping_options: Vec<ShippingOption>) -> Self {
        self.params.shipping_options = Some(shipping_options);
        self
    }

    /// Required if ok is False. Error message in human readable form that explains why it is impossible to
    /// complete the order (e.g. "Sorry, delivery to your desired address is unavailable"). Telegram will
    /// display this message to the user.
    pub fn error_message(mut self, error_message: impl Into<String>) -> Self {
        self.params.error_message = Some(error_message.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "answerShippingQuery",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct AnswerWebAppQueryParams {
    web_app_query_id: String,
    result: InlineQueryResult,
}

/// Use this method to set the result of an interaction with a Web App and send a corresponding message
/// on behalf of the user to the chat from which the query originated. On success, a SentWebAppMessage
/// object is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct AnswerWebAppQuery<'a> {
    bot: &'a Bot,
    params: AnswerWebAppQueryParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> AnswerWebAppQuery<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        web_app_query_id: impl Into<String>,
        result: InlineQueryResult,
    ) -> Self {
        Self {
            bot,
            params: AnswerWebAppQueryParams {
                web_app_query_id: web_app_query_id.into(),
                result: result,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<SentWebAppMessage> {
        send_params(
            self.bot,
            "answerWebAppQuery",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct AnswerWidgetQueryParams {
    widget_query_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    data: Option<String>,
}

/// Use this method to send an answer to a query from a widget. The query must be answered within 15
/// seconds. The answer is received only by the widget that sent the query and doesn't change data of
/// the widget; use editMessageWidgetData or editSharedWidgetData to change it. On success, True is
/// returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct AnswerWidgetQuery<'a> {
    bot: &'a Bot,
    params: AnswerWidgetQueryParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> AnswerWidgetQuery<'a> {
    pub(crate) fn new(bot: &'a Bot, widget_query_id: impl Into<String>) -> Self {
        Self {
            bot,
            params: AnswerWidgetQueryParams {
                widget_query_id: widget_query_id.into(),
                data: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Data to be returned to the widget, 0-1024 bytes
    pub fn data(mut self, data: impl Into<String>) -> Self {
        self.params.data = Some(data.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "answerWidgetQuery",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct ApproveChatJoinRequestParams {
    chat_id: ChatId,
    user_id: i64,
}

/// Use this method to approve a chat join request. The bot must be an administrator in the chat for
/// this to work and must have the can_invite_users administrator right. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct ApproveChatJoinRequest<'a> {
    bot: &'a Bot,
    params: ApproveChatJoinRequestParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> ApproveChatJoinRequest<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            bot,
            params: ApproveChatJoinRequestParams {
                chat_id: chat_id.into(),
                user_id: user_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "approveChatJoinRequest",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct ApproveSuggestedPostParams {
    chat_id: i64,
    message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    send_date: Option<i64>,
}

/// Use this method to approve a suggested post in a direct messages chat. The bot must have the
/// 'can_post_messages' administrator right in the corresponding channel chat. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct ApproveSuggestedPost<'a> {
    bot: &'a Bot,
    params: ApproveSuggestedPostParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> ApproveSuggestedPost<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: i64, message_id: i64) -> Self {
        Self {
            bot,
            params: ApproveSuggestedPostParams {
                chat_id: chat_id,
                message_id: message_id,
                send_date: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Point in time (Unix timestamp) when the post is expected to be published; omit if the date has
    /// already been specified when the suggested post was created. If specified, then the date must be not
    /// more than 2678400 seconds (30 days) in the future.
    pub fn send_date(mut self, send_date: i64) -> Self {
        self.params.send_date = Some(send_date);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "approveSuggestedPost",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct BanChatMemberParams {
    chat_id: ChatId,
    user_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until_date: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    revoke_messages: Option<bool>,
}

/// Use this method to ban a user in a group, a supergroup or a channel. In the case of supergroups and
/// channels, the user will not be able to return to the chat on their own using invite links, etc.,
/// unless unbanned first. The bot must be an administrator in the chat for this to work and must have
/// the appropriate administrator rights. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct BanChatMember<'a> {
    bot: &'a Bot,
    params: BanChatMemberParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> BanChatMember<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            bot,
            params: BanChatMemberParams {
                chat_id: chat_id.into(),
                user_id: user_id,
                until_date: None,
                revoke_messages: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Date when the user will be unbanned; Unix time. If user is banned for more than 366 days or less
    /// than 30 seconds from the current time they are considered to be banned forever. Applied for
    /// supergroups and channels only.
    pub fn until_date(mut self, until_date: i64) -> Self {
        self.params.until_date = Some(until_date);
        self
    }

    /// Pass True to delete all messages from the chat for the user that is being removed. If False, the
    /// user will be able to see messages in the group that were sent before the user was removed. Always
    /// True for supergroups and channels.
    pub fn revoke_messages(mut self, revoke_messages: bool) -> Self {
        self.params.revoke_messages = Some(revoke_messages);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "banChatMember",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct BanChatSenderChatParams {
    chat_id: ChatId,
    sender_chat_id: i64,
}

/// Use this method to ban a channel chat in a supergroup or a channel. Until the chat is unbanned, the
/// owner of the banned chat won't be able to send messages on behalf of any of their channels. The bot
/// must be an administrator in the supergroup or channel for this to work and must have the appropriate
/// administrator rights. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct BanChatSenderChat<'a> {
    bot: &'a Bot,
    params: BanChatSenderChatParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> BanChatSenderChat<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, sender_chat_id: i64) -> Self {
        Self {
            bot,
            params: BanChatSenderChatParams {
                chat_id: chat_id.into(),
                sender_chat_id: sender_chat_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "banChatSenderChat",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct CloseForumTopicParams {
    chat_id: ChatId,
    message_thread_id: i64,
}

/// Use this method to close an open topic in a forum supergroup chat. The bot must be an administrator
/// in the chat for this to work and must have the can_manage_topics administrator rights, unless it is
/// the creator of the topic. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct CloseForumTopic<'a> {
    bot: &'a Bot,
    params: CloseForumTopicParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> CloseForumTopic<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_thread_id: i64) -> Self {
        Self {
            bot,
            params: CloseForumTopicParams {
                chat_id: chat_id.into(),
                message_thread_id: message_thread_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "closeForumTopic",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct CloseGeneralForumTopicParams {
    chat_id: ChatId,
}

/// Use this method to close an open 'General' topic in a forum supergroup chat. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_topics administrator rights.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct CloseGeneralForumTopic<'a> {
    bot: &'a Bot,
    params: CloseGeneralForumTopicParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> CloseGeneralForumTopic<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: CloseGeneralForumTopicParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "closeGeneralForumTopic",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct ConvertGiftToStarsParams {
    business_connection_id: String,
    owned_gift_id: String,
}

/// Converts a given regular gift to Telegram Stars. Requires the can_convert_gifts_to_stars business
/// bot right. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct ConvertGiftToStars<'a> {
    bot: &'a Bot,
    params: ConvertGiftToStarsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> ConvertGiftToStars<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: ConvertGiftToStarsParams {
                business_connection_id: business_connection_id.into(),
                owned_gift_id: owned_gift_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "convertGiftToStars",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct CopyMessageParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    from_chat_id: ChatId,
    message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    video_start_timestamp: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to copy messages of any kind. Service messages, paid media messages, giveaway
/// messages, giveaway winners messages, invoice messages, and widget messages can't be copied. A quiz
/// poll can be copied only if the value of the field correct_option_ids is known to the bot. The method
/// is analogous to the method forwardMessage, but the copied message doesn't have a link to the
/// original message. Returns the MessageId of the sent message on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct CopyMessage<'a> {
    bot: &'a Bot,
    params: CopyMessageParams,
    attachments: Vec<(String, InputFile)>,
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
                direct_messages_topic_id: None,
                from_chat_id: from_chat_id.into(),
                message_id: message_id,
                video_start_timestamp: None,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// New start timestamp for the copied video in the message
    pub fn video_start_timestamp(mut self, video_start_timestamp: i64) -> Self {
        self.params.video_start_timestamp = Some(video_start_timestamp);
        self
    }

    /// New caption for media, 0-1024 characters after entities parsing. If not specified, the original
    /// caption is kept.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the new caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the new caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Pass True if the caption must be shown above the message media. Ignored if a new caption isn't
    /// specified.
    pub fn show_caption_above_media(mut self, show_caption_above_media: bool) -> Self {
        self.params.show_caption_above_media = Some(show_caption_above_media);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; only available when copying to
    /// private chats
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<MessageId> {
        send_params(
            self.bot,
            "copyMessage",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct CopyMessagesParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    from_chat_id: ChatId,
    message_ids: Vec<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    remove_caption: Option<bool>,
}

/// Use this method to copy messages of any kind. If some of the specified messages can't be found or
/// copied, they are skipped. Service messages, paid media messages, giveaway messages, giveaway winners
/// messages, invoice messages, and widget messages can't be copied. A quiz poll can be copied only if
/// the value of the field correct_option_ids is known to the bot. The method is analogous to the method
/// forwardMessages, but the copied messages don't have a link to the original message. Album grouping
/// is kept for copied messages. On success, an Array of MessageId of the sent messages is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct CopyMessages<'a> {
    bot: &'a Bot,
    params: CopyMessagesParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> CopyMessages<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_ids: Vec<i64>,
    ) -> Self {
        Self {
            bot,
            params: CopyMessagesParams {
                chat_id: chat_id.into(),
                message_thread_id: None,
                direct_messages_topic_id: None,
                from_chat_id: from_chat_id.into(),
                message_ids: message_ids,
                disable_notification: None,
                protect_content: None,
                remove_caption: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the messages will be sent; required if the messages
    /// are sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// Sends the messages silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent messages from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to copy the messages without their captions
    pub fn remove_caption(mut self, remove_caption: bool) -> Self {
        self.params.remove_caption = Some(remove_caption);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Vec<MessageId>> {
        send_params(
            self.bot,
            "copyMessages",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct CreateChatInviteLinkParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expire_date: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    member_limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    creates_join_request: Option<bool>,
}

/// Use this method to create an additional invite link for a chat. The bot must be an administrator in
/// the chat for this to work and must have the appropriate administrator rights. The link can be
/// revoked using the method revokeChatInviteLink. Returns the new invite link as ChatInviteLink object.
#[must_use = "builders do nothing until .send().await is called"]
pub struct CreateChatInviteLink<'a> {
    bot: &'a Bot,
    params: CreateChatInviteLinkParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> CreateChatInviteLink<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: CreateChatInviteLinkParams {
                chat_id: chat_id.into(),
                name: None,
                expire_date: None,
                member_limit: None,
                creates_join_request: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Invite link name; 0-32 characters
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.params.name = Some(name.into());
        self
    }

    /// Point in time (Unix timestamp) when the link will expire
    pub fn expire_date(mut self, expire_date: i64) -> Self {
        self.params.expire_date = Some(expire_date);
        self
    }

    /// The maximum number of users that can be members of the chat simultaneously after joining the chat
    /// via this invite link; 1-99999
    pub fn member_limit(mut self, member_limit: i64) -> Self {
        self.params.member_limit = Some(member_limit);
        self
    }

    /// True, if users joining the chat via the link need to be approved by chat administrators. If True,
    /// member_limit can't be specified.
    pub fn creates_join_request(mut self, creates_join_request: bool) -> Self {
        self.params.creates_join_request = Some(creates_join_request);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<ChatInviteLink> {
        send_params(
            self.bot,
            "createChatInviteLink",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct CreateChatSubscriptionInviteLinkParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    subscription_period: i64,
    subscription_price: i64,
}

/// Use this method to create a subscription invite link for a channel chat. The bot must have the
/// can_invite_users administrator rights. The link can be edited using the method
/// editChatSubscriptionInviteLink or revoked using the method revokeChatInviteLink. Returns the new
/// invite link as a ChatInviteLink object.
#[must_use = "builders do nothing until .send().await is called"]
pub struct CreateChatSubscriptionInviteLink<'a> {
    bot: &'a Bot,
    params: CreateChatSubscriptionInviteLinkParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> CreateChatSubscriptionInviteLink<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        subscription_period: i64,
        subscription_price: i64,
    ) -> Self {
        Self {
            bot,
            params: CreateChatSubscriptionInviteLinkParams {
                chat_id: chat_id.into(),
                name: None,
                subscription_period: subscription_period,
                subscription_price: subscription_price,
            },
            attachments: Vec::new(),
        }
    }

    /// Invite link name; 0-32 characters
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.params.name = Some(name.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<ChatInviteLink> {
        send_params(
            self.bot,
            "createChatSubscriptionInviteLink",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct CreateForumTopicParams {
    chat_id: ChatId,
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon_color: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon_custom_emoji_id: Option<String>,
}

/// Use this method to create a topic in a forum supergroup chat or a private chat with a user. In the
/// case of a supergroup chat the bot must be an administrator in the chat for this to work and must
/// have the can_manage_topics administrator right. In the case of a private chat, a link to the topic
/// can be created in the format https://t.me/<bot_username>/<message_thread_id>; the link opens the
/// topic only for the user. Returns information about the created topic as a ForumTopic object.
#[must_use = "builders do nothing until .send().await is called"]
pub struct CreateForumTopic<'a> {
    bot: &'a Bot,
    params: CreateForumTopicParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> CreateForumTopic<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, name: impl Into<String>) -> Self {
        Self {
            bot,
            params: CreateForumTopicParams {
                chat_id: chat_id.into(),
                name: name.into(),
                icon_color: None,
                icon_custom_emoji_id: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Color of the topic icon in RGB format. Currently, must be one of 7322096 (0x6FB9F0), 16766590
    /// (0xFFD67E), 13338331 (0xCB86DB), 9367192 (0x8EEE98), 16749490 (0xFF93B2), or 16478047 (0xFB6F5F).
    pub fn icon_color(mut self, icon_color: i64) -> Self {
        self.params.icon_color = Some(icon_color);
        self
    }

    /// Unique identifier of the custom emoji shown as the topic icon. Use getForumTopicIconStickers to get
    /// all allowed custom emoji identifiers.
    pub fn icon_custom_emoji_id(mut self, icon_custom_emoji_id: impl Into<String>) -> Self {
        self.params.icon_custom_emoji_id = Some(icon_custom_emoji_id.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<ForumTopic> {
        send_params(
            self.bot,
            "createForumTopic",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct CreateInvoiceLinkParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    title: String,
    description: String,
    payload: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    provider_token: Option<String>,
    currency: String,
    prices: Vec<LabeledPrice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    subscription_period: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max_tip_amount: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_tip_amounts: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    provider_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    photo_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    photo_size: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    photo_width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    photo_height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    need_name: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    need_phone_number: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    need_email: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    need_shipping_address: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    send_phone_number_to_provider: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    send_email_to_provider: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_flexible: Option<bool>,
}

/// Use this method to create a link for an invoice. Returns the created invoice link as String on
/// success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct CreateInvoiceLink<'a> {
    bot: &'a Bot,
    params: CreateInvoiceLinkParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> CreateInvoiceLink<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: Vec<LabeledPrice>,
    ) -> Self {
        Self {
            bot,
            params: CreateInvoiceLinkParams {
                business_connection_id: None,
                title: title.into(),
                description: description.into(),
                payload: payload.into(),
                provider_token: None,
                currency: currency.into(),
                prices: prices,
                subscription_period: None,
                max_tip_amount: None,
                suggested_tip_amounts: None,
                provider_data: None,
                photo_url: None,
                photo_size: None,
                photo_width: None,
                photo_height: None,
                need_name: None,
                need_phone_number: None,
                need_email: None,
                need_shipping_address: None,
                send_phone_number_to_provider: None,
                send_email_to_provider: None,
                is_flexible: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the link will be created. For
    /// payments in Telegram Stars only.
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Payment provider token, obtained via @BotFather. Pass an empty string for payments in Telegram
    /// Stars.
    pub fn provider_token(mut self, provider_token: impl Into<String>) -> Self {
        self.params.provider_token = Some(provider_token.into());
        self
    }

    /// The number of seconds the subscription will be active for before the next payment. The currency must
    /// be set to "XTR" (Telegram Stars) if the parameter is used. Currently, it must always be 2592000 (30
    /// days) if specified. Any number of subscriptions can be active for a given bot at the same time,
    /// including multiple concurrent subscriptions from the same user. Subscription price must no exceed
    /// 10000 Telegram Stars.
    pub fn subscription_period(mut self, subscription_period: i64) -> Self {
        self.params.subscription_period = Some(subscription_period);
        self
    }

    /// The maximum accepted amount for tips in the smallest units of the currency (integer, not
    /// float/double). For example, for a maximum tip of US$ 1.45 pass max_tip_amount = 145. See the exp
    /// parameter in currencies.json, it shows the number of digits past the decimal point for each currency
    /// (2 for the majority of currencies). Defaults to 0. Not supported for payments in Telegram Stars.
    pub fn max_tip_amount(mut self, max_tip_amount: i64) -> Self {
        self.params.max_tip_amount = Some(max_tip_amount);
        self
    }

    /// A JSON-serialized Array of suggested amounts of tips in the smallest units of the currency (integer,
    /// not float/double). At most 4 suggested tip amounts can be specified. The suggested tip amounts must
    /// be positive, passed in a strictly increased order and must not exceed max_tip_amount.
    pub fn suggested_tip_amounts(mut self, suggested_tip_amounts: Vec<i64>) -> Self {
        self.params.suggested_tip_amounts = Some(suggested_tip_amounts);
        self
    }

    /// JSON-serialized data about the invoice, which will be shared with the payment provider. A detailed
    /// description of required fields should be provided by the payment provider.
    pub fn provider_data(mut self, provider_data: impl Into<String>) -> Self {
        self.params.provider_data = Some(provider_data.into());
        self
    }

    /// URL of the product photo for the invoice. Can be a photo of the goods or a marketing image for a
    /// service.
    pub fn photo_url(mut self, photo_url: impl Into<String>) -> Self {
        self.params.photo_url = Some(photo_url.into());
        self
    }

    /// Photo size in bytes
    pub fn photo_size(mut self, photo_size: i64) -> Self {
        self.params.photo_size = Some(photo_size);
        self
    }

    /// Photo width
    pub fn photo_width(mut self, photo_width: i64) -> Self {
        self.params.photo_width = Some(photo_width);
        self
    }

    /// Photo height
    pub fn photo_height(mut self, photo_height: i64) -> Self {
        self.params.photo_height = Some(photo_height);
        self
    }

    /// Pass True if you require the user's full name to complete the order. Ignored for payments in
    /// Telegram Stars.
    pub fn need_name(mut self, need_name: bool) -> Self {
        self.params.need_name = Some(need_name);
        self
    }

    /// Pass True if you require the user's phone number to complete the order. Ignored for payments in
    /// Telegram Stars.
    pub fn need_phone_number(mut self, need_phone_number: bool) -> Self {
        self.params.need_phone_number = Some(need_phone_number);
        self
    }

    /// Pass True if you require the user's email address to complete the order. Ignored for payments in
    /// Telegram Stars.
    pub fn need_email(mut self, need_email: bool) -> Self {
        self.params.need_email = Some(need_email);
        self
    }

    /// Pass True if you require the user's shipping address to complete the order. Ignored for payments in
    /// Telegram Stars.
    pub fn need_shipping_address(mut self, need_shipping_address: bool) -> Self {
        self.params.need_shipping_address = Some(need_shipping_address);
        self
    }

    /// Pass True if the user's phone number should be sent to the provider. Ignored for payments in
    /// Telegram Stars.
    pub fn send_phone_number_to_provider(mut self, send_phone_number_to_provider: bool) -> Self {
        self.params.send_phone_number_to_provider = Some(send_phone_number_to_provider);
        self
    }

    /// Pass True if the user's email address should be sent to the provider. Ignored for payments in
    /// Telegram Stars.
    pub fn send_email_to_provider(mut self, send_email_to_provider: bool) -> Self {
        self.params.send_email_to_provider = Some(send_email_to_provider);
        self
    }

    /// Pass True if the final price depends on the shipping method. Ignored for payments in Telegram Stars.
    pub fn is_flexible(mut self, is_flexible: bool) -> Self {
        self.params.is_flexible = Some(is_flexible);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<String> {
        send_params(
            self.bot,
            "createInvoiceLink",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct CreateNewStickerSetParams {
    user_id: i64,
    name: String,
    title: String,
    stickers: Vec<InputSticker>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sticker_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    needs_repainting: Option<bool>,
}

/// Use this method to create a new sticker set owned by a user. The bot will be able to edit the
/// sticker set thus created. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct CreateNewStickerSet<'a> {
    bot: &'a Bot,
    params: CreateNewStickerSetParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> CreateNewStickerSet<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        user_id: i64,
        name: impl Into<String>,
        title: impl Into<String>,
        stickers: Vec<InputSticker>,
    ) -> Self {
        Self {
            bot,
            params: CreateNewStickerSetParams {
                user_id: user_id,
                name: name.into(),
                title: title.into(),
                stickers: stickers,
                sticker_type: None,
                needs_repainting: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Type of stickers in the set, pass "regular", "mask", or "custom_emoji". By default, a regular
    /// sticker set is created.
    pub fn sticker_type(mut self, sticker_type: impl Into<String>) -> Self {
        self.params.sticker_type = Some(sticker_type.into());
        self
    }

    /// Pass True if stickers in the sticker set must be repainted to the color of text when used in
    /// messages, the accent color if used as emoji status, white on chat photos, or another appropriate
    /// color based on context; for custom emoji sticker sets only
    pub fn needs_repainting(mut self, needs_repainting: bool) -> Self {
        self.params.needs_repainting = Some(needs_repainting);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "createNewStickerSet",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeclineChatJoinRequestParams {
    chat_id: ChatId,
    user_id: i64,
}

/// Use this method to decline a chat join request. The bot must be an administrator in the chat for
/// this to work and must have the can_invite_users administrator right. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeclineChatJoinRequest<'a> {
    bot: &'a Bot,
    params: DeclineChatJoinRequestParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeclineChatJoinRequest<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            bot,
            params: DeclineChatJoinRequestParams {
                chat_id: chat_id.into(),
                user_id: user_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "declineChatJoinRequest",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeclineSuggestedPostParams {
    chat_id: i64,
    message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    comment: Option<String>,
}

/// Use this method to decline a suggested post in a direct messages chat. The bot must have the
/// 'can_manage_direct_messages' administrator right in the corresponding channel chat. Returns True on
/// success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeclineSuggestedPost<'a> {
    bot: &'a Bot,
    params: DeclineSuggestedPostParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeclineSuggestedPost<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: i64, message_id: i64) -> Self {
        Self {
            bot,
            params: DeclineSuggestedPostParams {
                chat_id: chat_id,
                message_id: message_id,
                comment: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Comment for the creator of the suggested post; 0-128 characters
    pub fn comment(mut self, comment: impl Into<String>) -> Self {
        self.params.comment = Some(comment.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "declineSuggestedPost",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteAllMessageReactionsParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    actor_chat_id: Option<i64>,
}

/// Use this method to remove up to 10000 recent reactions in a group or a supergroup chat added by a
/// given user or chat. The bot must have the 'can_delete_messages' administrator right in the chat.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteAllMessageReactions<'a> {
    bot: &'a Bot,
    params: DeleteAllMessageReactionsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteAllMessageReactions<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: DeleteAllMessageReactionsParams {
                chat_id: chat_id.into(),
                user_id: None,
                actor_chat_id: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Identifier of the user whose reactions will be removed, if the reactions were added by a user
    pub fn user_id(mut self, user_id: i64) -> Self {
        self.params.user_id = Some(user_id);
        self
    }

    /// Identifier of the chat whose reactions will be removed, if the reactions were added by a chat
    pub fn actor_chat_id(mut self, actor_chat_id: i64) -> Self {
        self.params.actor_chat_id = Some(actor_chat_id);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteAllMessageReactions",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteBusinessAccountGiftParams {
    business_connection_id: String,
    owned_gift_id: String,
}

/// Deletes a regular gift owned by a managed business account without receiving Telegram Stars for it.
/// Requires the can_convert_gifts_to_stars business bot right. The gift can be deleted only if it isn't
/// limited (the field total_count of the Gift is omitted) and wasn't refunded. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteBusinessAccountGift<'a> {
    bot: &'a Bot,
    params: DeleteBusinessAccountGiftParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteBusinessAccountGift<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: DeleteBusinessAccountGiftParams {
                business_connection_id: business_connection_id.into(),
                owned_gift_id: owned_gift_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteBusinessAccountGift",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteBusinessMessagesParams {
    business_connection_id: String,
    message_ids: Vec<i64>,
}

/// Delete messages on behalf of a business account. Requires the can_delete_sent_messages business bot
/// right to delete messages sent by the bot itself, or the can_delete_all_messages business bot right
/// to delete any message. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteBusinessMessages<'a> {
    bot: &'a Bot,
    params: DeleteBusinessMessagesParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteBusinessMessages<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        message_ids: Vec<i64>,
    ) -> Self {
        Self {
            bot,
            params: DeleteBusinessMessagesParams {
                business_connection_id: business_connection_id.into(),
                message_ids: message_ids,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteBusinessMessages",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteChatPhotoParams {
    chat_id: ChatId,
}

/// Use this method to delete a chat photo. Photos can't be changed for private chats. The bot must be
/// an administrator in the chat for this to work and must have the appropriate administrator rights.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteChatPhoto<'a> {
    bot: &'a Bot,
    params: DeleteChatPhotoParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteChatPhoto<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: DeleteChatPhotoParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteChatPhoto",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteChatStickerSetParams {
    chat_id: ChatId,
}

/// Use this method to delete a group sticker set from a supergroup. The bot must be an administrator in
/// the chat for this to work and must have the appropriate administrator rights. Use the field
/// can_set_sticker_set optionally returned in getChat requests to check if the bot can use this method.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteChatStickerSet<'a> {
    bot: &'a Bot,
    params: DeleteChatStickerSetParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteChatStickerSet<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: DeleteChatStickerSetParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteChatStickerSet",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteEphemeralMessageParams {
    chat_id: ChatId,
    receiver_user_id: i64,
    ephemeral_message_id: i64,
}

/// Use this method to delete an ephemeral message. Note that it is not guaranteed that the user will
/// receive the message deletion event, especially if they are offline. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteEphemeralMessage<'a> {
    bot: &'a Bot,
    params: DeleteEphemeralMessageParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteEphemeralMessage<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> Self {
        Self {
            bot,
            params: DeleteEphemeralMessageParams {
                chat_id: chat_id.into(),
                receiver_user_id: receiver_user_id,
                ephemeral_message_id: ephemeral_message_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteEphemeralMessage",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteForumTopicParams {
    chat_id: ChatId,
    message_thread_id: i64,
}

/// Use this method to delete a forum topic along with all its messages in a forum supergroup chat or a
/// private chat with a user. In the case of a supergroup chat the bot must be an administrator in the
/// chat for this to work and must have the can_delete_messages administrator rights. Returns True on
/// success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteForumTopic<'a> {
    bot: &'a Bot,
    params: DeleteForumTopicParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteForumTopic<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_thread_id: i64) -> Self {
        Self {
            bot,
            params: DeleteForumTopicParams {
                chat_id: chat_id.into(),
                message_thread_id: message_thread_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteForumTopic",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteMessageParams {
    chat_id: ChatId,
    message_id: i64,
}

/// Use this method to delete a message, including service messages, with the following limitations: - A
/// message can only be deleted if it was sent less than 48 hours ago. - Service messages about a
/// supergroup, channel, or forum topic creation can't be deleted. - A dice message in a private chat
/// can only be deleted if it was sent more than 24 hours ago. - Bots can delete outgoing messages in
/// private chats, groups, and supergroups. - Bots can delete incoming messages in private chats. - Bots
/// granted can_post_messages permissions can delete outgoing messages in channels. - If the bot is an
/// administrator of a group, it can delete any message there. - If the bot has can_delete_messages
/// administrator right in a supergroup or a channel, it can delete any message there. - If the bot has
/// can_manage_direct_messages administrator right in a channel, it can delete any message in the
/// corresponding direct messages chat. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteMessage<'a> {
    bot: &'a Bot,
    params: DeleteMessageParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteMessage<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self {
            bot,
            params: DeleteMessageParams {
                chat_id: chat_id.into(),
                message_id: message_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteMessage",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteMessageReactionParams {
    chat_id: ChatId,
    message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    actor_chat_id: Option<i64>,
}

/// Use this method to remove a reaction from a message in a group or a supergroup chat. The bot must
/// have the 'can_delete_messages' administrator right in the chat. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteMessageReaction<'a> {
    bot: &'a Bot,
    params: DeleteMessageReactionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteMessageReaction<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self {
            bot,
            params: DeleteMessageReactionParams {
                chat_id: chat_id.into(),
                message_id: message_id,
                user_id: None,
                actor_chat_id: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Identifier of the user whose reaction will be removed, if the reaction was added by a user
    pub fn user_id(mut self, user_id: i64) -> Self {
        self.params.user_id = Some(user_id);
        self
    }

    /// Identifier of the chat whose reaction will be removed, if the reaction was added by a chat
    pub fn actor_chat_id(mut self, actor_chat_id: i64) -> Self {
        self.params.actor_chat_id = Some(actor_chat_id);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteMessageReaction",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteMessagesParams {
    chat_id: ChatId,
    message_ids: Vec<i64>,
}

/// Use this method to delete multiple messages simultaneously. If some of the specified messages can't
/// be found, they are skipped. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteMessages<'a> {
    bot: &'a Bot,
    params: DeleteMessagesParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteMessages<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_ids: Vec<i64>) -> Self {
        Self {
            bot,
            params: DeleteMessagesParams {
                chat_id: chat_id.into(),
                message_ids: message_ids,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteMessages",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteMyCommandsParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scope: Option<BotCommandScope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Use this method to delete the list of the bot's commands for the given scope and user language.
/// After deletion, higher level commands will be shown to affected users. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteMyCommands<'a> {
    bot: &'a Bot,
    params: DeleteMyCommandsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteMyCommands<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: DeleteMyCommandsParams {
                scope: None,
                language_code: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A JSON-serialized object, describing scope of users for which the commands are relevant. Defaults to
    /// BotCommandScopeDefault.
    pub fn scope(mut self, scope: BotCommandScope) -> Self {
        self.params.scope = Some(scope);
        self
    }

    /// A two-letter ISO 639-1 language code. If empty, commands will be applied to all users from the given
    /// scope, for whose language there are no dedicated commands.
    pub fn language_code(mut self, language_code: impl Into<String>) -> Self {
        self.params.language_code = Some(language_code.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteMyCommands",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteStickerFromSetParams {
    sticker: String,
}

/// Use this method to delete a sticker from a set created by the bot. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteStickerFromSet<'a> {
    bot: &'a Bot,
    params: DeleteStickerFromSetParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteStickerFromSet<'a> {
    pub(crate) fn new(bot: &'a Bot, sticker: impl Into<String>) -> Self {
        Self {
            bot,
            params: DeleteStickerFromSetParams {
                sticker: sticker.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteStickerFromSet",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteStickerSetParams {
    name: String,
}

/// Use this method to delete a sticker set that was created by the bot. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteStickerSet<'a> {
    bot: &'a Bot,
    params: DeleteStickerSetParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteStickerSet<'a> {
    pub(crate) fn new(bot: &'a Bot, name: impl Into<String>) -> Self {
        Self {
            bot,
            params: DeleteStickerSetParams { name: name.into() },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteStickerSet",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteStoryParams {
    business_connection_id: String,
    story_id: i64,
}

/// Deletes a story previously posted by the bot on behalf of a managed business account. Requires the
/// can_manage_stories business bot right. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteStory<'a> {
    bot: &'a Bot,
    params: DeleteStoryParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteStory<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        story_id: i64,
    ) -> Self {
        Self {
            bot,
            params: DeleteStoryParams {
                business_connection_id: business_connection_id.into(),
                story_id: story_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteStory",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct DeleteWebhookParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    drop_pending_updates: Option<bool>,
}

/// Use this method to remove webhook integration if you decide to switch back to getUpdates. Returns
/// True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct DeleteWebhook<'a> {
    bot: &'a Bot,
    params: DeleteWebhookParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> DeleteWebhook<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: DeleteWebhookParams {
                drop_pending_updates: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True to drop all pending updates
    pub fn drop_pending_updates(mut self, drop_pending_updates: bool) -> Self {
        self.params.drop_pending_updates = Some(drop_pending_updates);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "deleteWebhook",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditChatInviteLinkParams {
    chat_id: ChatId,
    invite_link: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expire_date: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    member_limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    creates_join_request: Option<bool>,
}

/// Use this method to edit a non-primary invite link created by the bot. The bot must be an
/// administrator in the chat for this to work and must have the appropriate administrator rights.
/// Returns the edited invite link as a ChatInviteLink object.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditChatInviteLink<'a> {
    bot: &'a Bot,
    params: EditChatInviteLinkParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditChatInviteLink<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        invite_link: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: EditChatInviteLinkParams {
                chat_id: chat_id.into(),
                invite_link: invite_link.into(),
                name: None,
                expire_date: None,
                member_limit: None,
                creates_join_request: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Invite link name; 0-32 characters
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.params.name = Some(name.into());
        self
    }

    /// Point in time (Unix timestamp) when the link will expire
    pub fn expire_date(mut self, expire_date: i64) -> Self {
        self.params.expire_date = Some(expire_date);
        self
    }

    /// The maximum number of users that can be members of the chat simultaneously after joining the chat
    /// via this invite link; 1-99999
    pub fn member_limit(mut self, member_limit: i64) -> Self {
        self.params.member_limit = Some(member_limit);
        self
    }

    /// True, if users joining the chat via the link need to be approved by chat administrators. If True,
    /// member_limit can't be specified.
    pub fn creates_join_request(mut self, creates_join_request: bool) -> Self {
        self.params.creates_join_request = Some(creates_join_request);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<ChatInviteLink> {
        send_params(
            self.bot,
            "editChatInviteLink",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditChatSubscriptionInviteLinkParams {
    chat_id: ChatId,
    invite_link: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}

/// Use this method to edit a subscription invite link created by the bot. The bot must have the
/// can_invite_users administrator rights. Returns the edited invite link as a ChatInviteLink object.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditChatSubscriptionInviteLink<'a> {
    bot: &'a Bot,
    params: EditChatSubscriptionInviteLinkParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditChatSubscriptionInviteLink<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        invite_link: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: EditChatSubscriptionInviteLinkParams {
                chat_id: chat_id.into(),
                invite_link: invite_link.into(),
                name: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Invite link name; 0-32 characters
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.params.name = Some(name.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<ChatInviteLink> {
        send_params(
            self.bot,
            "editChatSubscriptionInviteLink",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditEphemeralMessageCaptionParams {
    chat_id: ChatId,
    receiver_user_id: i64,
    ephemeral_message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to edit the caption of an ephemeral message. Note that it is not guaranteed that the
/// user will receive the message edit event, especially if they are offline. On success, True is
/// returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditEphemeralMessageCaption<'a> {
    bot: &'a Bot,
    params: EditEphemeralMessageCaptionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditEphemeralMessageCaption<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> Self {
        Self {
            bot,
            params: EditEphemeralMessageCaptionParams {
                chat_id: chat_id.into(),
                receiver_user_id: receiver_user_id,
                ephemeral_message_id: ephemeral_message_id,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// New caption of the message, 0-1024 characters after entities parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the message caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Pass True if the caption must be shown above the message media. Supported only for animation, photo
    /// and video messages.
    pub fn show_caption_above_media(mut self, show_caption_above_media: bool) -> Self {
        self.params.show_caption_above_media = Some(show_caption_above_media);
        self
    }

    /// A JSON-serialized object for an inline keyboard
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "editEphemeralMessageCaption",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditEphemeralMessageMediaParams {
    chat_id: ChatId,
    receiver_user_id: i64,
    ephemeral_message_id: i64,
    media: InputMedia,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to edit the media of an ephemeral message. Note that it is not guaranteed that the
/// user will receive the message edit event, especially if they are offline. On success, True is
/// returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditEphemeralMessageMedia<'a> {
    bot: &'a Bot,
    params: EditEphemeralMessageMediaParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditEphemeralMessageMedia<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
        media: InputMedia,
    ) -> Self {
        Self {
            bot,
            params: EditEphemeralMessageMediaParams {
                chat_id: chat_id.into(),
                receiver_user_id: receiver_user_id,
                ephemeral_message_id: ephemeral_message_id,
                media: media,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A JSON-serialized object for an inline keyboard
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "editEphemeralMessageMedia",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditEphemeralMessageReplyMarkupParams {
    chat_id: ChatId,
    receiver_user_id: i64,
    ephemeral_message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to edit only the reply markup of an ephemeral message. Note that it is not
/// guaranteed that the user will receive the message edit event, especially if they are offline. On
/// success, True is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditEphemeralMessageReplyMarkup<'a> {
    bot: &'a Bot,
    params: EditEphemeralMessageReplyMarkupParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditEphemeralMessageReplyMarkup<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> Self {
        Self {
            bot,
            params: EditEphemeralMessageReplyMarkupParams {
                chat_id: chat_id.into(),
                receiver_user_id: receiver_user_id,
                ephemeral_message_id: ephemeral_message_id,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A JSON-serialized object for an inline keyboard
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "editEphemeralMessageReplyMarkup",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditEphemeralMessageTextParams {
    chat_id: ChatId,
    receiver_user_id: i64,
    ephemeral_message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rich_message: Option<InputRichMessage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    link_preview_options: Option<LinkPreviewOptions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to edit an ephemeral text or rich message. Note that it is not guaranteed that the
/// user will receive the message edit event, especially if they are offline. On success, True is
/// returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditEphemeralMessageText<'a> {
    bot: &'a Bot,
    params: EditEphemeralMessageTextParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditEphemeralMessageText<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> Self {
        Self {
            bot,
            params: EditEphemeralMessageTextParams {
                chat_id: chat_id.into(),
                receiver_user_id: receiver_user_id,
                ephemeral_message_id: ephemeral_message_id,
                text: None,
                parse_mode: None,
                entities: None,
                rich_message: None,
                link_preview_options: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// New text of the message, 1-4096 characters after entity parsing; required if rich_message isn't
    /// specified
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.params.text = Some(text.into());
        self
    }

    /// Mode for parsing entities in the message text. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in message text, which can be specified
    /// instead of parse_mode
    pub fn entities(mut self, entities: Vec<MessageEntity>) -> Self {
        self.params.entities = Some(entities);
        self
    }

    /// New rich content of the message; required if text isn't specified
    pub fn rich_message(mut self, rich_message: InputRichMessage) -> Self {
        self.params.rich_message = Some(rich_message);
        self
    }

    /// Link preview generation options for the message
    pub fn link_preview_options(mut self, link_preview_options: LinkPreviewOptions) -> Self {
        self.params.link_preview_options = Some(link_preview_options);
        self
    }

    /// A JSON-serialized object for an inline keyboard
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "editEphemeralMessageText",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditForumTopicParams {
    chat_id: ChatId,
    message_thread_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon_custom_emoji_id: Option<String>,
}

/// Use this method to edit name and icon of a topic in a forum supergroup chat or a private chat with a
/// user. In the case of a supergroup chat the bot must be an administrator in the chat for this to work
/// and must have the can_manage_topics administrator rights, unless it is the creator of the topic.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditForumTopic<'a> {
    bot: &'a Bot,
    params: EditForumTopicParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditForumTopic<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_thread_id: i64) -> Self {
        Self {
            bot,
            params: EditForumTopicParams {
                chat_id: chat_id.into(),
                message_thread_id: message_thread_id,
                name: None,
                icon_custom_emoji_id: None,
            },
            attachments: Vec::new(),
        }
    }

    /// New topic name, 0-128 characters. If not specified or empty, the current name of the topic will be
    /// kept.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.params.name = Some(name.into());
        self
    }

    /// New unique identifier of the custom emoji shown as the topic icon. Use getForumTopicIconStickers to
    /// get all allowed custom emoji identifiers. Pass an empty string to remove the icon. If not specified,
    /// the current icon will be kept.
    pub fn icon_custom_emoji_id(mut self, icon_custom_emoji_id: impl Into<String>) -> Self {
        self.params.icon_custom_emoji_id = Some(icon_custom_emoji_id.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "editForumTopic",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditGeneralForumTopicParams {
    chat_id: ChatId,
    name: String,
}

/// Use this method to edit the name of the 'General' topic in a forum supergroup chat. The bot must be
/// an administrator in the chat for this to work and must have the can_manage_topics administrator
/// rights. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditGeneralForumTopic<'a> {
    bot: &'a Bot,
    params: EditGeneralForumTopicParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditGeneralForumTopic<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, name: impl Into<String>) -> Self {
        Self {
            bot,
            params: EditGeneralForumTopicParams {
                chat_id: chat_id.into(),
                name: name.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "editGeneralForumTopic",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditMessageCaptionParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inline_message_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to edit captions of messages. On success, if the edited message is not an inline
/// message, the edited Message is returned, otherwise True is returned. Note that business messages
/// that were not sent by the bot and do not contain an inline keyboard can only be edited within 48
/// hours from the time they were sent.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditMessageCaption<'a> {
    bot: &'a Bot,
    params: EditMessageCaptionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditMessageCaption<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: EditMessageCaptionParams {
                business_connection_id: None,
                chat_id: None,
                message_id: None,
                inline_message_id: None,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username of
    /// the target bot, supergroup, or channel in the format @username.
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Identifier of the message to edit.
    pub fn message_id(mut self, message_id: i64) -> Self {
        self.params.message_id = Some(message_id);
        self
    }

    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    pub fn inline_message_id(mut self, inline_message_id: impl Into<String>) -> Self {
        self.params.inline_message_id = Some(inline_message_id.into());
        self
    }

    /// New caption of the message, 0-1024 characters after entities parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the message caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Pass True if the caption must be shown above the message media. Supported only for animation, photo
    /// and video messages.
    pub fn show_caption_above_media(mut self, show_caption_above_media: bool) -> Self {
        self.params.show_caption_above_media = Some(show_caption_above_media);
        self
    }

    /// A JSON-serialized object for an inline keyboard
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<MessageOrBool> {
        send_params(
            self.bot,
            "editMessageCaption",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditMessageChecklistParams {
    business_connection_id: String,
    chat_id: ChatId,
    message_id: i64,
    checklist: InputChecklist,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to edit a checklist on behalf of a connected business account. On success, the
/// edited Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditMessageChecklist<'a> {
    bot: &'a Bot,
    params: EditMessageChecklistParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditMessageChecklist<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        chat_id: impl Into<ChatId>,
        message_id: i64,
        checklist: InputChecklist,
    ) -> Self {
        Self {
            bot,
            params: EditMessageChecklistParams {
                business_connection_id: business_connection_id.into(),
                chat_id: chat_id.into(),
                message_id: message_id,
                checklist: checklist,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A JSON-serialized object for the new inline keyboard for the message
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "editMessageChecklist",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditMessageLiveLocationParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inline_message_id: Option<String>,
    latitude: f64,
    longitude: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    live_period: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    horizontal_accuracy: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    heading: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    proximity_alert_radius: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to edit live location messages. A location can be edited until its live_period
/// expires or editing is explicitly disabled by a call to stopMessageLiveLocation. On success, if the
/// edited message is not an inline message, the edited Message is returned, otherwise True is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditMessageLiveLocation<'a> {
    bot: &'a Bot,
    params: EditMessageLiveLocationParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditMessageLiveLocation<'a> {
    pub(crate) fn new(bot: &'a Bot, latitude: f64, longitude: f64) -> Self {
        Self {
            bot,
            params: EditMessageLiveLocationParams {
                business_connection_id: None,
                chat_id: None,
                message_id: None,
                inline_message_id: None,
                latitude: latitude,
                longitude: longitude,
                live_period: None,
                horizontal_accuracy: None,
                heading: None,
                proximity_alert_radius: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username of
    /// the target bot, supergroup, or channel in the format @username.
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Identifier of the message to edit.
    pub fn message_id(mut self, message_id: i64) -> Self {
        self.params.message_id = Some(message_id);
        self
    }

    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    pub fn inline_message_id(mut self, inline_message_id: impl Into<String>) -> Self {
        self.params.inline_message_id = Some(inline_message_id.into());
        self
    }

    /// New period in seconds during which the location can be updated, starting from the message send date.
    /// If 0x7FFFFFFF is specified, then the location can be updated forever. Otherwise, the new value must
    /// not exceed the current live_period by more than a day, and the live location expiration date must
    /// remain within the next 90 days. If not specified, then live_period remains unchanged.
    pub fn live_period(mut self, live_period: i64) -> Self {
        self.params.live_period = Some(live_period);
        self
    }

    /// The radius of uncertainty for the location, measured in meters; 0-1500
    pub fn horizontal_accuracy(mut self, horizontal_accuracy: f64) -> Self {
        self.params.horizontal_accuracy = Some(horizontal_accuracy);
        self
    }

    /// Direction in which the user is moving, in degrees. Must be between 1 and 360 if specified.
    pub fn heading(mut self, heading: i64) -> Self {
        self.params.heading = Some(heading);
        self
    }

    /// The maximum distance for proximity alerts about approaching another chat member, in meters. Must be
    /// between 1 and 100000 if specified.
    pub fn proximity_alert_radius(mut self, proximity_alert_radius: i64) -> Self {
        self.params.proximity_alert_radius = Some(proximity_alert_radius);
        self
    }

    /// A JSON-serialized object for a new inline keyboard
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<MessageOrBool> {
        send_params(
            self.bot,
            "editMessageLiveLocation",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditMessageMediaParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inline_message_id: Option<String>,
    media: InputMedia,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to edit animation, audio, document, live photo, photo, or video messages, or to
/// replace a text or a rich message with a media. If a message is part of a message album, then it can
/// be edited only to an audio for audio albums, only to a document for document albums and to a photo,
/// a live photo, or a video otherwise. When an inline message is edited, a new file can't be uploaded;
/// use a previously uploaded file via its file_id or specify a URL. On success, if the edited message
/// is not an inline message, the edited Message is returned, otherwise True is returned. Note that
/// business messages that were not sent by the bot and do not contain an inline keyboard can only be
/// edited within 48 hours from the time they were sent.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditMessageMedia<'a> {
    bot: &'a Bot,
    params: EditMessageMediaParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditMessageMedia<'a> {
    pub(crate) fn new(bot: &'a Bot, media: InputMedia) -> Self {
        Self {
            bot,
            params: EditMessageMediaParams {
                business_connection_id: None,
                chat_id: None,
                message_id: None,
                inline_message_id: None,
                media: media,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username of
    /// the target bot, supergroup, or channel in the format @username.
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Identifier of the message to edit.
    pub fn message_id(mut self, message_id: i64) -> Self {
        self.params.message_id = Some(message_id);
        self
    }

    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    pub fn inline_message_id(mut self, inline_message_id: impl Into<String>) -> Self {
        self.params.inline_message_id = Some(inline_message_id.into());
        self
    }

    /// A JSON-serialized object for a new inline keyboard
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<MessageOrBool> {
        send_params(
            self.bot,
            "editMessageMedia",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditMessageReplyMarkupParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inline_message_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to edit only the reply markup of messages. On success, if the edited message is not
/// an inline message, the edited Message is returned, otherwise True is returned. Note that business
/// messages that were not sent by the bot and do not contain an inline keyboard can only be edited
/// within 48 hours from the time they were sent.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditMessageReplyMarkup<'a> {
    bot: &'a Bot,
    params: EditMessageReplyMarkupParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditMessageReplyMarkup<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: EditMessageReplyMarkupParams {
                business_connection_id: None,
                chat_id: None,
                message_id: None,
                inline_message_id: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username of
    /// the target bot, supergroup, or channel in the format @username.
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Identifier of the message to edit.
    pub fn message_id(mut self, message_id: i64) -> Self {
        self.params.message_id = Some(message_id);
        self
    }

    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    pub fn inline_message_id(mut self, inline_message_id: impl Into<String>) -> Self {
        self.params.inline_message_id = Some(inline_message_id.into());
        self
    }

    /// A JSON-serialized object for an inline keyboard
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<MessageOrBool> {
        send_params(
            self.bot,
            "editMessageReplyMarkup",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditMessageTextParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inline_message_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    link_preview_options: Option<LinkPreviewOptions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rich_message: Option<InputRichMessage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to edit text, rich and game messages. On success, if the edited message is not an
/// inline message, the edited Message is returned, otherwise True is returned. Note that business
/// messages that were not sent by the bot and do not contain an inline keyboard can only be edited
/// within 48 hours from the time they were sent.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditMessageText<'a> {
    bot: &'a Bot,
    params: EditMessageTextParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditMessageText<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: EditMessageTextParams {
                business_connection_id: None,
                chat_id: None,
                message_id: None,
                inline_message_id: None,
                text: None,
                parse_mode: None,
                entities: None,
                link_preview_options: None,
                rich_message: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username of
    /// the target bot, supergroup, or channel in the format @username.
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Identifier of the message to edit.
    pub fn message_id(mut self, message_id: i64) -> Self {
        self.params.message_id = Some(message_id);
        self
    }

    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    pub fn inline_message_id(mut self, inline_message_id: impl Into<String>) -> Self {
        self.params.inline_message_id = Some(inline_message_id.into());
        self
    }

    /// New text of the message, 1-4096 characters after entity parsing; required if rich_message isn't
    /// specified
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.params.text = Some(text.into());
        self
    }

    /// Mode for parsing entities in the message text. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in message text, which can be specified
    /// instead of parse_mode
    pub fn entities(mut self, entities: Vec<MessageEntity>) -> Self {
        self.params.entities = Some(entities);
        self
    }

    /// Link preview generation options for the message
    pub fn link_preview_options(mut self, link_preview_options: LinkPreviewOptions) -> Self {
        self.params.link_preview_options = Some(link_preview_options);
        self
    }

    /// New rich content of the message; required if text isn't specified. Direct upload of new files and
    /// explicit upload of files by a URL isn't supported when an inline message is edited.
    pub fn rich_message(mut self, rich_message: InputRichMessage) -> Self {
        self.params.rich_message = Some(rich_message);
        self
    }

    /// A JSON-serialized object for an inline keyboard
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<MessageOrBool> {
        send_params(
            self.bot,
            "editMessageText",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditMessageWidgetDataParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inline_message_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    public_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_data: Option<String>,
}

/// Use this method to edit data of a widget in a message sent by the bot or via the bot (for inline
/// bots). Public data of a shared widget can be changed at most once per second. On success, True is
/// returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditMessageWidgetData<'a> {
    bot: &'a Bot,
    params: EditMessageWidgetDataParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditMessageWidgetData<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: EditMessageWidgetDataParams {
                chat_id: None,
                message_id: None,
                inline_message_id: None,
                public_data: None,
                chat_data: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username of
    /// the target supergroup in the format @username.
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Identifier of the message with the widget.
    pub fn message_id(mut self, message_id: i64) -> Self {
        self.params.message_id = Some(message_id);
        self
    }

    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    pub fn inline_message_id(mut self, inline_message_id: impl Into<String>) -> Self {
        self.params.inline_message_id = Some(inline_message_id.into());
        self
    }

    /// New public data of the widget, 0-1024 bytes; pass an empty string to remove the public data. If
    /// omitted, then the public data isn't changed.
    pub fn public_data(mut self, public_data: impl Into<String>) -> Self {
        self.params.public_data = Some(public_data.into());
        self
    }

    /// New data of the widget, which is specific to the message, 0-1024 bytes; pass an empty string to
    /// remove the data. If omitted, then the data isn't changed.
    pub fn chat_data(mut self, chat_data: impl Into<String>) -> Self {
        self.params.chat_data = Some(chat_data.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "editMessageWidgetData",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditSharedWidgetDataParams {
    widget_id: String,
    public_data: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cache_time: Option<i64>,
}

/// Use this method to edit public data of a shared widget created by the bot. A shared widget can be
/// edited at most once per second. On success, True is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditSharedWidgetData<'a> {
    bot: &'a Bot,
    params: EditSharedWidgetDataParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditSharedWidgetData<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        widget_id: impl Into<String>,
        public_data: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: EditSharedWidgetDataParams {
                widget_id: widget_id.into(),
                public_data: public_data.into(),
                cache_time: None,
            },
            attachments: Vec::new(),
        }
    }

    /// The maximum amount of time in seconds that the public data of the widget may be cached client-side;
    /// 5-3600. If omitted, then the current value is kept, which is 30 by default.
    pub fn cache_time(mut self, cache_time: i64) -> Self {
        self.params.cache_time = Some(cache_time);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "editSharedWidgetData",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditStoryParams {
    business_connection_id: String,
    story_id: i64,
    content: InputStoryContent,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    areas: Option<Vec<StoryArea>>,
}

/// Edits a story previously posted by the bot on behalf of a managed business account. Requires the
/// can_manage_stories business bot right. Returns Story on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditStory<'a> {
    bot: &'a Bot,
    params: EditStoryParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditStory<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        story_id: i64,
        content: InputStoryContent,
    ) -> Self {
        Self {
            bot,
            params: EditStoryParams {
                business_connection_id: business_connection_id.into(),
                story_id: story_id,
                content: content,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                areas: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Caption of the story, 0-2048 characters after entities parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the story caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// A JSON-serialized list of clickable areas to be shown on the story
    pub fn areas(mut self, areas: Vec<StoryArea>) -> Self {
        self.params.areas = Some(areas);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Story> {
        send_params(
            self.bot,
            "editStory",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct EditUserStarSubscriptionParams {
    user_id: i64,
    telegram_payment_charge_id: String,
    is_canceled: bool,
}

/// Allows the bot to cancel or re-enable extension of a subscription paid in Telegram Stars. Returns
/// True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct EditUserStarSubscription<'a> {
    bot: &'a Bot,
    params: EditUserStarSubscriptionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> EditUserStarSubscription<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        user_id: i64,
        telegram_payment_charge_id: impl Into<String>,
        is_canceled: bool,
    ) -> Self {
        Self {
            bot,
            params: EditUserStarSubscriptionParams {
                user_id: user_id,
                telegram_payment_charge_id: telegram_payment_charge_id.into(),
                is_canceled: is_canceled,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "editUserStarSubscription",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct ExportChatInviteLinkParams {
    chat_id: ChatId,
}

/// Use this method to generate a new primary invite link for a chat; any previously generated primary
/// link is revoked. The bot must be an administrator in the chat for this to work and must have the
/// appropriate administrator rights. Returns the new invite link as String on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct ExportChatInviteLink<'a> {
    bot: &'a Bot,
    params: ExportChatInviteLinkParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> ExportChatInviteLink<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: ExportChatInviteLinkParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<String> {
        send_params(
            self.bot,
            "exportChatInviteLink",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct ForwardMessageParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    from_chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    video_start_timestamp: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    message_id: i64,
}

/// Use this method to forward messages of any kind. Service messages and messages with protected
/// content can't be forwarded. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct ForwardMessage<'a> {
    bot: &'a Bot,
    params: ForwardMessageParams,
    attachments: Vec<(String, InputFile)>,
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
                direct_messages_topic_id: None,
                from_chat_id: from_chat_id.into(),
                video_start_timestamp: None,
                disable_notification: None,
                protect_content: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                message_id: message_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be forwarded; required if the
    /// message is forwarded to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// New start timestamp for the forwarded video in the message
    pub fn video_start_timestamp(mut self, video_start_timestamp: i64) -> Self {
        self.params.video_start_timestamp = Some(video_start_timestamp);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the forwarded message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Unique identifier of the message effect to be added to the message; only available when forwarding
    /// to private chats
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "forwardMessage",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct ForwardMessagesParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    from_chat_id: ChatId,
    message_ids: Vec<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
}

/// Use this method to forward multiple messages of any kind. If some of the specified messages can't be
/// found or forwarded, they are skipped. Service messages and messages with protected content can't be
/// forwarded. Album grouping is kept for forwarded messages. On success, an Array of MessageId of the
/// sent messages is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct ForwardMessages<'a> {
    bot: &'a Bot,
    params: ForwardMessagesParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> ForwardMessages<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_ids: Vec<i64>,
    ) -> Self {
        Self {
            bot,
            params: ForwardMessagesParams {
                chat_id: chat_id.into(),
                message_thread_id: None,
                direct_messages_topic_id: None,
                from_chat_id: from_chat_id.into(),
                message_ids: message_ids,
                disable_notification: None,
                protect_content: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the messages will be forwarded; required if the
    /// messages are forwarded to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// Sends the messages silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the forwarded messages from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Vec<MessageId>> {
        send_params(
            self.bot,
            "forwardMessages",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetBusinessAccountGiftsParams {
    business_connection_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_unsaved: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_saved: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_unlimited: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_limited_upgradable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_limited_non_upgradable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_unique: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_from_blockchain: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sort_by_price: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
}

/// Returns the gifts received and owned by a managed business account. Requires the
/// can_view_gifts_and_stars business bot right. Returns OwnedGifts on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetBusinessAccountGifts<'a> {
    bot: &'a Bot,
    params: GetBusinessAccountGiftsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetBusinessAccountGifts<'a> {
    pub(crate) fn new(bot: &'a Bot, business_connection_id: impl Into<String>) -> Self {
        Self {
            bot,
            params: GetBusinessAccountGiftsParams {
                business_connection_id: business_connection_id.into(),
                exclude_unsaved: None,
                exclude_saved: None,
                exclude_unlimited: None,
                exclude_limited_upgradable: None,
                exclude_limited_non_upgradable: None,
                exclude_unique: None,
                exclude_from_blockchain: None,
                sort_by_price: None,
                offset: None,
                limit: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True to exclude gifts that aren't saved to the account's profile page
    pub fn exclude_unsaved(mut self, exclude_unsaved: bool) -> Self {
        self.params.exclude_unsaved = Some(exclude_unsaved);
        self
    }

    /// Pass True to exclude gifts that are saved to the account's profile page
    pub fn exclude_saved(mut self, exclude_saved: bool) -> Self {
        self.params.exclude_saved = Some(exclude_saved);
        self
    }

    /// Pass True to exclude gifts that can be purchased an unlimited number of times
    pub fn exclude_unlimited(mut self, exclude_unlimited: bool) -> Self {
        self.params.exclude_unlimited = Some(exclude_unlimited);
        self
    }

    /// Pass True to exclude gifts that can be purchased a limited number of times and can be upgraded to
    /// unique
    pub fn exclude_limited_upgradable(mut self, exclude_limited_upgradable: bool) -> Self {
        self.params.exclude_limited_upgradable = Some(exclude_limited_upgradable);
        self
    }

    /// Pass True to exclude gifts that can be purchased a limited number of times and can't be upgraded to
    /// unique
    pub fn exclude_limited_non_upgradable(mut self, exclude_limited_non_upgradable: bool) -> Self {
        self.params.exclude_limited_non_upgradable = Some(exclude_limited_non_upgradable);
        self
    }

    /// Pass True to exclude unique gifts
    pub fn exclude_unique(mut self, exclude_unique: bool) -> Self {
        self.params.exclude_unique = Some(exclude_unique);
        self
    }

    /// Pass True to exclude gifts that were assigned from the TON blockchain and can't be resold or
    /// transferred in Telegram
    pub fn exclude_from_blockchain(mut self, exclude_from_blockchain: bool) -> Self {
        self.params.exclude_from_blockchain = Some(exclude_from_blockchain);
        self
    }

    /// Pass True to sort results by gift price instead of send date. Sorting is applied before pagination.
    pub fn sort_by_price(mut self, sort_by_price: bool) -> Self {
        self.params.sort_by_price = Some(sort_by_price);
        self
    }

    /// Offset of the first entry to return as received from the previous request; use empty string to get
    /// the first chunk of results
    pub fn offset(mut self, offset: impl Into<String>) -> Self {
        self.params.offset = Some(offset.into());
        self
    }

    /// The maximum number of gifts to be returned; 1-100. Defaults to 100.
    pub fn limit(mut self, limit: i64) -> Self {
        self.params.limit = Some(limit);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<OwnedGifts> {
        send_params(
            self.bot,
            "getBusinessAccountGifts",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetBusinessAccountStarBalanceParams {
    business_connection_id: String,
}

/// Returns the amount of Telegram Stars owned by a managed business account. Requires the
/// can_view_gifts_and_stars business bot right. Returns StarAmount on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetBusinessAccountStarBalance<'a> {
    bot: &'a Bot,
    params: GetBusinessAccountStarBalanceParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetBusinessAccountStarBalance<'a> {
    pub(crate) fn new(bot: &'a Bot, business_connection_id: impl Into<String>) -> Self {
        Self {
            bot,
            params: GetBusinessAccountStarBalanceParams {
                business_connection_id: business_connection_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<StarAmount> {
        send_params(
            self.bot,
            "getBusinessAccountStarBalance",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetBusinessConnectionParams {
    business_connection_id: String,
}

/// Use this method to get information about the connection of the bot with a business account. Returns
/// a BusinessConnection object on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetBusinessConnection<'a> {
    bot: &'a Bot,
    params: GetBusinessConnectionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetBusinessConnection<'a> {
    pub(crate) fn new(bot: &'a Bot, business_connection_id: impl Into<String>) -> Self {
        Self {
            bot,
            params: GetBusinessConnectionParams {
                business_connection_id: business_connection_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<BusinessConnection> {
        send_params(
            self.bot,
            "getBusinessConnection",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetChatParams {
    chat_id: ChatId,
}

/// Use this method to get up-to-date information about the chat. Returns a ChatFullInfo object on
/// success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetChat<'a> {
    bot: &'a Bot,
    params: GetChatParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetChat<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: GetChatParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<ChatFullInfo> {
        send_params(
            self.bot,
            "getChat",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetChatAdministratorsParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    return_bots: Option<bool>,
}

/// Use this method to get a list of administrators in a chat. Returns an Array of ChatMember objects.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetChatAdministrators<'a> {
    bot: &'a Bot,
    params: GetChatAdministratorsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetChatAdministrators<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: GetChatAdministratorsParams {
                chat_id: chat_id.into(),
                return_bots: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True to additionally receive all bots that are administrators of the chat. By default, bots
    /// other than the current bot are omitted.
    pub fn return_bots(mut self, return_bots: bool) -> Self {
        self.params.return_bots = Some(return_bots);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Vec<ChatMember>> {
        send_params(
            self.bot,
            "getChatAdministrators",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetChatGiftsParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_unsaved: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_saved: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_unlimited: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_limited_upgradable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_limited_non_upgradable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_from_blockchain: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_unique: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sort_by_price: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
}

/// Returns the gifts owned by a chat. Returns OwnedGifts on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetChatGifts<'a> {
    bot: &'a Bot,
    params: GetChatGiftsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetChatGifts<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: GetChatGiftsParams {
                chat_id: chat_id.into(),
                exclude_unsaved: None,
                exclude_saved: None,
                exclude_unlimited: None,
                exclude_limited_upgradable: None,
                exclude_limited_non_upgradable: None,
                exclude_from_blockchain: None,
                exclude_unique: None,
                sort_by_price: None,
                offset: None,
                limit: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True to exclude gifts that aren't saved to the chat's profile page. Always True, unless the bot
    /// has the can_post_messages administrator right in the channel.
    pub fn exclude_unsaved(mut self, exclude_unsaved: bool) -> Self {
        self.params.exclude_unsaved = Some(exclude_unsaved);
        self
    }

    /// Pass True to exclude gifts that are saved to the chat's profile page. Always False, unless the bot
    /// has the can_post_messages administrator right in the channel.
    pub fn exclude_saved(mut self, exclude_saved: bool) -> Self {
        self.params.exclude_saved = Some(exclude_saved);
        self
    }

    /// Pass True to exclude gifts that can be purchased an unlimited number of times
    pub fn exclude_unlimited(mut self, exclude_unlimited: bool) -> Self {
        self.params.exclude_unlimited = Some(exclude_unlimited);
        self
    }

    /// Pass True to exclude gifts that can be purchased a limited number of times and can be upgraded to
    /// unique
    pub fn exclude_limited_upgradable(mut self, exclude_limited_upgradable: bool) -> Self {
        self.params.exclude_limited_upgradable = Some(exclude_limited_upgradable);
        self
    }

    /// Pass True to exclude gifts that can be purchased a limited number of times and can't be upgraded to
    /// unique
    pub fn exclude_limited_non_upgradable(mut self, exclude_limited_non_upgradable: bool) -> Self {
        self.params.exclude_limited_non_upgradable = Some(exclude_limited_non_upgradable);
        self
    }

    /// Pass True to exclude gifts that were assigned from the TON blockchain and can't be resold or
    /// transferred in Telegram
    pub fn exclude_from_blockchain(mut self, exclude_from_blockchain: bool) -> Self {
        self.params.exclude_from_blockchain = Some(exclude_from_blockchain);
        self
    }

    /// Pass True to exclude unique gifts
    pub fn exclude_unique(mut self, exclude_unique: bool) -> Self {
        self.params.exclude_unique = Some(exclude_unique);
        self
    }

    /// Pass True to sort results by gift price instead of send date. Sorting is applied before pagination.
    pub fn sort_by_price(mut self, sort_by_price: bool) -> Self {
        self.params.sort_by_price = Some(sort_by_price);
        self
    }

    /// Offset of the first entry to return as received from the previous request; use an empty string to
    /// get the first chunk of results
    pub fn offset(mut self, offset: impl Into<String>) -> Self {
        self.params.offset = Some(offset.into());
        self
    }

    /// The maximum number of gifts to be returned; 1-100. Defaults to 100.
    pub fn limit(mut self, limit: i64) -> Self {
        self.params.limit = Some(limit);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<OwnedGifts> {
        send_params(
            self.bot,
            "getChatGifts",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetChatMemberParams {
    chat_id: ChatId,
    user_id: i64,
}

/// Use this method to get information about a member of a chat. The method is only guaranteed to work
/// for other users if the bot is an administrator in the chat. Returns a ChatMember object on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetChatMember<'a> {
    bot: &'a Bot,
    params: GetChatMemberParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetChatMember<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            bot,
            params: GetChatMemberParams {
                chat_id: chat_id.into(),
                user_id: user_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<ChatMember> {
        send_params(
            self.bot,
            "getChatMember",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetChatMemberCountParams {
    chat_id: ChatId,
}

/// Use this method to get the number of members in a chat. Returns Integer on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetChatMemberCount<'a> {
    bot: &'a Bot,
    params: GetChatMemberCountParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetChatMemberCount<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: GetChatMemberCountParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<i64> {
        send_params(
            self.bot,
            "getChatMemberCount",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetChatMenuButtonParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<i64>,
}

/// Use this method to get the current value of the bot's menu button in a private chat, or the default
/// menu button. Returns MenuButton on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetChatMenuButton<'a> {
    bot: &'a Bot,
    params: GetChatMenuButtonParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetChatMenuButton<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: GetChatMenuButtonParams { chat_id: None },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier for the target private chat. If not specified, the bot's default menu button will
    /// be returned.
    pub fn chat_id(mut self, chat_id: i64) -> Self {
        self.params.chat_id = Some(chat_id);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<MenuButton> {
        send_params(
            self.bot,
            "getChatMenuButton",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetCustomEmojiStickersParams {
    custom_emoji_ids: Vec<String>,
}

/// Use this method to get information about custom emoji stickers by their identifiers. Returns an
/// Array of Sticker objects.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetCustomEmojiStickers<'a> {
    bot: &'a Bot,
    params: GetCustomEmojiStickersParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetCustomEmojiStickers<'a> {
    pub(crate) fn new(bot: &'a Bot, custom_emoji_ids: Vec<String>) -> Self {
        Self {
            bot,
            params: GetCustomEmojiStickersParams {
                custom_emoji_ids: custom_emoji_ids,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Vec<Sticker>> {
        send_params(
            self.bot,
            "getCustomEmojiStickers",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetFileParams {
    file_id: String,
}

/// Use this method to get basic information about a file and prepare it for downloading. For the
/// moment, bots can download files of up to 20MB in size. On success, a File object is returned. The
/// file can then be downloaded via the link https://api.telegram.org/file/bot<token>/<file_path>, where
/// <file_path> is taken from the response. It is guaranteed that the link will be valid for at least 1
/// hour. When the link expires, a new one can be requested by calling getFile again. Note: This
/// function may not preserve the original file name and MIME type. You should save the file's MIME type
/// and name (if available) when the File object is received.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetFile<'a> {
    bot: &'a Bot,
    params: GetFileParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetFile<'a> {
    pub(crate) fn new(bot: &'a Bot, file_id: impl Into<String>) -> Self {
        Self {
            bot,
            params: GetFileParams {
                file_id: file_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<File> {
        send_params(
            self.bot,
            "getFile",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetGameHighScoresParams {
    user_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inline_message_id: Option<String>,
}

/// Use this method to get data for high score tables. Will return the score of the specified user and
/// several of their neighbors in a game. Returns an Array of GameHighScore objects.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetGameHighScores<'a> {
    bot: &'a Bot,
    params: GetGameHighScoresParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetGameHighScores<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64) -> Self {
        Self {
            bot,
            params: GetGameHighScoresParams {
                user_id: user_id,
                chat_id: None,
                message_id: None,
                inline_message_id: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Required if inline_message_id is not specified. Unique identifier for the target chat.
    pub fn chat_id(mut self, chat_id: i64) -> Self {
        self.params.chat_id = Some(chat_id);
        self
    }

    /// Required if inline_message_id is not specified. Identifier of the sent message.
    pub fn message_id(mut self, message_id: i64) -> Self {
        self.params.message_id = Some(message_id);
        self
    }

    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    pub fn inline_message_id(mut self, inline_message_id: impl Into<String>) -> Self {
        self.params.inline_message_id = Some(inline_message_id.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Vec<GameHighScore>> {
        send_params(
            self.bot,
            "getGameHighScores",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetManagedBotAccessSettingsParams {
    user_id: i64,
}

/// Use this method to get the access settings of a managed bot. Returns a BotAccessSettings object on
/// success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetManagedBotAccessSettings<'a> {
    bot: &'a Bot,
    params: GetManagedBotAccessSettingsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetManagedBotAccessSettings<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64) -> Self {
        Self {
            bot,
            params: GetManagedBotAccessSettingsParams { user_id: user_id },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<BotAccessSettings> {
        send_params(
            self.bot,
            "getManagedBotAccessSettings",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetManagedBotTokenParams {
    user_id: i64,
}

/// Use this method to get the token of a managed bot. Returns the token as String on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetManagedBotToken<'a> {
    bot: &'a Bot,
    params: GetManagedBotTokenParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetManagedBotToken<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64) -> Self {
        Self {
            bot,
            params: GetManagedBotTokenParams { user_id: user_id },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<String> {
        send_params(
            self.bot,
            "getManagedBotToken",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetMyCommandsParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scope: Option<BotCommandScope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Use this method to get the current list of the bot's commands for the given scope and user language.
/// Returns an Array of BotCommand objects. If commands aren't set, an empty list is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetMyCommands<'a> {
    bot: &'a Bot,
    params: GetMyCommandsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetMyCommands<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: GetMyCommandsParams {
                scope: None,
                language_code: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A JSON-serialized object, describing scope of users. Defaults to BotCommandScopeDefault.
    pub fn scope(mut self, scope: BotCommandScope) -> Self {
        self.params.scope = Some(scope);
        self
    }

    /// A two-letter ISO 639-1 language code or an empty string
    pub fn language_code(mut self, language_code: impl Into<String>) -> Self {
        self.params.language_code = Some(language_code.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Vec<BotCommand>> {
        send_params(
            self.bot,
            "getMyCommands",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetMyDefaultAdministratorRightsParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    for_channels: Option<bool>,
}

/// Use this method to get the current default administrator rights of the bot. Returns
/// ChatAdministratorRights on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetMyDefaultAdministratorRights<'a> {
    bot: &'a Bot,
    params: GetMyDefaultAdministratorRightsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetMyDefaultAdministratorRights<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: GetMyDefaultAdministratorRightsParams { for_channels: None },
            attachments: Vec::new(),
        }
    }

    /// Pass True to get default administrator rights of the bot in channels. Otherwise, default
    /// administrator rights of the bot for groups and supergroups will be returned.
    pub fn for_channels(mut self, for_channels: bool) -> Self {
        self.params.for_channels = Some(for_channels);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<ChatAdministratorRights> {
        send_params(
            self.bot,
            "getMyDefaultAdministratorRights",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetMyDescriptionParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Use this method to get the current bot description for the given user language. Returns
/// BotDescription on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetMyDescription<'a> {
    bot: &'a Bot,
    params: GetMyDescriptionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetMyDescription<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: GetMyDescriptionParams {
                language_code: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A two-letter ISO 639-1 language code or an empty string
    pub fn language_code(mut self, language_code: impl Into<String>) -> Self {
        self.params.language_code = Some(language_code.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<BotDescription> {
        send_params(
            self.bot,
            "getMyDescription",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetMyNameParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Use this method to get the current bot name for the given user language. Returns BotName on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetMyName<'a> {
    bot: &'a Bot,
    params: GetMyNameParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetMyName<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: GetMyNameParams {
                language_code: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A two-letter ISO 639-1 language code or an empty string
    pub fn language_code(mut self, language_code: impl Into<String>) -> Self {
        self.params.language_code = Some(language_code.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<BotName> {
        send_params(
            self.bot,
            "getMyName",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetMyShortDescriptionParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Use this method to get the current bot short description for the given user language. Returns
/// BotShortDescription on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetMyShortDescription<'a> {
    bot: &'a Bot,
    params: GetMyShortDescriptionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetMyShortDescription<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: GetMyShortDescriptionParams {
                language_code: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A two-letter ISO 639-1 language code or an empty string
    pub fn language_code(mut self, language_code: impl Into<String>) -> Self {
        self.params.language_code = Some(language_code.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<BotShortDescription> {
        send_params(
            self.bot,
            "getMyShortDescription",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetStarTransactionsParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
}

/// Returns the bot's Telegram Star transactions in chronological order. On success, returns a
/// StarTransactions object.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetStarTransactions<'a> {
    bot: &'a Bot,
    params: GetStarTransactionsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetStarTransactions<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: GetStarTransactionsParams {
                offset: None,
                limit: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Number of transactions to skip in the response
    pub fn offset(mut self, offset: i64) -> Self {
        self.params.offset = Some(offset);
        self
    }

    /// The maximum number of transactions to be retrieved. Values between 1-100 are accepted. Defaults to
    /// 100.
    pub fn limit(mut self, limit: i64) -> Self {
        self.params.limit = Some(limit);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<StarTransactions> {
        send_params(
            self.bot,
            "getStarTransactions",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetStickerSetParams {
    name: String,
}

/// Use this method to get a sticker set. On success, a StickerSet object is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetStickerSet<'a> {
    bot: &'a Bot,
    params: GetStickerSetParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetStickerSet<'a> {
    pub(crate) fn new(bot: &'a Bot, name: impl Into<String>) -> Self {
        Self {
            bot,
            params: GetStickerSetParams { name: name.into() },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<StickerSet> {
        send_params(
            self.bot,
            "getStickerSet",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetUniqueGiftParams {
    name: String,
}

/// Use this method to get information about a unique gift by its name. Returns a UniqueGift object on
/// success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetUniqueGift<'a> {
    bot: &'a Bot,
    params: GetUniqueGiftParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetUniqueGift<'a> {
    pub(crate) fn new(bot: &'a Bot, name: impl Into<String>) -> Self {
        Self {
            bot,
            params: GetUniqueGiftParams { name: name.into() },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<UniqueGift> {
        send_params(
            self.bot,
            "getUniqueGift",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetUpdatesParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    timeout: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allowed_updates: Option<Vec<String>>,
}

/// Use this method to receive incoming updates using long polling (wiki). Returns an Array of Update
/// objects.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetUpdates<'a> {
    bot: &'a Bot,
    params: GetUpdatesParams,
    attachments: Vec<(String, InputFile)>,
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
            attachments: Vec::new(),
        }
    }

    /// Identifier of the first update to be returned. Must be greater by one than the highest among the
    /// identifiers of previously received updates. By default, updates starting with the earliest
    /// unconfirmed update are returned. An update is considered confirmed as soon as getUpdates is called
    /// with an offset higher than its update_id. The negative offset can be specified to retrieve updates
    /// starting from -offset update from the end of the updates queue. All previous updates will be
    /// forgotten.
    pub fn offset(mut self, offset: i64) -> Self {
        self.params.offset = Some(offset);
        self
    }

    /// Limits the number of updates to be retrieved. Values between 1-100 are accepted. Defaults to 100.
    pub fn limit(mut self, limit: i64) -> Self {
        self.params.limit = Some(limit);
        self
    }

    /// Timeout in seconds for long polling. Defaults to 0, i.e. usual short polling. Should be positive,
    /// short polling should be used for testing purposes only.
    pub fn timeout(mut self, timeout: i64) -> Self {
        self.params.timeout = Some(timeout);
        self
    }

    /// A JSON-serialized list of the update types you want your bot to receive. For example, specify
    /// ("message", "edited_channel_post", "callback_query") to only receive updates of these types. See
    /// Update for a complete list of available update types. Specify an empty list to receive all update
    /// types except chat_member, message_reaction, and message_reaction_count (default). If not specified,
    /// the previous setting will be used. Please note that this parameter doesn't affect updates created
    /// before the call to getUpdates, so unwanted updates may be received for a short period of time.
    pub fn allowed_updates(mut self, allowed_updates: Vec<String>) -> Self {
        self.params.allowed_updates = Some(allowed_updates);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Vec<Update>> {
        send_params(
            self.bot,
            "getUpdates",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetUserChatBoostsParams {
    chat_id: ChatId,
    user_id: i64,
}

/// Use this method to get the list of boosts added to a chat by a user. Requires administrator rights
/// in the chat. Returns a UserChatBoosts object.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetUserChatBoosts<'a> {
    bot: &'a Bot,
    params: GetUserChatBoostsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetUserChatBoosts<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            bot,
            params: GetUserChatBoostsParams {
                chat_id: chat_id.into(),
                user_id: user_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<UserChatBoosts> {
        send_params(
            self.bot,
            "getUserChatBoosts",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetUserGiftsParams {
    user_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_unlimited: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_limited_upgradable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_limited_non_upgradable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_from_blockchain: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exclude_unique: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sort_by_price: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
}

/// Returns the gifts owned and hosted by a user. Returns OwnedGifts on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetUserGifts<'a> {
    bot: &'a Bot,
    params: GetUserGiftsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetUserGifts<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64) -> Self {
        Self {
            bot,
            params: GetUserGiftsParams {
                user_id: user_id,
                exclude_unlimited: None,
                exclude_limited_upgradable: None,
                exclude_limited_non_upgradable: None,
                exclude_from_blockchain: None,
                exclude_unique: None,
                sort_by_price: None,
                offset: None,
                limit: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True to exclude gifts that can be purchased an unlimited number of times
    pub fn exclude_unlimited(mut self, exclude_unlimited: bool) -> Self {
        self.params.exclude_unlimited = Some(exclude_unlimited);
        self
    }

    /// Pass True to exclude gifts that can be purchased a limited number of times and can be upgraded to
    /// unique
    pub fn exclude_limited_upgradable(mut self, exclude_limited_upgradable: bool) -> Self {
        self.params.exclude_limited_upgradable = Some(exclude_limited_upgradable);
        self
    }

    /// Pass True to exclude gifts that can be purchased a limited number of times and can't be upgraded to
    /// unique
    pub fn exclude_limited_non_upgradable(mut self, exclude_limited_non_upgradable: bool) -> Self {
        self.params.exclude_limited_non_upgradable = Some(exclude_limited_non_upgradable);
        self
    }

    /// Pass True to exclude gifts that were assigned from the TON blockchain and can't be resold or
    /// transferred in Telegram
    pub fn exclude_from_blockchain(mut self, exclude_from_blockchain: bool) -> Self {
        self.params.exclude_from_blockchain = Some(exclude_from_blockchain);
        self
    }

    /// Pass True to exclude unique gifts
    pub fn exclude_unique(mut self, exclude_unique: bool) -> Self {
        self.params.exclude_unique = Some(exclude_unique);
        self
    }

    /// Pass True to sort results by gift price instead of send date. Sorting is applied before pagination.
    pub fn sort_by_price(mut self, sort_by_price: bool) -> Self {
        self.params.sort_by_price = Some(sort_by_price);
        self
    }

    /// Offset of the first entry to return as received from the previous request; use an empty string to
    /// get the first chunk of results
    pub fn offset(mut self, offset: impl Into<String>) -> Self {
        self.params.offset = Some(offset.into());
        self
    }

    /// The maximum number of gifts to be returned; 1-100. Defaults to 100.
    pub fn limit(mut self, limit: i64) -> Self {
        self.params.limit = Some(limit);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<OwnedGifts> {
        send_params(
            self.bot,
            "getUserGifts",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetUserPersonalChatMessagesParams {
    user_id: i64,
    limit: i64,
}

/// Use this method to get the last messages from the personal chat (i.e., the chat currently added to
/// their profile) of a given user. On success, an Array of Message objects is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetUserPersonalChatMessages<'a> {
    bot: &'a Bot,
    params: GetUserPersonalChatMessagesParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetUserPersonalChatMessages<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64, limit: i64) -> Self {
        Self {
            bot,
            params: GetUserPersonalChatMessagesParams {
                user_id: user_id,
                limit: limit,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Vec<Message>> {
        send_params(
            self.bot,
            "getUserPersonalChatMessages",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetUserProfileAudiosParams {
    user_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
}

/// Use this method to get a list of profile audios for a user. Returns a UserProfileAudios object.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetUserProfileAudios<'a> {
    bot: &'a Bot,
    params: GetUserProfileAudiosParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetUserProfileAudios<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64) -> Self {
        Self {
            bot,
            params: GetUserProfileAudiosParams {
                user_id: user_id,
                offset: None,
                limit: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Sequential number of the first audio to be returned. By default, all audios are returned.
    pub fn offset(mut self, offset: i64) -> Self {
        self.params.offset = Some(offset);
        self
    }

    /// Limits the number of audios to be retrieved. Values between 1-100 are accepted. Defaults to 100.
    pub fn limit(mut self, limit: i64) -> Self {
        self.params.limit = Some(limit);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<UserProfileAudios> {
        send_params(
            self.bot,
            "getUserProfileAudios",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GetUserProfilePhotosParams {
    user_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
}

/// Use this method to get a list of profile pictures for a user. Returns a UserProfilePhotos object.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GetUserProfilePhotos<'a> {
    bot: &'a Bot,
    params: GetUserProfilePhotosParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GetUserProfilePhotos<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64) -> Self {
        Self {
            bot,
            params: GetUserProfilePhotosParams {
                user_id: user_id,
                offset: None,
                limit: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Sequential number of the first photo to be returned. By default, all photos are returned.
    pub fn offset(mut self, offset: i64) -> Self {
        self.params.offset = Some(offset);
        self
    }

    /// Limits the number of photos to be retrieved. Values between 1-100 are accepted. Defaults to 100.
    pub fn limit(mut self, limit: i64) -> Self {
        self.params.limit = Some(limit);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<UserProfilePhotos> {
        send_params(
            self.bot,
            "getUserProfilePhotos",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct GiftPremiumSubscriptionParams {
    user_id: i64,
    month_count: i64,
    star_count: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text_parse_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text_entities: Option<Vec<MessageEntity>>,
}

/// Gifts a Telegram Premium subscription to the given user. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct GiftPremiumSubscription<'a> {
    bot: &'a Bot,
    params: GiftPremiumSubscriptionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> GiftPremiumSubscription<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64, month_count: i64, star_count: i64) -> Self {
        Self {
            bot,
            params: GiftPremiumSubscriptionParams {
                user_id: user_id,
                month_count: month_count,
                star_count: star_count,
                text: None,
                text_parse_mode: None,
                text_entities: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Text that will be shown along with the service message about the subscription; 0-128 characters
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.params.text = Some(text.into());
        self
    }

    /// Mode for parsing entities in the text. See formatting options for more details. Entities other than
    /// "bold", "italic", "underline", "strikethrough", "spoiler", "custom_emoji", and "date_time" are
    /// ignored.
    pub fn text_parse_mode(mut self, text_parse_mode: impl Into<String>) -> Self {
        self.params.text_parse_mode = Some(text_parse_mode.into());
        self
    }

    /// A JSON-serialized list of special entities that appear in the gift text. It can be specified instead
    /// of text_parse_mode. Entities other than "bold", "italic", "underline", "strikethrough", "spoiler",
    /// "custom_emoji", and "date_time" are ignored.
    pub fn text_entities(mut self, text_entities: Vec<MessageEntity>) -> Self {
        self.params.text_entities = Some(text_entities);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "giftPremiumSubscription",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct HideGeneralForumTopicParams {
    chat_id: ChatId,
}

/// Use this method to hide the 'General' topic in a forum supergroup chat. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_topics administrator rights.
/// The topic will be automatically closed if it was open. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct HideGeneralForumTopic<'a> {
    bot: &'a Bot,
    params: HideGeneralForumTopicParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> HideGeneralForumTopic<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: HideGeneralForumTopicParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "hideGeneralForumTopic",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct LeaveChatParams {
    chat_id: ChatId,
}

/// Use this method for your bot to leave a group, supergroup or channel. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct LeaveChat<'a> {
    bot: &'a Bot,
    params: LeaveChatParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> LeaveChat<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: LeaveChatParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "leaveChat",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct PinChatMessageParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    chat_id: ChatId,
    message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
}

/// Use this method to add a message to the list of pinned messages in a chat. In private chats and
/// channel direct messages chats, all non-service messages can be pinned. Conversely, the bot must be
/// an administrator with the 'can_pin_messages' right or the 'can_edit_messages' right to pin messages
/// in groups and channels respectively. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct PinChatMessage<'a> {
    bot: &'a Bot,
    params: PinChatMessageParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> PinChatMessage<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self {
            bot,
            params: PinChatMessageParams {
                business_connection_id: None,
                chat_id: chat_id.into(),
                message_id: message_id,
                disable_notification: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be pinned
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Pass True if it is not necessary to send a notification to all chat members about the new pinned
    /// message. Notifications are always disabled in channels and private chats.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "pinChatMessage",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct PostStoryParams {
    business_connection_id: String,
    content: InputStoryContent,
    active_period: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    areas: Option<Vec<StoryArea>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    post_to_chat_page: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
}

/// Posts a story on behalf of a managed business account. Requires the can_manage_stories business bot
/// right. Returns Story on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct PostStory<'a> {
    bot: &'a Bot,
    params: PostStoryParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> PostStory<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        content: InputStoryContent,
        active_period: i64,
    ) -> Self {
        Self {
            bot,
            params: PostStoryParams {
                business_connection_id: business_connection_id.into(),
                content: content,
                active_period: active_period,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                areas: None,
                post_to_chat_page: None,
                protect_content: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Caption of the story, 0-2048 characters after entities parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the story caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// A JSON-serialized list of clickable areas to be shown on the story
    pub fn areas(mut self, areas: Vec<StoryArea>) -> Self {
        self.params.areas = Some(areas);
        self
    }

    /// Pass True to keep the story accessible after it expires
    pub fn post_to_chat_page(mut self, post_to_chat_page: bool) -> Self {
        self.params.post_to_chat_page = Some(post_to_chat_page);
        self
    }

    /// Pass True if the content of the story must be protected from forwarding and screenshotting
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Story> {
        send_params(
            self.bot,
            "postStory",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct PromoteChatMemberParams {
    chat_id: ChatId,
    user_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_anonymous: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_manage_chat: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_delete_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_manage_video_chats: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_restrict_members: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_promote_members: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_change_info: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_invite_users: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_post_stories: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_edit_stories: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_delete_stories: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_post_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_edit_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_pin_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_manage_topics: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_manage_direct_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_manage_tags: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_send_welcome_messages: Option<bool>,
}

/// Use this method to promote or demote a user in a supergroup or a channel. The bot must be an
/// administrator in the chat for this to work and must have the appropriate administrator rights. Pass
/// False for all boolean parameters to demote a user. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct PromoteChatMember<'a> {
    bot: &'a Bot,
    params: PromoteChatMemberParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> PromoteChatMember<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            bot,
            params: PromoteChatMemberParams {
                chat_id: chat_id.into(),
                user_id: user_id,
                is_anonymous: None,
                can_manage_chat: None,
                can_delete_messages: None,
                can_manage_video_chats: None,
                can_restrict_members: None,
                can_promote_members: None,
                can_change_info: None,
                can_invite_users: None,
                can_post_stories: None,
                can_edit_stories: None,
                can_delete_stories: None,
                can_post_messages: None,
                can_edit_messages: None,
                can_pin_messages: None,
                can_manage_topics: None,
                can_manage_direct_messages: None,
                can_manage_tags: None,
                can_send_welcome_messages: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True if the administrator's presence in the chat is hidden
    pub fn is_anonymous(mut self, is_anonymous: bool) -> Self {
        self.params.is_anonymous = Some(is_anonymous);
        self
    }

    /// Pass True if the administrator can access the chat event log, get boost list, see hidden supergroup
    /// and channel members, report spam messages, ignore slow mode, and send messages to the chat without
    /// paying Telegram Stars. Implied by any other administrator privilege.
    pub fn can_manage_chat(mut self, can_manage_chat: bool) -> Self {
        self.params.can_manage_chat = Some(can_manage_chat);
        self
    }

    /// Pass True if the administrator can delete messages of other users
    pub fn can_delete_messages(mut self, can_delete_messages: bool) -> Self {
        self.params.can_delete_messages = Some(can_delete_messages);
        self
    }

    /// Pass True if the administrator can manage video chats
    pub fn can_manage_video_chats(mut self, can_manage_video_chats: bool) -> Self {
        self.params.can_manage_video_chats = Some(can_manage_video_chats);
        self
    }

    /// Pass True if the administrator can restrict, ban or unban chat members, or access supergroup
    /// statistics. For backward compatibility, defaults to True for promotions of channel administrators.
    pub fn can_restrict_members(mut self, can_restrict_members: bool) -> Self {
        self.params.can_restrict_members = Some(can_restrict_members);
        self
    }

    /// Pass True if the administrator can add new administrators with a subset of their own privileges or
    /// demote administrators that they have promoted, directly or indirectly (promoted by administrators
    /// that were appointed by him)
    pub fn can_promote_members(mut self, can_promote_members: bool) -> Self {
        self.params.can_promote_members = Some(can_promote_members);
        self
    }

    /// Pass True if the administrator can change chat title, photo and other settings
    pub fn can_change_info(mut self, can_change_info: bool) -> Self {
        self.params.can_change_info = Some(can_change_info);
        self
    }

    /// Pass True if the administrator can invite new users to the chat
    pub fn can_invite_users(mut self, can_invite_users: bool) -> Self {
        self.params.can_invite_users = Some(can_invite_users);
        self
    }

    /// Pass True if the administrator can post stories to the chat
    pub fn can_post_stories(mut self, can_post_stories: bool) -> Self {
        self.params.can_post_stories = Some(can_post_stories);
        self
    }

    /// Pass True if the administrator can edit stories posted by other users, post stories to the chat
    /// page, pin chat stories, and access the chat's story archive
    pub fn can_edit_stories(mut self, can_edit_stories: bool) -> Self {
        self.params.can_edit_stories = Some(can_edit_stories);
        self
    }

    /// Pass True if the administrator can delete stories posted by other users
    pub fn can_delete_stories(mut self, can_delete_stories: bool) -> Self {
        self.params.can_delete_stories = Some(can_delete_stories);
        self
    }

    /// Pass True if the administrator can post messages in the channel, approve suggested posts, or access
    /// channel statistics; for channels only
    pub fn can_post_messages(mut self, can_post_messages: bool) -> Self {
        self.params.can_post_messages = Some(can_post_messages);
        self
    }

    /// Pass True if the administrator can edit messages of other users and can pin messages; for channels
    /// only
    pub fn can_edit_messages(mut self, can_edit_messages: bool) -> Self {
        self.params.can_edit_messages = Some(can_edit_messages);
        self
    }

    /// Pass True if the administrator can pin messages; for supergroups only
    pub fn can_pin_messages(mut self, can_pin_messages: bool) -> Self {
        self.params.can_pin_messages = Some(can_pin_messages);
        self
    }

    /// Pass True if the user is allowed to create, rename, close, and reopen forum topics; for supergroups
    /// only
    pub fn can_manage_topics(mut self, can_manage_topics: bool) -> Self {
        self.params.can_manage_topics = Some(can_manage_topics);
        self
    }

    /// Pass True if the administrator can manage direct messages within the channel and decline suggested
    /// posts; for channels only
    pub fn can_manage_direct_messages(mut self, can_manage_direct_messages: bool) -> Self {
        self.params.can_manage_direct_messages = Some(can_manage_direct_messages);
        self
    }

    /// Pass True if the administrator can edit the tags of regular members; for groups and supergroups only
    pub fn can_manage_tags(mut self, can_manage_tags: bool) -> Self {
        self.params.can_manage_tags = Some(can_manage_tags);
        self
    }

    /// Pass True if the administrator can manage chat welcome messages or directly send them in the case of
    /// bots
    pub fn can_send_welcome_messages(mut self, can_send_welcome_messages: bool) -> Self {
        self.params.can_send_welcome_messages = Some(can_send_welcome_messages);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "promoteChatMember",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct ReadBusinessMessageParams {
    business_connection_id: String,
    chat_id: i64,
    message_id: i64,
}

/// Marks incoming message as read on behalf of a business account. Requires the can_read_messages
/// business bot right. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct ReadBusinessMessage<'a> {
    bot: &'a Bot,
    params: ReadBusinessMessageParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> ReadBusinessMessage<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        chat_id: i64,
        message_id: i64,
    ) -> Self {
        Self {
            bot,
            params: ReadBusinessMessageParams {
                business_connection_id: business_connection_id.into(),
                chat_id: chat_id,
                message_id: message_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "readBusinessMessage",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct RefundStarPaymentParams {
    user_id: i64,
    telegram_payment_charge_id: String,
}

/// Refunds a successful payment in Telegram Stars. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct RefundStarPayment<'a> {
    bot: &'a Bot,
    params: RefundStarPaymentParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> RefundStarPayment<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        user_id: i64,
        telegram_payment_charge_id: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: RefundStarPaymentParams {
                user_id: user_id,
                telegram_payment_charge_id: telegram_payment_charge_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "refundStarPayment",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct RemoveBusinessAccountProfilePhotoParams {
    business_connection_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_public: Option<bool>,
}

/// Removes the current profile photo of a managed business account. Requires the can_edit_profile_photo
/// business bot right. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct RemoveBusinessAccountProfilePhoto<'a> {
    bot: &'a Bot,
    params: RemoveBusinessAccountProfilePhotoParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> RemoveBusinessAccountProfilePhoto<'a> {
    pub(crate) fn new(bot: &'a Bot, business_connection_id: impl Into<String>) -> Self {
        Self {
            bot,
            params: RemoveBusinessAccountProfilePhotoParams {
                business_connection_id: business_connection_id.into(),
                is_public: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True to remove the public photo, which is visible even if the main photo is hidden by the
    /// business account's privacy settings. After the main photo is removed, the previous profile photo (if
    /// present) becomes the main photo.
    pub fn is_public(mut self, is_public: bool) -> Self {
        self.params.is_public = Some(is_public);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "removeBusinessAccountProfilePhoto",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct RemoveChatVerificationParams {
    chat_id: ChatId,
}

/// Removes verification from a chat that is currently verified on behalf of the organization
/// represented by the bot. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct RemoveChatVerification<'a> {
    bot: &'a Bot,
    params: RemoveChatVerificationParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> RemoveChatVerification<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: RemoveChatVerificationParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "removeChatVerification",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct RemoveUserVerificationParams {
    user_id: i64,
}

/// Removes verification from a user who is currently verified on behalf of the organization represented
/// by the bot. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct RemoveUserVerification<'a> {
    bot: &'a Bot,
    params: RemoveUserVerificationParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> RemoveUserVerification<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64) -> Self {
        Self {
            bot,
            params: RemoveUserVerificationParams { user_id: user_id },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "removeUserVerification",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct ReopenForumTopicParams {
    chat_id: ChatId,
    message_thread_id: i64,
}

/// Use this method to reopen a closed topic in a forum supergroup chat. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_topics administrator rights,
/// unless it is the creator of the topic. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct ReopenForumTopic<'a> {
    bot: &'a Bot,
    params: ReopenForumTopicParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> ReopenForumTopic<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_thread_id: i64) -> Self {
        Self {
            bot,
            params: ReopenForumTopicParams {
                chat_id: chat_id.into(),
                message_thread_id: message_thread_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "reopenForumTopic",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct ReopenGeneralForumTopicParams {
    chat_id: ChatId,
}

/// Use this method to reopen a closed 'General' topic in a forum supergroup chat. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_topics administrator rights.
/// The topic will be automatically unhidden if it was hidden. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct ReopenGeneralForumTopic<'a> {
    bot: &'a Bot,
    params: ReopenGeneralForumTopicParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> ReopenGeneralForumTopic<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: ReopenGeneralForumTopicParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "reopenGeneralForumTopic",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct ReplaceManagedBotTokenParams {
    user_id: i64,
}

/// Use this method to revoke the current token of a managed bot and generate a new one. Returns the new
/// token as String on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct ReplaceManagedBotToken<'a> {
    bot: &'a Bot,
    params: ReplaceManagedBotTokenParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> ReplaceManagedBotToken<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64) -> Self {
        Self {
            bot,
            params: ReplaceManagedBotTokenParams { user_id: user_id },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<String> {
        send_params(
            self.bot,
            "replaceManagedBotToken",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct ReplaceStickerInSetParams {
    user_id: i64,
    name: String,
    old_sticker: String,
    sticker: InputSticker,
}

/// Use this method to replace an existing sticker in a sticker set with a new one. The method is
/// equivalent to calling deleteStickerFromSet, then addStickerToSet, then setStickerPositionInSet.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct ReplaceStickerInSet<'a> {
    bot: &'a Bot,
    params: ReplaceStickerInSetParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> ReplaceStickerInSet<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        user_id: i64,
        name: impl Into<String>,
        old_sticker: impl Into<String>,
        sticker: InputSticker,
    ) -> Self {
        Self {
            bot,
            params: ReplaceStickerInSetParams {
                user_id: user_id,
                name: name.into(),
                old_sticker: old_sticker.into(),
                sticker: sticker,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "replaceStickerInSet",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct RepostStoryParams {
    business_connection_id: String,
    from_chat_id: i64,
    from_story_id: i64,
    active_period: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    post_to_chat_page: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
}

/// Reposts a story on behalf of a business account from another business account. Both business
/// accounts must be managed by the same bot, and the story on the source account must have been posted
/// (or reposted) by the bot. Requires the can_manage_stories business bot right for both business
/// accounts. Returns Story on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct RepostStory<'a> {
    bot: &'a Bot,
    params: RepostStoryParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> RepostStory<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        from_chat_id: i64,
        from_story_id: i64,
        active_period: i64,
    ) -> Self {
        Self {
            bot,
            params: RepostStoryParams {
                business_connection_id: business_connection_id.into(),
                from_chat_id: from_chat_id,
                from_story_id: from_story_id,
                active_period: active_period,
                post_to_chat_page: None,
                protect_content: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True to keep the story accessible after it expires
    pub fn post_to_chat_page(mut self, post_to_chat_page: bool) -> Self {
        self.params.post_to_chat_page = Some(post_to_chat_page);
        self
    }

    /// Pass True if the content of the story must be protected from forwarding and screenshotting
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Story> {
        send_params(
            self.bot,
            "repostStory",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct RestrictChatMemberParams {
    chat_id: ChatId,
    user_id: i64,
    permissions: ChatPermissions,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    use_independent_chat_permissions: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until_date: Option<i64>,
}

/// Use this method to restrict a user in a supergroup. The bot must be an administrator in the
/// supergroup for this to work and must have the appropriate administrator rights. Pass True for all
/// permissions to lift restrictions from a user. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct RestrictChatMember<'a> {
    bot: &'a Bot,
    params: RestrictChatMemberParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> RestrictChatMember<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        user_id: i64,
        permissions: ChatPermissions,
    ) -> Self {
        Self {
            bot,
            params: RestrictChatMemberParams {
                chat_id: chat_id.into(),
                user_id: user_id,
                permissions: permissions,
                use_independent_chat_permissions: None,
                until_date: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True if chat permissions are set independently. Otherwise, the can_send_other_messages and
    /// can_add_web_page_previews permissions will imply the can_send_messages, can_send_audios,
    /// can_send_documents, can_send_photos, can_send_videos, can_send_video_notes, and can_send_voice_notes
    /// permissions; the can_send_polls permission will imply the can_send_messages permission.
    pub fn use_independent_chat_permissions(
        mut self,
        use_independent_chat_permissions: bool,
    ) -> Self {
        self.params.use_independent_chat_permissions = Some(use_independent_chat_permissions);
        self
    }

    /// Date when restrictions will be lifted for the user; Unix time. If user is restricted for more than
    /// 366 days or less than 30 seconds from the current time, they are considered to be restricted
    /// forever.
    pub fn until_date(mut self, until_date: i64) -> Self {
        self.params.until_date = Some(until_date);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "restrictChatMember",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct RevokeChatInviteLinkParams {
    chat_id: ChatId,
    invite_link: String,
}

/// Use this method to revoke an invite link created by the bot. If the primary link is revoked, a new
/// link is automatically generated. The bot must be an administrator in the chat for this to work and
/// must have the appropriate administrator rights. Returns the revoked invite link as ChatInviteLink
/// object.
#[must_use = "builders do nothing until .send().await is called"]
pub struct RevokeChatInviteLink<'a> {
    bot: &'a Bot,
    params: RevokeChatInviteLinkParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> RevokeChatInviteLink<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        invite_link: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: RevokeChatInviteLinkParams {
                chat_id: chat_id.into(),
                invite_link: invite_link.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<ChatInviteLink> {
        send_params(
            self.bot,
            "revokeChatInviteLink",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SavePreparedInlineMessageParams {
    user_id: i64,
    result: InlineQueryResult,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_user_chats: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_bot_chats: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_group_chats: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_channel_chats: Option<bool>,
}

/// Stores a message that can be sent by a user of a Mini App. Returns a PreparedInlineMessage object.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SavePreparedInlineMessage<'a> {
    bot: &'a Bot,
    params: SavePreparedInlineMessageParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SavePreparedInlineMessage<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64, result: InlineQueryResult) -> Self {
        Self {
            bot,
            params: SavePreparedInlineMessageParams {
                user_id: user_id,
                result: result,
                allow_user_chats: None,
                allow_bot_chats: None,
                allow_group_chats: None,
                allow_channel_chats: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True if the message can be sent to private chats with users
    pub fn allow_user_chats(mut self, allow_user_chats: bool) -> Self {
        self.params.allow_user_chats = Some(allow_user_chats);
        self
    }

    /// Pass True if the message can be sent to private chats with bots
    pub fn allow_bot_chats(mut self, allow_bot_chats: bool) -> Self {
        self.params.allow_bot_chats = Some(allow_bot_chats);
        self
    }

    /// Pass True if the message can be sent to group and supergroup chats
    pub fn allow_group_chats(mut self, allow_group_chats: bool) -> Self {
        self.params.allow_group_chats = Some(allow_group_chats);
        self
    }

    /// Pass True if the message can be sent to channel chats
    pub fn allow_channel_chats(mut self, allow_channel_chats: bool) -> Self {
        self.params.allow_channel_chats = Some(allow_channel_chats);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<PreparedInlineMessage> {
        send_params(
            self.bot,
            "savePreparedInlineMessage",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SavePreparedKeyboardButtonParams {
    user_id: i64,
    button: KeyboardButton,
}

/// Stores a keyboard button that can be used by a user within a Mini App. Returns a
/// PreparedKeyboardButton object.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SavePreparedKeyboardButton<'a> {
    bot: &'a Bot,
    params: SavePreparedKeyboardButtonParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SavePreparedKeyboardButton<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64, button: KeyboardButton) -> Self {
        Self {
            bot,
            params: SavePreparedKeyboardButtonParams {
                user_id: user_id,
                button: button,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<PreparedKeyboardButton> {
        send_params(
            self.bot,
            "savePreparedKeyboardButton",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendAnimationParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    animation: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    thumbnail: Option<InputFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    has_spoiler: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send animation files (GIF or H.264/MPEG-4 AVC video without sound). On success,
/// the sent Message is returned. Bots can currently send animation files of up to 50 MB in size, this
/// limit may be changed in the future.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendAnimation<'a> {
    bot: &'a Bot,
    params: SendAnimationParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendAnimation<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, animation: InputFile) -> Self {
        Self {
            bot,
            params: SendAnimationParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                animation: animation,
                duration: None,
                width: None,
                height: None,
                thumbnail: None,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                has_spoiler: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Duration of sent animation in seconds
    pub fn duration(mut self, duration: i64) -> Self {
        self.params.duration = Some(duration);
        self
    }

    /// Animation width
    pub fn width(mut self, width: i64) -> Self {
        self.params.width = Some(width);
        self
    }

    /// Animation height
    pub fn height(mut self, height: i64) -> Self {
        self.params.height = Some(height);
        self
    }

    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported
    /// server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A thumbnail's
    /// width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    pub fn thumbnail(mut self, thumbnail: InputFile) -> Self {
        self.params.thumbnail = Some(thumbnail);
        self
    }

    /// Animation caption (may also be used when resending animation by file_id), 0-1024 characters after
    /// entities parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the animation caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Pass True if the caption must be shown above the message media
    pub fn show_caption_above_media(mut self, show_caption_above_media: bool) -> Self {
        self.params.show_caption_above_media = Some(show_caption_above_media);
        self
    }

    /// Pass True if the animation needs to be covered with a spoiler animation
    pub fn has_spoiler(mut self, has_spoiler: bool) -> Self {
        self.params.has_spoiler = Some(has_spoiler);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        let files: Vec<(String, InputFile)> = [
            Some(("animation".to_owned(), self.params.animation.clone())),
            self.params
                .thumbnail
                .clone()
                .map(|file| ("thumbnail".to_owned(), file)),
        ]
        .into_iter()
        .flatten()
        .collect();
        send_params(
            self.bot,
            "sendAnimation",
            &self.params,
            files,
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendAudioParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    audio: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    performer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    thumbnail: Option<InputFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send audio files, if you want Telegram clients to display them in the music
/// player. Your audio must be in the .MP3 or .M4A format. On success, the sent Message is returned.
/// Bots can currently send audio files of up to 50 MB in size, this limit may be changed in the future.
/// For sending voice messages, use the sendVoice method instead.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendAudio<'a> {
    bot: &'a Bot,
    params: SendAudioParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendAudio<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, audio: InputFile) -> Self {
        Self {
            bot,
            params: SendAudioParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                audio: audio,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                duration: None,
                performer: None,
                title: None,
                thumbnail: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Audio caption, 0-1024 characters after entities parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the audio caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Duration of the audio in seconds
    pub fn duration(mut self, duration: i64) -> Self {
        self.params.duration = Some(duration);
        self
    }

    /// Performer
    pub fn performer(mut self, performer: impl Into<String>) -> Self {
        self.params.performer = Some(performer.into());
        self
    }

    /// Track name
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.params.title = Some(title.into());
        self
    }

    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported
    /// server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A thumbnail's
    /// width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    pub fn thumbnail(mut self, thumbnail: InputFile) -> Self {
        self.params.thumbnail = Some(thumbnail);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        let files: Vec<(String, InputFile)> = [
            Some(("audio".to_owned(), self.params.audio.clone())),
            self.params
                .thumbnail
                .clone()
                .map(|file| ("thumbnail".to_owned(), file)),
        ]
        .into_iter()
        .flatten()
        .collect();
        send_params(self.bot, "sendAudio", &self.params, files, self.attachments).await
    }
}

#[derive(Debug, Serialize)]
struct SendChatActionParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    action: String,
}

/// Use this method when you need to tell the user that something is happening on the bot's side. The
/// status is set for 5 seconds or less (when a message arrives from your bot, Telegram clients clear
/// its typing status). Returns True on success. We only recommend using this method when a response
/// from the bot will take a noticeable amount of time to arrive.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendChatAction<'a> {
    bot: &'a Bot,
    params: SendChatActionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendChatAction<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, action: impl Into<String>) -> Self {
        Self {
            bot,
            params: SendChatActionParams {
                business_connection_id: None,
                chat_id: chat_id.into(),
                message_thread_id: None,
                action: action.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the action will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target message thread or topic of a forum; for supergroups and private
    /// chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "sendChatAction",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendChatJoinRequestWebAppParams {
    chat_join_request_query_id: String,
    web_app_url: String,
}

/// Use this method to process a received chat join request query by showing a Mini App to the user
/// before deciding the outcome. Call answerChatJoinRequestQuery to resolve the join request query based
/// on the user interaction with the Mini App. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendChatJoinRequestWebApp<'a> {
    bot: &'a Bot,
    params: SendChatJoinRequestWebAppParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendChatJoinRequestWebApp<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_join_request_query_id: impl Into<String>,
        web_app_url: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: SendChatJoinRequestWebAppParams {
                chat_join_request_query_id: chat_join_request_query_id.into(),
                web_app_url: web_app_url.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "sendChatJoinRequestWebApp",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendChecklistParams {
    business_connection_id: String,
    chat_id: ChatId,
    checklist: InputChecklist,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to send a checklist on behalf of a connected business account. On success, the sent
/// Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendChecklist<'a> {
    bot: &'a Bot,
    params: SendChecklistParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendChecklist<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        chat_id: impl Into<ChatId>,
        checklist: InputChecklist,
    ) -> Self {
        Self {
            bot,
            params: SendChecklistParams {
                business_connection_id: business_connection_id.into(),
                chat_id: chat_id.into(),
                checklist: checklist,
                disable_notification: None,
                protect_content: None,
                message_effect_id: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Unique identifier of the message effect to be added to the message
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object for description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// A JSON-serialized object for an inline keyboard
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendChecklist",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendContactParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    phone_number: String,
    first_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    vcard: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send phone contacts. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendContact<'a> {
    bot: &'a Bot,
    params: SendContactParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendContact<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: SendContactParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                phone_number: phone_number.into(),
                first_name: first_name.into(),
                last_name: None,
                vcard: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Contact's last name
    pub fn last_name(mut self, last_name: impl Into<String>) -> Self {
        self.params.last_name = Some(last_name.into());
        self
    }

    /// Additional data about the contact in the form of a vCard, 0-2048 bytes
    pub fn vcard(mut self, vcard: impl Into<String>) -> Self {
        self.params.vcard = Some(vcard.into());
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendContact",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendDiceParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    emoji: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send an animated emoji that will display a random value. On success, the sent
/// Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendDice<'a> {
    bot: &'a Bot,
    params: SendDiceParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendDice<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: SendDiceParams {
                business_connection_id: None,
                chat_id: chat_id.into(),
                message_thread_id: None,
                direct_messages_topic_id: None,
                emoji: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// Emoji on which the dice throw animation is based. Currently, must be one of "🎲", "🎯", "🏀", "⚽", "🎳",
    /// or "🎰". Dice can have values 1-6 for "🎲", "🎯" and "🎳", values 1-5 for "🏀" and "⚽", and values 1-64
    /// for "🎰". Defaults to "🎲".
    pub fn emoji(mut self, emoji: impl Into<String>) -> Self {
        self.params.emoji = Some(emoji.into());
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendDice",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendDocumentParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    document: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    thumbnail: Option<InputFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_content_type_detection: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send general files. On success, the sent Message is returned. Bots can currently
/// send files of any type of up to 50 MB in size, this limit may be changed in the future.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendDocument<'a> {
    bot: &'a Bot,
    params: SendDocumentParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendDocument<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, document: InputFile) -> Self {
        Self {
            bot,
            params: SendDocumentParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                document: document,
                thumbnail: None,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                disable_content_type_detection: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported
    /// server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A thumbnail's
    /// width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    pub fn thumbnail(mut self, thumbnail: InputFile) -> Self {
        self.params.thumbnail = Some(thumbnail);
        self
    }

    /// Document caption (may also be used when resending documents by file_id), 0-1024 characters after
    /// entities parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the document caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Disables automatic server-side content type detection for files uploaded using multipart/form-data
    pub fn disable_content_type_detection(mut self, disable_content_type_detection: bool) -> Self {
        self.params.disable_content_type_detection = Some(disable_content_type_detection);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        let files: Vec<(String, InputFile)> = [
            Some(("document".to_owned(), self.params.document.clone())),
            self.params
                .thumbnail
                .clone()
                .map(|file| ("thumbnail".to_owned(), file)),
        ]
        .into_iter()
        .flatten()
        .collect();
        send_params(
            self.bot,
            "sendDocument",
            &self.params,
            files,
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendGameParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    game_short_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to send a game. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendGame<'a> {
    bot: &'a Bot,
    params: SendGameParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendGame<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        game_short_name: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: SendGameParams {
                business_connection_id: None,
                chat_id: chat_id.into(),
                message_thread_id: None,
                game_short_name: game_short_name.into(),
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// A JSON-serialized object for an inline keyboard. If empty, one 'Play game_title' button will be
    /// shown. If not empty, the first button must launch the game.
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendGame",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendGiftParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    gift_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pay_for_upgrade: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text_parse_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text_entities: Option<Vec<MessageEntity>>,
}

/// Sends a gift to the given user or channel chat. The gift can't be converted to Telegram Stars by the
/// receiver. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendGift<'a> {
    bot: &'a Bot,
    params: SendGiftParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendGift<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        gift_id: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: SendGiftParams {
                user_id: None,
                chat_id: Some(chat_id.into()),
                gift_id: gift_id.into(),
                pay_for_upgrade: None,
                text: None,
                text_parse_mode: None,
                text_entities: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Required if chat_id is not specified. Unique identifier of the target user who will receive the
    /// gift.
    pub fn user_id(mut self, user_id: i64) -> Self {
        self.params.user_id = Some(user_id);
        self
    }

    /// Required if user_id is not specified. Unique identifier for the chat that will receive the gift or
    /// username of the channel in the format @username.
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Pass True to pay for the gift upgrade from the bot's balance, thereby making the upgrade free for
    /// the receiver
    pub fn pay_for_upgrade(mut self, pay_for_upgrade: bool) -> Self {
        self.params.pay_for_upgrade = Some(pay_for_upgrade);
        self
    }

    /// Text that will be shown along with the gift; 0-128 characters
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.params.text = Some(text.into());
        self
    }

    /// Mode for parsing entities in the text. See formatting options for more details. Entities other than
    /// "bold", "italic", "underline", "strikethrough", "spoiler", "custom_emoji", and "date_time" are
    /// ignored.
    pub fn text_parse_mode(mut self, text_parse_mode: impl Into<String>) -> Self {
        self.params.text_parse_mode = Some(text_parse_mode.into());
        self
    }

    /// A JSON-serialized list of special entities that appear in the gift text. It can be specified instead
    /// of text_parse_mode. Entities other than "bold", "italic", "underline", "strikethrough", "spoiler",
    /// "custom_emoji", and "date_time" are ignored.
    pub fn text_entities(mut self, text_entities: Vec<MessageEntity>) -> Self {
        self.params.text_entities = Some(text_entities);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "sendGift",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendInvoiceParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    title: String,
    description: String,
    payload: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    provider_token: Option<String>,
    currency: String,
    prices: Vec<LabeledPrice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max_tip_amount: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_tip_amounts: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    start_parameter: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    provider_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    photo_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    photo_size: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    photo_width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    photo_height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    need_name: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    need_phone_number: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    need_email: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    need_shipping_address: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    send_phone_number_to_provider: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    send_email_to_provider: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_flexible: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to send invoices. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendInvoice<'a> {
    bot: &'a Bot,
    params: SendInvoiceParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendInvoice<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: Vec<LabeledPrice>,
    ) -> Self {
        Self {
            bot,
            params: SendInvoiceParams {
                chat_id: chat_id.into(),
                message_thread_id: None,
                direct_messages_topic_id: None,
                title: title.into(),
                description: description.into(),
                payload: payload.into(),
                provider_token: None,
                currency: currency.into(),
                prices: prices,
                max_tip_amount: None,
                suggested_tip_amounts: None,
                start_parameter: None,
                provider_data: None,
                photo_url: None,
                photo_size: None,
                photo_width: None,
                photo_height: None,
                need_name: None,
                need_phone_number: None,
                need_email: None,
                need_shipping_address: None,
                send_phone_number_to_provider: None,
                send_email_to_provider: None,
                is_flexible: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// Payment provider token, obtained via @BotFather. Pass an empty string for payments in Telegram
    /// Stars.
    pub fn provider_token(mut self, provider_token: impl Into<String>) -> Self {
        self.params.provider_token = Some(provider_token.into());
        self
    }

    /// The maximum accepted amount for tips in the smallest units of the currency (integer, not
    /// float/double). For example, for a maximum tip of US$ 1.45 pass max_tip_amount = 145. See the exp
    /// parameter in currencies.json, it shows the number of digits past the decimal point for each currency
    /// (2 for the majority of currencies). Defaults to 0. Not supported for payments in Telegram Stars.
    pub fn max_tip_amount(mut self, max_tip_amount: i64) -> Self {
        self.params.max_tip_amount = Some(max_tip_amount);
        self
    }

    /// A JSON-serialized Array of suggested amounts of tips in the smallest units of the currency (integer,
    /// not float/double). At most 4 suggested tip amounts can be specified. The suggested tip amounts must
    /// be positive, passed in a strictly increased order and must not exceed max_tip_amount.
    pub fn suggested_tip_amounts(mut self, suggested_tip_amounts: Vec<i64>) -> Self {
        self.params.suggested_tip_amounts = Some(suggested_tip_amounts);
        self
    }

    /// Unique deep-linking parameter. If left empty, forwarded copies of the sent message will have a Pay
    /// button, allowing multiple users to pay directly from the forwarded message, using the same invoice.
    /// If non-empty, forwarded copies of the sent message will have a URL button with a deep link to the
    /// bot (instead of a Pay button), with the value used as the start parameter.
    pub fn start_parameter(mut self, start_parameter: impl Into<String>) -> Self {
        self.params.start_parameter = Some(start_parameter.into());
        self
    }

    /// JSON-serialized data about the invoice, which will be shared with the payment provider. A detailed
    /// description of required fields should be provided by the payment provider.
    pub fn provider_data(mut self, provider_data: impl Into<String>) -> Self {
        self.params.provider_data = Some(provider_data.into());
        self
    }

    /// URL of the product photo for the invoice. Can be a photo of the goods or a marketing image for a
    /// service. People like it better when they see what they are paying for.
    pub fn photo_url(mut self, photo_url: impl Into<String>) -> Self {
        self.params.photo_url = Some(photo_url.into());
        self
    }

    /// Photo size in bytes
    pub fn photo_size(mut self, photo_size: i64) -> Self {
        self.params.photo_size = Some(photo_size);
        self
    }

    /// Photo width
    pub fn photo_width(mut self, photo_width: i64) -> Self {
        self.params.photo_width = Some(photo_width);
        self
    }

    /// Photo height
    pub fn photo_height(mut self, photo_height: i64) -> Self {
        self.params.photo_height = Some(photo_height);
        self
    }

    /// Pass True if you require the user's full name to complete the order. Ignored for payments in
    /// Telegram Stars.
    pub fn need_name(mut self, need_name: bool) -> Self {
        self.params.need_name = Some(need_name);
        self
    }

    /// Pass True if you require the user's phone number to complete the order. Ignored for payments in
    /// Telegram Stars.
    pub fn need_phone_number(mut self, need_phone_number: bool) -> Self {
        self.params.need_phone_number = Some(need_phone_number);
        self
    }

    /// Pass True if you require the user's email address to complete the order. Ignored for payments in
    /// Telegram Stars.
    pub fn need_email(mut self, need_email: bool) -> Self {
        self.params.need_email = Some(need_email);
        self
    }

    /// Pass True if you require the user's shipping address to complete the order. Ignored for payments in
    /// Telegram Stars.
    pub fn need_shipping_address(mut self, need_shipping_address: bool) -> Self {
        self.params.need_shipping_address = Some(need_shipping_address);
        self
    }

    /// Pass True if the user's phone number should be sent to the provider. Ignored for payments in
    /// Telegram Stars.
    pub fn send_phone_number_to_provider(mut self, send_phone_number_to_provider: bool) -> Self {
        self.params.send_phone_number_to_provider = Some(send_phone_number_to_provider);
        self
    }

    /// Pass True if the user's email address should be sent to the provider. Ignored for payments in
    /// Telegram Stars.
    pub fn send_email_to_provider(mut self, send_email_to_provider: bool) -> Self {
        self.params.send_email_to_provider = Some(send_email_to_provider);
        self
    }

    /// Pass True if the final price depends on the shipping method. Ignored for payments in Telegram Stars.
    pub fn is_flexible(mut self, is_flexible: bool) -> Self {
        self.params.is_flexible = Some(is_flexible);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// A JSON-serialized object for an inline keyboard. If empty, one 'Pay total price' button will be
    /// shown. If not empty, the first button must be a Pay button.
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendInvoice",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendLivePhotoParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    live_photo: InputFile,
    photo: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    has_spoiler: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send live photos. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendLivePhoto<'a> {
    bot: &'a Bot,
    params: SendLivePhotoParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendLivePhoto<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        live_photo: InputFile,
        photo: InputFile,
    ) -> Self {
        Self {
            bot,
            params: SendLivePhotoParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                live_photo: live_photo,
                photo: photo,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                has_spoiler: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Video caption (may also be used when resending videos by file_id), 0-1024 characters after entities
    /// parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the video caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Pass True if the caption must be shown above the message media
    pub fn show_caption_above_media(mut self, show_caption_above_media: bool) -> Self {
        self.params.show_caption_above_media = Some(show_caption_above_media);
        self
    }

    /// Pass True if the video needs to be covered with a spoiler animation
    pub fn has_spoiler(mut self, has_spoiler: bool) -> Self {
        self.params.has_spoiler = Some(has_spoiler);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        let files: Vec<(String, InputFile)> = [
            Some(("live_photo".to_owned(), self.params.live_photo.clone())),
            Some(("photo".to_owned(), self.params.photo.clone())),
        ]
        .into_iter()
        .flatten()
        .collect();
        send_params(
            self.bot,
            "sendLivePhoto",
            &self.params,
            files,
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendLocationParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    latitude: f64,
    longitude: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    horizontal_accuracy: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    live_period: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    heading: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    proximity_alert_radius: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send point on the map. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendLocation<'a> {
    bot: &'a Bot,
    params: SendLocationParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendLocation<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        latitude: f64,
        longitude: f64,
    ) -> Self {
        Self {
            bot,
            params: SendLocationParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                latitude: latitude,
                longitude: longitude,
                horizontal_accuracy: None,
                live_period: None,
                heading: None,
                proximity_alert_radius: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// The radius of uncertainty for the location, measured in meters; 0-1500
    pub fn horizontal_accuracy(mut self, horizontal_accuracy: f64) -> Self {
        self.params.horizontal_accuracy = Some(horizontal_accuracy);
        self
    }

    /// Period in seconds during which the location will be updated (see Live Locations), must be between 60
    /// and 86400, or 0x7FFFFFFF for live locations that can be edited indefinitely. Must be 0 for ephemeral
    /// messages.
    pub fn live_period(mut self, live_period: i64) -> Self {
        self.params.live_period = Some(live_period);
        self
    }

    /// For live locations, a direction in which the user is moving, in degrees. Must be between 1 and 360
    /// if specified.
    pub fn heading(mut self, heading: i64) -> Self {
        self.params.heading = Some(heading);
        self
    }

    /// For live locations, a maximum distance for proximity alerts about approaching another chat member,
    /// in meters. Must be between 1 and 100000 if specified.
    pub fn proximity_alert_radius(mut self, proximity_alert_radius: i64) -> Self {
        self.params.proximity_alert_radius = Some(proximity_alert_radius);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendLocation",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendMediaGroupParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    media: Vec<InputMedia>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
}

/// Use this method to send a group of photos, live photos, videos, documents or audios as an album.
/// Documents and audio files can be only grouped in an album with messages of the same type. On
/// success, an Array of Message objects that were sent is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendMediaGroup<'a> {
    bot: &'a Bot,
    params: SendMediaGroupParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendMediaGroup<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, media: Vec<InputMedia>) -> Self {
        Self {
            bot,
            params: SendMediaGroupParams {
                business_connection_id: None,
                chat_id: chat_id.into(),
                message_thread_id: None,
                direct_messages_topic_id: None,
                media: media,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                reply_parameters: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the messages will be sent; required if the messages
    /// are sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// Sends messages silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent messages from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Vec<Message>> {
        send_params(
            self.bot,
            "sendMediaGroup",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendMessageParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    link_preview_options: Option<LinkPreviewOptions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send text messages. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendMessage<'a> {
    bot: &'a Bot,
    params: SendMessageParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendMessage<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, text: impl Into<String>) -> Self {
        Self {
            bot,
            params: SendMessageParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                text: text.into(),
                parse_mode: None,
                entities: None,
                link_preview_options: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Mode for parsing entities in the message text. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in message text, which can be specified
    /// instead of parse_mode
    pub fn entities(mut self, entities: Vec<MessageEntity>) -> Self {
        self.params.entities = Some(entities);
        self
    }

    /// Link preview generation options for the message
    pub fn link_preview_options(mut self, link_preview_options: LinkPreviewOptions) -> Self {
        self.params.link_preview_options = Some(link_preview_options);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendMessage",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendMessageDraftParams {
    chat_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    draft_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_stop: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    keep_on_stop: Option<bool>,
}

/// Use this method to stream a partial message to a user while the message is being generated. Note
/// that the streamed draft is ephemeral and acts as a temporary 30-second preview - once the output is
/// finalized, you must call sendMessage with the complete message to persist it in the user's chat.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendMessageDraft<'a> {
    bot: &'a Bot,
    params: SendMessageDraftParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendMessageDraft<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: i64, draft_id: i64) -> Self {
        Self {
            bot,
            params: SendMessageDraftParams {
                chat_id: chat_id,
                message_thread_id: None,
                draft_id: draft_id,
                text: None,
                parse_mode: None,
                entities: None,
                can_stop: None,
                keep_on_stop: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier for the target message thread
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Text of the message to be sent, 0-4096 characters after entities parsing. Pass an empty text to show
    /// a "Thinking..." placeholder.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.params.text = Some(text.into());
        self
    }

    /// Mode for parsing entities in the message text. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in message text, which can be specified
    /// instead of parse_mode
    pub fn entities(mut self, entities: Vec<MessageEntity>) -> Self {
        self.params.entities = Some(entities);
        self
    }

    /// Pass True to show the user a button to stop further drafts. The bot will receive an Update
    /// "stopped_message_generation" if the user presses the button.
    pub fn can_stop(mut self, can_stop: bool) -> Self {
        self.params.can_stop = Some(can_stop);
        self
    }

    /// Pass True to keep the draft in the chat when the button is pressed. The draft will still disappear
    /// after a short time or if the bot sends a message. To fully preserve the partial draft, the bot
    /// should send it as a new message.
    pub fn keep_on_stop(mut self, keep_on_stop: bool) -> Self {
        self.params.keep_on_stop = Some(keep_on_stop);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "sendMessageDraft",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendPaidMediaParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    star_count: i64,
    media: Vec<InputPaidMedia>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    payload: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send paid media. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendPaidMedia<'a> {
    bot: &'a Bot,
    params: SendPaidMediaParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendPaidMedia<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        star_count: i64,
        media: Vec<InputPaidMedia>,
    ) -> Self {
        Self {
            bot,
            params: SendPaidMediaParams {
                business_connection_id: None,
                chat_id: chat_id.into(),
                message_thread_id: None,
                direct_messages_topic_id: None,
                star_count: star_count,
                media: media,
                payload: None,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// Bot-defined paid media payload, 0-128 bytes. This will not be displayed to the user, use it for your
    /// internal processes.
    pub fn payload(mut self, payload: impl Into<String>) -> Self {
        self.params.payload = Some(payload.into());
        self
    }

    /// Media caption, 0-1024 characters after entities parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the media caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Pass True if the caption must be shown above the message media
    pub fn show_caption_above_media(mut self, show_caption_above_media: bool) -> Self {
        self.params.show_caption_above_media = Some(show_caption_above_media);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendPaidMedia",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendPhotoParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    photo: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    has_spoiler: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send photos. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendPhoto<'a> {
    bot: &'a Bot,
    params: SendPhotoParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendPhoto<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, photo: InputFile) -> Self {
        Self {
            bot,
            params: SendPhotoParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                photo: photo,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                has_spoiler: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Photo caption (may also be used when resending photos by file_id), 0-1024 characters after entities
    /// parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the photo caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Pass True if the caption must be shown above the message media
    pub fn show_caption_above_media(mut self, show_caption_above_media: bool) -> Self {
        self.params.show_caption_above_media = Some(show_caption_above_media);
        self
    }

    /// Pass True if the photo needs to be covered with a spoiler animation
    pub fn has_spoiler(mut self, has_spoiler: bool) -> Self {
        self.params.has_spoiler = Some(has_spoiler);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        let files: Vec<(String, InputFile)> =
            [Some(("photo".to_owned(), self.params.photo.clone()))]
                .into_iter()
                .flatten()
                .collect();
        send_params(self.bot, "sendPhoto", &self.params, files, self.attachments).await
    }
}

#[derive(Debug, Serialize)]
struct SendPollParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    question: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    question_parse_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    question_entities: Option<Vec<MessageEntity>>,
    options: Vec<InputPollOption>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_anonymous: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "type")]
    type_: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allows_multiple_answers: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allows_revoting: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shuffle_options: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_adding_options: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hide_results_until_closes: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    members_only: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    country_codes: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    correct_option_ids: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    explanation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    explanation_parse_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    explanation_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    explanation_media: Option<InputPollMedia>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    open_period: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    close_date: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_closed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    description_parse_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    description_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    media: Option<InputPollMedia>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send a native poll. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendPoll<'a> {
    bot: &'a Bot,
    params: SendPollParams,
    attachments: Vec<(String, InputFile)>,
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
                business_connection_id: None,
                chat_id: chat_id.into(),
                message_thread_id: None,
                question: question.into(),
                question_parse_mode: None,
                question_entities: None,
                options: options,
                is_anonymous: None,
                type_: None,
                allows_multiple_answers: None,
                allows_revoting: None,
                shuffle_options: None,
                allow_adding_options: None,
                hide_results_until_closes: None,
                members_only: None,
                country_codes: None,
                correct_option_ids: None,
                explanation: None,
                explanation_parse_mode: None,
                explanation_entities: None,
                explanation_media: None,
                open_period: None,
                close_date: None,
                is_closed: None,
                description: None,
                description_parse_mode: None,
                description_entities: None,
                media: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Mode for parsing entities in the question. See formatting options for more details. Currently, only
    /// custom emoji entities are allowed.
    pub fn question_parse_mode(mut self, question_parse_mode: impl Into<String>) -> Self {
        self.params.question_parse_mode = Some(question_parse_mode.into());
        self
    }

    /// A JSON-serialized list of special entities that appear in the poll question. It can be specified
    /// instead of question_parse_mode.
    pub fn question_entities(mut self, question_entities: Vec<MessageEntity>) -> Self {
        self.params.question_entities = Some(question_entities);
        self
    }

    /// True, if the poll needs to be anonymous, defaults to True
    pub fn is_anonymous(mut self, is_anonymous: bool) -> Self {
        self.params.is_anonymous = Some(is_anonymous);
        self
    }

    /// Poll type, "quiz" or "regular", defaults to "regular"
    pub fn type_(mut self, type_: impl Into<String>) -> Self {
        self.params.type_ = Some(type_.into());
        self
    }

    /// Pass True if the poll allows multiple answers, defaults to False
    pub fn allows_multiple_answers(mut self, allows_multiple_answers: bool) -> Self {
        self.params.allows_multiple_answers = Some(allows_multiple_answers);
        self
    }

    /// Pass True if the poll allows to change chosen answer options, defaults to False for quizzes and to
    /// True for regular polls
    pub fn allows_revoting(mut self, allows_revoting: bool) -> Self {
        self.params.allows_revoting = Some(allows_revoting);
        self
    }

    /// Pass True if the poll options must be shown in random order
    pub fn shuffle_options(mut self, shuffle_options: bool) -> Self {
        self.params.shuffle_options = Some(shuffle_options);
        self
    }

    /// Pass True if answer options can be added to the poll after creation; not supported for anonymous
    /// polls and quizzes
    pub fn allow_adding_options(mut self, allow_adding_options: bool) -> Self {
        self.params.allow_adding_options = Some(allow_adding_options);
        self
    }

    /// Pass True if poll results must be shown only after the poll closes
    pub fn hide_results_until_closes(mut self, hide_results_until_closes: bool) -> Self {
        self.params.hide_results_until_closes = Some(hide_results_until_closes);
        self
    }

    /// Pass True if voting is limited to users who have been members of the chat where the poll is being
    /// sent for more than 24 hours; for channel chats only
    pub fn members_only(mut self, members_only: bool) -> Self {
        self.params.members_only = Some(members_only);
        self
    }

    /// A JSON-serialized list of 0-12 two-letter ISO 3166-1 alpha-2 country codes indicating the countries
    /// from which users can vote in the poll; for channel chats only. Use "FT" as a country code to allow
    /// users with anonymous numbers to vote. If omitted or empty, then users from any country can
    /// participate in the poll.
    pub fn country_codes(mut self, country_codes: Vec<String>) -> Self {
        self.params.country_codes = Some(country_codes);
        self
    }

    /// A JSON-serialized list of monotonically increasing 0-based identifiers of the correct answer
    /// options, required for polls in quiz mode
    pub fn correct_option_ids(mut self, correct_option_ids: Vec<i64>) -> Self {
        self.params.correct_option_ids = Some(correct_option_ids);
        self
    }

    /// Text that is shown when a user chooses an incorrect answer or taps on the lamp icon in a quiz-style
    /// poll, 0-200 characters with at most 2 line feeds after entities parsing
    pub fn explanation(mut self, explanation: impl Into<String>) -> Self {
        self.params.explanation = Some(explanation.into());
        self
    }

    /// Mode for parsing entities in the explanation. See formatting options for more details.
    pub fn explanation_parse_mode(mut self, explanation_parse_mode: impl Into<String>) -> Self {
        self.params.explanation_parse_mode = Some(explanation_parse_mode.into());
        self
    }

    /// A JSON-serialized list of special entities that appear in the poll explanation. It can be specified
    /// instead of explanation_parse_mode.
    pub fn explanation_entities(mut self, explanation_entities: Vec<MessageEntity>) -> Self {
        self.params.explanation_entities = Some(explanation_entities);
        self
    }

    /// Media added to the quiz explanation
    pub fn explanation_media(mut self, explanation_media: InputPollMedia) -> Self {
        self.params.explanation_media = Some(explanation_media);
        self
    }

    /// Amount of time in seconds the poll will be active after creation, 5-2628000. Can't be used together
    /// with close_date.
    pub fn open_period(mut self, open_period: i64) -> Self {
        self.params.open_period = Some(open_period);
        self
    }

    /// Point in time (Unix timestamp) when the poll will be automatically closed. Must be at least 5 and no
    /// more than 2628000 seconds in the future. Can't be used together with open_period.
    pub fn close_date(mut self, close_date: i64) -> Self {
        self.params.close_date = Some(close_date);
        self
    }

    /// Pass True if the poll needs to be immediately closed. This can be useful for poll preview.
    pub fn is_closed(mut self, is_closed: bool) -> Self {
        self.params.is_closed = Some(is_closed);
        self
    }

    /// Description of the poll to be sent, 0-1024 characters after entities parsing
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.params.description = Some(description.into());
        self
    }

    /// Mode for parsing entities in the poll description. See formatting options for more details.
    pub fn description_parse_mode(mut self, description_parse_mode: impl Into<String>) -> Self {
        self.params.description_parse_mode = Some(description_parse_mode.into());
        self
    }

    /// A JSON-serialized list of special entities that appear in the poll description, which can be
    /// specified instead of description_parse_mode
    pub fn description_entities(mut self, description_entities: Vec<MessageEntity>) -> Self {
        self.params.description_entities = Some(description_entities);
        self
    }

    /// Media added to the poll description
    pub fn media(mut self, media: InputPollMedia) -> Self {
        self.params.media = Some(media);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendPoll",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendRichMessageParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    rich_message: InputRichMessage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send rich messages. If the message contains a block with a media element, then
/// the bot must have the right to send the media to the chat. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendRichMessage<'a> {
    bot: &'a Bot,
    params: SendRichMessageParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendRichMessage<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        rich_message: InputRichMessage,
    ) -> Self {
        Self {
            bot,
            params: SendRichMessageParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                rich_message: rich_message,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent. Bot can
    /// send rich messages on behalf of a business account only if the corresponding user can send rich
    /// messages.
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendRichMessage",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendRichMessageDraftParams {
    chat_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    draft_id: i64,
    rich_message: InputRichMessage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_stop: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    keep_on_stop: Option<bool>,
}

/// Use this method to stream a partial rich message to a user while the message is being generated.
/// Note that the streamed draft is ephemeral and acts as a temporary 30-second preview - once the
/// output is finalized, you must call sendRichMessage with the complete message to persist it in the
/// user's chat. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendRichMessageDraft<'a> {
    bot: &'a Bot,
    params: SendRichMessageDraftParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendRichMessageDraft<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: i64,
        draft_id: i64,
        rich_message: InputRichMessage,
    ) -> Self {
        Self {
            bot,
            params: SendRichMessageDraftParams {
                chat_id: chat_id,
                message_thread_id: None,
                draft_id: draft_id,
                rich_message: rich_message,
                can_stop: None,
                keep_on_stop: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier for the target message thread
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Pass True to show the user a button to stop further drafts. The bot will receive an Update
    /// "stopped_message_generation" if the user presses the button.
    pub fn can_stop(mut self, can_stop: bool) -> Self {
        self.params.can_stop = Some(can_stop);
        self
    }

    /// Pass True to keep the draft in the chat when the button is pressed. The draft will still disappear
    /// after a short time or if the bot sends a message. To fully preserve the partial draft, the bot
    /// should send it as a new message.
    pub fn keep_on_stop(mut self, keep_on_stop: bool) -> Self {
        self.params.keep_on_stop = Some(keep_on_stop);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "sendRichMessageDraft",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendSharedWidgetParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    widget_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send again a shared widget created by the bot. Currently, in the production
/// environment, widgets can be sent only to private chats, and sent widgets automatically have
/// protected content and therefore can't be forwarded. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendSharedWidget<'a> {
    bot: &'a Bot,
    params: SendSharedWidgetParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendSharedWidget<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        widget_id: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: SendSharedWidgetParams {
                chat_id: chat_id.into(),
                message_thread_id: None,
                widget_id: widget_id.into(),
                chat_data: None,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Data of the widget, which is specific to the message, 0-1024 bytes
    pub fn chat_data(mut self, chat_data: impl Into<String>) -> Self {
        self.params.chat_data = Some(chat_data.into());
        self
    }

    /// Widget caption, 0-1024 characters after entities parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the widget caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Pass True if the caption must be shown above the widget
    pub fn show_caption_above_media(mut self, show_caption_above_media: bool) -> Self {
        self.params.show_caption_above_media = Some(show_caption_above_media);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendSharedWidget",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendStickerParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    sticker: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    emoji: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send static .WEBP, animated .TGS, or video .WEBM stickers. On success, the sent
/// Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendSticker<'a> {
    bot: &'a Bot,
    params: SendStickerParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendSticker<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, sticker: InputFile) -> Self {
        Self {
            bot,
            params: SendStickerParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                sticker: sticker,
                emoji: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Emoji associated with the sticker; only for just uploaded stickers
    pub fn emoji(mut self, emoji: impl Into<String>) -> Self {
        self.params.emoji = Some(emoji.into());
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        let files: Vec<(String, InputFile)> =
            [Some(("sticker".to_owned(), self.params.sticker.clone()))]
                .into_iter()
                .flatten()
                .collect();
        send_params(
            self.bot,
            "sendSticker",
            &self.params,
            files,
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendVenueParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    latitude: f64,
    longitude: f64,
    title: String,
    address: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    foursquare_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    foursquare_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    google_place_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    google_place_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send information about a venue. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendVenue<'a> {
    bot: &'a Bot,
    params: SendVenueParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendVenue<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: SendVenueParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                latitude: latitude,
                longitude: longitude,
                title: title.into(),
                address: address.into(),
                foursquare_id: None,
                foursquare_type: None,
                google_place_id: None,
                google_place_type: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Foursquare identifier of the venue
    pub fn foursquare_id(mut self, foursquare_id: impl Into<String>) -> Self {
        self.params.foursquare_id = Some(foursquare_id.into());
        self
    }

    /// Foursquare type of the venue, if known. (For example, "arts_entertainment/default",
    /// "arts_entertainment/aquarium" or "food/icecream".)
    pub fn foursquare_type(mut self, foursquare_type: impl Into<String>) -> Self {
        self.params.foursquare_type = Some(foursquare_type.into());
        self
    }

    /// Google Places identifier of the venue
    pub fn google_place_id(mut self, google_place_id: impl Into<String>) -> Self {
        self.params.google_place_id = Some(google_place_id.into());
        self
    }

    /// Google Places type of the venue. (See supported types.)
    pub fn google_place_type(mut self, google_place_type: impl Into<String>) -> Self {
        self.params.google_place_type = Some(google_place_type.into());
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendVenue",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendVideoParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    video: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    thumbnail: Option<InputFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cover: Option<InputFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    start_timestamp: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    has_spoiler: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    supports_streaming: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send video files, Telegram clients support MPEG4 videos (other formats may be
/// sent as Document). On success, the sent Message is returned. Bots can currently send video files of
/// up to 50 MB in size, this limit may be changed in the future.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendVideo<'a> {
    bot: &'a Bot,
    params: SendVideoParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendVideo<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, video: InputFile) -> Self {
        Self {
            bot,
            params: SendVideoParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                video: video,
                duration: None,
                width: None,
                height: None,
                thumbnail: None,
                cover: None,
                start_timestamp: None,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                has_spoiler: None,
                supports_streaming: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Duration of sent video in seconds
    pub fn duration(mut self, duration: i64) -> Self {
        self.params.duration = Some(duration);
        self
    }

    /// Video width
    pub fn width(mut self, width: i64) -> Self {
        self.params.width = Some(width);
        self
    }

    /// Video height
    pub fn height(mut self, height: i64) -> Self {
        self.params.height = Some(height);
        self
    }

    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported
    /// server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A thumbnail's
    /// width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    pub fn thumbnail(mut self, thumbnail: InputFile) -> Self {
        self.params.thumbnail = Some(thumbnail);
        self
    }

    /// Cover for the video in the message. Pass a file_id to send a file that exists on the Telegram
    /// servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass
    /// "attach://<file_attach_name>" to upload a new one using multipart/form-data under <file_attach_name>
    /// name. More information on Sending Files: https://core.telegram.org/bots/api#sending-files
    pub fn cover(mut self, cover: InputFile) -> Self {
        self.params.cover = Some(cover);
        self
    }

    /// Start timestamp for the video in the message
    pub fn start_timestamp(mut self, start_timestamp: i64) -> Self {
        self.params.start_timestamp = Some(start_timestamp);
        self
    }

    /// Video caption (may also be used when resending videos by file_id), 0-1024 characters after entities
    /// parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the video caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Pass True if the caption must be shown above the message media
    pub fn show_caption_above_media(mut self, show_caption_above_media: bool) -> Self {
        self.params.show_caption_above_media = Some(show_caption_above_media);
        self
    }

    /// Pass True if the video needs to be covered with a spoiler animation
    pub fn has_spoiler(mut self, has_spoiler: bool) -> Self {
        self.params.has_spoiler = Some(has_spoiler);
        self
    }

    /// Pass True if the uploaded video is suitable for streaming
    pub fn supports_streaming(mut self, supports_streaming: bool) -> Self {
        self.params.supports_streaming = Some(supports_streaming);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        let files: Vec<(String, InputFile)> = [
            Some(("video".to_owned(), self.params.video.clone())),
            self.params
                .thumbnail
                .clone()
                .map(|file| ("thumbnail".to_owned(), file)),
            self.params
                .cover
                .clone()
                .map(|file| ("cover".to_owned(), file)),
        ]
        .into_iter()
        .flatten()
        .collect();
        send_params(self.bot, "sendVideo", &self.params, files, self.attachments).await
    }
}

#[derive(Debug, Serialize)]
struct SendVideoNoteParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    video_note: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    length: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    thumbnail: Option<InputFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send a rounded square MPEG4 video of up to 1 minute long. On success, the sent
/// Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendVideoNote<'a> {
    bot: &'a Bot,
    params: SendVideoNoteParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendVideoNote<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, video_note: InputFile) -> Self {
        Self {
            bot,
            params: SendVideoNoteParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                video_note: video_note,
                duration: None,
                length: None,
                thumbnail: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Duration of sent video in seconds
    pub fn duration(mut self, duration: i64) -> Self {
        self.params.duration = Some(duration);
        self
    }

    /// Video width and height, i.e. diameter of the video message
    pub fn length(mut self, length: i64) -> Self {
        self.params.length = Some(length);
        self
    }

    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported
    /// server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A thumbnail's
    /// width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    pub fn thumbnail(mut self, thumbnail: InputFile) -> Self {
        self.params.thumbnail = Some(thumbnail);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        let files: Vec<(String, InputFile)> = [
            Some(("video_note".to_owned(), self.params.video_note.clone())),
            self.params
                .thumbnail
                .clone()
                .map(|file| ("thumbnail".to_owned(), file)),
        ]
        .into_iter()
        .flatten()
        .collect();
        send_params(
            self.bot,
            "sendVideoNote",
            &self.params,
            files,
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SendVoiceParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    voice: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send audio files, if you want Telegram clients to display the file as a playable
/// voice message. For this to work, your audio must be in an .OGG file encoded with OPUS, or in .MP3
/// format, or in .M4A format (other formats may be sent as Audio or Document). On success, the sent
/// Message is returned. Bots can currently send voice messages of up to 50 MB in size, this limit may
/// be changed in the future.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendVoice<'a> {
    bot: &'a Bot,
    params: SendVoiceParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendVoice<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, voice: InputFile) -> Self {
        Self {
            bot,
            params: SendVoiceParams {
                business_connection_id: None,
                chat_id: Some(chat_id.into()),
                message_thread_id: None,
                direct_messages_topic_id: None,
                ephemeral_message_parameters: None,
                voice: voice,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                duration: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                suggested_post_parameters: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the
    /// format @username; required unless the message is sent as an ephemeral reply to a callback query
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Identifier of the direct messages topic to which the message will be sent; required if the message
    /// is sent to a direct messages chat
    pub fn direct_messages_topic_id(mut self, direct_messages_topic_id: i64) -> Self {
        self.params.direct_messages_topic_id = Some(direct_messages_topic_id);
        self
    }

    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    pub fn ephemeral_message_parameters(
        mut self,
        ephemeral_message_parameters: EphemeralMessageParameters,
    ) -> Self {
        self.params.ephemeral_message_parameters = Some(ephemeral_message_parameters);
        self
    }

    /// Voice message caption, 0-1024 characters after entities parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the voice message caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Duration of the voice message in seconds
    pub fn duration(mut self, duration: i64) -> Self {
        self.params.duration = Some(duration);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct
    /// messages chats only. If the message is sent as a reply to another suggested post, then that
    /// suggested post is automatically declined.
    pub fn suggested_post_parameters(
        mut self,
        suggested_post_parameters: SuggestedPostParameters,
    ) -> Self {
        self.params.suggested_post_parameters = Some(suggested_post_parameters);
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        let files: Vec<(String, InputFile)> =
            [Some(("voice".to_owned(), self.params.voice.clone()))]
                .into_iter()
                .flatten()
                .collect();
        send_params(self.bot, "sendVoice", &self.params, files, self.attachments).await
    }
}

#[derive(Debug, Serialize)]
struct SendWidgetParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    html: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    public_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_queries: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_shared: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Use this method to send a message with an HTML widget. Currently, in the production environment,
/// widgets can be sent only to private chats, and sent widgets automatically have protected content and
/// therefore can't be forwarded. On success, the sent Message is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SendWidget<'a> {
    bot: &'a Bot,
    params: SendWidgetParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SendWidget<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, html: impl Into<String>) -> Self {
        Self {
            bot,
            params: SendWidgetParams {
                chat_id: chat_id.into(),
                message_thread_id: None,
                html: html.into(),
                width: None,
                height: None,
                public_data: None,
                chat_data: None,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                allow_queries: None,
                is_shared: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                reply_parameters: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and
    /// private chats of bots with forum topic mode enabled only
    pub fn message_thread_id(mut self, message_thread_id: i64) -> Self {
        self.params.message_thread_id = Some(message_thread_id);
        self
    }

    /// Width of the widget in logical pixels; omit if the widget must occupy the whole width of the message
    /// bubble. The width is clamped by the app to the range from 200 to the maximum width of the message
    /// bubble.
    pub fn width(mut self, width: i64) -> Self {
        self.params.width = Some(width);
        self
    }

    /// Height of the widget in logical pixels; omit if the height of the widget isn't fixed. The height is
    /// clamped by the app to the range 50-600.
    pub fn height(mut self, height: i64) -> Self {
        self.params.height = Some(height);
        self
    }

    /// Public data of the widget, 0-1024 bytes, which will be available wherever the widget is shown. If
    /// the widget is shared, then all messages with it will have the same public data.
    pub fn public_data(mut self, public_data: impl Into<String>) -> Self {
        self.params.public_data = Some(public_data.into());
        self
    }

    /// Data of the widget, which is specific to the message, 0-1024 bytes
    pub fn chat_data(mut self, chat_data: impl Into<String>) -> Self {
        self.params.chat_data = Some(chat_data.into());
        self
    }

    /// Widget caption, 0-1024 characters after entities parsing
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }

    /// Mode for parsing entities in the widget caption. See formatting options for more details.
    pub fn parse_mode(mut self, parse_mode: ParseMode) -> Self {
        self.params.parse_mode = Some(parse_mode);
        self
    }

    /// A JSON-serialized list of special entities that appear in the caption, which can be specified
    /// instead of parse_mode
    pub fn caption_entities(mut self, caption_entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(caption_entities);
        self
    }

    /// Pass True if the caption must be shown above the widget
    pub fn show_caption_above_media(mut self, show_caption_above_media: bool) -> Self {
        self.params.show_caption_above_media = Some(show_caption_above_media);
        self
    }

    /// Pass True to allow the widget to send queries to the bot
    pub fn allow_queries(mut self, allow_queries: bool) -> Self {
        self.params.allow_queries = Some(allow_queries);
        self
    }

    /// Pass True to create a shared widget, which can be sent again using the method sendSharedWidget
    pub fn is_shared(mut self, is_shared: bool) -> Self {
        self.params.is_shared = Some(is_shared);
        self
    }

    /// Sends the message silently. Users will receive a notification with no sound.
    pub fn disable_notification(mut self, disable_notification: bool) -> Self {
        self.params.disable_notification = Some(disable_notification);
        self
    }

    /// Protects the contents of the sent message from forwarding and saving
    pub fn protect_content(mut self, protect_content: bool) -> Self {
        self.params.protect_content = Some(protect_content);
        self
    }

    /// Pass True to allow up to 1000 messages per second, ignoring broadcasting limits for a fee of 0.1
    /// Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    pub fn allow_paid_broadcast(mut self, allow_paid_broadcast: bool) -> Self {
        self.params.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    /// Unique identifier of the message effect to be added to the message; for private chats only
    pub fn message_effect_id(mut self, message_effect_id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(message_effect_id.into());
        self
    }

    /// Description of the message to reply to
    pub fn reply_parameters(mut self, reply_parameters: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(reply_parameters);
        self
    }

    /// Additional interface options. A JSON-serialized object for an inline keyboard, custom reply
    /// keyboard, instructions to remove a reply keyboard or to force a reply from the user.
    pub fn reply_markup(mut self, reply_markup: ReplyMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Message> {
        send_params(
            self.bot,
            "sendWidget",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetBusinessAccountBioParams {
    business_connection_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bio: Option<String>,
}

/// Changes the bio of a managed business account. Requires the can_change_bio business bot right.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetBusinessAccountBio<'a> {
    bot: &'a Bot,
    params: SetBusinessAccountBioParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetBusinessAccountBio<'a> {
    pub(crate) fn new(bot: &'a Bot, business_connection_id: impl Into<String>) -> Self {
        Self {
            bot,
            params: SetBusinessAccountBioParams {
                business_connection_id: business_connection_id.into(),
                bio: None,
            },
            attachments: Vec::new(),
        }
    }

    /// The new value of the bio for the business account; 0-140 characters
    pub fn bio(mut self, bio: impl Into<String>) -> Self {
        self.params.bio = Some(bio.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setBusinessAccountBio",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetBusinessAccountGiftSettingsParams {
    business_connection_id: String,
    show_gift_button: bool,
    accepted_gift_types: AcceptedGiftTypes,
}

/// Changes the privacy settings pertaining to incoming gifts in a managed business account. Requires
/// the can_change_gift_settings business bot right. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetBusinessAccountGiftSettings<'a> {
    bot: &'a Bot,
    params: SetBusinessAccountGiftSettingsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetBusinessAccountGiftSettings<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        show_gift_button: bool,
        accepted_gift_types: AcceptedGiftTypes,
    ) -> Self {
        Self {
            bot,
            params: SetBusinessAccountGiftSettingsParams {
                business_connection_id: business_connection_id.into(),
                show_gift_button: show_gift_button,
                accepted_gift_types: accepted_gift_types,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setBusinessAccountGiftSettings",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetBusinessAccountNameParams {
    business_connection_id: String,
    first_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_name: Option<String>,
}

/// Changes the first and last name of a managed business account. Requires the can_change_name business
/// bot right. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetBusinessAccountName<'a> {
    bot: &'a Bot,
    params: SetBusinessAccountNameParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetBusinessAccountName<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        first_name: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: SetBusinessAccountNameParams {
                business_connection_id: business_connection_id.into(),
                first_name: first_name.into(),
                last_name: None,
            },
            attachments: Vec::new(),
        }
    }

    /// The new value of the last name for the business account; 0-64 characters
    pub fn last_name(mut self, last_name: impl Into<String>) -> Self {
        self.params.last_name = Some(last_name.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setBusinessAccountName",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetBusinessAccountProfilePhotoParams {
    business_connection_id: String,
    photo: InputProfilePhoto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_public: Option<bool>,
}

/// Changes the profile photo of a managed business account. Requires the can_edit_profile_photo
/// business bot right. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetBusinessAccountProfilePhoto<'a> {
    bot: &'a Bot,
    params: SetBusinessAccountProfilePhotoParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetBusinessAccountProfilePhoto<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        photo: InputProfilePhoto,
    ) -> Self {
        Self {
            bot,
            params: SetBusinessAccountProfilePhotoParams {
                business_connection_id: business_connection_id.into(),
                photo: photo,
                is_public: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True to set the public photo, which will be visible even if the main photo is hidden by the
    /// business account's privacy settings. An account can have only one public photo.
    pub fn is_public(mut self, is_public: bool) -> Self {
        self.params.is_public = Some(is_public);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setBusinessAccountProfilePhoto",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetBusinessAccountUsernameParams {
    business_connection_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    username: Option<String>,
}

/// Changes the username of a managed business account. Requires the can_change_username business bot
/// right. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetBusinessAccountUsername<'a> {
    bot: &'a Bot,
    params: SetBusinessAccountUsernameParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetBusinessAccountUsername<'a> {
    pub(crate) fn new(bot: &'a Bot, business_connection_id: impl Into<String>) -> Self {
        Self {
            bot,
            params: SetBusinessAccountUsernameParams {
                business_connection_id: business_connection_id.into(),
                username: None,
            },
            attachments: Vec::new(),
        }
    }

    /// The new value of the username for the business account; 0-32 characters
    pub fn username(mut self, username: impl Into<String>) -> Self {
        self.params.username = Some(username.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setBusinessAccountUsername",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetChatAdministratorCustomTitleParams {
    chat_id: ChatId,
    user_id: i64,
    custom_title: String,
}

/// Use this method to set a custom title for an administrator in a supergroup promoted by the bot.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetChatAdministratorCustomTitle<'a> {
    bot: &'a Bot,
    params: SetChatAdministratorCustomTitleParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetChatAdministratorCustomTitle<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        user_id: i64,
        custom_title: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: SetChatAdministratorCustomTitleParams {
                chat_id: chat_id.into(),
                user_id: user_id,
                custom_title: custom_title.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setChatAdministratorCustomTitle",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetChatDescriptionParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    description: Option<String>,
}

/// Use this method to change the description of a group, a supergroup or a channel. The bot must be an
/// administrator in the chat for this to work and must have the appropriate administrator rights.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetChatDescription<'a> {
    bot: &'a Bot,
    params: SetChatDescriptionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetChatDescription<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: SetChatDescriptionParams {
                chat_id: chat_id.into(),
                description: None,
            },
            attachments: Vec::new(),
        }
    }

    /// New chat description, 0-255 characters
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.params.description = Some(description.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setChatDescription",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetChatMemberTagParams {
    chat_id: ChatId,
    user_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tag: Option<String>,
}

/// Use this method to set a tag for a regular member in a group or a supergroup. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_tags administrator right.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetChatMemberTag<'a> {
    bot: &'a Bot,
    params: SetChatMemberTagParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetChatMemberTag<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            bot,
            params: SetChatMemberTagParams {
                chat_id: chat_id.into(),
                user_id: user_id,
                tag: None,
            },
            attachments: Vec::new(),
        }
    }

    /// New tag for the member; 0-16 characters, emoji are not allowed
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.params.tag = Some(tag.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setChatMemberTag",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetChatMenuButtonParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    menu_button: Option<MenuButton>,
}

/// Use this method to change the bot's menu button in a private chat, or the default menu button.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetChatMenuButton<'a> {
    bot: &'a Bot,
    params: SetChatMenuButtonParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetChatMenuButton<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: SetChatMenuButtonParams {
                chat_id: None,
                menu_button: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier for the target private chat. If not specified, the bot's default menu button will
    /// be changed.
    pub fn chat_id(mut self, chat_id: i64) -> Self {
        self.params.chat_id = Some(chat_id);
        self
    }

    /// A JSON-serialized object for the bot's new menu button. Defaults to MenuButtonDefault.
    pub fn menu_button(mut self, menu_button: MenuButton) -> Self {
        self.params.menu_button = Some(menu_button);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setChatMenuButton",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetChatPermissionsParams {
    chat_id: ChatId,
    permissions: ChatPermissions,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    use_independent_chat_permissions: Option<bool>,
}

/// Use this method to set default chat permissions for all members. The bot must be an administrator in
/// the group or a supergroup for this to work and must have the can_restrict_members administrator
/// rights. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetChatPermissions<'a> {
    bot: &'a Bot,
    params: SetChatPermissionsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetChatPermissions<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        permissions: ChatPermissions,
    ) -> Self {
        Self {
            bot,
            params: SetChatPermissionsParams {
                chat_id: chat_id.into(),
                permissions: permissions,
                use_independent_chat_permissions: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True if chat permissions are set independently. Otherwise, the can_send_other_messages and
    /// can_add_web_page_previews permissions will imply the can_send_messages, can_send_audios,
    /// can_send_documents, can_send_photos, can_send_videos, can_send_video_notes, and can_send_voice_notes
    /// permissions; the can_send_polls permission will imply the can_send_messages permission.
    pub fn use_independent_chat_permissions(
        mut self,
        use_independent_chat_permissions: bool,
    ) -> Self {
        self.params.use_independent_chat_permissions = Some(use_independent_chat_permissions);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setChatPermissions",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetChatPhotoParams {
    chat_id: ChatId,
    photo: InputFile,
}

/// Use this method to set a new profile photo for the chat. Photos can't be changed for private chats.
/// The bot must be an administrator in the chat for this to work and must have the appropriate
/// administrator rights. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetChatPhoto<'a> {
    bot: &'a Bot,
    params: SetChatPhotoParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetChatPhoto<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, photo: InputFile) -> Self {
        Self {
            bot,
            params: SetChatPhotoParams {
                chat_id: chat_id.into(),
                photo: photo,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        let files: Vec<(String, InputFile)> =
            [Some(("photo".to_owned(), self.params.photo.clone()))]
                .into_iter()
                .flatten()
                .collect();
        send_params(
            self.bot,
            "setChatPhoto",
            &self.params,
            files,
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetChatStickerSetParams {
    chat_id: ChatId,
    sticker_set_name: String,
}

/// Use this method to set a new group sticker set for a supergroup. The bot must be an administrator in
/// the chat for this to work and must have the appropriate administrator rights. Use the field
/// can_set_sticker_set optionally returned in getChat requests to check if the bot can use this method.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetChatStickerSet<'a> {
    bot: &'a Bot,
    params: SetChatStickerSetParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetChatStickerSet<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        chat_id: impl Into<ChatId>,
        sticker_set_name: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: SetChatStickerSetParams {
                chat_id: chat_id.into(),
                sticker_set_name: sticker_set_name.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setChatStickerSet",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetChatTitleParams {
    chat_id: ChatId,
    title: String,
}

/// Use this method to change the title of a chat. Titles can't be changed for private chats. The bot
/// must be an administrator in the chat for this to work and must have the appropriate administrator
/// rights. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetChatTitle<'a> {
    bot: &'a Bot,
    params: SetChatTitleParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetChatTitle<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, title: impl Into<String>) -> Self {
        Self {
            bot,
            params: SetChatTitleParams {
                chat_id: chat_id.into(),
                title: title.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setChatTitle",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetCustomEmojiStickerSetThumbnailParams {
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    custom_emoji_id: Option<String>,
}

/// Use this method to set the thumbnail of a custom emoji sticker set. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetCustomEmojiStickerSetThumbnail<'a> {
    bot: &'a Bot,
    params: SetCustomEmojiStickerSetThumbnailParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetCustomEmojiStickerSetThumbnail<'a> {
    pub(crate) fn new(bot: &'a Bot, name: impl Into<String>) -> Self {
        Self {
            bot,
            params: SetCustomEmojiStickerSetThumbnailParams {
                name: name.into(),
                custom_emoji_id: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Custom emoji identifier of a sticker from the sticker set; pass an empty string to drop the
    /// thumbnail and use the first sticker as the thumbnail
    pub fn custom_emoji_id(mut self, custom_emoji_id: impl Into<String>) -> Self {
        self.params.custom_emoji_id = Some(custom_emoji_id.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setCustomEmojiStickerSetThumbnail",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetGameScoreParams {
    user_id: i64,
    score: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    force: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disable_edit_message: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inline_message_id: Option<String>,
}

/// Use this method to set the score of the specified user in a game message. On success, if the message
/// is not an inline message, the Message is returned, otherwise True is returned. Returns an error, if
/// the new score is not greater than the user's current score in the chat and force is False.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetGameScore<'a> {
    bot: &'a Bot,
    params: SetGameScoreParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetGameScore<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64, score: i64) -> Self {
        Self {
            bot,
            params: SetGameScoreParams {
                user_id: user_id,
                score: score,
                force: None,
                disable_edit_message: None,
                chat_id: None,
                message_id: None,
                inline_message_id: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True if the high score is allowed to decrease. This can be useful when fixing mistakes or
    /// banning cheaters.
    pub fn force(mut self, force: bool) -> Self {
        self.params.force = Some(force);
        self
    }

    /// Pass True if the game message should not be automatically edited to include the current scoreboard
    pub fn disable_edit_message(mut self, disable_edit_message: bool) -> Self {
        self.params.disable_edit_message = Some(disable_edit_message);
        self
    }

    /// Required if inline_message_id is not specified. Unique identifier for the target chat.
    pub fn chat_id(mut self, chat_id: i64) -> Self {
        self.params.chat_id = Some(chat_id);
        self
    }

    /// Required if inline_message_id is not specified. Identifier of the sent message.
    pub fn message_id(mut self, message_id: i64) -> Self {
        self.params.message_id = Some(message_id);
        self
    }

    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    pub fn inline_message_id(mut self, inline_message_id: impl Into<String>) -> Self {
        self.params.inline_message_id = Some(inline_message_id.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<MessageOrBool> {
        send_params(
            self.bot,
            "setGameScore",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetManagedBotAccessSettingsParams {
    user_id: i64,
    is_access_restricted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    added_user_ids: Option<Vec<i64>>,
}

/// Use this method to change the access settings of a managed bot. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetManagedBotAccessSettings<'a> {
    bot: &'a Bot,
    params: SetManagedBotAccessSettingsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetManagedBotAccessSettings<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64, is_access_restricted: bool) -> Self {
        Self {
            bot,
            params: SetManagedBotAccessSettingsParams {
                user_id: user_id,
                is_access_restricted: is_access_restricted,
                added_user_ids: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A JSON-serialized list of up to 10 identifiers of users who will have access to the bot in addition
    /// to its owner. Ignored if is_access_restricted is False.
    pub fn added_user_ids(mut self, added_user_ids: Vec<i64>) -> Self {
        self.params.added_user_ids = Some(added_user_ids);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setManagedBotAccessSettings",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetMessageReactionParams {
    chat_id: ChatId,
    message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reaction: Option<Vec<ReactionType>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_big: Option<bool>,
}

/// Use this method to change the chosen reactions on a message. Service messages of some types can't be
/// reacted to. Automatically forwarded messages from a channel to its discussion group have the same
/// available reactions as messages in the channel. Bots can't use paid reactions. Returns True on
/// success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetMessageReaction<'a> {
    bot: &'a Bot,
    params: SetMessageReactionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetMessageReaction<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self {
            bot,
            params: SetMessageReactionParams {
                chat_id: chat_id.into(),
                message_id: message_id,
                reaction: None,
                is_big: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A JSON-serialized list of reaction types to set on the message. Currently, as non-premium users,
    /// bots can set up to one reaction per message. A custom emoji reaction can be used if it is either
    /// already present on the message or explicitly allowed by chat administrators. Paid reactions can't be
    /// used by bots.
    pub fn reaction(mut self, reaction: Vec<ReactionType>) -> Self {
        self.params.reaction = Some(reaction);
        self
    }

    /// Pass True to set the reaction with a big animation
    pub fn is_big(mut self, is_big: bool) -> Self {
        self.params.is_big = Some(is_big);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setMessageReaction",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetMyCommandsParams {
    commands: Vec<BotCommand>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scope: Option<BotCommandScope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Use this method to change the list of the bot's commands. See this manual for more details about bot
/// commands. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetMyCommands<'a> {
    bot: &'a Bot,
    params: SetMyCommandsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetMyCommands<'a> {
    pub(crate) fn new(bot: &'a Bot, commands: Vec<BotCommand>) -> Self {
        Self {
            bot,
            params: SetMyCommandsParams {
                commands: commands,
                scope: None,
                language_code: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A JSON-serialized object, describing scope of users for which the commands are relevant. Defaults to
    /// BotCommandScopeDefault.
    pub fn scope(mut self, scope: BotCommandScope) -> Self {
        self.params.scope = Some(scope);
        self
    }

    /// A two-letter ISO 639-1 language code. If empty, commands will be applied to all users from the given
    /// scope, for whose language there are no dedicated commands.
    pub fn language_code(mut self, language_code: impl Into<String>) -> Self {
        self.params.language_code = Some(language_code.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setMyCommands",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetMyDefaultAdministratorRightsParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rights: Option<ChatAdministratorRights>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    for_channels: Option<bool>,
}

/// Use this method to change the default administrator rights requested by the bot when it's added as
/// an administrator to groups or channels. These rights will be suggested to users, but they are free
/// to modify the list before adding the bot. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetMyDefaultAdministratorRights<'a> {
    bot: &'a Bot,
    params: SetMyDefaultAdministratorRightsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetMyDefaultAdministratorRights<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: SetMyDefaultAdministratorRightsParams {
                rights: None,
                for_channels: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A JSON-serialized object describing new default administrator rights. If not specified, the default
    /// administrator rights will be cleared.
    pub fn rights(mut self, rights: ChatAdministratorRights) -> Self {
        self.params.rights = Some(rights);
        self
    }

    /// Pass True to change the default administrator rights of the bot in channels. Otherwise, the default
    /// administrator rights of the bot for groups and supergroups will be changed.
    pub fn for_channels(mut self, for_channels: bool) -> Self {
        self.params.for_channels = Some(for_channels);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setMyDefaultAdministratorRights",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetMyDescriptionParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Use this method to change the bot's description, which is shown in the chat with the bot if the chat
/// is empty. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetMyDescription<'a> {
    bot: &'a Bot,
    params: SetMyDescriptionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetMyDescription<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: SetMyDescriptionParams {
                description: None,
                language_code: None,
            },
            attachments: Vec::new(),
        }
    }

    /// New bot description; 0-512 characters. Pass an empty string to remove the dedicated description for
    /// the given language.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.params.description = Some(description.into());
        self
    }

    /// A two-letter ISO 639-1 language code. If empty, the description will be applied to all users for
    /// whose language there is no dedicated description.
    pub fn language_code(mut self, language_code: impl Into<String>) -> Self {
        self.params.language_code = Some(language_code.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setMyDescription",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetMyNameParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Use this method to change the bot's name. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetMyName<'a> {
    bot: &'a Bot,
    params: SetMyNameParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetMyName<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: SetMyNameParams {
                name: None,
                language_code: None,
            },
            attachments: Vec::new(),
        }
    }

    /// New bot name; 0-64 characters. Pass an empty string to remove the dedicated name for the given
    /// language.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.params.name = Some(name.into());
        self
    }

    /// A two-letter ISO 639-1 language code. If empty, the name will be shown to all users for whose
    /// language there is no dedicated name.
    pub fn language_code(mut self, language_code: impl Into<String>) -> Self {
        self.params.language_code = Some(language_code.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setMyName",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetMyProfilePhotoParams {
    photo: InputProfilePhoto,
}

/// Changes the profile photo of the bot. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetMyProfilePhoto<'a> {
    bot: &'a Bot,
    params: SetMyProfilePhotoParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetMyProfilePhoto<'a> {
    pub(crate) fn new(bot: &'a Bot, photo: InputProfilePhoto) -> Self {
        Self {
            bot,
            params: SetMyProfilePhotoParams { photo: photo },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setMyProfilePhoto",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetMySettingsParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    supports_inline_queries: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inline_query_placeholder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    needs_inline_query_location: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inline_feedback_share_denominator: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_join_groups: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_read_all_group_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_connect_to_business: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_manage_bots: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    supports_guest_queries: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    supports_join_request_queries: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    has_topics_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allows_users_to_create_topics: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    has_topic_sidebar: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    can_communicate_with_bots: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    callback_query_mode: Option<String>,
}

/// Use this method to change settings of the bot. Settings that aren't specified remain unchanged.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetMySettings<'a> {
    bot: &'a Bot,
    params: SetMySettingsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetMySettings<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: SetMySettingsParams {
                supports_inline_queries: None,
                inline_query_placeholder: None,
                needs_inline_query_location: None,
                inline_feedback_share_denominator: None,
                can_join_groups: None,
                can_read_all_group_messages: None,
                can_connect_to_business: None,
                can_manage_bots: None,
                supports_guest_queries: None,
                supports_join_request_queries: None,
                has_topics_enabled: None,
                allows_users_to_create_topics: None,
                has_topic_sidebar: None,
                can_communicate_with_bots: None,
                callback_query_mode: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True to enable inline mode for the bot or False to disable it
    pub fn supports_inline_queries(mut self, supports_inline_queries: bool) -> Self {
        self.params.supports_inline_queries = Some(supports_inline_queries);
        self
    }

    /// New placeholder for inline queries, which is shown in the input field after the bot's username. Pass
    /// an empty string to use the default placeholder.
    pub fn inline_query_placeholder(mut self, inline_query_placeholder: impl Into<String>) -> Self {
        self.params.inline_query_placeholder = Some(inline_query_placeholder.into());
        self
    }

    /// Pass True to request the location of the user with every inline query to the bot or False to stop
    /// requesting it
    pub fn needs_inline_query_location(mut self, needs_inline_query_location: bool) -> Self {
        self.params.needs_inline_query_location = Some(needs_inline_query_location);
        self
    }

    /// Denominator of the share of chosen inline results received by the bot; the bot receives 1 out of
    /// inline_feedback_share_denominator chosen results. Must be one of 1, 10, 100, or 1000. Pass 0 to stop
    /// receiving chosen inline results.
    pub fn inline_feedback_share_denominator(
        mut self,
        inline_feedback_share_denominator: i64,
    ) -> Self {
        self.params.inline_feedback_share_denominator = Some(inline_feedback_share_denominator);
        self
    }

    /// Pass True to allow adding the bot to groups or False to disallow it
    pub fn can_join_groups(mut self, can_join_groups: bool) -> Self {
        self.params.can_join_groups = Some(can_join_groups);
        self
    }

    /// Pass True to disable privacy mode for the bot or False to enable it
    pub fn can_read_all_group_messages(mut self, can_read_all_group_messages: bool) -> Self {
        self.params.can_read_all_group_messages = Some(can_read_all_group_messages);
        self
    }

    /// Pass True to allow connecting the bot to user accounts to manage them or False to disallow it
    pub fn can_connect_to_business(mut self, can_connect_to_business: bool) -> Self {
        self.params.can_connect_to_business = Some(can_connect_to_business);
        self
    }

    /// Pass True to allow creating other bots that will be controlled by the bot or False to disallow it
    pub fn can_manage_bots(mut self, can_manage_bots: bool) -> Self {
        self.params.can_manage_bots = Some(can_manage_bots);
        self
    }

    /// Pass True to allow guest queries to the bot from chats it isn't a member of or False to disallow
    /// them
    pub fn supports_guest_queries(mut self, supports_guest_queries: bool) -> Self {
        self.params.supports_guest_queries = Some(supports_guest_queries);
        self
    }

    /// Pass True to allow assigning the bot to process join request queries or False to disallow it
    pub fn supports_join_request_queries(mut self, supports_join_request_queries: bool) -> Self {
        self.params.supports_join_request_queries = Some(supports_join_request_queries);
        self
    }

    /// Pass True to enable forum topic mode in private chats with the bot or False to disable it
    pub fn has_topics_enabled(mut self, has_topics_enabled: bool) -> Self {
        self.params.has_topics_enabled = Some(has_topics_enabled);
        self
    }

    /// Pass True to allow users to create and delete topics in private chats with the bot or False to
    /// disallow it
    pub fn allows_users_to_create_topics(mut self, allows_users_to_create_topics: bool) -> Self {
        self.params.allows_users_to_create_topics = Some(allows_users_to_create_topics);
        self
    }

    /// Pass True to show topics in private chats with the bot in a sidebar or False to stop showing them in
    /// a sidebar
    pub fn has_topic_sidebar(mut self, has_topic_sidebar: bool) -> Self {
        self.params.has_topic_sidebar = Some(has_topic_sidebar);
        self
    }

    /// Pass True to allow the bot to communicate with other bots in groups, private chats, and through
    /// business accounts or False to disallow it
    pub fn can_communicate_with_bots(mut self, can_communicate_with_bots: bool) -> Self {
        self.params.can_communicate_with_bots = Some(can_communicate_with_bots);
        self
    }

    /// Mode in which the bot receives callback queries from buttons in messages sent by the bot. Must be
    /// one of "default" (the field message is always used and contains an InaccessibleMessage if the
    /// message is inaccessible to the bot), "auto" (the field inline_message_id is used instead of the
    /// field message if the message is inaccessible to the bot; the field message can still contain an
    /// inaccessible message if the message has just been deleted), or "inline" (the field inline_message_id
    /// is always used instead of the field message).
    pub fn callback_query_mode(mut self, callback_query_mode: impl Into<String>) -> Self {
        self.params.callback_query_mode = Some(callback_query_mode.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setMySettings",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetMyShortDescriptionParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    short_description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Use this method to change the bot's short description, which is shown on the bot's profile page and
/// is sent together with the link when users share the bot. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetMyShortDescription<'a> {
    bot: &'a Bot,
    params: SetMyShortDescriptionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetMyShortDescription<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: SetMyShortDescriptionParams {
                short_description: None,
                language_code: None,
            },
            attachments: Vec::new(),
        }
    }

    /// New short description for the bot; 0-120 characters. Pass an empty string to remove the dedicated
    /// short description for the given language.
    pub fn short_description(mut self, short_description: impl Into<String>) -> Self {
        self.params.short_description = Some(short_description.into());
        self
    }

    /// A two-letter ISO 639-1 language code. If empty, the short description will be applied to all users
    /// for whose language there is no dedicated short description.
    pub fn language_code(mut self, language_code: impl Into<String>) -> Self {
        self.params.language_code = Some(language_code.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setMyShortDescription",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetPassportDataErrorsParams {
    user_id: i64,
    errors: Vec<PassportElementError>,
}

/// Informs a user that some of the Telegram Passport elements they provided contains errors. The user
/// will not be able to re-submit their Passport to you until the errors are fixed (the contents of the
/// field for which you returned the error must change). Returns True on success. Use this if the data
/// submitted by the user doesn't satisfy the standards your service requires for any reason. For
/// example, if a birthday date seems invalid, a submitted document is blurry, a scan shows evidence of
/// tampering, etc. Supply some details in the error message to make sure the user knows how to correct
/// the issues.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetPassportDataErrors<'a> {
    bot: &'a Bot,
    params: SetPassportDataErrorsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetPassportDataErrors<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64, errors: Vec<PassportElementError>) -> Self {
        Self {
            bot,
            params: SetPassportDataErrorsParams {
                user_id: user_id,
                errors: errors,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setPassportDataErrors",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetStickerEmojiListParams {
    sticker: String,
    emoji_list: Vec<String>,
}

/// Use this method to change the list of emoji assigned to a regular or custom emoji sticker. The
/// sticker must belong to a sticker set created by the bot. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetStickerEmojiList<'a> {
    bot: &'a Bot,
    params: SetStickerEmojiListParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetStickerEmojiList<'a> {
    pub(crate) fn new(bot: &'a Bot, sticker: impl Into<String>, emoji_list: Vec<String>) -> Self {
        Self {
            bot,
            params: SetStickerEmojiListParams {
                sticker: sticker.into(),
                emoji_list: emoji_list,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setStickerEmojiList",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetStickerKeywordsParams {
    sticker: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    keywords: Option<Vec<String>>,
}

/// Use this method to change search keywords assigned to a regular or custom emoji sticker. The sticker
/// must belong to a sticker set created by the bot. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetStickerKeywords<'a> {
    bot: &'a Bot,
    params: SetStickerKeywordsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetStickerKeywords<'a> {
    pub(crate) fn new(bot: &'a Bot, sticker: impl Into<String>) -> Self {
        Self {
            bot,
            params: SetStickerKeywordsParams {
                sticker: sticker.into(),
                keywords: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A JSON-serialized list of 0-20 search keywords for the sticker with total length of up to 64
    /// characters
    pub fn keywords(mut self, keywords: Vec<String>) -> Self {
        self.params.keywords = Some(keywords);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setStickerKeywords",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetStickerMaskPositionParams {
    sticker: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mask_position: Option<MaskPosition>,
}

/// Use this method to change the mask position of a mask sticker. The sticker must belong to a sticker
/// set that was created by the bot. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetStickerMaskPosition<'a> {
    bot: &'a Bot,
    params: SetStickerMaskPositionParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetStickerMaskPosition<'a> {
    pub(crate) fn new(bot: &'a Bot, sticker: impl Into<String>) -> Self {
        Self {
            bot,
            params: SetStickerMaskPositionParams {
                sticker: sticker.into(),
                mask_position: None,
            },
            attachments: Vec::new(),
        }
    }

    /// A JSON-serialized object with the position where the mask should be placed on faces. Omit the
    /// parameter to remove the mask position.
    pub fn mask_position(mut self, mask_position: MaskPosition) -> Self {
        self.params.mask_position = Some(mask_position);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setStickerMaskPosition",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetStickerPositionInSetParams {
    sticker: String,
    position: i64,
}

/// Use this method to move a sticker in a set created by the bot to a specific position. Returns True
/// on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetStickerPositionInSet<'a> {
    bot: &'a Bot,
    params: SetStickerPositionInSetParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetStickerPositionInSet<'a> {
    pub(crate) fn new(bot: &'a Bot, sticker: impl Into<String>, position: i64) -> Self {
        Self {
            bot,
            params: SetStickerPositionInSetParams {
                sticker: sticker.into(),
                position: position,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setStickerPositionInSet",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetStickerSetThumbnailParams {
    name: String,
    user_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    thumbnail: Option<InputFile>,
    format: String,
}

/// Use this method to set the thumbnail of a regular or mask sticker set. The format of the thumbnail
/// file must match the format of the stickers in the set. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetStickerSetThumbnail<'a> {
    bot: &'a Bot,
    params: SetStickerSetThumbnailParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetStickerSetThumbnail<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        name: impl Into<String>,
        user_id: i64,
        format: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: SetStickerSetThumbnailParams {
                name: name.into(),
                user_id: user_id,
                thumbnail: None,
                format: format.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// A .WEBP or .PNG image with the thumbnail, must be up to 128 kilobytes in size and have a width and
    /// height of exactly 100px, or a .TGS animation with a thumbnail up to 32 kilobytes in size (see
    /// https://core.telegram.org/stickers#animation-requirements for animated sticker technical
    /// requirements), or a .WEBM video with the thumbnail up to 32 kilobytes in size; see
    /// https://core.telegram.org/stickers#video-requirements for video sticker technical requirements. Pass
    /// a file_id as a String to send a file that already exists on the Telegram servers, pass an HTTP URL
    /// as a String for Telegram to get a file from the Internet, or upload a new one using
    /// multipart/form-data. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files. Animated and video sticker set thumbnails can't be
    /// uploaded via HTTP URL. If omitted, then the thumbnail is dropped and the first sticker is used as
    /// the thumbnail.
    pub fn thumbnail(mut self, thumbnail: InputFile) -> Self {
        self.params.thumbnail = Some(thumbnail);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        let files: Vec<(String, InputFile)> = [self
            .params
            .thumbnail
            .clone()
            .map(|file| ("thumbnail".to_owned(), file))]
        .into_iter()
        .flatten()
        .collect();
        send_params(
            self.bot,
            "setStickerSetThumbnail",
            &self.params,
            files,
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetStickerSetTitleParams {
    name: String,
    title: String,
}

/// Use this method to set the title of a created sticker set. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetStickerSetTitle<'a> {
    bot: &'a Bot,
    params: SetStickerSetTitleParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetStickerSetTitle<'a> {
    pub(crate) fn new(bot: &'a Bot, name: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            bot,
            params: SetStickerSetTitleParams {
                name: name.into(),
                title: title.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setStickerSetTitle",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetUserEmojiStatusParams {
    user_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    emoji_status_custom_emoji_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    emoji_status_expiration_date: Option<i64>,
}

/// Changes the emoji status for a given user that previously allowed the bot to manage their emoji
/// status via the Mini App method requestEmojiStatusAccess. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetUserEmojiStatus<'a> {
    bot: &'a Bot,
    params: SetUserEmojiStatusParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetUserEmojiStatus<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64) -> Self {
        Self {
            bot,
            params: SetUserEmojiStatusParams {
                user_id: user_id,
                emoji_status_custom_emoji_id: None,
                emoji_status_expiration_date: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Custom emoji identifier of the emoji status to set. Pass an empty string to remove the status.
    pub fn emoji_status_custom_emoji_id(
        mut self,
        emoji_status_custom_emoji_id: impl Into<String>,
    ) -> Self {
        self.params.emoji_status_custom_emoji_id = Some(emoji_status_custom_emoji_id.into());
        self
    }

    /// Expiration date of the emoji status, if any
    pub fn emoji_status_expiration_date(mut self, emoji_status_expiration_date: i64) -> Self {
        self.params.emoji_status_expiration_date = Some(emoji_status_expiration_date);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "setUserEmojiStatus",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct SetWebhookParams {
    url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    certificate: Option<InputFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ip_address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max_connections: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allowed_updates: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    drop_pending_updates: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    secret_token: Option<String>,
}

/// Use this method to specify a URL and receive incoming updates via an outgoing webhook. Whenever
/// there is an update for the bot, we will send an HTTPS POST request to the specified URL, containing
/// a JSON-serialized Update. In case of an unsuccessful request (a request with response HTTP status
/// code different from 2XY), we will repeat the request and give up after a reasonable amount of
/// attempts. Returns True on success. If you'd like to make sure that the webhook was set by you, you
/// can specify secret data in the parameter secret_token. If specified, the request will contain a
/// header "X-Telegram-Bot-Api-Secret-Token" with the secret token as content.
#[must_use = "builders do nothing until .send().await is called"]
pub struct SetWebhook<'a> {
    bot: &'a Bot,
    params: SetWebhookParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> SetWebhook<'a> {
    pub(crate) fn new(bot: &'a Bot, url: impl Into<String>) -> Self {
        Self {
            bot,
            params: SetWebhookParams {
                url: url.into(),
                certificate: None,
                ip_address: None,
                max_connections: None,
                allowed_updates: None,
                drop_pending_updates: None,
                secret_token: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Upload your public key certificate so that the root certificate in use can be checked. See our
    /// self-signed guide for details.
    pub fn certificate(mut self, certificate: InputFile) -> Self {
        self.params.certificate = Some(certificate);
        self
    }

    /// The fixed IP address which will be used to send webhook requests instead of the IP address resolved
    /// through DNS
    pub fn ip_address(mut self, ip_address: impl Into<String>) -> Self {
        self.params.ip_address = Some(ip_address.into());
        self
    }

    /// The maximum allowed number of simultaneous HTTPS connections to the webhook for update delivery,
    /// 1-100. Defaults to 40. Use lower values to limit the load on your bot's server, and higher values to
    /// increase your bot's throughput.
    pub fn max_connections(mut self, max_connections: i64) -> Self {
        self.params.max_connections = Some(max_connections);
        self
    }

    /// A JSON-serialized list of the update types you want your bot to receive. For example, specify
    /// ("message", "edited_channel_post", "callback_query") to only receive updates of these types. See
    /// Update for a complete list of available update types. Specify an empty list to receive all update
    /// types except chat_member, message_reaction, and message_reaction_count (default). If not specified,
    /// the previous setting will be used. Please note that this parameter doesn't affect updates created
    /// before the call to the setWebhook, so unwanted updates may be received for a short period of time.
    pub fn allowed_updates(mut self, allowed_updates: Vec<String>) -> Self {
        self.params.allowed_updates = Some(allowed_updates);
        self
    }

    /// Pass True to drop all pending updates
    pub fn drop_pending_updates(mut self, drop_pending_updates: bool) -> Self {
        self.params.drop_pending_updates = Some(drop_pending_updates);
        self
    }

    /// A secret token to be sent in a header "X-Telegram-Bot-Api-Secret-Token" in every webhook request,
    /// 1-256 characters. Only characters A-Z, a-z, 0-9, _ and - are allowed. The header is useful to ensure
    /// that the request comes from a webhook set by you.
    pub fn secret_token(mut self, secret_token: impl Into<String>) -> Self {
        self.params.secret_token = Some(secret_token.into());
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        let files: Vec<(String, InputFile)> = [self
            .params
            .certificate
            .clone()
            .map(|file| ("certificate".to_owned(), file))]
        .into_iter()
        .flatten()
        .collect();
        send_params(
            self.bot,
            "setWebhook",
            &self.params,
            files,
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct StopMessageLiveLocationParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inline_message_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to stop updating a live location message before live_period expires. On success, if
/// the message is not an inline message, the edited Message is returned, otherwise True is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct StopMessageLiveLocation<'a> {
    bot: &'a Bot,
    params: StopMessageLiveLocationParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> StopMessageLiveLocation<'a> {
    pub(crate) fn new(bot: &'a Bot) -> Self {
        Self {
            bot,
            params: StopMessageLiveLocationParams {
                business_connection_id: None,
                chat_id: None,
                message_id: None,
                inline_message_id: None,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Unique identifier for the target chat or username of
    /// the target bot, supergroup, or channel in the format @username.
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(chat_id.into());
        self
    }

    /// Required if inline_message_id is not specified. Identifier of the message with live location to
    /// stop.
    pub fn message_id(mut self, message_id: i64) -> Self {
        self.params.message_id = Some(message_id);
        self
    }

    /// Required if chat_id and message_id are not specified. Identifier of the inline message.
    pub fn inline_message_id(mut self, inline_message_id: impl Into<String>) -> Self {
        self.params.inline_message_id = Some(inline_message_id.into());
        self
    }

    /// A JSON-serialized object for a new inline keyboard
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<MessageOrBool> {
        send_params(
            self.bot,
            "stopMessageLiveLocation",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct StopPollParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    chat_id: ChatId,
    message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Use this method to stop a poll which was sent by the bot. On success, the stopped Poll is returned.
#[must_use = "builders do nothing until .send().await is called"]
pub struct StopPoll<'a> {
    bot: &'a Bot,
    params: StopPollParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> StopPoll<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self {
            bot,
            params: StopPollParams {
                business_connection_id: None,
                chat_id: chat_id.into(),
                message_id: message_id,
                reply_markup: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// A JSON-serialized object for a new message inline keyboard
    pub fn reply_markup(mut self, reply_markup: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(reply_markup);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<Poll> {
        send_params(
            self.bot,
            "stopPoll",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct TransferBusinessAccountStarsParams {
    business_connection_id: String,
    star_count: i64,
}

/// Transfers Telegram Stars from the business account balance to the bot's balance. Requires the
/// can_transfer_stars business bot right. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct TransferBusinessAccountStars<'a> {
    bot: &'a Bot,
    params: TransferBusinessAccountStarsParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> TransferBusinessAccountStars<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        star_count: i64,
    ) -> Self {
        Self {
            bot,
            params: TransferBusinessAccountStarsParams {
                business_connection_id: business_connection_id.into(),
                star_count: star_count,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "transferBusinessAccountStars",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct TransferGiftParams {
    business_connection_id: String,
    owned_gift_id: String,
    new_owner_chat_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    star_count: Option<i64>,
}

/// Transfers an owned unique gift to another user. Requires the can_transfer_and_upgrade_gifts business
/// bot right. Requires can_transfer_stars business bot right if the transfer is paid. Returns True on
/// success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct TransferGift<'a> {
    bot: &'a Bot,
    params: TransferGiftParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> TransferGift<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
        new_owner_chat_id: i64,
    ) -> Self {
        Self {
            bot,
            params: TransferGiftParams {
                business_connection_id: business_connection_id.into(),
                owned_gift_id: owned_gift_id.into(),
                new_owner_chat_id: new_owner_chat_id,
                star_count: None,
            },
            attachments: Vec::new(),
        }
    }

    /// The amount of Telegram Stars that will be paid for the transfer from the business account balance.
    /// If positive, then the can_transfer_stars business bot right is required.
    pub fn star_count(mut self, star_count: i64) -> Self {
        self.params.star_count = Some(star_count);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "transferGift",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct UnbanChatMemberParams {
    chat_id: ChatId,
    user_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    only_if_banned: Option<bool>,
}

/// Use this method to unban a previously banned user in a supergroup or channel. The user will not
/// return to the group or channel automatically, but will be able to join via link, etc. The bot must
/// be an administrator for this to work. By default, this method guarantees that after the call the
/// user is not a member of the chat, but will be able to join it. So if the user is a member of the
/// chat they will also be removed from the chat. If you don't want this, use the parameter
/// only_if_banned. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct UnbanChatMember<'a> {
    bot: &'a Bot,
    params: UnbanChatMemberParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> UnbanChatMember<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            bot,
            params: UnbanChatMemberParams {
                chat_id: chat_id.into(),
                user_id: user_id,
                only_if_banned: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Do nothing if the user is not banned
    pub fn only_if_banned(mut self, only_if_banned: bool) -> Self {
        self.params.only_if_banned = Some(only_if_banned);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "unbanChatMember",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct UnbanChatSenderChatParams {
    chat_id: ChatId,
    sender_chat_id: i64,
}

/// Use this method to unban a previously banned channel chat in a supergroup or channel. The bot must
/// be an administrator for this to work and must have the appropriate administrator rights. Returns
/// True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct UnbanChatSenderChat<'a> {
    bot: &'a Bot,
    params: UnbanChatSenderChatParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> UnbanChatSenderChat<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, sender_chat_id: i64) -> Self {
        Self {
            bot,
            params: UnbanChatSenderChatParams {
                chat_id: chat_id.into(),
                sender_chat_id: sender_chat_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "unbanChatSenderChat",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct UnhideGeneralForumTopicParams {
    chat_id: ChatId,
}

/// Use this method to unhide the 'General' topic in a forum supergroup chat. The bot must be an
/// administrator in the chat for this to work and must have the can_manage_topics administrator rights.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct UnhideGeneralForumTopic<'a> {
    bot: &'a Bot,
    params: UnhideGeneralForumTopicParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> UnhideGeneralForumTopic<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: UnhideGeneralForumTopicParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "unhideGeneralForumTopic",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct UnpinAllChatMessagesParams {
    chat_id: ChatId,
}

/// Use this method to clear the list of pinned messages in a chat. In private chats and channel direct
/// messages chats, no additional rights are required to unpin all pinned messages. Conversely, the bot
/// must be an administrator with the 'can_pin_messages' right or the 'can_edit_messages' right to unpin
/// all pinned messages in groups and channels respectively. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct UnpinAllChatMessages<'a> {
    bot: &'a Bot,
    params: UnpinAllChatMessagesParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> UnpinAllChatMessages<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: UnpinAllChatMessagesParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "unpinAllChatMessages",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct UnpinAllForumTopicMessagesParams {
    chat_id: ChatId,
    message_thread_id: i64,
}

/// Use this method to clear the list of pinned messages in a forum topic in a forum supergroup chat or
/// a private chat with a user. In the case of a supergroup chat the bot must be an administrator in the
/// chat for this to work and must have the can_pin_messages administrator right in the supergroup.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct UnpinAllForumTopicMessages<'a> {
    bot: &'a Bot,
    params: UnpinAllForumTopicMessagesParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> UnpinAllForumTopicMessages<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>, message_thread_id: i64) -> Self {
        Self {
            bot,
            params: UnpinAllForumTopicMessagesParams {
                chat_id: chat_id.into(),
                message_thread_id: message_thread_id,
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "unpinAllForumTopicMessages",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct UnpinAllGeneralForumTopicMessagesParams {
    chat_id: ChatId,
}

/// Use this method to clear the list of pinned messages in a General forum topic. The bot must be an
/// administrator in the chat for this to work and must have the can_pin_messages administrator right in
/// the supergroup. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct UnpinAllGeneralForumTopicMessages<'a> {
    bot: &'a Bot,
    params: UnpinAllGeneralForumTopicMessagesParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> UnpinAllGeneralForumTopicMessages<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: UnpinAllGeneralForumTopicMessagesParams {
                chat_id: chat_id.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "unpinAllGeneralForumTopicMessages",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct UnpinChatMessageParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
}

/// Use this method to remove a message from the list of pinned messages in a chat. In private chats and
/// channel direct messages chats, all messages can be unpinned. Conversely, the bot must be an
/// administrator with the 'can_pin_messages' right or the 'can_edit_messages' right to unpin messages
/// in groups and channels respectively. Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct UnpinChatMessage<'a> {
    bot: &'a Bot,
    params: UnpinChatMessageParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> UnpinChatMessage<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: UnpinChatMessageParams {
                business_connection_id: None,
                chat_id: chat_id.into(),
                message_id: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Unique identifier of the business connection on behalf of which the message will be unpinned
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(business_connection_id.into());
        self
    }

    /// Identifier of the message to unpin. Required if business_connection_id is specified. If not
    /// specified, the most recent pinned message (by sending date) will be unpinned.
    pub fn message_id(mut self, message_id: i64) -> Self {
        self.params.message_id = Some(message_id);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "unpinChatMessage",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct UpgradeGiftParams {
    business_connection_id: String,
    owned_gift_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    keep_original_details: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    star_count: Option<i64>,
}

/// Upgrades a given regular gift to a unique gift. Requires the can_transfer_and_upgrade_gifts business
/// bot right. Additionally requires the can_transfer_stars business bot right if the upgrade is paid.
/// Returns True on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct UpgradeGift<'a> {
    bot: &'a Bot,
    params: UpgradeGiftParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> UpgradeGift<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: UpgradeGiftParams {
                business_connection_id: business_connection_id.into(),
                owned_gift_id: owned_gift_id.into(),
                keep_original_details: None,
                star_count: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Pass True to keep the original gift text, sender and receiver in the upgraded gift
    pub fn keep_original_details(mut self, keep_original_details: bool) -> Self {
        self.params.keep_original_details = Some(keep_original_details);
        self
    }

    /// The amount of Telegram Stars that will be paid for the upgrade from the business account balance. If
    /// gift.prepaid_upgrade_star_count > 0, then pass 0, otherwise, the can_transfer_stars business bot
    /// right is required and gift.upgrade_star_count must be passed.
    pub fn star_count(mut self, star_count: i64) -> Self {
        self.params.star_count = Some(star_count);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "upgradeGift",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct UploadStickerFileParams {
    user_id: i64,
    sticker: InputFile,
    sticker_format: String,
}

/// Use this method to upload a file with a sticker for later use in the createNewStickerSet,
/// addStickerToSet, or replaceStickerInSet methods (the file can be used multiple times). Returns the
/// uploaded File on success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct UploadStickerFile<'a> {
    bot: &'a Bot,
    params: UploadStickerFileParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> UploadStickerFile<'a> {
    pub(crate) fn new(
        bot: &'a Bot,
        user_id: i64,
        sticker: InputFile,
        sticker_format: impl Into<String>,
    ) -> Self {
        Self {
            bot,
            params: UploadStickerFileParams {
                user_id: user_id,
                sticker: sticker,
                sticker_format: sticker_format.into(),
            },
            attachments: Vec::new(),
        }
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<File> {
        let files: Vec<(String, InputFile)> =
            [Some(("sticker".to_owned(), self.params.sticker.clone()))]
                .into_iter()
                .flatten()
                .collect();
        send_params(
            self.bot,
            "uploadStickerFile",
            &self.params,
            files,
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct VerifyChatParams {
    chat_id: ChatId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    custom_description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    custom_description_parse_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    custom_description_entities: Option<Vec<MessageEntity>>,
}

/// Verifies a chat on behalf of the organization which is represented by the bot. Returns True on
/// success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct VerifyChat<'a> {
    bot: &'a Bot,
    params: VerifyChatParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> VerifyChat<'a> {
    pub(crate) fn new(bot: &'a Bot, chat_id: impl Into<ChatId>) -> Self {
        Self {
            bot,
            params: VerifyChatParams {
                chat_id: chat_id.into(),
                custom_description: None,
                custom_description_parse_mode: None,
                custom_description_entities: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Custom description for the verification; 0-70 characters. Must be empty if the organization isn't
    /// allowed to provide a custom verification description.
    pub fn custom_description(mut self, custom_description: impl Into<String>) -> Self {
        self.params.custom_description = Some(custom_description.into());
        self
    }

    /// Mode for parsing entities in the custom description. See formatting options for more details. Only
    /// "text_link" entities are supported.
    pub fn custom_description_parse_mode(
        mut self,
        custom_description_parse_mode: impl Into<String>,
    ) -> Self {
        self.params.custom_description_parse_mode = Some(custom_description_parse_mode.into());
        self
    }

    /// A JSON-serialized list of special entities that appear in the custom description, which can be
    /// specified instead of custom_description_parse_mode. Only "text_link" entities are supported.
    pub fn custom_description_entities(
        mut self,
        custom_description_entities: Vec<MessageEntity>,
    ) -> Self {
        self.params.custom_description_entities = Some(custom_description_entities);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "verifyChat",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

#[derive(Debug, Serialize)]
struct VerifyUserParams {
    user_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    custom_description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    custom_description_parse_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    custom_description_entities: Option<Vec<MessageEntity>>,
}

/// Verifies a user on behalf of the organization which is represented by the bot. Returns True on
/// success.
#[must_use = "builders do nothing until .send().await is called"]
pub struct VerifyUser<'a> {
    bot: &'a Bot,
    params: VerifyUserParams,
    attachments: Vec<(String, InputFile)>,
}

impl<'a> VerifyUser<'a> {
    pub(crate) fn new(bot: &'a Bot, user_id: i64) -> Self {
        Self {
            bot,
            params: VerifyUserParams {
                user_id: user_id,
                custom_description: None,
                custom_description_parse_mode: None,
                custom_description_entities: None,
            },
            attachments: Vec::new(),
        }
    }

    /// Custom description for the verification; 0-70 characters. Must be empty if the organization isn't
    /// allowed to provide a custom verification description.
    pub fn custom_description(mut self, custom_description: impl Into<String>) -> Self {
        self.params.custom_description = Some(custom_description.into());
        self
    }

    /// Mode for parsing entities in the custom description. See formatting options for more details. Only
    /// "text_link" entities are supported.
    pub fn custom_description_parse_mode(
        mut self,
        custom_description_parse_mode: impl Into<String>,
    ) -> Self {
        self.params.custom_description_parse_mode = Some(custom_description_parse_mode.into());
        self
    }

    /// A JSON-serialized list of special entities that appear in the custom description, which can be
    /// specified instead of custom_description_parse_mode. Only "text_link" entities are supported.
    pub fn custom_description_entities(
        mut self,
        custom_description_entities: Vec<MessageEntity>,
    ) -> Self {
        self.params.custom_description_entities = Some(custom_description_entities);
        self
    }

    /// Attaches a file for an `attach://name` reference inside media parameters.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.push((name.into(), file));
        self
    }

    pub async fn send(self) -> Result<bool> {
        send_params(
            self.bot,
            "verifyUser",
            &self.params,
            Vec::new(),
            self.attachments,
        )
        .await
    }
}

impl Bot {
    /// Use this method to add a new sticker to a set created by the bot. Emoji sticker sets can have up to
    /// 200 stickers. Other sticker sets can have up to 120 stickers. Returns True on success.
    pub fn add_sticker_to_set(
        &self,
        user_id: i64,
        name: impl Into<String>,
        sticker: InputSticker,
    ) -> AddStickerToSet<'_> {
        AddStickerToSet::new(self, user_id, name, sticker)
    }

    /// Use this method to send answers to callback queries sent from inline keyboards or rich messages. The
    /// answer will be displayed to the user as a notification at the top of the chat screen or as an alert.
    /// On success, True is returned.
    pub fn answer_callback_query(
        &self,
        callback_query_id: impl Into<String>,
    ) -> AnswerCallbackQuery<'_> {
        AnswerCallbackQuery::new(self, callback_query_id)
    }

    /// Use this method to process a received chat join request query. Returns True on success.
    pub fn answer_chat_join_request_query(
        &self,
        chat_join_request_query_id: impl Into<String>,
        result: impl Into<String>,
    ) -> AnswerChatJoinRequestQuery<'_> {
        AnswerChatJoinRequestQuery::new(self, chat_join_request_query_id, result)
    }

    /// Use this method to reply to a received guest message. On success, a SentGuestMessage object is
    /// returned.
    pub fn answer_guest_query(
        &self,
        guest_query_id: impl Into<String>,
        result: InlineQueryResult,
    ) -> AnswerGuestQuery<'_> {
        AnswerGuestQuery::new(self, guest_query_id, result)
    }

    /// Use this method to send answers to an inline query. On success, True is returned. No more than 50
    /// results per query are allowed.
    pub fn answer_inline_query(
        &self,
        inline_query_id: impl Into<String>,
        results: Vec<InlineQueryResult>,
    ) -> AnswerInlineQuery<'_> {
        AnswerInlineQuery::new(self, inline_query_id, results)
    }

    /// Once the user has confirmed their payment and shipping details, the Bot API sends the final
    /// confirmation in the form of an Update with the field pre_checkout_query. Use this method to respond
    /// to such pre-checkout queries. On success, True is returned. Note: The Bot API must receive an answer
    /// within 10 seconds after the pre-checkout query was sent.
    pub fn answer_pre_checkout_query(
        &self,
        pre_checkout_query_id: impl Into<String>,
        ok: bool,
    ) -> AnswerPreCheckoutQuery<'_> {
        AnswerPreCheckoutQuery::new(self, pre_checkout_query_id, ok)
    }

    /// If you sent an invoice requesting a shipping address and the parameter is_flexible was specified,
    /// the Bot API will send an Update with a shipping_query field to the bot. Use this method to reply to
    /// shipping queries. On success, True is returned.
    pub fn answer_shipping_query(
        &self,
        shipping_query_id: impl Into<String>,
        ok: bool,
    ) -> AnswerShippingQuery<'_> {
        AnswerShippingQuery::new(self, shipping_query_id, ok)
    }

    /// Use this method to set the result of an interaction with a Web App and send a corresponding message
    /// on behalf of the user to the chat from which the query originated. On success, a SentWebAppMessage
    /// object is returned.
    pub fn answer_web_app_query(
        &self,
        web_app_query_id: impl Into<String>,
        result: InlineQueryResult,
    ) -> AnswerWebAppQuery<'_> {
        AnswerWebAppQuery::new(self, web_app_query_id, result)
    }

    /// Use this method to send an answer to a query from a widget. The query must be answered within 15
    /// seconds. The answer is received only by the widget that sent the query and doesn't change data of
    /// the widget; use editMessageWidgetData or editSharedWidgetData to change it. On success, True is
    /// returned.
    pub fn answer_widget_query(&self, widget_query_id: impl Into<String>) -> AnswerWidgetQuery<'_> {
        AnswerWidgetQuery::new(self, widget_query_id)
    }

    /// Use this method to approve a chat join request. The bot must be an administrator in the chat for
    /// this to work and must have the can_invite_users administrator right. Returns True on success.
    pub fn approve_chat_join_request(
        &self,
        chat_id: impl Into<ChatId>,
        user_id: i64,
    ) -> ApproveChatJoinRequest<'_> {
        ApproveChatJoinRequest::new(self, chat_id, user_id)
    }

    /// Use this method to approve a suggested post in a direct messages chat. The bot must have the
    /// 'can_post_messages' administrator right in the corresponding channel chat. Returns True on success.
    pub fn approve_suggested_post(
        &self,
        chat_id: i64,
        message_id: i64,
    ) -> ApproveSuggestedPost<'_> {
        ApproveSuggestedPost::new(self, chat_id, message_id)
    }

    /// Use this method to ban a user in a group, a supergroup or a channel. In the case of supergroups and
    /// channels, the user will not be able to return to the chat on their own using invite links, etc.,
    /// unless unbanned first. The bot must be an administrator in the chat for this to work and must have
    /// the appropriate administrator rights. Returns True on success.
    pub fn ban_chat_member(&self, chat_id: impl Into<ChatId>, user_id: i64) -> BanChatMember<'_> {
        BanChatMember::new(self, chat_id, user_id)
    }

    /// Use this method to ban a channel chat in a supergroup or a channel. Until the chat is unbanned, the
    /// owner of the banned chat won't be able to send messages on behalf of any of their channels. The bot
    /// must be an administrator in the supergroup or channel for this to work and must have the appropriate
    /// administrator rights. Returns True on success.
    pub fn ban_chat_sender_chat(
        &self,
        chat_id: impl Into<ChatId>,
        sender_chat_id: i64,
    ) -> BanChatSenderChat<'_> {
        BanChatSenderChat::new(self, chat_id, sender_chat_id)
    }

    /// Use this method to close the bot instance before moving it from one local server to another. You
    /// need to delete the webhook before calling this method to ensure that the bot isn't launched again
    /// after server restart. The method will return error 429 in the first 10 minutes after the bot is
    /// launched. Returns True on success. Requires no parameters.
    pub async fn close(&self) -> Result<bool> {
        self.call("close", &serde_json::json!({})).await
    }

    /// Use this method to close an open topic in a forum supergroup chat. The bot must be an administrator
    /// in the chat for this to work and must have the can_manage_topics administrator rights, unless it is
    /// the creator of the topic. Returns True on success.
    pub fn close_forum_topic(
        &self,
        chat_id: impl Into<ChatId>,
        message_thread_id: i64,
    ) -> CloseForumTopic<'_> {
        CloseForumTopic::new(self, chat_id, message_thread_id)
    }

    /// Use this method to close an open 'General' topic in a forum supergroup chat. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_topics administrator rights.
    /// Returns True on success.
    pub fn close_general_forum_topic(
        &self,
        chat_id: impl Into<ChatId>,
    ) -> CloseGeneralForumTopic<'_> {
        CloseGeneralForumTopic::new(self, chat_id)
    }

    /// Converts a given regular gift to Telegram Stars. Requires the can_convert_gifts_to_stars business
    /// bot right. Returns True on success.
    pub fn convert_gift_to_stars(
        &self,
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> ConvertGiftToStars<'_> {
        ConvertGiftToStars::new(self, business_connection_id, owned_gift_id)
    }

    /// Use this method to copy messages of any kind. Service messages, paid media messages, giveaway
    /// messages, giveaway winners messages, invoice messages, and widget messages can't be copied. A quiz
    /// poll can be copied only if the value of the field correct_option_ids is known to the bot. The method
    /// is analogous to the method forwardMessage, but the copied message doesn't have a link to the
    /// original message. Returns the MessageId of the sent message on success.
    pub fn copy_message(
        &self,
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_id: i64,
    ) -> CopyMessage<'_> {
        CopyMessage::new(self, chat_id, from_chat_id, message_id)
    }

    /// Use this method to copy messages of any kind. If some of the specified messages can't be found or
    /// copied, they are skipped. Service messages, paid media messages, giveaway messages, giveaway winners
    /// messages, invoice messages, and widget messages can't be copied. A quiz poll can be copied only if
    /// the value of the field correct_option_ids is known to the bot. The method is analogous to the method
    /// forwardMessages, but the copied messages don't have a link to the original message. Album grouping
    /// is kept for copied messages. On success, an Array of MessageId of the sent messages is returned.
    pub fn copy_messages(
        &self,
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_ids: Vec<i64>,
    ) -> CopyMessages<'_> {
        CopyMessages::new(self, chat_id, from_chat_id, message_ids)
    }

    /// Use this method to create an additional invite link for a chat. The bot must be an administrator in
    /// the chat for this to work and must have the appropriate administrator rights. The link can be
    /// revoked using the method revokeChatInviteLink. Returns the new invite link as ChatInviteLink object.
    pub fn create_chat_invite_link(&self, chat_id: impl Into<ChatId>) -> CreateChatInviteLink<'_> {
        CreateChatInviteLink::new(self, chat_id)
    }

    /// Use this method to create a subscription invite link for a channel chat. The bot must have the
    /// can_invite_users administrator rights. The link can be edited using the method
    /// editChatSubscriptionInviteLink or revoked using the method revokeChatInviteLink. Returns the new
    /// invite link as a ChatInviteLink object.
    pub fn create_chat_subscription_invite_link(
        &self,
        chat_id: impl Into<ChatId>,
        subscription_period: i64,
        subscription_price: i64,
    ) -> CreateChatSubscriptionInviteLink<'_> {
        CreateChatSubscriptionInviteLink::new(
            self,
            chat_id,
            subscription_period,
            subscription_price,
        )
    }

    /// Use this method to create a topic in a forum supergroup chat or a private chat with a user. In the
    /// case of a supergroup chat the bot must be an administrator in the chat for this to work and must
    /// have the can_manage_topics administrator right. In the case of a private chat, a link to the topic
    /// can be created in the format https://t.me/<bot_username>/<message_thread_id>; the link opens the
    /// topic only for the user. Returns information about the created topic as a ForumTopic object.
    pub fn create_forum_topic(
        &self,
        chat_id: impl Into<ChatId>,
        name: impl Into<String>,
    ) -> CreateForumTopic<'_> {
        CreateForumTopic::new(self, chat_id, name)
    }

    /// Use this method to create a link for an invoice. Returns the created invoice link as String on
    /// success.
    pub fn create_invoice_link(
        &self,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: Vec<LabeledPrice>,
    ) -> CreateInvoiceLink<'_> {
        CreateInvoiceLink::new(self, title, description, payload, currency, prices)
    }

    /// Use this method to create a new sticker set owned by a user. The bot will be able to edit the
    /// sticker set thus created. Returns True on success.
    pub fn create_new_sticker_set(
        &self,
        user_id: i64,
        name: impl Into<String>,
        title: impl Into<String>,
        stickers: Vec<InputSticker>,
    ) -> CreateNewStickerSet<'_> {
        CreateNewStickerSet::new(self, user_id, name, title, stickers)
    }

    /// Use this method to decline a chat join request. The bot must be an administrator in the chat for
    /// this to work and must have the can_invite_users administrator right. Returns True on success.
    pub fn decline_chat_join_request(
        &self,
        chat_id: impl Into<ChatId>,
        user_id: i64,
    ) -> DeclineChatJoinRequest<'_> {
        DeclineChatJoinRequest::new(self, chat_id, user_id)
    }

    /// Use this method to decline a suggested post in a direct messages chat. The bot must have the
    /// 'can_manage_direct_messages' administrator right in the corresponding channel chat. Returns True on
    /// success.
    pub fn decline_suggested_post(
        &self,
        chat_id: i64,
        message_id: i64,
    ) -> DeclineSuggestedPost<'_> {
        DeclineSuggestedPost::new(self, chat_id, message_id)
    }

    /// Use this method to remove up to 10000 recent reactions in a group or a supergroup chat added by a
    /// given user or chat. The bot must have the 'can_delete_messages' administrator right in the chat.
    /// Returns True on success.
    pub fn delete_all_message_reactions(
        &self,
        chat_id: impl Into<ChatId>,
    ) -> DeleteAllMessageReactions<'_> {
        DeleteAllMessageReactions::new(self, chat_id)
    }

    /// Deletes a regular gift owned by a managed business account without receiving Telegram Stars for it.
    /// Requires the can_convert_gifts_to_stars business bot right. The gift can be deleted only if it isn't
    /// limited (the field total_count of the Gift is omitted) and wasn't refunded. Returns True on success.
    pub fn delete_business_account_gift(
        &self,
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> DeleteBusinessAccountGift<'_> {
        DeleteBusinessAccountGift::new(self, business_connection_id, owned_gift_id)
    }

    /// Delete messages on behalf of a business account. Requires the can_delete_sent_messages business bot
    /// right to delete messages sent by the bot itself, or the can_delete_all_messages business bot right
    /// to delete any message. Returns True on success.
    pub fn delete_business_messages(
        &self,
        business_connection_id: impl Into<String>,
        message_ids: Vec<i64>,
    ) -> DeleteBusinessMessages<'_> {
        DeleteBusinessMessages::new(self, business_connection_id, message_ids)
    }

    /// Use this method to delete a chat photo. Photos can't be changed for private chats. The bot must be
    /// an administrator in the chat for this to work and must have the appropriate administrator rights.
    /// Returns True on success.
    pub fn delete_chat_photo(&self, chat_id: impl Into<ChatId>) -> DeleteChatPhoto<'_> {
        DeleteChatPhoto::new(self, chat_id)
    }

    /// Use this method to delete a group sticker set from a supergroup. The bot must be an administrator in
    /// the chat for this to work and must have the appropriate administrator rights. Use the field
    /// can_set_sticker_set optionally returned in getChat requests to check if the bot can use this method.
    /// Returns True on success.
    pub fn delete_chat_sticker_set(&self, chat_id: impl Into<ChatId>) -> DeleteChatStickerSet<'_> {
        DeleteChatStickerSet::new(self, chat_id)
    }

    /// Use this method to delete an ephemeral message. Note that it is not guaranteed that the user will
    /// receive the message deletion event, especially if they are offline. Returns True on success.
    pub fn delete_ephemeral_message(
        &self,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> DeleteEphemeralMessage<'_> {
        DeleteEphemeralMessage::new(self, chat_id, receiver_user_id, ephemeral_message_id)
    }

    /// Use this method to delete a forum topic along with all its messages in a forum supergroup chat or a
    /// private chat with a user. In the case of a supergroup chat the bot must be an administrator in the
    /// chat for this to work and must have the can_delete_messages administrator rights. Returns True on
    /// success.
    pub fn delete_forum_topic(
        &self,
        chat_id: impl Into<ChatId>,
        message_thread_id: i64,
    ) -> DeleteForumTopic<'_> {
        DeleteForumTopic::new(self, chat_id, message_thread_id)
    }

    /// Use this method to delete a message, including service messages, with the following limitations: - A
    /// message can only be deleted if it was sent less than 48 hours ago. - Service messages about a
    /// supergroup, channel, or forum topic creation can't be deleted. - A dice message in a private chat
    /// can only be deleted if it was sent more than 24 hours ago. - Bots can delete outgoing messages in
    /// private chats, groups, and supergroups. - Bots can delete incoming messages in private chats. - Bots
    /// granted can_post_messages permissions can delete outgoing messages in channels. - If the bot is an
    /// administrator of a group, it can delete any message there. - If the bot has can_delete_messages
    /// administrator right in a supergroup or a channel, it can delete any message there. - If the bot has
    /// can_manage_direct_messages administrator right in a channel, it can delete any message in the
    /// corresponding direct messages chat. Returns True on success.
    pub fn delete_message(&self, chat_id: impl Into<ChatId>, message_id: i64) -> DeleteMessage<'_> {
        DeleteMessage::new(self, chat_id, message_id)
    }

    /// Use this method to remove a reaction from a message in a group or a supergroup chat. The bot must
    /// have the 'can_delete_messages' administrator right in the chat. Returns True on success.
    pub fn delete_message_reaction(
        &self,
        chat_id: impl Into<ChatId>,
        message_id: i64,
    ) -> DeleteMessageReaction<'_> {
        DeleteMessageReaction::new(self, chat_id, message_id)
    }

    /// Use this method to delete multiple messages simultaneously. If some of the specified messages can't
    /// be found, they are skipped. Returns True on success.
    pub fn delete_messages(
        &self,
        chat_id: impl Into<ChatId>,
        message_ids: Vec<i64>,
    ) -> DeleteMessages<'_> {
        DeleteMessages::new(self, chat_id, message_ids)
    }

    /// Use this method to delete the list of the bot's commands for the given scope and user language.
    /// After deletion, higher level commands will be shown to affected users. Returns True on success.
    pub fn delete_my_commands(&self) -> DeleteMyCommands<'_> {
        DeleteMyCommands::new(self)
    }

    /// Use this method to delete a sticker from a set created by the bot. Returns True on success.
    pub fn delete_sticker_from_set(&self, sticker: impl Into<String>) -> DeleteStickerFromSet<'_> {
        DeleteStickerFromSet::new(self, sticker)
    }

    /// Use this method to delete a sticker set that was created by the bot. Returns True on success.
    pub fn delete_sticker_set(&self, name: impl Into<String>) -> DeleteStickerSet<'_> {
        DeleteStickerSet::new(self, name)
    }

    /// Deletes a story previously posted by the bot on behalf of a managed business account. Requires the
    /// can_manage_stories business bot right. Returns True on success.
    pub fn delete_story(
        &self,
        business_connection_id: impl Into<String>,
        story_id: i64,
    ) -> DeleteStory<'_> {
        DeleteStory::new(self, business_connection_id, story_id)
    }

    /// Use this method to remove webhook integration if you decide to switch back to getUpdates. Returns
    /// True on success.
    pub fn delete_webhook(&self) -> DeleteWebhook<'_> {
        DeleteWebhook::new(self)
    }

    /// Use this method to edit a non-primary invite link created by the bot. The bot must be an
    /// administrator in the chat for this to work and must have the appropriate administrator rights.
    /// Returns the edited invite link as a ChatInviteLink object.
    pub fn edit_chat_invite_link(
        &self,
        chat_id: impl Into<ChatId>,
        invite_link: impl Into<String>,
    ) -> EditChatInviteLink<'_> {
        EditChatInviteLink::new(self, chat_id, invite_link)
    }

    /// Use this method to edit a subscription invite link created by the bot. The bot must have the
    /// can_invite_users administrator rights. Returns the edited invite link as a ChatInviteLink object.
    pub fn edit_chat_subscription_invite_link(
        &self,
        chat_id: impl Into<ChatId>,
        invite_link: impl Into<String>,
    ) -> EditChatSubscriptionInviteLink<'_> {
        EditChatSubscriptionInviteLink::new(self, chat_id, invite_link)
    }

    /// Use this method to edit the caption of an ephemeral message. Note that it is not guaranteed that the
    /// user will receive the message edit event, especially if they are offline. On success, True is
    /// returned.
    pub fn edit_ephemeral_message_caption(
        &self,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> EditEphemeralMessageCaption<'_> {
        EditEphemeralMessageCaption::new(self, chat_id, receiver_user_id, ephemeral_message_id)
    }

    /// Use this method to edit the media of an ephemeral message. Note that it is not guaranteed that the
    /// user will receive the message edit event, especially if they are offline. On success, True is
    /// returned.
    pub fn edit_ephemeral_message_media(
        &self,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
        media: InputMedia,
    ) -> EditEphemeralMessageMedia<'_> {
        EditEphemeralMessageMedia::new(self, chat_id, receiver_user_id, ephemeral_message_id, media)
    }

    /// Use this method to edit only the reply markup of an ephemeral message. Note that it is not
    /// guaranteed that the user will receive the message edit event, especially if they are offline. On
    /// success, True is returned.
    pub fn edit_ephemeral_message_reply_markup(
        &self,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> EditEphemeralMessageReplyMarkup<'_> {
        EditEphemeralMessageReplyMarkup::new(self, chat_id, receiver_user_id, ephemeral_message_id)
    }

    /// Use this method to edit an ephemeral text or rich message. Note that it is not guaranteed that the
    /// user will receive the message edit event, especially if they are offline. On success, True is
    /// returned.
    pub fn edit_ephemeral_message_text(
        &self,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> EditEphemeralMessageText<'_> {
        EditEphemeralMessageText::new(self, chat_id, receiver_user_id, ephemeral_message_id)
    }

    /// Use this method to edit name and icon of a topic in a forum supergroup chat or a private chat with a
    /// user. In the case of a supergroup chat the bot must be an administrator in the chat for this to work
    /// and must have the can_manage_topics administrator rights, unless it is the creator of the topic.
    /// Returns True on success.
    pub fn edit_forum_topic(
        &self,
        chat_id: impl Into<ChatId>,
        message_thread_id: i64,
    ) -> EditForumTopic<'_> {
        EditForumTopic::new(self, chat_id, message_thread_id)
    }

    /// Use this method to edit the name of the 'General' topic in a forum supergroup chat. The bot must be
    /// an administrator in the chat for this to work and must have the can_manage_topics administrator
    /// rights. Returns True on success.
    pub fn edit_general_forum_topic(
        &self,
        chat_id: impl Into<ChatId>,
        name: impl Into<String>,
    ) -> EditGeneralForumTopic<'_> {
        EditGeneralForumTopic::new(self, chat_id, name)
    }

    /// Use this method to edit captions of messages. On success, if the edited message is not an inline
    /// message, the edited Message is returned, otherwise True is returned. Note that business messages
    /// that were not sent by the bot and do not contain an inline keyboard can only be edited within 48
    /// hours from the time they were sent.
    pub fn edit_message_caption(&self) -> EditMessageCaption<'_> {
        EditMessageCaption::new(self)
    }

    /// Use this method to edit a checklist on behalf of a connected business account. On success, the
    /// edited Message is returned.
    pub fn edit_message_checklist(
        &self,
        business_connection_id: impl Into<String>,
        chat_id: impl Into<ChatId>,
        message_id: i64,
        checklist: InputChecklist,
    ) -> EditMessageChecklist<'_> {
        EditMessageChecklist::new(self, business_connection_id, chat_id, message_id, checklist)
    }

    /// Use this method to edit live location messages. A location can be edited until its live_period
    /// expires or editing is explicitly disabled by a call to stopMessageLiveLocation. On success, if the
    /// edited message is not an inline message, the edited Message is returned, otherwise True is returned.
    pub fn edit_message_live_location(
        &self,
        latitude: f64,
        longitude: f64,
    ) -> EditMessageLiveLocation<'_> {
        EditMessageLiveLocation::new(self, latitude, longitude)
    }

    /// Use this method to edit animation, audio, document, live photo, photo, or video messages, or to
    /// replace a text or a rich message with a media. If a message is part of a message album, then it can
    /// be edited only to an audio for audio albums, only to a document for document albums and to a photo,
    /// a live photo, or a video otherwise. When an inline message is edited, a new file can't be uploaded;
    /// use a previously uploaded file via its file_id or specify a URL. On success, if the edited message
    /// is not an inline message, the edited Message is returned, otherwise True is returned. Note that
    /// business messages that were not sent by the bot and do not contain an inline keyboard can only be
    /// edited within 48 hours from the time they were sent.
    pub fn edit_message_media(&self, media: InputMedia) -> EditMessageMedia<'_> {
        EditMessageMedia::new(self, media)
    }

    /// Use this method to edit only the reply markup of messages. On success, if the edited message is not
    /// an inline message, the edited Message is returned, otherwise True is returned. Note that business
    /// messages that were not sent by the bot and do not contain an inline keyboard can only be edited
    /// within 48 hours from the time they were sent.
    pub fn edit_message_reply_markup(&self) -> EditMessageReplyMarkup<'_> {
        EditMessageReplyMarkup::new(self)
    }

    /// Use this method to edit text, rich and game messages. On success, if the edited message is not an
    /// inline message, the edited Message is returned, otherwise True is returned. Note that business
    /// messages that were not sent by the bot and do not contain an inline keyboard can only be edited
    /// within 48 hours from the time they were sent.
    pub fn edit_message_text(&self) -> EditMessageText<'_> {
        EditMessageText::new(self)
    }

    /// Use this method to edit data of a widget in a message sent by the bot or via the bot (for inline
    /// bots). Public data of a shared widget can be changed at most once per second. On success, True is
    /// returned.
    pub fn edit_message_widget_data(&self) -> EditMessageWidgetData<'_> {
        EditMessageWidgetData::new(self)
    }

    /// Use this method to edit public data of a shared widget created by the bot. A shared widget can be
    /// edited at most once per second. On success, True is returned.
    pub fn edit_shared_widget_data(
        &self,
        widget_id: impl Into<String>,
        public_data: impl Into<String>,
    ) -> EditSharedWidgetData<'_> {
        EditSharedWidgetData::new(self, widget_id, public_data)
    }

    /// Edits a story previously posted by the bot on behalf of a managed business account. Requires the
    /// can_manage_stories business bot right. Returns Story on success.
    pub fn edit_story(
        &self,
        business_connection_id: impl Into<String>,
        story_id: i64,
        content: InputStoryContent,
    ) -> EditStory<'_> {
        EditStory::new(self, business_connection_id, story_id, content)
    }

    /// Allows the bot to cancel or re-enable extension of a subscription paid in Telegram Stars. Returns
    /// True on success.
    pub fn edit_user_star_subscription(
        &self,
        user_id: i64,
        telegram_payment_charge_id: impl Into<String>,
        is_canceled: bool,
    ) -> EditUserStarSubscription<'_> {
        EditUserStarSubscription::new(self, user_id, telegram_payment_charge_id, is_canceled)
    }

    /// Use this method to generate a new primary invite link for a chat; any previously generated primary
    /// link is revoked. The bot must be an administrator in the chat for this to work and must have the
    /// appropriate administrator rights. Returns the new invite link as String on success.
    pub fn export_chat_invite_link(&self, chat_id: impl Into<ChatId>) -> ExportChatInviteLink<'_> {
        ExportChatInviteLink::new(self, chat_id)
    }

    /// Use this method to forward messages of any kind. Service messages and messages with protected
    /// content can't be forwarded. On success, the sent Message is returned.
    pub fn forward_message(
        &self,
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_id: i64,
    ) -> ForwardMessage<'_> {
        ForwardMessage::new(self, chat_id, from_chat_id, message_id)
    }

    /// Use this method to forward multiple messages of any kind. If some of the specified messages can't be
    /// found or forwarded, they are skipped. Service messages and messages with protected content can't be
    /// forwarded. Album grouping is kept for forwarded messages. On success, an Array of MessageId of the
    /// sent messages is returned.
    pub fn forward_messages(
        &self,
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_ids: Vec<i64>,
    ) -> ForwardMessages<'_> {
        ForwardMessages::new(self, chat_id, from_chat_id, message_ids)
    }

    /// Returns the list of gifts that can be sent by the bot to users and channel chats. Requires no
    /// parameters. Returns a Gifts object.
    pub async fn get_available_gifts(&self) -> Result<Gifts> {
        self.call("getAvailableGifts", &serde_json::json!({})).await
    }

    /// Returns the gifts received and owned by a managed business account. Requires the
    /// can_view_gifts_and_stars business bot right. Returns OwnedGifts on success.
    pub fn get_business_account_gifts(
        &self,
        business_connection_id: impl Into<String>,
    ) -> GetBusinessAccountGifts<'_> {
        GetBusinessAccountGifts::new(self, business_connection_id)
    }

    /// Returns the amount of Telegram Stars owned by a managed business account. Requires the
    /// can_view_gifts_and_stars business bot right. Returns StarAmount on success.
    pub fn get_business_account_star_balance(
        &self,
        business_connection_id: impl Into<String>,
    ) -> GetBusinessAccountStarBalance<'_> {
        GetBusinessAccountStarBalance::new(self, business_connection_id)
    }

    /// Use this method to get information about the connection of the bot with a business account. Returns
    /// a BusinessConnection object on success.
    pub fn get_business_connection(
        &self,
        business_connection_id: impl Into<String>,
    ) -> GetBusinessConnection<'_> {
        GetBusinessConnection::new(self, business_connection_id)
    }

    /// Use this method to get up-to-date information about the chat. Returns a ChatFullInfo object on
    /// success.
    pub fn get_chat(&self, chat_id: impl Into<ChatId>) -> GetChat<'_> {
        GetChat::new(self, chat_id)
    }

    /// Use this method to get a list of administrators in a chat. Returns an Array of ChatMember objects.
    pub fn get_chat_administrators(&self, chat_id: impl Into<ChatId>) -> GetChatAdministrators<'_> {
        GetChatAdministrators::new(self, chat_id)
    }

    /// Returns the gifts owned by a chat. Returns OwnedGifts on success.
    pub fn get_chat_gifts(&self, chat_id: impl Into<ChatId>) -> GetChatGifts<'_> {
        GetChatGifts::new(self, chat_id)
    }

    /// Use this method to get information about a member of a chat. The method is only guaranteed to work
    /// for other users if the bot is an administrator in the chat. Returns a ChatMember object on success.
    pub fn get_chat_member(&self, chat_id: impl Into<ChatId>, user_id: i64) -> GetChatMember<'_> {
        GetChatMember::new(self, chat_id, user_id)
    }

    /// Use this method to get the number of members in a chat. Returns Integer on success.
    pub fn get_chat_member_count(&self, chat_id: impl Into<ChatId>) -> GetChatMemberCount<'_> {
        GetChatMemberCount::new(self, chat_id)
    }

    /// Use this method to get the current value of the bot's menu button in a private chat, or the default
    /// menu button. Returns MenuButton on success.
    pub fn get_chat_menu_button(&self) -> GetChatMenuButton<'_> {
        GetChatMenuButton::new(self)
    }

    /// Use this method to get the list of backdrops, which can be used as the background of a theme of the
    /// screen for sharing a link to a user or a chat. Requires no parameters. Returns a
    /// ChatShareThemeBackdrops object.
    pub async fn get_chat_share_theme_backdrops(&self) -> Result<ChatShareThemeBackdrops> {
        self.call("getChatShareThemeBackdrops", &serde_json::json!({}))
            .await
    }

    /// Use this method to get information about custom emoji stickers by their identifiers. Returns an
    /// Array of Sticker objects.
    pub fn get_custom_emoji_stickers(
        &self,
        custom_emoji_ids: Vec<String>,
    ) -> GetCustomEmojiStickers<'_> {
        GetCustomEmojiStickers::new(self, custom_emoji_ids)
    }

    /// Use this method to get basic information about a file and prepare it for downloading. For the
    /// moment, bots can download files of up to 20MB in size. On success, a File object is returned. The
    /// file can then be downloaded via the link https://api.telegram.org/file/bot<token>/<file_path>, where
    /// <file_path> is taken from the response. It is guaranteed that the link will be valid for at least 1
    /// hour. When the link expires, a new one can be requested by calling getFile again. Note: This
    /// function may not preserve the original file name and MIME type. You should save the file's MIME type
    /// and name (if available) when the File object is received.
    pub fn get_file(&self, file_id: impl Into<String>) -> GetFile<'_> {
        GetFile::new(self, file_id)
    }

    /// Use this method to get custom emoji stickers, which can be used as a forum topic icon by any user.
    /// Requires no parameters. Returns an Array of Sticker objects.
    pub async fn get_forum_topic_icon_stickers(&self) -> Result<Vec<Sticker>> {
        self.call("getForumTopicIconStickers", &serde_json::json!({}))
            .await
    }

    /// Use this method to get data for high score tables. Will return the score of the specified user and
    /// several of their neighbors in a game. Returns an Array of GameHighScore objects.
    pub fn get_game_high_scores(&self, user_id: i64) -> GetGameHighScores<'_> {
        GetGameHighScores::new(self, user_id)
    }

    /// Use this method to get the access settings of a managed bot. Returns a BotAccessSettings object on
    /// success.
    pub fn get_managed_bot_access_settings(&self, user_id: i64) -> GetManagedBotAccessSettings<'_> {
        GetManagedBotAccessSettings::new(self, user_id)
    }

    /// Use this method to get the token of a managed bot. Returns the token as String on success.
    pub fn get_managed_bot_token(&self, user_id: i64) -> GetManagedBotToken<'_> {
        GetManagedBotToken::new(self, user_id)
    }

    /// A simple method for testing your bot's authentication token. Requires no parameters. Returns
    /// information about the bot in form of a BotFullInfo object.
    pub async fn get_me(&self) -> Result<BotFullInfo> {
        self.call("getMe", &serde_json::json!({})).await
    }

    /// Use this method to get the current list of the bot's commands for the given scope and user language.
    /// Returns an Array of BotCommand objects. If commands aren't set, an empty list is returned.
    pub fn get_my_commands(&self) -> GetMyCommands<'_> {
        GetMyCommands::new(self)
    }

    /// Use this method to get the current default administrator rights of the bot. Returns
    /// ChatAdministratorRights on success.
    pub fn get_my_default_administrator_rights(&self) -> GetMyDefaultAdministratorRights<'_> {
        GetMyDefaultAdministratorRights::new(self)
    }

    /// Use this method to get the current bot description for the given user language. Returns
    /// BotDescription on success.
    pub fn get_my_description(&self) -> GetMyDescription<'_> {
        GetMyDescription::new(self)
    }

    /// Use this method to get the current bot name for the given user language. Returns BotName on success.
    pub fn get_my_name(&self) -> GetMyName<'_> {
        GetMyName::new(self)
    }

    /// Use this method to get the current bot short description for the given user language. Returns
    /// BotShortDescription on success.
    pub fn get_my_short_description(&self) -> GetMyShortDescription<'_> {
        GetMyShortDescription::new(self)
    }

    /// A method to get the current Telegram Stars balance of the bot. Requires no parameters. On success,
    /// returns a StarAmount object.
    pub async fn get_my_star_balance(&self) -> Result<StarAmount> {
        self.call("getMyStarBalance", &serde_json::json!({})).await
    }

    /// Returns the bot's Telegram Star transactions in chronological order. On success, returns a
    /// StarTransactions object.
    pub fn get_star_transactions(&self) -> GetStarTransactions<'_> {
        GetStarTransactions::new(self)
    }

    /// Use this method to get a sticker set. On success, a StickerSet object is returned.
    pub fn get_sticker_set(&self, name: impl Into<String>) -> GetStickerSet<'_> {
        GetStickerSet::new(self, name)
    }

    /// Use this method to get information about a unique gift by its name. Returns a UniqueGift object on
    /// success.
    pub fn get_unique_gift(&self, name: impl Into<String>) -> GetUniqueGift<'_> {
        GetUniqueGift::new(self, name)
    }

    /// Use this method to receive incoming updates using long polling (wiki). Returns an Array of Update
    /// objects.
    pub fn get_updates(&self) -> GetUpdates<'_> {
        GetUpdates::new(self)
    }

    /// Use this method to get the list of boosts added to a chat by a user. Requires administrator rights
    /// in the chat. Returns a UserChatBoosts object.
    pub fn get_user_chat_boosts(
        &self,
        chat_id: impl Into<ChatId>,
        user_id: i64,
    ) -> GetUserChatBoosts<'_> {
        GetUserChatBoosts::new(self, chat_id, user_id)
    }

    /// Returns the gifts owned and hosted by a user. Returns OwnedGifts on success.
    pub fn get_user_gifts(&self, user_id: i64) -> GetUserGifts<'_> {
        GetUserGifts::new(self, user_id)
    }

    /// Use this method to get the last messages from the personal chat (i.e., the chat currently added to
    /// their profile) of a given user. On success, an Array of Message objects is returned.
    pub fn get_user_personal_chat_messages(
        &self,
        user_id: i64,
        limit: i64,
    ) -> GetUserPersonalChatMessages<'_> {
        GetUserPersonalChatMessages::new(self, user_id, limit)
    }

    /// Use this method to get a list of profile audios for a user. Returns a UserProfileAudios object.
    pub fn get_user_profile_audios(&self, user_id: i64) -> GetUserProfileAudios<'_> {
        GetUserProfileAudios::new(self, user_id)
    }

    /// Use this method to get a list of profile pictures for a user. Returns a UserProfilePhotos object.
    pub fn get_user_profile_photos(&self, user_id: i64) -> GetUserProfilePhotos<'_> {
        GetUserProfilePhotos::new(self, user_id)
    }

    /// Use this method to get current webhook status. Requires no parameters. On success, returns a
    /// WebhookInfo object. If the bot is using getUpdates, will return an object with the url field empty.
    pub async fn get_webhook_info(&self) -> Result<WebhookInfo> {
        self.call("getWebhookInfo", &serde_json::json!({})).await
    }

    /// Gifts a Telegram Premium subscription to the given user. Returns True on success.
    pub fn gift_premium_subscription(
        &self,
        user_id: i64,
        month_count: i64,
        star_count: i64,
    ) -> GiftPremiumSubscription<'_> {
        GiftPremiumSubscription::new(self, user_id, month_count, star_count)
    }

    /// Use this method to hide the 'General' topic in a forum supergroup chat. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_topics administrator rights.
    /// The topic will be automatically closed if it was open. Returns True on success.
    pub fn hide_general_forum_topic(
        &self,
        chat_id: impl Into<ChatId>,
    ) -> HideGeneralForumTopic<'_> {
        HideGeneralForumTopic::new(self, chat_id)
    }

    /// Use this method for your bot to leave a group, supergroup or channel. Returns True on success.
    pub fn leave_chat(&self, chat_id: impl Into<ChatId>) -> LeaveChat<'_> {
        LeaveChat::new(self, chat_id)
    }

    /// Use this method to log out from the cloud Bot API server before launching the bot locally. You must
    /// log out the bot before running it locally, otherwise there is no guarantee that the bot will receive
    /// updates. After a successful call, you can immediately log in on a local server, but will not be able
    /// to log in back to the cloud Bot API server for 10 minutes. Returns True on success. Requires no
    /// parameters.
    pub async fn log_out(&self) -> Result<bool> {
        self.call("logOut", &serde_json::json!({})).await
    }

    /// Use this method to add a message to the list of pinned messages in a chat. In private chats and
    /// channel direct messages chats, all non-service messages can be pinned. Conversely, the bot must be
    /// an administrator with the 'can_pin_messages' right or the 'can_edit_messages' right to pin messages
    /// in groups and channels respectively. Returns True on success.
    pub fn pin_chat_message(
        &self,
        chat_id: impl Into<ChatId>,
        message_id: i64,
    ) -> PinChatMessage<'_> {
        PinChatMessage::new(self, chat_id, message_id)
    }

    /// Posts a story on behalf of a managed business account. Requires the can_manage_stories business bot
    /// right. Returns Story on success.
    pub fn post_story(
        &self,
        business_connection_id: impl Into<String>,
        content: InputStoryContent,
        active_period: i64,
    ) -> PostStory<'_> {
        PostStory::new(self, business_connection_id, content, active_period)
    }

    /// Use this method to promote or demote a user in a supergroup or a channel. The bot must be an
    /// administrator in the chat for this to work and must have the appropriate administrator rights. Pass
    /// False for all boolean parameters to demote a user. Returns True on success.
    pub fn promote_chat_member(
        &self,
        chat_id: impl Into<ChatId>,
        user_id: i64,
    ) -> PromoteChatMember<'_> {
        PromoteChatMember::new(self, chat_id, user_id)
    }

    /// Marks incoming message as read on behalf of a business account. Requires the can_read_messages
    /// business bot right. Returns True on success.
    pub fn read_business_message(
        &self,
        business_connection_id: impl Into<String>,
        chat_id: i64,
        message_id: i64,
    ) -> ReadBusinessMessage<'_> {
        ReadBusinessMessage::new(self, business_connection_id, chat_id, message_id)
    }

    /// Refunds a successful payment in Telegram Stars. Returns True on success.
    pub fn refund_star_payment(
        &self,
        user_id: i64,
        telegram_payment_charge_id: impl Into<String>,
    ) -> RefundStarPayment<'_> {
        RefundStarPayment::new(self, user_id, telegram_payment_charge_id)
    }

    /// Removes the current profile photo of a managed business account. Requires the can_edit_profile_photo
    /// business bot right. Returns True on success.
    pub fn remove_business_account_profile_photo(
        &self,
        business_connection_id: impl Into<String>,
    ) -> RemoveBusinessAccountProfilePhoto<'_> {
        RemoveBusinessAccountProfilePhoto::new(self, business_connection_id)
    }

    /// Removes verification from a chat that is currently verified on behalf of the organization
    /// represented by the bot. Returns True on success.
    pub fn remove_chat_verification(
        &self,
        chat_id: impl Into<ChatId>,
    ) -> RemoveChatVerification<'_> {
        RemoveChatVerification::new(self, chat_id)
    }

    /// Removes the profile photo of the bot. Requires no parameters. Returns True on success.
    pub async fn remove_my_profile_photo(&self) -> Result<bool> {
        self.call("removeMyProfilePhoto", &serde_json::json!({}))
            .await
    }

    /// Removes verification from a user who is currently verified on behalf of the organization represented
    /// by the bot. Returns True on success.
    pub fn remove_user_verification(&self, user_id: i64) -> RemoveUserVerification<'_> {
        RemoveUserVerification::new(self, user_id)
    }

    /// Use this method to reopen a closed topic in a forum supergroup chat. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_topics administrator rights,
    /// unless it is the creator of the topic. Returns True on success.
    pub fn reopen_forum_topic(
        &self,
        chat_id: impl Into<ChatId>,
        message_thread_id: i64,
    ) -> ReopenForumTopic<'_> {
        ReopenForumTopic::new(self, chat_id, message_thread_id)
    }

    /// Use this method to reopen a closed 'General' topic in a forum supergroup chat. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_topics administrator rights.
    /// The topic will be automatically unhidden if it was hidden. Returns True on success.
    pub fn reopen_general_forum_topic(
        &self,
        chat_id: impl Into<ChatId>,
    ) -> ReopenGeneralForumTopic<'_> {
        ReopenGeneralForumTopic::new(self, chat_id)
    }

    /// Use this method to revoke the current token of a managed bot and generate a new one. Returns the new
    /// token as String on success.
    pub fn replace_managed_bot_token(&self, user_id: i64) -> ReplaceManagedBotToken<'_> {
        ReplaceManagedBotToken::new(self, user_id)
    }

    /// Use this method to replace an existing sticker in a sticker set with a new one. The method is
    /// equivalent to calling deleteStickerFromSet, then addStickerToSet, then setStickerPositionInSet.
    /// Returns True on success.
    pub fn replace_sticker_in_set(
        &self,
        user_id: i64,
        name: impl Into<String>,
        old_sticker: impl Into<String>,
        sticker: InputSticker,
    ) -> ReplaceStickerInSet<'_> {
        ReplaceStickerInSet::new(self, user_id, name, old_sticker, sticker)
    }

    /// Reposts a story on behalf of a business account from another business account. Both business
    /// accounts must be managed by the same bot, and the story on the source account must have been posted
    /// (or reposted) by the bot. Requires the can_manage_stories business bot right for both business
    /// accounts. Returns Story on success.
    pub fn repost_story(
        &self,
        business_connection_id: impl Into<String>,
        from_chat_id: i64,
        from_story_id: i64,
        active_period: i64,
    ) -> RepostStory<'_> {
        RepostStory::new(
            self,
            business_connection_id,
            from_chat_id,
            from_story_id,
            active_period,
        )
    }

    /// Use this method to restrict a user in a supergroup. The bot must be an administrator in the
    /// supergroup for this to work and must have the appropriate administrator rights. Pass True for all
    /// permissions to lift restrictions from a user. Returns True on success.
    pub fn restrict_chat_member(
        &self,
        chat_id: impl Into<ChatId>,
        user_id: i64,
        permissions: ChatPermissions,
    ) -> RestrictChatMember<'_> {
        RestrictChatMember::new(self, chat_id, user_id, permissions)
    }

    /// Use this method to revoke an invite link created by the bot. If the primary link is revoked, a new
    /// link is automatically generated. The bot must be an administrator in the chat for this to work and
    /// must have the appropriate administrator rights. Returns the revoked invite link as ChatInviteLink
    /// object.
    pub fn revoke_chat_invite_link(
        &self,
        chat_id: impl Into<ChatId>,
        invite_link: impl Into<String>,
    ) -> RevokeChatInviteLink<'_> {
        RevokeChatInviteLink::new(self, chat_id, invite_link)
    }

    /// Stores a message that can be sent by a user of a Mini App. Returns a PreparedInlineMessage object.
    pub fn save_prepared_inline_message(
        &self,
        user_id: i64,
        result: InlineQueryResult,
    ) -> SavePreparedInlineMessage<'_> {
        SavePreparedInlineMessage::new(self, user_id, result)
    }

    /// Stores a keyboard button that can be used by a user within a Mini App. Returns a
    /// PreparedKeyboardButton object.
    pub fn save_prepared_keyboard_button(
        &self,
        user_id: i64,
        button: KeyboardButton,
    ) -> SavePreparedKeyboardButton<'_> {
        SavePreparedKeyboardButton::new(self, user_id, button)
    }

    /// Use this method to send animation files (GIF or H.264/MPEG-4 AVC video without sound). On success,
    /// the sent Message is returned. Bots can currently send animation files of up to 50 MB in size, this
    /// limit may be changed in the future.
    pub fn send_animation(
        &self,
        chat_id: impl Into<ChatId>,
        animation: InputFile,
    ) -> SendAnimation<'_> {
        SendAnimation::new(self, chat_id, animation)
    }

    /// Use this method to send audio files, if you want Telegram clients to display them in the music
    /// player. Your audio must be in the .MP3 or .M4A format. On success, the sent Message is returned.
    /// Bots can currently send audio files of up to 50 MB in size, this limit may be changed in the future.
    /// For sending voice messages, use the sendVoice method instead.
    pub fn send_audio(&self, chat_id: impl Into<ChatId>, audio: InputFile) -> SendAudio<'_> {
        SendAudio::new(self, chat_id, audio)
    }

    /// Use this method when you need to tell the user that something is happening on the bot's side. The
    /// status is set for 5 seconds or less (when a message arrives from your bot, Telegram clients clear
    /// its typing status). Returns True on success. We only recommend using this method when a response
    /// from the bot will take a noticeable amount of time to arrive.
    pub fn send_chat_action(
        &self,
        chat_id: impl Into<ChatId>,
        action: impl Into<String>,
    ) -> SendChatAction<'_> {
        SendChatAction::new(self, chat_id, action)
    }

    /// Use this method to process a received chat join request query by showing a Mini App to the user
    /// before deciding the outcome. Call answerChatJoinRequestQuery to resolve the join request query based
    /// on the user interaction with the Mini App. Returns True on success.
    pub fn send_chat_join_request_web_app(
        &self,
        chat_join_request_query_id: impl Into<String>,
        web_app_url: impl Into<String>,
    ) -> SendChatJoinRequestWebApp<'_> {
        SendChatJoinRequestWebApp::new(self, chat_join_request_query_id, web_app_url)
    }

    /// Use this method to send a checklist on behalf of a connected business account. On success, the sent
    /// Message is returned.
    pub fn send_checklist(
        &self,
        business_connection_id: impl Into<String>,
        chat_id: impl Into<ChatId>,
        checklist: InputChecklist,
    ) -> SendChecklist<'_> {
        SendChecklist::new(self, business_connection_id, chat_id, checklist)
    }

    /// Use this method to send phone contacts. On success, the sent Message is returned.
    pub fn send_contact(
        &self,
        chat_id: impl Into<ChatId>,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> SendContact<'_> {
        SendContact::new(self, chat_id, phone_number, first_name)
    }

    /// Use this method to send an animated emoji that will display a random value. On success, the sent
    /// Message is returned.
    pub fn send_dice(&self, chat_id: impl Into<ChatId>) -> SendDice<'_> {
        SendDice::new(self, chat_id)
    }

    /// Use this method to send general files. On success, the sent Message is returned. Bots can currently
    /// send files of any type of up to 50 MB in size, this limit may be changed in the future.
    pub fn send_document(
        &self,
        chat_id: impl Into<ChatId>,
        document: InputFile,
    ) -> SendDocument<'_> {
        SendDocument::new(self, chat_id, document)
    }

    /// Use this method to send a game. On success, the sent Message is returned.
    pub fn send_game(
        &self,
        chat_id: impl Into<ChatId>,
        game_short_name: impl Into<String>,
    ) -> SendGame<'_> {
        SendGame::new(self, chat_id, game_short_name)
    }

    /// Sends a gift to the given user or channel chat. The gift can't be converted to Telegram Stars by the
    /// receiver. Returns True on success.
    pub fn send_gift(
        &self,
        chat_id: impl Into<ChatId>,
        gift_id: impl Into<String>,
    ) -> SendGift<'_> {
        SendGift::new(self, chat_id, gift_id)
    }

    /// Use this method to send invoices. On success, the sent Message is returned.
    pub fn send_invoice(
        &self,
        chat_id: impl Into<ChatId>,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: Vec<LabeledPrice>,
    ) -> SendInvoice<'_> {
        SendInvoice::new(self, chat_id, title, description, payload, currency, prices)
    }

    /// Use this method to send live photos. On success, the sent Message is returned.
    pub fn send_live_photo(
        &self,
        chat_id: impl Into<ChatId>,
        live_photo: InputFile,
        photo: InputFile,
    ) -> SendLivePhoto<'_> {
        SendLivePhoto::new(self, chat_id, live_photo, photo)
    }

    /// Use this method to send point on the map. On success, the sent Message is returned.
    pub fn send_location(
        &self,
        chat_id: impl Into<ChatId>,
        latitude: f64,
        longitude: f64,
    ) -> SendLocation<'_> {
        SendLocation::new(self, chat_id, latitude, longitude)
    }

    /// Use this method to send a group of photos, live photos, videos, documents or audios as an album.
    /// Documents and audio files can be only grouped in an album with messages of the same type. On
    /// success, an Array of Message objects that were sent is returned.
    pub fn send_media_group(
        &self,
        chat_id: impl Into<ChatId>,
        media: Vec<InputMedia>,
    ) -> SendMediaGroup<'_> {
        SendMediaGroup::new(self, chat_id, media)
    }

    /// Use this method to send text messages. On success, the sent Message is returned.
    pub fn send_message(
        &self,
        chat_id: impl Into<ChatId>,
        text: impl Into<String>,
    ) -> SendMessage<'_> {
        SendMessage::new(self, chat_id, text)
    }

    /// Use this method to stream a partial message to a user while the message is being generated. Note
    /// that the streamed draft is ephemeral and acts as a temporary 30-second preview - once the output is
    /// finalized, you must call sendMessage with the complete message to persist it in the user's chat.
    /// Returns True on success.
    pub fn send_message_draft(&self, chat_id: i64, draft_id: i64) -> SendMessageDraft<'_> {
        SendMessageDraft::new(self, chat_id, draft_id)
    }

    /// Use this method to send paid media. On success, the sent Message is returned.
    pub fn send_paid_media(
        &self,
        chat_id: impl Into<ChatId>,
        star_count: i64,
        media: Vec<InputPaidMedia>,
    ) -> SendPaidMedia<'_> {
        SendPaidMedia::new(self, chat_id, star_count, media)
    }

    /// Use this method to send photos. On success, the sent Message is returned.
    pub fn send_photo(&self, chat_id: impl Into<ChatId>, photo: InputFile) -> SendPhoto<'_> {
        SendPhoto::new(self, chat_id, photo)
    }

    /// Use this method to send a native poll. On success, the sent Message is returned.
    pub fn send_poll(
        &self,
        chat_id: impl Into<ChatId>,
        question: impl Into<String>,
        options: Vec<InputPollOption>,
    ) -> SendPoll<'_> {
        SendPoll::new(self, chat_id, question, options)
    }

    /// Use this method to send rich messages. If the message contains a block with a media element, then
    /// the bot must have the right to send the media to the chat. On success, the sent Message is returned.
    pub fn send_rich_message(
        &self,
        chat_id: impl Into<ChatId>,
        rich_message: InputRichMessage,
    ) -> SendRichMessage<'_> {
        SendRichMessage::new(self, chat_id, rich_message)
    }

    /// Use this method to stream a partial rich message to a user while the message is being generated.
    /// Note that the streamed draft is ephemeral and acts as a temporary 30-second preview - once the
    /// output is finalized, you must call sendRichMessage with the complete message to persist it in the
    /// user's chat. Returns True on success.
    pub fn send_rich_message_draft(
        &self,
        chat_id: i64,
        draft_id: i64,
        rich_message: InputRichMessage,
    ) -> SendRichMessageDraft<'_> {
        SendRichMessageDraft::new(self, chat_id, draft_id, rich_message)
    }

    /// Use this method to send again a shared widget created by the bot. Currently, in the production
    /// environment, widgets can be sent only to private chats, and sent widgets automatically have
    /// protected content and therefore can't be forwarded. On success, the sent Message is returned.
    pub fn send_shared_widget(
        &self,
        chat_id: impl Into<ChatId>,
        widget_id: impl Into<String>,
    ) -> SendSharedWidget<'_> {
        SendSharedWidget::new(self, chat_id, widget_id)
    }

    /// Use this method to send static .WEBP, animated .TGS, or video .WEBM stickers. On success, the sent
    /// Message is returned.
    pub fn send_sticker(&self, chat_id: impl Into<ChatId>, sticker: InputFile) -> SendSticker<'_> {
        SendSticker::new(self, chat_id, sticker)
    }

    /// Use this method to send information about a venue. On success, the sent Message is returned.
    pub fn send_venue(
        &self,
        chat_id: impl Into<ChatId>,
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> SendVenue<'_> {
        SendVenue::new(self, chat_id, latitude, longitude, title, address)
    }

    /// Use this method to send video files, Telegram clients support MPEG4 videos (other formats may be
    /// sent as Document). On success, the sent Message is returned. Bots can currently send video files of
    /// up to 50 MB in size, this limit may be changed in the future.
    pub fn send_video(&self, chat_id: impl Into<ChatId>, video: InputFile) -> SendVideo<'_> {
        SendVideo::new(self, chat_id, video)
    }

    /// Use this method to send a rounded square MPEG4 video of up to 1 minute long. On success, the sent
    /// Message is returned.
    pub fn send_video_note(
        &self,
        chat_id: impl Into<ChatId>,
        video_note: InputFile,
    ) -> SendVideoNote<'_> {
        SendVideoNote::new(self, chat_id, video_note)
    }

    /// Use this method to send audio files, if you want Telegram clients to display the file as a playable
    /// voice message. For this to work, your audio must be in an .OGG file encoded with OPUS, or in .MP3
    /// format, or in .M4A format (other formats may be sent as Audio or Document). On success, the sent
    /// Message is returned. Bots can currently send voice messages of up to 50 MB in size, this limit may
    /// be changed in the future.
    pub fn send_voice(&self, chat_id: impl Into<ChatId>, voice: InputFile) -> SendVoice<'_> {
        SendVoice::new(self, chat_id, voice)
    }

    /// Use this method to send a message with an HTML widget. Currently, in the production environment,
    /// widgets can be sent only to private chats, and sent widgets automatically have protected content and
    /// therefore can't be forwarded. On success, the sent Message is returned.
    pub fn send_widget(
        &self,
        chat_id: impl Into<ChatId>,
        html: impl Into<String>,
    ) -> SendWidget<'_> {
        SendWidget::new(self, chat_id, html)
    }

    /// Changes the bio of a managed business account. Requires the can_change_bio business bot right.
    /// Returns True on success.
    pub fn set_business_account_bio(
        &self,
        business_connection_id: impl Into<String>,
    ) -> SetBusinessAccountBio<'_> {
        SetBusinessAccountBio::new(self, business_connection_id)
    }

    /// Changes the privacy settings pertaining to incoming gifts in a managed business account. Requires
    /// the can_change_gift_settings business bot right. Returns True on success.
    pub fn set_business_account_gift_settings(
        &self,
        business_connection_id: impl Into<String>,
        show_gift_button: bool,
        accepted_gift_types: AcceptedGiftTypes,
    ) -> SetBusinessAccountGiftSettings<'_> {
        SetBusinessAccountGiftSettings::new(
            self,
            business_connection_id,
            show_gift_button,
            accepted_gift_types,
        )
    }

    /// Changes the first and last name of a managed business account. Requires the can_change_name business
    /// bot right. Returns True on success.
    pub fn set_business_account_name(
        &self,
        business_connection_id: impl Into<String>,
        first_name: impl Into<String>,
    ) -> SetBusinessAccountName<'_> {
        SetBusinessAccountName::new(self, business_connection_id, first_name)
    }

    /// Changes the profile photo of a managed business account. Requires the can_edit_profile_photo
    /// business bot right. Returns True on success.
    pub fn set_business_account_profile_photo(
        &self,
        business_connection_id: impl Into<String>,
        photo: InputProfilePhoto,
    ) -> SetBusinessAccountProfilePhoto<'_> {
        SetBusinessAccountProfilePhoto::new(self, business_connection_id, photo)
    }

    /// Changes the username of a managed business account. Requires the can_change_username business bot
    /// right. Returns True on success.
    pub fn set_business_account_username(
        &self,
        business_connection_id: impl Into<String>,
    ) -> SetBusinessAccountUsername<'_> {
        SetBusinessAccountUsername::new(self, business_connection_id)
    }

    /// Use this method to set a custom title for an administrator in a supergroup promoted by the bot.
    /// Returns True on success.
    pub fn set_chat_administrator_custom_title(
        &self,
        chat_id: impl Into<ChatId>,
        user_id: i64,
        custom_title: impl Into<String>,
    ) -> SetChatAdministratorCustomTitle<'_> {
        SetChatAdministratorCustomTitle::new(self, chat_id, user_id, custom_title)
    }

    /// Use this method to change the description of a group, a supergroup or a channel. The bot must be an
    /// administrator in the chat for this to work and must have the appropriate administrator rights.
    /// Returns True on success.
    pub fn set_chat_description(&self, chat_id: impl Into<ChatId>) -> SetChatDescription<'_> {
        SetChatDescription::new(self, chat_id)
    }

    /// Use this method to set a tag for a regular member in a group or a supergroup. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_tags administrator right.
    /// Returns True on success.
    pub fn set_chat_member_tag(
        &self,
        chat_id: impl Into<ChatId>,
        user_id: i64,
    ) -> SetChatMemberTag<'_> {
        SetChatMemberTag::new(self, chat_id, user_id)
    }

    /// Use this method to change the bot's menu button in a private chat, or the default menu button.
    /// Returns True on success.
    pub fn set_chat_menu_button(&self) -> SetChatMenuButton<'_> {
        SetChatMenuButton::new(self)
    }

    /// Use this method to set default chat permissions for all members. The bot must be an administrator in
    /// the group or a supergroup for this to work and must have the can_restrict_members administrator
    /// rights. Returns True on success.
    pub fn set_chat_permissions(
        &self,
        chat_id: impl Into<ChatId>,
        permissions: ChatPermissions,
    ) -> SetChatPermissions<'_> {
        SetChatPermissions::new(self, chat_id, permissions)
    }

    /// Use this method to set a new profile photo for the chat. Photos can't be changed for private chats.
    /// The bot must be an administrator in the chat for this to work and must have the appropriate
    /// administrator rights. Returns True on success.
    pub fn set_chat_photo(&self, chat_id: impl Into<ChatId>, photo: InputFile) -> SetChatPhoto<'_> {
        SetChatPhoto::new(self, chat_id, photo)
    }

    /// Use this method to set a new group sticker set for a supergroup. The bot must be an administrator in
    /// the chat for this to work and must have the appropriate administrator rights. Use the field
    /// can_set_sticker_set optionally returned in getChat requests to check if the bot can use this method.
    /// Returns True on success.
    pub fn set_chat_sticker_set(
        &self,
        chat_id: impl Into<ChatId>,
        sticker_set_name: impl Into<String>,
    ) -> SetChatStickerSet<'_> {
        SetChatStickerSet::new(self, chat_id, sticker_set_name)
    }

    /// Use this method to change the title of a chat. Titles can't be changed for private chats. The bot
    /// must be an administrator in the chat for this to work and must have the appropriate administrator
    /// rights. Returns True on success.
    pub fn set_chat_title(
        &self,
        chat_id: impl Into<ChatId>,
        title: impl Into<String>,
    ) -> SetChatTitle<'_> {
        SetChatTitle::new(self, chat_id, title)
    }

    /// Use this method to set the thumbnail of a custom emoji sticker set. Returns True on success.
    pub fn set_custom_emoji_sticker_set_thumbnail(
        &self,
        name: impl Into<String>,
    ) -> SetCustomEmojiStickerSetThumbnail<'_> {
        SetCustomEmojiStickerSetThumbnail::new(self, name)
    }

    /// Use this method to set the score of the specified user in a game message. On success, if the message
    /// is not an inline message, the Message is returned, otherwise True is returned. Returns an error, if
    /// the new score is not greater than the user's current score in the chat and force is False.
    pub fn set_game_score(&self, user_id: i64, score: i64) -> SetGameScore<'_> {
        SetGameScore::new(self, user_id, score)
    }

    /// Use this method to change the access settings of a managed bot. Returns True on success.
    pub fn set_managed_bot_access_settings(
        &self,
        user_id: i64,
        is_access_restricted: bool,
    ) -> SetManagedBotAccessSettings<'_> {
        SetManagedBotAccessSettings::new(self, user_id, is_access_restricted)
    }

    /// Use this method to change the chosen reactions on a message. Service messages of some types can't be
    /// reacted to. Automatically forwarded messages from a channel to its discussion group have the same
    /// available reactions as messages in the channel. Bots can't use paid reactions. Returns True on
    /// success.
    pub fn set_message_reaction(
        &self,
        chat_id: impl Into<ChatId>,
        message_id: i64,
    ) -> SetMessageReaction<'_> {
        SetMessageReaction::new(self, chat_id, message_id)
    }

    /// Use this method to change the list of the bot's commands. See this manual for more details about bot
    /// commands. Returns True on success.
    pub fn set_my_commands(&self, commands: Vec<BotCommand>) -> SetMyCommands<'_> {
        SetMyCommands::new(self, commands)
    }

    /// Use this method to change the default administrator rights requested by the bot when it's added as
    /// an administrator to groups or channels. These rights will be suggested to users, but they are free
    /// to modify the list before adding the bot. Returns True on success.
    pub fn set_my_default_administrator_rights(&self) -> SetMyDefaultAdministratorRights<'_> {
        SetMyDefaultAdministratorRights::new(self)
    }

    /// Use this method to change the bot's description, which is shown in the chat with the bot if the chat
    /// is empty. Returns True on success.
    pub fn set_my_description(&self) -> SetMyDescription<'_> {
        SetMyDescription::new(self)
    }

    /// Use this method to change the bot's name. Returns True on success.
    pub fn set_my_name(&self) -> SetMyName<'_> {
        SetMyName::new(self)
    }

    /// Changes the profile photo of the bot. Returns True on success.
    pub fn set_my_profile_photo(&self, photo: InputProfilePhoto) -> SetMyProfilePhoto<'_> {
        SetMyProfilePhoto::new(self, photo)
    }

    /// Use this method to change settings of the bot. Settings that aren't specified remain unchanged.
    /// Returns True on success.
    pub fn set_my_settings(&self) -> SetMySettings<'_> {
        SetMySettings::new(self)
    }

    /// Use this method to change the bot's short description, which is shown on the bot's profile page and
    /// is sent together with the link when users share the bot. Returns True on success.
    pub fn set_my_short_description(&self) -> SetMyShortDescription<'_> {
        SetMyShortDescription::new(self)
    }

    /// Informs a user that some of the Telegram Passport elements they provided contains errors. The user
    /// will not be able to re-submit their Passport to you until the errors are fixed (the contents of the
    /// field for which you returned the error must change). Returns True on success. Use this if the data
    /// submitted by the user doesn't satisfy the standards your service requires for any reason. For
    /// example, if a birthday date seems invalid, a submitted document is blurry, a scan shows evidence of
    /// tampering, etc. Supply some details in the error message to make sure the user knows how to correct
    /// the issues.
    pub fn set_passport_data_errors(
        &self,
        user_id: i64,
        errors: Vec<PassportElementError>,
    ) -> SetPassportDataErrors<'_> {
        SetPassportDataErrors::new(self, user_id, errors)
    }

    /// Use this method to change the list of emoji assigned to a regular or custom emoji sticker. The
    /// sticker must belong to a sticker set created by the bot. Returns True on success.
    pub fn set_sticker_emoji_list(
        &self,
        sticker: impl Into<String>,
        emoji_list: Vec<String>,
    ) -> SetStickerEmojiList<'_> {
        SetStickerEmojiList::new(self, sticker, emoji_list)
    }

    /// Use this method to change search keywords assigned to a regular or custom emoji sticker. The sticker
    /// must belong to a sticker set created by the bot. Returns True on success.
    pub fn set_sticker_keywords(&self, sticker: impl Into<String>) -> SetStickerKeywords<'_> {
        SetStickerKeywords::new(self, sticker)
    }

    /// Use this method to change the mask position of a mask sticker. The sticker must belong to a sticker
    /// set that was created by the bot. Returns True on success.
    pub fn set_sticker_mask_position(
        &self,
        sticker: impl Into<String>,
    ) -> SetStickerMaskPosition<'_> {
        SetStickerMaskPosition::new(self, sticker)
    }

    /// Use this method to move a sticker in a set created by the bot to a specific position. Returns True
    /// on success.
    pub fn set_sticker_position_in_set(
        &self,
        sticker: impl Into<String>,
        position: i64,
    ) -> SetStickerPositionInSet<'_> {
        SetStickerPositionInSet::new(self, sticker, position)
    }

    /// Use this method to set the thumbnail of a regular or mask sticker set. The format of the thumbnail
    /// file must match the format of the stickers in the set. Returns True on success.
    pub fn set_sticker_set_thumbnail(
        &self,
        name: impl Into<String>,
        user_id: i64,
        format: impl Into<String>,
    ) -> SetStickerSetThumbnail<'_> {
        SetStickerSetThumbnail::new(self, name, user_id, format)
    }

    /// Use this method to set the title of a created sticker set. Returns True on success.
    pub fn set_sticker_set_title(
        &self,
        name: impl Into<String>,
        title: impl Into<String>,
    ) -> SetStickerSetTitle<'_> {
        SetStickerSetTitle::new(self, name, title)
    }

    /// Changes the emoji status for a given user that previously allowed the bot to manage their emoji
    /// status via the Mini App method requestEmojiStatusAccess. Returns True on success.
    pub fn set_user_emoji_status(&self, user_id: i64) -> SetUserEmojiStatus<'_> {
        SetUserEmojiStatus::new(self, user_id)
    }

    /// Use this method to specify a URL and receive incoming updates via an outgoing webhook. Whenever
    /// there is an update for the bot, we will send an HTTPS POST request to the specified URL, containing
    /// a JSON-serialized Update. In case of an unsuccessful request (a request with response HTTP status
    /// code different from 2XY), we will repeat the request and give up after a reasonable amount of
    /// attempts. Returns True on success. If you'd like to make sure that the webhook was set by you, you
    /// can specify secret data in the parameter secret_token. If specified, the request will contain a
    /// header "X-Telegram-Bot-Api-Secret-Token" with the secret token as content.
    pub fn set_webhook(&self, url: impl Into<String>) -> SetWebhook<'_> {
        SetWebhook::new(self, url)
    }

    /// Use this method to stop updating a live location message before live_period expires. On success, if
    /// the message is not an inline message, the edited Message is returned, otherwise True is returned.
    pub fn stop_message_live_location(&self) -> StopMessageLiveLocation<'_> {
        StopMessageLiveLocation::new(self)
    }

    /// Use this method to stop a poll which was sent by the bot. On success, the stopped Poll is returned.
    pub fn stop_poll(&self, chat_id: impl Into<ChatId>, message_id: i64) -> StopPoll<'_> {
        StopPoll::new(self, chat_id, message_id)
    }

    /// Transfers Telegram Stars from the business account balance to the bot's balance. Requires the
    /// can_transfer_stars business bot right. Returns True on success.
    pub fn transfer_business_account_stars(
        &self,
        business_connection_id: impl Into<String>,
        star_count: i64,
    ) -> TransferBusinessAccountStars<'_> {
        TransferBusinessAccountStars::new(self, business_connection_id, star_count)
    }

    /// Transfers an owned unique gift to another user. Requires the can_transfer_and_upgrade_gifts business
    /// bot right. Requires can_transfer_stars business bot right if the transfer is paid. Returns True on
    /// success.
    pub fn transfer_gift(
        &self,
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
        new_owner_chat_id: i64,
    ) -> TransferGift<'_> {
        TransferGift::new(
            self,
            business_connection_id,
            owned_gift_id,
            new_owner_chat_id,
        )
    }

    /// Use this method to unban a previously banned user in a supergroup or channel. The user will not
    /// return to the group or channel automatically, but will be able to join via link, etc. The bot must
    /// be an administrator for this to work. By default, this method guarantees that after the call the
    /// user is not a member of the chat, but will be able to join it. So if the user is a member of the
    /// chat they will also be removed from the chat. If you don't want this, use the parameter
    /// only_if_banned. Returns True on success.
    pub fn unban_chat_member(
        &self,
        chat_id: impl Into<ChatId>,
        user_id: i64,
    ) -> UnbanChatMember<'_> {
        UnbanChatMember::new(self, chat_id, user_id)
    }

    /// Use this method to unban a previously banned channel chat in a supergroup or channel. The bot must
    /// be an administrator for this to work and must have the appropriate administrator rights. Returns
    /// True on success.
    pub fn unban_chat_sender_chat(
        &self,
        chat_id: impl Into<ChatId>,
        sender_chat_id: i64,
    ) -> UnbanChatSenderChat<'_> {
        UnbanChatSenderChat::new(self, chat_id, sender_chat_id)
    }

    /// Use this method to unhide the 'General' topic in a forum supergroup chat. The bot must be an
    /// administrator in the chat for this to work and must have the can_manage_topics administrator rights.
    /// Returns True on success.
    pub fn unhide_general_forum_topic(
        &self,
        chat_id: impl Into<ChatId>,
    ) -> UnhideGeneralForumTopic<'_> {
        UnhideGeneralForumTopic::new(self, chat_id)
    }

    /// Use this method to clear the list of pinned messages in a chat. In private chats and channel direct
    /// messages chats, no additional rights are required to unpin all pinned messages. Conversely, the bot
    /// must be an administrator with the 'can_pin_messages' right or the 'can_edit_messages' right to unpin
    /// all pinned messages in groups and channels respectively. Returns True on success.
    pub fn unpin_all_chat_messages(&self, chat_id: impl Into<ChatId>) -> UnpinAllChatMessages<'_> {
        UnpinAllChatMessages::new(self, chat_id)
    }

    /// Use this method to clear the list of pinned messages in a forum topic in a forum supergroup chat or
    /// a private chat with a user. In the case of a supergroup chat the bot must be an administrator in the
    /// chat for this to work and must have the can_pin_messages administrator right in the supergroup.
    /// Returns True on success.
    pub fn unpin_all_forum_topic_messages(
        &self,
        chat_id: impl Into<ChatId>,
        message_thread_id: i64,
    ) -> UnpinAllForumTopicMessages<'_> {
        UnpinAllForumTopicMessages::new(self, chat_id, message_thread_id)
    }

    /// Use this method to clear the list of pinned messages in a General forum topic. The bot must be an
    /// administrator in the chat for this to work and must have the can_pin_messages administrator right in
    /// the supergroup. Returns True on success.
    pub fn unpin_all_general_forum_topic_messages(
        &self,
        chat_id: impl Into<ChatId>,
    ) -> UnpinAllGeneralForumTopicMessages<'_> {
        UnpinAllGeneralForumTopicMessages::new(self, chat_id)
    }

    /// Use this method to remove a message from the list of pinned messages in a chat. In private chats and
    /// channel direct messages chats, all messages can be unpinned. Conversely, the bot must be an
    /// administrator with the 'can_pin_messages' right or the 'can_edit_messages' right to unpin messages
    /// in groups and channels respectively. Returns True on success.
    pub fn unpin_chat_message(&self, chat_id: impl Into<ChatId>) -> UnpinChatMessage<'_> {
        UnpinChatMessage::new(self, chat_id)
    }

    /// Upgrades a given regular gift to a unique gift. Requires the can_transfer_and_upgrade_gifts business
    /// bot right. Additionally requires the can_transfer_stars business bot right if the upgrade is paid.
    /// Returns True on success.
    pub fn upgrade_gift(
        &self,
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> UpgradeGift<'_> {
        UpgradeGift::new(self, business_connection_id, owned_gift_id)
    }

    /// Use this method to upload a file with a sticker for later use in the createNewStickerSet,
    /// addStickerToSet, or replaceStickerInSet methods (the file can be used multiple times). Returns the
    /// uploaded File on success.
    pub fn upload_sticker_file(
        &self,
        user_id: i64,
        sticker: InputFile,
        sticker_format: impl Into<String>,
    ) -> UploadStickerFile<'_> {
        UploadStickerFile::new(self, user_id, sticker, sticker_format)
    }

    /// Verifies a chat on behalf of the organization which is represented by the bot. Returns True on
    /// success.
    pub fn verify_chat(&self, chat_id: impl Into<ChatId>) -> VerifyChat<'_> {
        VerifyChat::new(self, chat_id)
    }

    /// Verifies a user on behalf of the organization which is represented by the bot. Returns True on
    /// success.
    pub fn verify_user(&self, user_id: i64) -> VerifyUser<'_> {
        VerifyUser::new(self, user_id)
    }
}
