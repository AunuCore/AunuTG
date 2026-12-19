//! Hand-written convenience helpers on top of the generated Bot API types.

#[allow(clippy::wildcard_imports)]
use crate::methods::*;
#[allow(clippy::wildcard_imports)]
use crate::types::*;

impl User {
    /// Display name: first name plus last name when present.
    pub fn full_name(&self) -> String {
        match &self.last_name {
            Some(last) if !last.is_empty() => format!("{} {}", self.first_name, last),
            _ => self.first_name.clone(),
        }
    }
}

impl Chat {
    pub fn is_group(&self) -> bool {
        self.type_ == "group" || self.type_ == "supergroup"
    }

    pub fn is_private(&self) -> bool {
        self.type_ == "private"
    }
}

impl Message {
    /// Message text, falling back to the media caption.
    pub fn text_or_caption(&self) -> Option<&str> {
        self.text.as_deref().or(self.caption.as_deref())
    }

    /// Parses a bot command from the text: `/ping@MyBot hello` → `("ping", "hello")`.
    pub fn command(&self) -> Option<(&str, &str)> {
        let text = self.text_or_caption()?.trim_start();
        let rest = text.strip_prefix('/')?;
        let (raw_name, args) = match rest.find(char::is_whitespace) {
            Some(index) => (&rest[..index], rest[index..].trim_start()),
            None => (rest, ""),
        };
        let name = raw_name.split('@').next().unwrap_or(raw_name);
        if name.is_empty() {
            return None;
        }
        Some((name, args))
    }

    /// True when the message text starts with a `/command`.
    pub fn is_command(&self) -> bool {
        self.command().is_some()
    }
}

/// The kind of an [`Update`], for quick matching.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateKind {
    Message,
    EditedMessage,
    ChannelPost,
    EditedChannelPost,
    BusinessConnection,
    BusinessMessage,
    EditedBusinessMessage,
    DeletedBusinessMessages,
    GuestMessage,
    MessageReaction,
    MessageReactionCount,
    InlineQuery,
    ChosenInlineResult,
    CallbackQuery,
    WidgetQuery,
    SharedWidgetQuery,
    ShippingQuery,
    PreCheckoutQuery,
    PurchasedPaidMedia,
    Poll,
    PollAnswer,
    MyChatMember,
    ChatMember,
    ChatJoinRequest,
    ChatBoost,
    RemovedChatBoost,
    ManagedBot,
    Subscription,
    StoppedMessageGeneration,
    Unknown,
}

impl Update {
    pub fn kind(&self) -> UpdateKind {
        if self.message.is_some() {
            UpdateKind::Message
        } else if self.edited_message.is_some() {
            UpdateKind::EditedMessage
        } else if self.channel_post.is_some() {
            UpdateKind::ChannelPost
        } else if self.edited_channel_post.is_some() {
            UpdateKind::EditedChannelPost
        } else if self.business_connection.is_some() {
            UpdateKind::BusinessConnection
        } else if self.business_message.is_some() {
            UpdateKind::BusinessMessage
        } else if self.edited_business_message.is_some() {
            UpdateKind::EditedBusinessMessage
        } else if self.deleted_business_messages.is_some() {
            UpdateKind::DeletedBusinessMessages
        } else if self.guest_message.is_some() {
            UpdateKind::GuestMessage
        } else if self.message_reaction.is_some() {
            UpdateKind::MessageReaction
        } else if self.message_reaction_count.is_some() {
            UpdateKind::MessageReactionCount
        } else if self.inline_query.is_some() {
            UpdateKind::InlineQuery
        } else if self.chosen_inline_result.is_some() {
            UpdateKind::ChosenInlineResult
        } else if self.callback_query.is_some() {
            UpdateKind::CallbackQuery
        } else if self.widget_query.is_some() {
            UpdateKind::WidgetQuery
        } else if self.shared_widget_query.is_some() {
            UpdateKind::SharedWidgetQuery
        } else if self.shipping_query.is_some() {
            UpdateKind::ShippingQuery
        } else if self.pre_checkout_query.is_some() {
            UpdateKind::PreCheckoutQuery
        } else if self.purchased_paid_media.is_some() {
            UpdateKind::PurchasedPaidMedia
        } else if self.poll.is_some() {
            UpdateKind::Poll
        } else if self.poll_answer.is_some() {
            UpdateKind::PollAnswer
        } else if self.my_chat_member.is_some() {
            UpdateKind::MyChatMember
        } else if self.chat_member.is_some() {
            UpdateKind::ChatMember
        } else if self.chat_join_request.is_some() {
            UpdateKind::ChatJoinRequest
        } else if self.chat_boost.is_some() {
            UpdateKind::ChatBoost
        } else if self.removed_chat_boost.is_some() {
            UpdateKind::RemovedChatBoost
        } else if self.managed_bot.is_some() {
            UpdateKind::ManagedBot
        } else if self.subscription.is_some() {
            UpdateKind::Subscription
        } else if self.stopped_message_generation.is_some() {
            UpdateKind::StoppedMessageGeneration
        } else {
            UpdateKind::Unknown
        }
    }

    /// The message carried by this update, if any (including callback queries).
    pub fn effective_message(&self) -> Option<&Message> {
        self.message
            .as_deref()
            .or(self.edited_message.as_deref())
            .or(self.channel_post.as_deref())
            .or(self.edited_channel_post.as_deref())
            .or(self.business_message.as_deref())
            .or(self.edited_business_message.as_deref())
            .or(self.guest_message.as_deref())
            .or_else(|| {
                match self
                    .callback_query
                    .as_ref()
                    .and_then(|q| q.message.as_ref())
                {
                    Some(MaybeInaccessibleMessage::Message(message)) => {
                        Some(message.as_ref() as &Message)
                    }
                    _ => None,
                }
            })
    }
}

impl ChatMember {
    pub fn user(&self) -> &User {
        match self {
            ChatMember::Creator { user, .. }
            | ChatMember::Administrator { user, .. }
            | ChatMember::Member { user, .. }
            | ChatMember::Restricted { user, .. }
            | ChatMember::Left { user }
            | ChatMember::Kicked { user, .. } => user,
        }
    }

    /// True for creators and administrators.
    pub fn is_admin(&self) -> bool {
        matches!(
            self,
            ChatMember::Creator { .. } | ChatMember::Administrator { .. }
        )
    }
}

impl InlineKeyboardButton {
    /// A button that sends a callback query with `data` (1–64 bytes).
    pub fn callback(text: impl Into<String>, data: impl Into<String>) -> Self {
        let mut button = Self::new(text.into());
        button.callback_data = Some(data.into());
        button
    }

    /// A button that opens a URL.
    pub fn url(text: impl Into<String>, url: impl Into<String>) -> Self {
        let mut button = Self::new(text.into());
        button.url = Some(url.into());
        button
    }

    /// A button that opens a Web App.
    pub fn web_app(text: impl Into<String>, url: impl Into<String>) -> Self {
        let mut button = Self::new(text.into());
        button.web_app = Some(WebAppInfo { url: url.into() });
        button
    }
}

impl InlineKeyboardMarkup {
    /// A single row of buttons.
    pub fn row(buttons: Vec<InlineKeyboardButton>) -> Self {
        Self::new(vec![buttons])
    }
}

impl LinkPreviewOptions {
    pub fn disabled() -> Self {
        let mut options = Self::new();
        options.is_disabled = Some(true);
        options
    }
}

impl ReactionType {
    pub fn emoji(emoji: impl Into<String>) -> Self {
        ReactionType::Emoji {
            emoji: emoji.into(),
        }
    }
}

macro_rules! reply_to_impl {
	($($builder:ident),+ $(,)?) => {
		$(
			impl $builder<'_> {
				/// Quote-replies to the given message.
				pub fn reply_to(self, message_id: i64) -> Self {
					{
					let mut params = ReplyParameters::new();
					params.message_id = Some(message_id);
					self.reply_parameters(params)
				}
				}
			}
		)+
	};
}

reply_to_impl!(
    SendMessage,
    SendPhoto,
    SendLivePhoto,
    SendAudio,
    SendDocument,
    SendVideo,
    SendAnimation,
    SendVoice,
    SendVideoNote,
    SendMediaGroup,
    SendLocation,
    SendVenue,
    SendContact,
    SendPoll,
    SendDice,
    SendSticker,
    SendPaidMedia,
    SendChecklist,
    SendRichMessage,
    SendInvoice,
    SendGame,
);
