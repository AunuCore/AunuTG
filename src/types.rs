//! Typed models for the Telegram Bot API.
//!
//! This module is generated from the official Bot API specification by
//! `tools/generate.py` — every type and field mirrors the Bot API JSON.
//! Unknown future fields are ignored during deserialization, so new Bot API
//! releases do not break existing code. Hand-written convenience helpers live
//! in [`crate::helpers`].

use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;

/// Identifier of a chat: a numeric id or a public `@username`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChatId {
    Id(i64),
    Username(String),
}

impl From<i64> for ChatId {
    fn from(id: i64) -> Self {
        ChatId::Id(id)
    }
}

impl From<i32> for ChatId {
    fn from(id: i32) -> Self {
        ChatId::Id(i64::from(id))
    }
}

impl From<&str> for ChatId {
    fn from(value: &str) -> Self {
        if let Ok(id) = value.parse::<i64>() {
            ChatId::Id(id)
        } else {
            ChatId::Username(value.to_owned())
        }
    }
}

impl From<String> for ChatId {
    fn from(value: String) -> Self {
        ChatId::from(value.as_str())
    }
}

impl fmt::Display for ChatId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChatId::Id(id) => write!(f, "{id}"),
            ChatId::Username(name) => write!(f, "{name}"),
        }
    }
}

/// Formatting mode for message text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParseMode {
    #[serde(rename = "HTML")]
    Html,
    #[serde(rename = "Markdown")]
    Markdown,
    #[serde(rename = "MarkdownV2")]
    MarkdownV2,
}

impl ParseMode {
    /// The wire value sent to Telegram.
    pub fn as_str(&self) -> &'static str {
        match self {
            ParseMode::Html => "HTML",
            ParseMode::Markdown => "Markdown",
            ParseMode::MarkdownV2 => "MarkdownV2",
        }
    }
}

/// A file to send: an existing `file_id`, a public URL, raw bytes, or a local path.
#[derive(Debug, Clone, PartialEq)]
pub enum InputFile {
    FileId(String),
    Url(String),
    Bytes { bytes: Vec<u8>, file_name: String },
    Path(PathBuf),
}

impl InputFile {
    pub fn file_id(id: impl Into<String>) -> Self {
        InputFile::FileId(id.into())
    }

    pub fn url(url: impl Into<String>) -> Self {
        InputFile::Url(url.into())
    }

    pub fn bytes(bytes: Vec<u8>, file_name: impl Into<String>) -> Self {
        InputFile::Bytes {
            bytes,
            file_name: file_name.into(),
        }
    }

    pub fn path(path: impl Into<PathBuf>) -> Self {
        InputFile::Path(path.into())
    }

    /// True when the file must be uploaded as multipart form data.
    pub fn needs_upload(&self) -> bool {
        matches!(self, InputFile::Bytes { .. } | InputFile::Path(_))
    }
}

impl Serialize for InputFile {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            InputFile::FileId(value) | InputFile::Url(value) => serializer.serialize_str(value),
            InputFile::Bytes { .. } | InputFile::Path(_) => {
                serializer.serialize_str("attach://file")
            }
        }
    }
}

impl<'de> Deserialize<'de> for InputFile {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(InputFile::FileId(value))
    }
}

/// Any markup that can be attached to a message via `reply_markup`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReplyMarkup {
    Inline(InlineKeyboardMarkup),
    Reply(ReplyKeyboardMarkup),
    Remove(ReplyKeyboardRemove),
    ForceReply(ForceReply),
}

impl From<InlineKeyboardMarkup> for ReplyMarkup {
    fn from(markup: InlineKeyboardMarkup) -> Self {
        ReplyMarkup::Inline(markup)
    }
}

impl From<ReplyKeyboardMarkup> for ReplyMarkup {
    fn from(markup: ReplyKeyboardMarkup) -> Self {
        ReplyMarkup::Reply(markup)
    }
}

/// Result of methods that return either the edited message or `true`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessageOrBool {
    Message(Box<Message>),
    Bool(bool),
}

/// This object describes the types of gifts that can be gifted to a user or a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcceptedGiftTypes {
    /// True, if unlimited regular gifts are accepted
    pub unlimited_gifts: bool,
    /// True, if limited regular gifts are accepted
    pub limited_gifts: bool,
    /// True, if unique gifts or gifts that can be upgraded to unique for free are accepted
    pub unique_gifts: bool,
    /// True, if a Telegram Premium subscription is accepted
    pub premium_subscription: bool,
    /// True, if transfers of unique gifts from channels are accepted
    pub gifts_from_channels: bool,
}

impl AcceptedGiftTypes {
    /// Creates a `AcceptedGiftTypes` with its required fields set.
    pub fn new(
        unlimited_gifts: bool,
        limited_gifts: bool,
        unique_gifts: bool,
        premium_subscription: bool,
        gifts_from_channels: bool,
    ) -> Self {
        Self {
            unlimited_gifts,
            limited_gifts,
            unique_gifts,
            premium_subscription,
            gifts_from_channels,
        }
    }
}

/// Contains information about the affiliate that received a commission via this transaction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AffiliateInfo {
    /// Optional. The bot or the user that received an affiliate commission if it was received by a bot or a
    /// user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliate_user: Option<User>,
    /// Optional. The chat that received an affiliate commission if it was received by a chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliate_chat: Option<Chat>,
    /// The number of Telegram Stars received by the affiliate for each 1000 Telegram Stars received by the
    /// bot from referred users
    pub commission_per_mille: i64,
    /// Integer amount of Telegram Stars received by the affiliate from the transaction, rounded to 0; can
    /// be negative for refunds
    pub amount: i64,
    /// Optional. The number of 1/1000000000 shares of Telegram Stars received by the affiliate; from
    /// -999999999 to 999999999; can be negative for refunds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nanostar_amount: Option<i64>,
}

impl AffiliateInfo {
    /// Creates a `AffiliateInfo` with its required fields set.
    pub fn new(commission_per_mille: i64, amount: i64) -> Self {
        Self {
            affiliate_user: None,
            affiliate_chat: None,
            commission_per_mille,
            amount,
            nanostar_amount: None,
        }
    }
}

/// This object represents an animation file (GIF or H.264/MPEG-4 AVC video without sound).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Animation {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots.
    /// Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Video width as defined by the sender
    pub width: i64,
    /// Video height as defined by the sender
    pub height: i64,
    /// Duration of the video in seconds as defined by the sender
    pub duration: i64,
    /// Optional. Animation thumbnail as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
    /// Optional. Original animation filename as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Optional. MIME type of the file as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Optional. File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

impl Animation {
    /// Creates a `Animation` with its required fields set.
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        width: i64,
        height: i64,
        duration: i64,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            width,
            height,
            duration,
            thumbnail: None,
            file_name: None,
            mime_type: None,
            file_size: None,
        }
    }
}

/// Describes the position of a rectangle area on a story media or a TON wallet card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AreaPosition {
    /// The abscissa of the area's center, as a percentage of the media or the card width
    pub x_percentage: f64,
    /// The ordinate of the area's center, as a percentage of the media or the card height
    pub y_percentage: f64,
    /// The width of the area's rectangle, as a percentage of the media or the card width
    pub width_percentage: f64,
    /// The height of the area's rectangle, as a percentage of the media or the card height
    pub height_percentage: f64,
    /// The clockwise rotation angle of the rectangle, in degrees; 0-360
    pub rotation_angle: f64,
    /// The radius of the rectangle corner rounding, as a percentage of the media or the card width
    pub corner_radius_percentage: f64,
}

impl AreaPosition {
    /// Creates a `AreaPosition` with its required fields set.
    pub fn new(
        x_percentage: f64,
        y_percentage: f64,
        width_percentage: f64,
        height_percentage: f64,
        rotation_angle: f64,
        corner_radius_percentage: f64,
    ) -> Self {
        Self {
            x_percentage,
            y_percentage,
            width_percentage,
            height_percentage,
            rotation_angle,
            corner_radius_percentage,
        }
    }
}

/// This object represents an audio file to be treated as music by the Telegram clients.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Audio {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots.
    /// Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Duration of the audio in seconds as defined by the sender
    pub duration: i64,
    /// Optional. Performer of the audio as defined by the sender or by audio tags
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performer: Option<String>,
    /// Optional. Title of the audio as defined by the sender or by audio tags
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional. Original filename as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Optional. MIME type of the file as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Optional. File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
    /// Optional. Thumbnail of the album cover to which the music file belongs
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
}

impl Audio {
    /// Creates a `Audio` with its required fields set.
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        duration: i64,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            duration,
            performer: None,
            title: None,
            file_name: None,
            mime_type: None,
            file_size: None,
            thumbnail: None,
        }
    }
}

/// This object describes the way a background is filled based on the selected colors. Currently, it can
/// be one of - BackgroundFillSolid - BackgroundFillGradient - BackgroundFillFreeformGradient
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum BackgroundFill {
    /// The background is filled using the selected color.
    #[serde(rename = "solid")]
    Solid {
        /// The color of the background fill in the RGB24 format
        color: i64,
    },
    /// The background is a gradient fill.
    #[serde(rename = "gradient")]
    Gradient {
        /// Top color of the gradient in the RGB24 format
        top_color: i64,
        /// Bottom color of the gradient in the RGB24 format
        bottom_color: i64,
        /// Clockwise rotation angle of the background fill in degrees; 0-359
        rotation_angle: i64,
    },
    /// The background is a freeform gradient that rotates after every message in the chat.
    #[serde(rename = "freeform_gradient")]
    FreeformGradient {
        /// A list of the 3 or 4 base colors that are used to generate the freeform gradient in the RGB24 format
        colors: Vec<i64>,
    },
}

/// The background is a freeform gradient that rotates after every message in the chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackgroundFillFreeformGradient {
    /// Type of the background fill, always "freeform_gradient"
    #[serde(rename = "type")]
    pub type_: String,
    /// A list of the 3 or 4 base colors that are used to generate the freeform gradient in the RGB24 format
    pub colors: Vec<i64>,
}

impl BackgroundFillFreeformGradient {
    /// Creates a `BackgroundFillFreeformGradient` with its required fields set.
    pub fn new(colors: Vec<i64>) -> Self {
        Self {
            type_: "freeform_gradient".to_owned(),
            colors,
        }
    }
}

impl From<BackgroundFillFreeformGradient> for BackgroundFill {
    fn from(value: BackgroundFillFreeformGradient) -> Self {
        BackgroundFill::FreeformGradient {
            colors: value.colors,
        }
    }
}

/// The background is a gradient fill.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackgroundFillGradient {
    /// Type of the background fill, always "gradient"
    #[serde(rename = "type")]
    pub type_: String,
    /// Top color of the gradient in the RGB24 format
    pub top_color: i64,
    /// Bottom color of the gradient in the RGB24 format
    pub bottom_color: i64,
    /// Clockwise rotation angle of the background fill in degrees; 0-359
    pub rotation_angle: i64,
}

impl BackgroundFillGradient {
    /// Creates a `BackgroundFillGradient` with its required fields set.
    pub fn new(top_color: i64, bottom_color: i64, rotation_angle: i64) -> Self {
        Self {
            type_: "gradient".to_owned(),
            top_color,
            bottom_color,
            rotation_angle,
        }
    }
}

impl From<BackgroundFillGradient> for BackgroundFill {
    fn from(value: BackgroundFillGradient) -> Self {
        BackgroundFill::Gradient {
            top_color: value.top_color,
            bottom_color: value.bottom_color,
            rotation_angle: value.rotation_angle,
        }
    }
}

/// The background is filled using the selected color.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackgroundFillSolid {
    /// Type of the background fill, always "solid"
    #[serde(rename = "type")]
    pub type_: String,
    /// The color of the background fill in the RGB24 format
    pub color: i64,
}

impl BackgroundFillSolid {
    /// Creates a `BackgroundFillSolid` with its required fields set.
    pub fn new(color: i64) -> Self {
        Self {
            type_: "solid".to_owned(),
            color,
        }
    }
}

impl From<BackgroundFillSolid> for BackgroundFill {
    fn from(value: BackgroundFillSolid) -> Self {
        BackgroundFill::Solid { color: value.color }
    }
}

/// This object describes the type of a background. Currently, it can be one of - BackgroundTypeFill -
/// BackgroundTypeWallpaper - BackgroundTypePattern - BackgroundTypeChatTheme
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum BackgroundType {
    /// The background is automatically filled based on the selected colors.
    #[serde(rename = "fill")]
    Fill {
        /// The background fill
        fill: BackgroundFill,
        /// Dimming of the background in dark themes, as a percentage; 0-100
        dark_theme_dimming: i64,
    },
    /// The background is a wallpaper in the JPEG format.
    #[serde(rename = "wallpaper")]
    Wallpaper {
        /// Document with the wallpaper
        document: Document,
        /// Dimming of the background in dark themes, as a percentage; 0-100
        dark_theme_dimming: i64,
        /// Optional. True, if the wallpaper is downscaled to fit in a 450x450 square and then box-blurred with
        /// radius 12
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_blurred: Option<bool>,
        /// Optional. True, if the background moves slightly when the device is tilted
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_moving: Option<bool>,
    },
    /// The background is a .PNG or .TGV (gzipped subset of SVG with MIME type
    /// "application/x-tgwallpattern") pattern to be combined with the background fill chosen by the user.
    #[serde(rename = "pattern")]
    Pattern {
        /// Document with the pattern
        document: Document,
        /// The background fill that is combined with the pattern
        fill: BackgroundFill,
        /// Intensity of the pattern when it is shown above the filled background; 0-100
        intensity: i64,
        /// Optional. True, if the background fill must be applied only to the pattern itself. All other pixels
        /// are black in this case. For dark themes only.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_inverted: Option<bool>,
        /// Optional. True, if the background moves slightly when the device is tilted
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_moving: Option<bool>,
    },
    /// The background is taken directly from a built-in chat theme.
    #[serde(rename = "chat_theme")]
    ChatTheme {
        /// Name of the chat theme, which is usually an emoji
        theme_name: String,
    },
}

/// The background is taken directly from a built-in chat theme.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackgroundTypeChatTheme {
    /// Type of the background, always "chat_theme"
    #[serde(rename = "type")]
    pub type_: String,
    /// Name of the chat theme, which is usually an emoji
    pub theme_name: String,
}

impl BackgroundTypeChatTheme {
    /// Creates a `BackgroundTypeChatTheme` with its required fields set.
    pub fn new(theme_name: impl Into<String>) -> Self {
        Self {
            type_: "chat_theme".to_owned(),
            theme_name: theme_name.into(),
        }
    }
}

impl From<BackgroundTypeChatTheme> for BackgroundType {
    fn from(value: BackgroundTypeChatTheme) -> Self {
        BackgroundType::ChatTheme {
            theme_name: value.theme_name,
        }
    }
}

/// The background is automatically filled based on the selected colors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackgroundTypeFill {
    /// Type of the background, always "fill"
    #[serde(rename = "type")]
    pub type_: String,
    /// The background fill
    pub fill: BackgroundFill,
    /// Dimming of the background in dark themes, as a percentage; 0-100
    pub dark_theme_dimming: i64,
}

impl BackgroundTypeFill {
    /// Creates a `BackgroundTypeFill` with its required fields set.
    pub fn new(fill: BackgroundFill, dark_theme_dimming: i64) -> Self {
        Self {
            type_: "fill".to_owned(),
            fill,
            dark_theme_dimming,
        }
    }
}

impl From<BackgroundTypeFill> for BackgroundType {
    fn from(value: BackgroundTypeFill) -> Self {
        BackgroundType::Fill {
            fill: value.fill,
            dark_theme_dimming: value.dark_theme_dimming,
        }
    }
}

/// The background is a .PNG or .TGV (gzipped subset of SVG with MIME type
/// "application/x-tgwallpattern") pattern to be combined with the background fill chosen by the user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackgroundTypePattern {
    /// Type of the background, always "pattern"
    #[serde(rename = "type")]
    pub type_: String,
    /// Document with the pattern
    pub document: Document,
    /// The background fill that is combined with the pattern
    pub fill: BackgroundFill,
    /// Intensity of the pattern when it is shown above the filled background; 0-100
    pub intensity: i64,
    /// Optional. True, if the background fill must be applied only to the pattern itself. All other pixels
    /// are black in this case. For dark themes only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_inverted: Option<bool>,
    /// Optional. True, if the background moves slightly when the device is tilted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_moving: Option<bool>,
}

impl BackgroundTypePattern {
    /// Creates a `BackgroundTypePattern` with its required fields set.
    pub fn new(document: Document, fill: BackgroundFill, intensity: i64) -> Self {
        Self {
            type_: "pattern".to_owned(),
            document,
            fill,
            intensity,
            is_inverted: None,
            is_moving: None,
        }
    }
}

impl From<BackgroundTypePattern> for BackgroundType {
    fn from(value: BackgroundTypePattern) -> Self {
        BackgroundType::Pattern {
            document: value.document,
            fill: value.fill,
            intensity: value.intensity,
            is_inverted: value.is_inverted,
            is_moving: value.is_moving,
        }
    }
}

/// The background is a wallpaper in the JPEG format.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackgroundTypeWallpaper {
    /// Type of the background, always "wallpaper"
    #[serde(rename = "type")]
    pub type_: String,
    /// Document with the wallpaper
    pub document: Document,
    /// Dimming of the background in dark themes, as a percentage; 0-100
    pub dark_theme_dimming: i64,
    /// Optional. True, if the wallpaper is downscaled to fit in a 450x450 square and then box-blurred with
    /// radius 12
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_blurred: Option<bool>,
    /// Optional. True, if the background moves slightly when the device is tilted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_moving: Option<bool>,
}

impl BackgroundTypeWallpaper {
    /// Creates a `BackgroundTypeWallpaper` with its required fields set.
    pub fn new(document: Document, dark_theme_dimming: i64) -> Self {
        Self {
            type_: "wallpaper".to_owned(),
            document,
            dark_theme_dimming,
            is_blurred: None,
            is_moving: None,
        }
    }
}

impl From<BackgroundTypeWallpaper> for BackgroundType {
    fn from(value: BackgroundTypeWallpaper) -> Self {
        BackgroundType::Wallpaper {
            document: value.document,
            dark_theme_dimming: value.dark_theme_dimming,
            is_blurred: value.is_blurred,
            is_moving: value.is_moving,
        }
    }
}

/// Describes the birthdate of a user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Birthdate {
    /// Day of the user's birth; 1-31
    pub day: i64,
    /// Month of the user's birth; 1-12
    pub month: i64,
    /// Optional. Year of the user's birth
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i64>,
}

impl Birthdate {
    /// Creates a `Birthdate` with its required fields set.
    pub fn new(day: i64, month: i64) -> Self {
        Self {
            day,
            month,
            year: None,
        }
    }
}

/// This object describes the access settings of a bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotAccessSettings {
    /// True, if only selected users can access the bot. The bot's owner can always access it.
    pub is_access_restricted: bool,
    /// Optional. The list of other users who have access to the bot if the access is restricted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_users: Option<Vec<User>>,
}

impl BotAccessSettings {
    /// Creates a `BotAccessSettings` with its required fields set.
    pub fn new(is_access_restricted: bool) -> Self {
        Self {
            is_access_restricted,
            added_users: None,
        }
    }
}

/// This object represents a bot command.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotCommand {
    /// Text of the command; 1-32 characters. Can contain only lowercase English letters, digits and
    /// underscores.
    pub command: String,
    /// Description of the command; 1-256 characters
    pub description: String,
    /// Optional. True, if the command sends an ephemeral message, which can be seen only by the sender of
    /// the message and the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_ephemeral: Option<bool>,
}

impl BotCommand {
    /// Creates a `BotCommand` with its required fields set.
    pub fn new(command: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            description: description.into(),
            is_ephemeral: None,
        }
    }
}

/// This object represents the scope to which bot commands are applied. Currently, the following 7
/// scopes are supported: - BotCommandScopeDefault - BotCommandScopeAllPrivateChats -
/// BotCommandScopeAllGroupChats - BotCommandScopeAllChatAdministrators - BotCommandScopeChat -
/// BotCommandScopeChatAdministrators - BotCommandScopeChatMember
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum BotCommandScope {
    /// Represents the default scope of bot commands. Default commands are used if no commands with a
    /// narrower scope are specified for the user.
    #[serde(rename = "default")]
    Default,
    /// Represents the scope of bot commands, covering all private chats.
    #[serde(rename = "all_private_chats")]
    AllPrivateChats,
    /// Represents the scope of bot commands, covering all group and supergroup chats.
    #[serde(rename = "all_group_chats")]
    AllGroupChats,
    /// Represents the scope of bot commands, covering all group and supergroup chat administrators.
    #[serde(rename = "all_chat_administrators")]
    AllChatAdministrators,
    /// Represents the scope of bot commands, covering a specific chat.
    #[serde(rename = "chat")]
    Chat {
        /// Unique identifier for the target chat or username of the target supergroup in the format @username.
        /// Channel direct messages chats and channel chats aren't supported.
        chat_id: ChatId,
    },
    /// Represents the scope of bot commands, covering all administrators of a specific group or supergroup
    /// chat.
    #[serde(rename = "chat_administrators")]
    ChatAdministrators {
        /// Unique identifier for the target chat or username of the target supergroup in the format @username.
        /// Channel direct messages chats and channel chats aren't supported.
        chat_id: ChatId,
    },
    /// Represents the scope of bot commands, covering a specific member of a group or supergroup chat.
    #[serde(rename = "chat_member")]
    ChatMember {
        /// Unique identifier for the target chat or username of the target supergroup in the format @username.
        /// Channel direct messages chats and channel chats aren't supported.
        chat_id: ChatId,
        /// Unique identifier of the target user
        user_id: i64,
    },
}

/// Represents the scope of bot commands, covering all group and supergroup chat administrators.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeAllChatAdministrators {
    /// Scope type, must be all_chat_administrators
    #[serde(rename = "type")]
    pub type_: String,
}

impl BotCommandScopeAllChatAdministrators {
    /// Creates a `BotCommandScopeAllChatAdministrators` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "all_chat_administrators".to_owned(),
        }
    }
}

impl From<BotCommandScopeAllChatAdministrators> for BotCommandScope {
    fn from(_value: BotCommandScopeAllChatAdministrators) -> Self {
        BotCommandScope::AllChatAdministrators {}
    }
}

/// Represents the scope of bot commands, covering all group and supergroup chats.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeAllGroupChats {
    /// Scope type, must be all_group_chats
    #[serde(rename = "type")]
    pub type_: String,
}

impl BotCommandScopeAllGroupChats {
    /// Creates a `BotCommandScopeAllGroupChats` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "all_group_chats".to_owned(),
        }
    }
}

impl From<BotCommandScopeAllGroupChats> for BotCommandScope {
    fn from(_value: BotCommandScopeAllGroupChats) -> Self {
        BotCommandScope::AllGroupChats {}
    }
}

/// Represents the scope of bot commands, covering all private chats.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeAllPrivateChats {
    /// Scope type, must be all_private_chats
    #[serde(rename = "type")]
    pub type_: String,
}

impl BotCommandScopeAllPrivateChats {
    /// Creates a `BotCommandScopeAllPrivateChats` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "all_private_chats".to_owned(),
        }
    }
}

impl From<BotCommandScopeAllPrivateChats> for BotCommandScope {
    fn from(_value: BotCommandScopeAllPrivateChats) -> Self {
        BotCommandScope::AllPrivateChats {}
    }
}

/// Represents the scope of bot commands, covering a specific chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeChat {
    /// Scope type, must be chat
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for the target chat or username of the target supergroup in the format @username.
    /// Channel direct messages chats and channel chats aren't supported.
    pub chat_id: ChatId,
}

impl BotCommandScopeChat {
    /// Creates a `BotCommandScopeChat` with its required fields set.
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            type_: "chat".to_owned(),
            chat_id: chat_id.into(),
        }
    }
}

impl From<BotCommandScopeChat> for BotCommandScope {
    fn from(value: BotCommandScopeChat) -> Self {
        BotCommandScope::Chat {
            chat_id: value.chat_id,
        }
    }
}

/// Represents the scope of bot commands, covering all administrators of a specific group or supergroup
/// chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeChatAdministrators {
    /// Scope type, must be chat_administrators
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for the target chat or username of the target supergroup in the format @username.
    /// Channel direct messages chats and channel chats aren't supported.
    pub chat_id: ChatId,
}

impl BotCommandScopeChatAdministrators {
    /// Creates a `BotCommandScopeChatAdministrators` with its required fields set.
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            type_: "chat_administrators".to_owned(),
            chat_id: chat_id.into(),
        }
    }
}

impl From<BotCommandScopeChatAdministrators> for BotCommandScope {
    fn from(value: BotCommandScopeChatAdministrators) -> Self {
        BotCommandScope::ChatAdministrators {
            chat_id: value.chat_id,
        }
    }
}

/// Represents the scope of bot commands, covering a specific member of a group or supergroup chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeChatMember {
    /// Scope type, must be chat_member
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for the target chat or username of the target supergroup in the format @username.
    /// Channel direct messages chats and channel chats aren't supported.
    pub chat_id: ChatId,
    /// Unique identifier of the target user
    pub user_id: i64,
}

impl BotCommandScopeChatMember {
    /// Creates a `BotCommandScopeChatMember` with its required fields set.
    pub fn new(chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            type_: "chat_member".to_owned(),
            chat_id: chat_id.into(),
            user_id,
        }
    }
}

impl From<BotCommandScopeChatMember> for BotCommandScope {
    fn from(value: BotCommandScopeChatMember) -> Self {
        BotCommandScope::ChatMember {
            chat_id: value.chat_id,
            user_id: value.user_id,
        }
    }
}

/// Represents the default scope of bot commands. Default commands are used if no commands with a
/// narrower scope are specified for the user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeDefault {
    /// Scope type, must be default
    #[serde(rename = "type")]
    pub type_: String,
}

impl BotCommandScopeDefault {
    /// Creates a `BotCommandScopeDefault` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "default".to_owned(),
        }
    }
}

impl From<BotCommandScopeDefault> for BotCommandScope {
    fn from(_value: BotCommandScopeDefault) -> Self {
        BotCommandScope::Default {}
    }
}

/// This object represents the bot's description.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotDescription {
    /// The bot's description
    pub description: String,
}

impl BotDescription {
    /// Creates a `BotDescription` with its required fields set.
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
        }
    }
}

/// This object contains full information about the bot itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotFullInfo {
    /// Unique identifier for this bot. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so a 64-bit integer or double-precision float type are safe for storing this
    /// identifier.
    pub id: i64,
    /// Always True
    pub is_bot: bool,
    /// Bot's first name
    pub first_name: String,
    /// Optional. Bot's username
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Optional. If non-empty, the list of all active usernames of the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_usernames: Option<Vec<String>>,
    /// True, if the bot can be added to groups
    pub can_join_groups: bool,
    /// True, if privacy mode is disabled for the bot
    pub can_read_all_group_messages: bool,
    /// True, if the bot supports guest queries from chats it is not a member of
    pub supports_guest_queries: bool,
    /// True, if the bot supports inline queries
    pub supports_inline_queries: bool,
    /// Optional. Placeholder for inline queries, which is shown in the input field after the bot's
    /// username; omitted if the default placeholder is used
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_query_placeholder: Option<String>,
    /// True, if the bot requests the location of the user with every inline query
    pub needs_inline_query_location: bool,
    /// True, if the bot can be connected to a user account to manage it
    pub can_connect_to_business: bool,
    /// True, if the bot has a main Web App
    pub has_main_web_app: bool,
    /// True, if the bot has forum topic mode enabled in private chats
    pub has_topics_enabled: bool,
    /// True, if the bot allows users to create and delete topics in private chats
    pub allows_users_to_create_topics: bool,
    /// True, if topics in private chats with the bot are shown in a sidebar
    pub has_topic_sidebar: bool,
    /// True, if other bots can be created to be controlled by the bot
    pub can_manage_bots: bool,
    /// True, if the bot supports join request queries and can be assigned to process them
    pub supports_join_request_queries: bool,
}

impl BotFullInfo {
    /// Creates a `BotFullInfo` with its required fields set.
    pub fn new(
        id: i64,
        is_bot: bool,
        first_name: impl Into<String>,
        can_join_groups: bool,
        can_read_all_group_messages: bool,
        supports_guest_queries: bool,
        supports_inline_queries: bool,
        needs_inline_query_location: bool,
        can_connect_to_business: bool,
        has_main_web_app: bool,
        has_topics_enabled: bool,
        allows_users_to_create_topics: bool,
        has_topic_sidebar: bool,
        can_manage_bots: bool,
        supports_join_request_queries: bool,
    ) -> Self {
        Self {
            id,
            is_bot,
            first_name: first_name.into(),
            username: None,
            active_usernames: None,
            can_join_groups,
            can_read_all_group_messages,
            supports_guest_queries,
            supports_inline_queries,
            inline_query_placeholder: None,
            needs_inline_query_location,
            can_connect_to_business,
            has_main_web_app,
            has_topics_enabled,
            allows_users_to_create_topics,
            has_topic_sidebar,
            can_manage_bots,
            supports_join_request_queries,
        }
    }
}

/// This object represents the bot's name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotName {
    /// The bot's name
    pub name: String,
}

impl BotName {
    /// Creates a `BotName` with its required fields set.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

/// This object represents the bot's short description.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotShortDescription {
    /// The bot's short description
    pub short_description: String,
}

impl BotShortDescription {
    /// Creates a `BotShortDescription` with its required fields set.
    pub fn new(short_description: impl Into<String>) -> Self {
        Self {
            short_description: short_description.into(),
        }
    }
}

/// This object contains information about changes to a user payment subscription toward the current
/// bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotSubscriptionUpdated {
    /// User who subscribed for payments toward the bot
    pub user: User,
    /// Bot-specified invoice payload
    pub invoice_payload: String,
    /// The new state of the subscription. Currently, it can be one of "canceled" if the user canceled the
    /// subscription, "active" if the user re-enabled a previously canceled subscription, or "failed" if
    /// payment for the subscription failed.
    pub state: String,
}

impl BotSubscriptionUpdated {
    /// Creates a `BotSubscriptionUpdated` with its required fields set.
    pub fn new(user: User, invoice_payload: impl Into<String>, state: impl Into<String>) -> Self {
        Self {
            user,
            invoice_payload: invoice_payload.into(),
            state: state.into(),
        }
    }
}

/// Represents the rights of a business bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BusinessBotRights {
    /// Optional. True, if the bot can send and edit messages in the private chats that had incoming
    /// messages in the last 24 hours
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_reply: Option<bool>,
    /// Optional. True, if the bot can mark incoming private messages as read
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_read_messages: Option<bool>,
    /// Optional. True, if the bot can delete messages sent by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_delete_sent_messages: Option<bool>,
    /// Optional. True, if the bot can delete all private messages in managed chats
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_delete_all_messages: Option<bool>,
    /// Optional. True, if the bot can edit the first and last name of the business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_name: Option<bool>,
    /// Optional. True, if the bot can edit the bio of the business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_bio: Option<bool>,
    /// Optional. True, if the bot can edit the profile photo of the business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_profile_photo: Option<bool>,
    /// Optional. True, if the bot can edit the username of the business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_username: Option<bool>,
    /// Optional. True, if the bot can change the privacy settings pertaining to gifts for the business
    /// account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_change_gift_settings: Option<bool>,
    /// Optional. True, if the bot can view gifts and the amount of Telegram Stars owned by the business
    /// account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_view_gifts_and_stars: Option<bool>,
    /// Optional. True, if the bot can convert regular gifts owned by the business account to Telegram Stars
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_convert_gifts_to_stars: Option<bool>,
    /// Optional. True, if the bot can transfer and upgrade gifts owned by the business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_transfer_and_upgrade_gifts: Option<bool>,
    /// Optional. True, if the bot can transfer Telegram Stars received by the business account to its own
    /// account, or use them to upgrade and transfer gifts
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_transfer_stars: Option<bool>,
    /// Optional. True, if the bot can post, edit and delete stories on behalf of the business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_stories: Option<bool>,
}

impl BusinessBotRights {
    /// Creates a `BusinessBotRights` with its required fields set.
    pub fn new() -> Self {
        Self {
            can_reply: None,
            can_read_messages: None,
            can_delete_sent_messages: None,
            can_delete_all_messages: None,
            can_edit_name: None,
            can_edit_bio: None,
            can_edit_profile_photo: None,
            can_edit_username: None,
            can_change_gift_settings: None,
            can_view_gifts_and_stars: None,
            can_convert_gifts_to_stars: None,
            can_transfer_and_upgrade_gifts: None,
            can_transfer_stars: None,
            can_manage_stories: None,
        }
    }
}

/// Describes the connection of the bot with a business account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BusinessConnection {
    /// Unique identifier of the business connection
    pub id: String,
    /// Business account user that created the business connection
    pub user: User,
    /// Identifier of a private chat with the user who created the business connection. This number may have
    /// more than 32 significant bits and some programming languages may have difficulty/silent defects in
    /// interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision
    /// float type are safe for storing this identifier.
    pub user_chat_id: i64,
    /// Date the connection was established in Unix time
    pub date: i64,
    /// Optional. Rights of the business bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rights: Option<BusinessBotRights>,
    /// True, if the connection is active
    pub is_enabled: bool,
}

impl BusinessConnection {
    /// Creates a `BusinessConnection` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        user: User,
        user_chat_id: i64,
        date: i64,
        is_enabled: bool,
    ) -> Self {
        Self {
            id: id.into(),
            user,
            user_chat_id,
            date,
            rights: None,
            is_enabled,
        }
    }
}

/// Contains information about the start page settings of a Telegram Business account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BusinessIntro {
    /// Optional. Title text of the business intro
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional. Message text of the business intro
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Optional. Sticker of the business intro
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<Box<Sticker>>,
}

impl BusinessIntro {
    /// Creates a `BusinessIntro` with its required fields set.
    pub fn new() -> Self {
        Self {
            title: None,
            message: None,
            sticker: None,
        }
    }
}

/// Contains information about the location of a Telegram Business account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BusinessLocation {
    /// Address of the business
    pub address: String,
    /// Optional. Location of the business
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
}

impl BusinessLocation {
    /// Creates a `BusinessLocation` with its required fields set.
    pub fn new(address: impl Into<String>) -> Self {
        Self {
            address: address.into(),
            location: None,
        }
    }
}

/// This object is received when messages are deleted from a connected business account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BusinessMessagesDeleted {
    /// Unique identifier of the business connection
    pub business_connection_id: String,
    /// Information about a chat in the business account. The bot may not have access to the chat or the
    /// corresponding user.
    pub chat: Chat,
    /// The list of identifiers of deleted messages in the chat of the business account
    pub message_ids: Vec<i64>,
}

impl BusinessMessagesDeleted {
    /// Creates a `BusinessMessagesDeleted` with its required fields set.
    pub fn new(
        business_connection_id: impl Into<String>,
        chat: Chat,
        message_ids: Vec<i64>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            chat,
            message_ids,
        }
    }
}

/// Describes the opening hours of a business.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BusinessOpeningHours {
    /// Unique name of the time zone for which the opening hours are defined
    pub time_zone_name: String,
    /// List of time intervals describing business opening hours
    pub opening_hours: Vec<BusinessOpeningHoursInterval>,
}

impl BusinessOpeningHours {
    /// Creates a `BusinessOpeningHours` with its required fields set.
    pub fn new(
        time_zone_name: impl Into<String>,
        opening_hours: Vec<BusinessOpeningHoursInterval>,
    ) -> Self {
        Self {
            time_zone_name: time_zone_name.into(),
            opening_hours,
        }
    }
}

/// Describes an interval of time during which a business is open.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BusinessOpeningHoursInterval {
    /// The minute's sequence number in a week, starting on Monday, marking the start of the time interval
    /// during which the business is open; 0 - 7 * 24 * 60
    pub opening_minute: i64,
    /// The minute's sequence number in a week, starting on Monday, marking the end of the time interval
    /// during which the business is open; 0 - 8 * 24 * 60
    pub closing_minute: i64,
}

impl BusinessOpeningHoursInterval {
    /// Creates a `BusinessOpeningHoursInterval` with its required fields set.
    pub fn new(opening_minute: i64, closing_minute: i64) -> Self {
        Self {
            opening_minute,
            closing_minute,
        }
    }
}

/// A placeholder, currently holds no information. Use BotFather to set up your game.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CallbackGame {}

impl CallbackGame {
    /// Creates a `CallbackGame` with its required fields set.
    pub fn new() -> Self {
        Self {}
    }
}

/// This object represents an incoming callback query from a callback button in an inline keyboard or in
/// a rich message. If the button that originated the query belongs to a message sent by the bot, the
/// field message will be present, unless the field inline_message_id is used instead as specified by
/// the parameter callback_query_mode of the method setMySettings. If the button belongs to a message
/// sent via the bot (in inline mode), the field inline_message_id will be present. Exactly one of the
/// fields data or game_short_name will be present.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CallbackQuery {
    /// Unique identifier for this query
    pub id: String,
    /// Sender
    pub from: User,
    /// Optional. Message sent by the bot with the callback button that originated the query
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<MaybeInaccessibleMessage>,
    /// Optional. Identifier of the message sent via the bot in inline mode, that originated the query. Can
    /// also be present for messages sent by the bot, depending on the parameter callback_query_mode of the
    /// method setMySettings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// Global identifier, uniquely corresponding to the chat to which the message with the callback button
    /// was sent. Useful for high scores in games.
    pub chat_instance: String,
    /// Optional. Data associated with the callback button. Be aware that the message originated the query
    /// can contain no callback buttons with this data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// Optional. Short name of a Game to be returned, serves as the unique identifier for the game
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_short_name: Option<String>,
}

impl CallbackQuery {
    /// Creates a `CallbackQuery` with its required fields set.
    pub fn new(id: impl Into<String>, from: User, chat_instance: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            from,
            message: None,
            inline_message_id: None,
            chat_instance: chat_instance.into(),
            data: None,
            game_short_name: None,
        }
    }
}

/// This object represents a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chat {
    /// Unique identifier for this chat. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so a signed 64-bit integer or double-precision float type are safe for storing
    /// this identifier.
    pub id: i64,
    /// Type of the chat, can be either "private", "group", "supergroup" or "channel"
    #[serde(rename = "type")]
    pub type_: String,
    /// Optional. Title, for supergroups, channels and group chats
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional. Username, for private chats, supergroups and channels if available
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Optional. First name of the other party in a private chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Optional. Last name of the other party in a private chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional. True, if the supergroup chat is a forum (has topics enabled)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_forum: Option<bool>,
    /// Optional. True, if the chat is the direct messages chat of a channel
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_direct_messages: Option<bool>,
}

impl Chat {
    /// Creates a `Chat` with its required fields set.
    pub fn new(id: i64, type_: impl Into<String>) -> Self {
        Self {
            id,
            type_: type_.into(),
            title: None,
            username: None,
            first_name: None,
            last_name: None,
            is_forum: None,
            is_direct_messages: None,
        }
    }
}

/// Represents the rights of an administrator in a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatAdministratorRights {
    /// True, if the user's presence in the chat is hidden
    pub is_anonymous: bool,
    /// True, if the administrator can access the chat event log, get boost list, see hidden supergroup and
    /// channel members, report spam messages, ignore slow mode, and send messages to the chat without
    /// paying Telegram Stars. Implied by any other administrator privilege.
    pub can_manage_chat: bool,
    /// True, if the administrator can delete messages of other users
    pub can_delete_messages: bool,
    /// True, if the administrator can manage video chats
    pub can_manage_video_chats: bool,
    /// True, if the administrator can restrict, ban or unban chat members, or access supergroup statistics
    pub can_restrict_members: bool,
    /// True, if the administrator can add new administrators with a subset of their own privileges or
    /// demote administrators that they have promoted, directly or indirectly (promoted by administrators
    /// that were appointed by the user)
    pub can_promote_members: bool,
    /// True, if the user is allowed to change the chat title, photo and other settings
    pub can_change_info: bool,
    /// True, if the user is allowed to invite new users to the chat
    pub can_invite_users: bool,
    /// True, if the administrator can post stories to the chat
    pub can_post_stories: bool,
    /// True, if the administrator can edit stories posted by other users, post stories to the chat page,
    /// pin chat stories, and access the chat's story archive
    pub can_edit_stories: bool,
    /// True, if the administrator can delete stories posted by other users
    pub can_delete_stories: bool,
    /// Optional. True, if the administrator can post messages in the channel, approve suggested posts, or
    /// access channel statistics; for channels only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_post_messages: Option<bool>,
    /// Optional. True, if the administrator can edit messages of other users and can pin messages; for
    /// channels only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_messages: Option<bool>,
    /// Optional. True, if the user is allowed to pin messages; for groups and supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_pin_messages: Option<bool>,
    /// Optional. True, if the user is allowed to create, rename, close, and reopen forum topics; for
    /// supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_topics: Option<bool>,
    /// Optional. True, if the administrator can manage direct messages of the channel and decline suggested
    /// posts; for channels only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_direct_messages: Option<bool>,
    /// Optional. True, if the administrator can edit the tags of regular members; for groups and
    /// supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_tags: Option<bool>,
    /// True, if the administrator can manage chat welcome messages or directly send them in the case of
    /// bots
    pub can_send_welcome_messages: bool,
}

impl ChatAdministratorRights {
    /// Creates a `ChatAdministratorRights` with its required fields set.
    pub fn new(
        is_anonymous: bool,
        can_manage_chat: bool,
        can_delete_messages: bool,
        can_manage_video_chats: bool,
        can_restrict_members: bool,
        can_promote_members: bool,
        can_change_info: bool,
        can_invite_users: bool,
        can_post_stories: bool,
        can_edit_stories: bool,
        can_delete_stories: bool,
        can_send_welcome_messages: bool,
    ) -> Self {
        Self {
            is_anonymous,
            can_manage_chat,
            can_delete_messages,
            can_manage_video_chats,
            can_restrict_members,
            can_promote_members,
            can_change_info,
            can_invite_users,
            can_post_stories,
            can_edit_stories,
            can_delete_stories,
            can_post_messages: None,
            can_edit_messages: None,
            can_pin_messages: None,
            can_manage_topics: None,
            can_manage_direct_messages: None,
            can_manage_tags: None,
            can_send_welcome_messages,
        }
    }
}

/// This object represents a chat background.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatBackground {
    /// Type of the background
    #[serde(rename = "type")]
    pub type_: Box<BackgroundType>,
}

impl ChatBackground {
    /// Creates a `ChatBackground` with its required fields set.
    pub fn new(type_: BackgroundType) -> Self {
        Self {
            type_: Box::new(type_),
        }
    }
}

/// This object contains information about a chat boost.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatBoost {
    /// Unique identifier of the boost
    pub boost_id: String,
    /// Point in time (Unix timestamp) when the chat was boosted
    pub add_date: i64,
    /// Point in time (Unix timestamp) when the boost will automatically expire, unless the booster's
    /// Telegram Premium subscription is prolonged
    pub expiration_date: i64,
    /// Source of the added boost
    pub source: ChatBoostSource,
}

impl ChatBoost {
    /// Creates a `ChatBoost` with its required fields set.
    pub fn new(
        boost_id: impl Into<String>,
        add_date: i64,
        expiration_date: i64,
        source: ChatBoostSource,
    ) -> Self {
        Self {
            boost_id: boost_id.into(),
            add_date,
            expiration_date,
            source,
        }
    }
}

/// This object represents a service message about a user boosting a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostAdded {
    /// Number of boosts added by the user
    pub boost_count: i64,
}

impl ChatBoostAdded {
    /// Creates a `ChatBoostAdded` with its required fields set.
    pub fn new(boost_count: i64) -> Self {
        Self { boost_count }
    }
}

/// This object represents a boost removed from a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostRemoved {
    /// Chat which was boosted
    pub chat: Chat,
    /// Unique identifier of the boost
    pub boost_id: String,
    /// Point in time (Unix timestamp) when the boost was removed
    pub remove_date: i64,
    /// Source of the removed boost
    pub source: ChatBoostSource,
}

impl ChatBoostRemoved {
    /// Creates a `ChatBoostRemoved` with its required fields set.
    pub fn new(
        chat: Chat,
        boost_id: impl Into<String>,
        remove_date: i64,
        source: ChatBoostSource,
    ) -> Self {
        Self {
            chat,
            boost_id: boost_id.into(),
            remove_date,
            source,
        }
    }
}

/// This object describes the source of a chat boost. It can be one of - ChatBoostSourcePremium -
/// ChatBoostSourceGiftCode - ChatBoostSourceGiveaway
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "source")]
pub enum ChatBoostSource {
    /// The boost was obtained by subscribing to Telegram Premium or by gifting a Telegram Premium
    /// subscription to another user.
    #[serde(rename = "premium")]
    Premium {
        /// User that boosted the chat
        user: User,
    },
    /// The boost was obtained by the creation of Telegram Premium gift codes to boost a chat. Each such
    /// code boosts the chat 4 times for the duration of the corresponding Telegram Premium subscription.
    #[serde(rename = "gift_code")]
    GiftCode {
        /// User for which the gift code was created
        user: User,
    },
    /// The boost was obtained by the creation of a Telegram Premium or a Telegram Star giveaway. This
    /// boosts the chat 4 times for the duration of the corresponding Telegram Premium subscription for
    /// Telegram Premium giveaways and prize_star_count / 500 times for one year for Telegram Star
    /// giveaways.
    #[serde(rename = "giveaway")]
    Giveaway {
        /// Identifier of a message in the chat with the giveaway; the message could have been deleted already.
        /// May be 0 if the message isn't sent yet.
        giveaway_message_id: i64,
        /// Optional. User that won the prize in the giveaway if any; for Telegram Premium giveaways only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        user: Option<User>,
        /// Optional. The number of Telegram Stars to be split between giveaway winners; for Telegram Star
        /// giveaways only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prize_star_count: Option<i64>,
        /// Optional. True, if the giveaway was completed, but there was no user to win the prize
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_unclaimed: Option<bool>,
    },
}

/// The boost was obtained by the creation of Telegram Premium gift codes to boost a chat. Each such
/// code boosts the chat 4 times for the duration of the corresponding Telegram Premium subscription.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostSourceGiftCode {
    /// Source of the boost, always "gift_code"
    pub source: String,
    /// User for which the gift code was created
    pub user: User,
}

impl ChatBoostSourceGiftCode {
    /// Creates a `ChatBoostSourceGiftCode` with its required fields set.
    pub fn new(user: User) -> Self {
        Self {
            source: "gift_code".to_owned(),
            user,
        }
    }
}

impl From<ChatBoostSourceGiftCode> for ChatBoostSource {
    fn from(value: ChatBoostSourceGiftCode) -> Self {
        ChatBoostSource::GiftCode { user: value.user }
    }
}

/// The boost was obtained by the creation of a Telegram Premium or a Telegram Star giveaway. This
/// boosts the chat 4 times for the duration of the corresponding Telegram Premium subscription for
/// Telegram Premium giveaways and prize_star_count / 500 times for one year for Telegram Star
/// giveaways.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostSourceGiveaway {
    /// Source of the boost, always "giveaway"
    pub source: String,
    /// Identifier of a message in the chat with the giveaway; the message could have been deleted already.
    /// May be 0 if the message isn't sent yet.
    pub giveaway_message_id: i64,
    /// Optional. User that won the prize in the giveaway if any; for Telegram Premium giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// Optional. The number of Telegram Stars to be split between giveaway winners; for Telegram Star
    /// giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_star_count: Option<i64>,
    /// Optional. True, if the giveaway was completed, but there was no user to win the prize
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_unclaimed: Option<bool>,
}

impl ChatBoostSourceGiveaway {
    /// Creates a `ChatBoostSourceGiveaway` with its required fields set.
    pub fn new(giveaway_message_id: i64) -> Self {
        Self {
            source: "giveaway".to_owned(),
            giveaway_message_id,
            user: None,
            prize_star_count: None,
            is_unclaimed: None,
        }
    }
}

impl From<ChatBoostSourceGiveaway> for ChatBoostSource {
    fn from(value: ChatBoostSourceGiveaway) -> Self {
        ChatBoostSource::Giveaway {
            giveaway_message_id: value.giveaway_message_id,
            user: value.user,
            prize_star_count: value.prize_star_count,
            is_unclaimed: value.is_unclaimed,
        }
    }
}

/// The boost was obtained by subscribing to Telegram Premium or by gifting a Telegram Premium
/// subscription to another user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostSourcePremium {
    /// Source of the boost, always "premium"
    pub source: String,
    /// User that boosted the chat
    pub user: User,
}

impl ChatBoostSourcePremium {
    /// Creates a `ChatBoostSourcePremium` with its required fields set.
    pub fn new(user: User) -> Self {
        Self {
            source: "premium".to_owned(),
            user,
        }
    }
}

impl From<ChatBoostSourcePremium> for ChatBoostSource {
    fn from(value: ChatBoostSourcePremium) -> Self {
        ChatBoostSource::Premium { user: value.user }
    }
}

/// This object represents a boost added to a chat or changed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostUpdated {
    /// Chat which was boosted
    pub chat: Chat,
    /// Information about the chat boost
    pub boost: Box<ChatBoost>,
}

impl ChatBoostUpdated {
    /// Creates a `ChatBoostUpdated` with its required fields set.
    pub fn new(chat: Chat, boost: ChatBoost) -> Self {
        Self {
            chat,
            boost: Box::new(boost),
        }
    }
}

/// This object contains full information about a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatFullInfo {
    /// Unique identifier for this chat. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so a signed 64-bit integer or double-precision float type are safe for storing
    /// this identifier.
    pub id: i64,
    /// Type of the chat, can be either "private", "group", "supergroup" or "channel"
    #[serde(rename = "type")]
    pub type_: String,
    /// Optional. Title, for supergroups, channels and group chats
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional. Username, for private chats, supergroups and channels if available
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Optional. First name of the other party in a private chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Optional. Last name of the other party in a private chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional. True, if the supergroup chat is a forum (has topics enabled)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_forum: Option<bool>,
    /// Optional. True, if the chat is the direct messages chat of a channel
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_direct_messages: Option<bool>,
    /// Identifier of the accent color for the chat name and backgrounds of the chat photo, reply header,
    /// and link preview. See accent colors for more details.
    pub accent_color_id: i64,
    /// The maximum number of reactions that can be set on a message in the chat
    pub max_reaction_count: i64,
    /// Optional. Chat photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<ChatPhoto>,
    /// Optional. If non-empty, the list of all active chat usernames; for private chats, supergroups and
    /// channels
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_usernames: Option<Vec<String>>,
    /// Optional. For private chats, the date of birth of the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birthdate: Option<Birthdate>,
    /// Optional. For private chats with business accounts, the intro of the business
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_intro: Option<BusinessIntro>,
    /// Optional. For private chats with business accounts, the location of the business
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_location: Option<BusinessLocation>,
    /// Optional. For private chats with business accounts, the opening hours of the business
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_opening_hours: Option<BusinessOpeningHours>,
    /// Optional. For private chats, the personal channel of the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_chat: Option<Chat>,
    /// Optional. Information about the corresponding channel chat; for direct messages chats only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_chat: Option<Chat>,
    /// Optional. List of available reactions allowed in the chat. If omitted, then all emoji reactions are
    /// allowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_reactions: Option<Vec<ReactionType>>,
    /// Optional. Custom emoji identifier of the emoji chosen by the chat for the reply header and link
    /// preview background
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_custom_emoji_id: Option<String>,
    /// Optional. Identifier of the accent color for the chat's profile background. See profile accent
    /// colors for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_accent_color_id: Option<i64>,
    /// Optional. Custom emoji identifier of the emoji chosen by the chat for its profile background
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_background_custom_emoji_id: Option<String>,
    /// Optional. Custom emoji identifier of the emoji status of the chat or the other party in a private
    /// chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji_status_custom_emoji_id: Option<String>,
    /// Optional. Expiration date of the emoji status of the chat or the other party in a private chat, in
    /// Unix time, if any
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji_status_expiration_date: Option<i64>,
    /// Optional. Bio of the other party in a private chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    /// Optional. True, if privacy settings of the other party in the private chat allows to use
    /// tg://user?id=<user_id> links only in chats with the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_private_forwards: Option<bool>,
    /// Optional. True, if the privacy settings of the other party restrict sending voice and video note
    /// messages in the private chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_restricted_voice_and_video_messages: Option<bool>,
    /// Optional. True, if users need to join the supergroup before they can send messages
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join_to_send_messages: Option<bool>,
    /// Optional. True, if all users directly joining the supergroup without using an invite link need to be
    /// approved by supergroup administrators
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join_by_request: Option<bool>,
    /// Optional. Description, for groups, supergroups and channel chats
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional. Primary invite link, for groups, supergroups and channel chats
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invite_link: Option<String>,
    /// Optional. The most recent pinned message (by sending date)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_message: Option<Box<Message>>,
    /// Optional. Default chat member permissions, for groups and supergroups
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<ChatPermissions>,
    /// Information about types of gifts that are accepted by the chat or by the corresponding user for
    /// private chats
    pub accepted_gift_types: AcceptedGiftTypes,
    /// Optional. True, if paid media messages can be sent or forwarded to the channel chat. The field is
    /// available only for channel chats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_paid_media: Option<bool>,
    /// Optional. For supergroups, the minimum allowed delay between consecutive messages sent by each
    /// unprivileged user; in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slow_mode_delay: Option<i64>,
    /// Optional. For supergroups, the minimum number of boosts that a non-administrator user needs to add
    /// in order to ignore slow mode and chat permissions
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unrestrict_boost_count: Option<i64>,
    /// Optional. The time after which all messages sent to the chat will be automatically deleted; in
    /// seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_auto_delete_time: Option<i64>,
    /// Optional. True, if aggressive anti-spam checks are enabled in the supergroup. The field is only
    /// available to chat administrators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_aggressive_anti_spam_enabled: Option<bool>,
    /// Optional. True, if non-administrators can only get the list of bots and administrators in the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_hidden_members: Option<bool>,
    /// Optional. True, if messages from the chat can't be forwarded to other chats
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_protected_content: Option<bool>,
    /// Optional. True, if new chat members will have access to old messages; available only to chat
    /// administrators
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_visible_history: Option<bool>,
    /// Optional. For supergroups, name of the group sticker set
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker_set_name: Option<String>,
    /// Optional. True, if the bot can change the group sticker set
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_set_sticker_set: Option<bool>,
    /// Optional. For supergroups, the name of the group's custom emoji sticker set. Custom emoji from this
    /// set can be used by all users and bots in the group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_emoji_sticker_set_name: Option<String>,
    /// Optional. Unique identifier for the linked chat, i.e. the discussion group identifier for a channel
    /// and vice versa; for supergroups and channel chats. This identifier may be greater than 32 bits and
    /// some programming languages may have difficulty/silent defects in interpreting it. But it is smaller
    /// than 52 bits, so a signed 64 bit integer or double-precision float type are safe for storing this
    /// identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linked_chat_id: Option<i64>,
    /// Optional. For supergroups, the location to which the supergroup is connected
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<ChatLocation>,
    /// Optional. For private chats, the rating of the user if any
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<UserRating>,
    /// Optional. For private chats, the first audio added to the profile of the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_profile_audio: Option<Box<Audio>>,
    /// Optional. The color scheme based on a unique gift that must be used for the chat's name, message
    /// replies and link previews
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift_colors: Option<UniqueGiftColors>,
    /// Optional. The number of Telegram Stars a general user has to pay to send a message to the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_message_star_count: Option<i64>,
    /// Optional. The bot that processes join request queries in the chat. The field is only available to
    /// chat administrators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guard_bot: Option<User>,
    /// Optional. The Community to which the chat belongs
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community: Option<Community>,
    /// Optional. For private chats, the TON wallet card of the user, which is shown on their profile page
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ton_wallet_card: Option<TonWalletCard>,
    /// Optional. For private chats, supergroups and channels, the theme of the screen for sharing a link to
    /// the user or the chat; omitted if the default theme is used
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share_theme: Option<ChatShareTheme>,
}

impl ChatFullInfo {
    /// Creates a `ChatFullInfo` with its required fields set.
    pub fn new(
        id: i64,
        type_: impl Into<String>,
        accent_color_id: i64,
        max_reaction_count: i64,
        accepted_gift_types: AcceptedGiftTypes,
    ) -> Self {
        Self {
            id,
            type_: type_.into(),
            title: None,
            username: None,
            first_name: None,
            last_name: None,
            is_forum: None,
            is_direct_messages: None,
            accent_color_id,
            max_reaction_count,
            photo: None,
            active_usernames: None,
            birthdate: None,
            business_intro: None,
            business_location: None,
            business_opening_hours: None,
            personal_chat: None,
            parent_chat: None,
            available_reactions: None,
            background_custom_emoji_id: None,
            profile_accent_color_id: None,
            profile_background_custom_emoji_id: None,
            emoji_status_custom_emoji_id: None,
            emoji_status_expiration_date: None,
            bio: None,
            has_private_forwards: None,
            has_restricted_voice_and_video_messages: None,
            join_to_send_messages: None,
            join_by_request: None,
            description: None,
            invite_link: None,
            pinned_message: None,
            permissions: None,
            accepted_gift_types,
            can_send_paid_media: None,
            slow_mode_delay: None,
            unrestrict_boost_count: None,
            message_auto_delete_time: None,
            has_aggressive_anti_spam_enabled: None,
            has_hidden_members: None,
            has_protected_content: None,
            has_visible_history: None,
            sticker_set_name: None,
            can_set_sticker_set: None,
            custom_emoji_sticker_set_name: None,
            linked_chat_id: None,
            location: None,
            rating: None,
            first_profile_audio: None,
            unique_gift_colors: None,
            paid_message_star_count: None,
            guard_bot: None,
            community: None,
            ton_wallet_card: None,
            share_theme: None,
        }
    }
}

/// Represents an invite link for a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatInviteLink {
    /// The invite link. If the link was created by another chat administrator, then the second part of the
    /// link will be replaced with "...".
    pub invite_link: String,
    /// Creator of the link
    pub creator: User,
    /// True, if users joining the chat via the link need to be approved by chat administrators
    pub creates_join_request: bool,
    /// True, if the link is primary
    pub is_primary: bool,
    /// True, if the link is revoked
    pub is_revoked: bool,
    /// Optional. Invite link name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional. Point in time (Unix timestamp) when the link will expire or has been expired
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expire_date: Option<i64>,
    /// Optional. The maximum number of users that can be members of the chat simultaneously after joining
    /// the chat via this invite link; 1-99999
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_limit: Option<i64>,
    /// Optional. Number of pending join requests created using this link
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_join_request_count: Option<i64>,
    /// Optional. The number of seconds the subscription will be active for before the next payment
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_period: Option<i64>,
    /// Optional. The amount of Telegram Stars a user must pay initially and after each subsequent
    /// subscription period to be a member of the chat using the link
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_price: Option<i64>,
}

impl ChatInviteLink {
    /// Creates a `ChatInviteLink` with its required fields set.
    pub fn new(
        invite_link: impl Into<String>,
        creator: User,
        creates_join_request: bool,
        is_primary: bool,
        is_revoked: bool,
    ) -> Self {
        Self {
            invite_link: invite_link.into(),
            creator,
            creates_join_request,
            is_primary,
            is_revoked,
            name: None,
            expire_date: None,
            member_limit: None,
            pending_join_request_count: None,
            subscription_period: None,
            subscription_price: None,
        }
    }
}

/// Represents a join request sent to a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatJoinRequest {
    /// Chat to which the request was sent
    pub chat: Chat,
    /// User that sent the join request
    pub from: User,
    /// Identifier of a private chat with the user who sent the join request. This number may have more than
    /// 32 significant bits and some programming languages may have difficulty/silent defects in
    /// interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision
    /// float type are safe for storing this identifier. The bot can use this identifier for 5 minutes to
    /// send messages until the join request is processed, assuming no other administrator contacted the
    /// user.
    pub user_chat_id: i64,
    /// Date the request was sent in Unix time
    pub date: i64,
    /// Optional. Bio of the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    /// Optional. Chat invite link that was used by the user to send the join request
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invite_link: Option<Box<ChatInviteLink>>,
    /// Optional. Identifier of the join request query; for bots assigned to process join requests only. If
    /// present, then the bot must call sendChatJoinRequestWebApp or directly call
    /// answerChatJoinRequestQuery within 10 seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query_id: Option<String>,
}

impl ChatJoinRequest {
    /// Creates a `ChatJoinRequest` with its required fields set.
    pub fn new(chat: Chat, from: User, user_chat_id: i64, date: i64) -> Self {
        Self {
            chat,
            from,
            user_chat_id,
            date,
            bio: None,
            invite_link: None,
            query_id: None,
        }
    }
}

/// Represents a location to which a chat is connected.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatLocation {
    /// The location to which the supergroup is connected. Can't be a live location.
    pub location: Location,
    /// Location address; 1-64 characters, as defined by the chat owner
    pub address: String,
}

impl ChatLocation {
    /// Creates a `ChatLocation` with its required fields set.
    pub fn new(location: Location, address: impl Into<String>) -> Self {
        Self {
            location,
            address: address.into(),
        }
    }
}

/// This object contains information about one member of a chat. Currently, the following 6 types of
/// chat members are supported: - ChatMemberOwner - ChatMemberAdministrator - ChatMemberMember -
/// ChatMemberRestricted - ChatMemberLeft - ChatMemberBanned
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum ChatMember {
    /// Represents a chat member that owns the chat and has all administrator privileges.
    #[serde(rename = "creator")]
    Creator {
        /// Information about the user
        user: User,
        /// True, if the user's presence in the chat is hidden
        is_anonymous: bool,
        /// Optional. Custom title for this user
        #[serde(default, skip_serializing_if = "Option::is_none")]
        custom_title: Option<String>,
    },
    /// Represents a chat member that has some additional privileges.
    #[serde(rename = "administrator")]
    Administrator {
        /// Information about the user
        user: User,
        /// True, if the bot is allowed to edit administrator privileges of that user
        can_be_edited: bool,
        /// True, if the user's presence in the chat is hidden
        is_anonymous: bool,
        /// True, if the administrator can access the chat event log, get boost list, see hidden supergroup and
        /// channel members, report spam messages, ignore slow mode, and send messages to the chat without
        /// paying Telegram Stars. Implied by any other administrator privilege.
        can_manage_chat: bool,
        /// True, if the administrator can delete messages of other users
        can_delete_messages: bool,
        /// True, if the administrator can manage video chats
        can_manage_video_chats: bool,
        /// True, if the administrator can restrict, ban or unban chat members, or access supergroup statistics
        can_restrict_members: bool,
        /// True, if the administrator can add new administrators with a subset of their own privileges or
        /// demote administrators that they have promoted, directly or indirectly (promoted by administrators
        /// that were appointed by the user)
        can_promote_members: bool,
        /// True, if the user is allowed to change the chat title, photo and other settings
        can_change_info: bool,
        /// True, if the user is allowed to invite new users to the chat
        can_invite_users: bool,
        /// True, if the administrator can post stories to the chat
        can_post_stories: bool,
        /// True, if the administrator can edit stories posted by other users, post stories to the chat page,
        /// pin chat stories, and access the chat's story archive
        can_edit_stories: bool,
        /// True, if the administrator can delete stories posted by other users
        can_delete_stories: bool,
        /// Optional. True, if the administrator can post messages in the channel, approve suggested posts, or
        /// access channel statistics; for channels only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        can_post_messages: Option<bool>,
        /// Optional. True, if the administrator can edit messages of other users and can pin messages; for
        /// channels only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        can_edit_messages: Option<bool>,
        /// Optional. True, if the user is allowed to pin messages; for groups and supergroups only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        can_pin_messages: Option<bool>,
        /// Optional. True, if the user is allowed to create, rename, close, and reopen forum topics; for
        /// supergroups only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        can_manage_topics: Option<bool>,
        /// Optional. True, if the administrator can manage direct messages of the channel and decline suggested
        /// posts; for channels only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        can_manage_direct_messages: Option<bool>,
        /// Optional. True, if the administrator can edit the tags of regular members; for groups and
        /// supergroups only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        can_manage_tags: Option<bool>,
        /// True, if the administrator can manage chat welcome messages or directly send them in the case of
        /// bots
        can_send_welcome_messages: bool,
        /// Optional. Custom title for this user
        #[serde(default, skip_serializing_if = "Option::is_none")]
        custom_title: Option<String>,
    },
    /// Represents a chat member that has no additional privileges or restrictions.
    #[serde(rename = "member")]
    Member {
        /// Optional. Tag of the member
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tag: Option<String>,
        /// Information about the user
        user: User,
        /// Optional. Date when the user's subscription will expire; Unix time
        #[serde(default, skip_serializing_if = "Option::is_none")]
        until_date: Option<i64>,
    },
    /// Represents a chat member that is under certain restrictions in the chat. Supergroups only.
    #[serde(rename = "restricted")]
    Restricted {
        /// Optional. Tag of the member
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tag: Option<String>,
        /// Information about the user
        user: User,
        /// True, if the user is a member of the chat at the moment of the request
        is_member: bool,
        /// True, if the user is allowed to send text messages, rich messages, contacts, giveaways, giveaway
        /// winners, invoices, locations and venues
        can_send_messages: bool,
        /// True, if the user is allowed to send audios
        can_send_audios: bool,
        /// True, if the user is allowed to send documents
        can_send_documents: bool,
        /// True, if the user is allowed to send photos
        can_send_photos: bool,
        /// True, if the user is allowed to send videos
        can_send_videos: bool,
        /// True, if the user is allowed to send video notes
        can_send_video_notes: bool,
        /// True, if the user is allowed to send voice notes
        can_send_voice_notes: bool,
        /// True, if the user is allowed to send polls and checklists
        can_send_polls: bool,
        /// True, if the user is allowed to send animations, games, stickers, widgets and use inline bots
        can_send_other_messages: bool,
        /// True, if the user is allowed to add web page previews to their messages
        can_add_web_page_previews: bool,
        /// True, if the user is allowed to react to messages
        can_react_to_messages: bool,
        /// True, if the user is allowed to edit their own tag
        can_edit_tag: bool,
        /// True, if the user is allowed to change the chat title, photo and other settings
        can_change_info: bool,
        /// True, if the user is allowed to invite new users to the chat
        can_invite_users: bool,
        /// True, if the user is allowed to pin messages
        can_pin_messages: bool,
        /// True, if the user is allowed to create forum topics
        can_manage_topics: bool,
        /// Date when restrictions will be lifted for this user; Unix time. If 0, then the user is restricted
        /// forever.
        until_date: i64,
    },
    /// Represents a chat member that isn't currently a member of the chat, but may join it themselves.
    #[serde(rename = "left")]
    Left {
        /// Information about the user
        user: User,
    },
    /// Represents a chat member that was banned in the chat and can't return to the chat or view chat
    /// messages.
    #[serde(rename = "kicked")]
    Kicked {
        /// Information about the user
        user: User,
        /// Date when restrictions will be lifted for this user; Unix time. If 0, then the user is banned
        /// forever.
        until_date: i64,
    },
}

/// Represents a chat member that has some additional privileges.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberAdministrator {
    /// The member's status in the chat, always "administrator"
    pub status: String,
    /// Information about the user
    pub user: User,
    /// True, if the bot is allowed to edit administrator privileges of that user
    pub can_be_edited: bool,
    /// True, if the user's presence in the chat is hidden
    pub is_anonymous: bool,
    /// True, if the administrator can access the chat event log, get boost list, see hidden supergroup and
    /// channel members, report spam messages, ignore slow mode, and send messages to the chat without
    /// paying Telegram Stars. Implied by any other administrator privilege.
    pub can_manage_chat: bool,
    /// True, if the administrator can delete messages of other users
    pub can_delete_messages: bool,
    /// True, if the administrator can manage video chats
    pub can_manage_video_chats: bool,
    /// True, if the administrator can restrict, ban or unban chat members, or access supergroup statistics
    pub can_restrict_members: bool,
    /// True, if the administrator can add new administrators with a subset of their own privileges or
    /// demote administrators that they have promoted, directly or indirectly (promoted by administrators
    /// that were appointed by the user)
    pub can_promote_members: bool,
    /// True, if the user is allowed to change the chat title, photo and other settings
    pub can_change_info: bool,
    /// True, if the user is allowed to invite new users to the chat
    pub can_invite_users: bool,
    /// True, if the administrator can post stories to the chat
    pub can_post_stories: bool,
    /// True, if the administrator can edit stories posted by other users, post stories to the chat page,
    /// pin chat stories, and access the chat's story archive
    pub can_edit_stories: bool,
    /// True, if the administrator can delete stories posted by other users
    pub can_delete_stories: bool,
    /// Optional. True, if the administrator can post messages in the channel, approve suggested posts, or
    /// access channel statistics; for channels only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_post_messages: Option<bool>,
    /// Optional. True, if the administrator can edit messages of other users and can pin messages; for
    /// channels only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_messages: Option<bool>,
    /// Optional. True, if the user is allowed to pin messages; for groups and supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_pin_messages: Option<bool>,
    /// Optional. True, if the user is allowed to create, rename, close, and reopen forum topics; for
    /// supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_topics: Option<bool>,
    /// Optional. True, if the administrator can manage direct messages of the channel and decline suggested
    /// posts; for channels only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_direct_messages: Option<bool>,
    /// Optional. True, if the administrator can edit the tags of regular members; for groups and
    /// supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_tags: Option<bool>,
    /// True, if the administrator can manage chat welcome messages or directly send them in the case of
    /// bots
    pub can_send_welcome_messages: bool,
    /// Optional. Custom title for this user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
}

impl ChatMemberAdministrator {
    /// Creates a `ChatMemberAdministrator` with its required fields set.
    pub fn new(
        user: User,
        can_be_edited: bool,
        is_anonymous: bool,
        can_manage_chat: bool,
        can_delete_messages: bool,
        can_manage_video_chats: bool,
        can_restrict_members: bool,
        can_promote_members: bool,
        can_change_info: bool,
        can_invite_users: bool,
        can_post_stories: bool,
        can_edit_stories: bool,
        can_delete_stories: bool,
        can_send_welcome_messages: bool,
    ) -> Self {
        Self {
            status: "administrator".to_owned(),
            user,
            can_be_edited,
            is_anonymous,
            can_manage_chat,
            can_delete_messages,
            can_manage_video_chats,
            can_restrict_members,
            can_promote_members,
            can_change_info,
            can_invite_users,
            can_post_stories,
            can_edit_stories,
            can_delete_stories,
            can_post_messages: None,
            can_edit_messages: None,
            can_pin_messages: None,
            can_manage_topics: None,
            can_manage_direct_messages: None,
            can_manage_tags: None,
            can_send_welcome_messages,
            custom_title: None,
        }
    }
}

impl From<ChatMemberAdministrator> for ChatMember {
    fn from(value: ChatMemberAdministrator) -> Self {
        ChatMember::Administrator {
            user: value.user,
            can_be_edited: value.can_be_edited,
            is_anonymous: value.is_anonymous,
            can_manage_chat: value.can_manage_chat,
            can_delete_messages: value.can_delete_messages,
            can_manage_video_chats: value.can_manage_video_chats,
            can_restrict_members: value.can_restrict_members,
            can_promote_members: value.can_promote_members,
            can_change_info: value.can_change_info,
            can_invite_users: value.can_invite_users,
            can_post_stories: value.can_post_stories,
            can_edit_stories: value.can_edit_stories,
            can_delete_stories: value.can_delete_stories,
            can_post_messages: value.can_post_messages,
            can_edit_messages: value.can_edit_messages,
            can_pin_messages: value.can_pin_messages,
            can_manage_topics: value.can_manage_topics,
            can_manage_direct_messages: value.can_manage_direct_messages,
            can_manage_tags: value.can_manage_tags,
            can_send_welcome_messages: value.can_send_welcome_messages,
            custom_title: value.custom_title,
        }
    }
}

/// Represents a chat member that was banned in the chat and can't return to the chat or view chat
/// messages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberBanned {
    /// The member's status in the chat, always "kicked"
    pub status: String,
    /// Information about the user
    pub user: User,
    /// Date when restrictions will be lifted for this user; Unix time. If 0, then the user is banned
    /// forever.
    pub until_date: i64,
}

impl ChatMemberBanned {
    /// Creates a `ChatMemberBanned` with its required fields set.
    pub fn new(user: User, until_date: i64) -> Self {
        Self {
            status: "kicked".to_owned(),
            user,
            until_date,
        }
    }
}

impl From<ChatMemberBanned> for ChatMember {
    fn from(value: ChatMemberBanned) -> Self {
        ChatMember::Kicked {
            user: value.user,
            until_date: value.until_date,
        }
    }
}

/// Represents a chat member that isn't currently a member of the chat, but may join it themselves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberLeft {
    /// The member's status in the chat, always "left"
    pub status: String,
    /// Information about the user
    pub user: User,
}

impl ChatMemberLeft {
    /// Creates a `ChatMemberLeft` with its required fields set.
    pub fn new(user: User) -> Self {
        Self {
            status: "left".to_owned(),
            user,
        }
    }
}

impl From<ChatMemberLeft> for ChatMember {
    fn from(value: ChatMemberLeft) -> Self {
        ChatMember::Left { user: value.user }
    }
}

/// Represents a chat member that has no additional privileges or restrictions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberMember {
    /// The member's status in the chat, always "member"
    pub status: String,
    /// Optional. Tag of the member
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Information about the user
    pub user: User,
    /// Optional. Date when the user's subscription will expire; Unix time
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until_date: Option<i64>,
}

impl ChatMemberMember {
    /// Creates a `ChatMemberMember` with its required fields set.
    pub fn new(user: User) -> Self {
        Self {
            status: "member".to_owned(),
            tag: None,
            user,
            until_date: None,
        }
    }
}

impl From<ChatMemberMember> for ChatMember {
    fn from(value: ChatMemberMember) -> Self {
        ChatMember::Member {
            tag: value.tag,
            user: value.user,
            until_date: value.until_date,
        }
    }
}

/// Represents a chat member that owns the chat and has all administrator privileges.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberOwner {
    /// The member's status in the chat, always "creator"
    pub status: String,
    /// Information about the user
    pub user: User,
    /// True, if the user's presence in the chat is hidden
    pub is_anonymous: bool,
    /// Optional. Custom title for this user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
}

impl ChatMemberOwner {
    /// Creates a `ChatMemberOwner` with its required fields set.
    pub fn new(user: User, is_anonymous: bool) -> Self {
        Self {
            status: "creator".to_owned(),
            user,
            is_anonymous,
            custom_title: None,
        }
    }
}

impl From<ChatMemberOwner> for ChatMember {
    fn from(value: ChatMemberOwner) -> Self {
        ChatMember::Creator {
            user: value.user,
            is_anonymous: value.is_anonymous,
            custom_title: value.custom_title,
        }
    }
}

/// Represents a chat member that is under certain restrictions in the chat. Supergroups only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberRestricted {
    /// The member's status in the chat, always "restricted"
    pub status: String,
    /// Optional. Tag of the member
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Information about the user
    pub user: User,
    /// True, if the user is a member of the chat at the moment of the request
    pub is_member: bool,
    /// True, if the user is allowed to send text messages, rich messages, contacts, giveaways, giveaway
    /// winners, invoices, locations and venues
    pub can_send_messages: bool,
    /// True, if the user is allowed to send audios
    pub can_send_audios: bool,
    /// True, if the user is allowed to send documents
    pub can_send_documents: bool,
    /// True, if the user is allowed to send photos
    pub can_send_photos: bool,
    /// True, if the user is allowed to send videos
    pub can_send_videos: bool,
    /// True, if the user is allowed to send video notes
    pub can_send_video_notes: bool,
    /// True, if the user is allowed to send voice notes
    pub can_send_voice_notes: bool,
    /// True, if the user is allowed to send polls and checklists
    pub can_send_polls: bool,
    /// True, if the user is allowed to send animations, games, stickers, widgets and use inline bots
    pub can_send_other_messages: bool,
    /// True, if the user is allowed to add web page previews to their messages
    pub can_add_web_page_previews: bool,
    /// True, if the user is allowed to react to messages
    pub can_react_to_messages: bool,
    /// True, if the user is allowed to edit their own tag
    pub can_edit_tag: bool,
    /// True, if the user is allowed to change the chat title, photo and other settings
    pub can_change_info: bool,
    /// True, if the user is allowed to invite new users to the chat
    pub can_invite_users: bool,
    /// True, if the user is allowed to pin messages
    pub can_pin_messages: bool,
    /// True, if the user is allowed to create forum topics
    pub can_manage_topics: bool,
    /// Date when restrictions will be lifted for this user; Unix time. If 0, then the user is restricted
    /// forever.
    pub until_date: i64,
}

impl ChatMemberRestricted {
    /// Creates a `ChatMemberRestricted` with its required fields set.
    pub fn new(
        user: User,
        is_member: bool,
        can_send_messages: bool,
        can_send_audios: bool,
        can_send_documents: bool,
        can_send_photos: bool,
        can_send_videos: bool,
        can_send_video_notes: bool,
        can_send_voice_notes: bool,
        can_send_polls: bool,
        can_send_other_messages: bool,
        can_add_web_page_previews: bool,
        can_react_to_messages: bool,
        can_edit_tag: bool,
        can_change_info: bool,
        can_invite_users: bool,
        can_pin_messages: bool,
        can_manage_topics: bool,
        until_date: i64,
    ) -> Self {
        Self {
            status: "restricted".to_owned(),
            tag: None,
            user,
            is_member,
            can_send_messages,
            can_send_audios,
            can_send_documents,
            can_send_photos,
            can_send_videos,
            can_send_video_notes,
            can_send_voice_notes,
            can_send_polls,
            can_send_other_messages,
            can_add_web_page_previews,
            can_react_to_messages,
            can_edit_tag,
            can_change_info,
            can_invite_users,
            can_pin_messages,
            can_manage_topics,
            until_date,
        }
    }
}

impl From<ChatMemberRestricted> for ChatMember {
    fn from(value: ChatMemberRestricted) -> Self {
        ChatMember::Restricted {
            tag: value.tag,
            user: value.user,
            is_member: value.is_member,
            can_send_messages: value.can_send_messages,
            can_send_audios: value.can_send_audios,
            can_send_documents: value.can_send_documents,
            can_send_photos: value.can_send_photos,
            can_send_videos: value.can_send_videos,
            can_send_video_notes: value.can_send_video_notes,
            can_send_voice_notes: value.can_send_voice_notes,
            can_send_polls: value.can_send_polls,
            can_send_other_messages: value.can_send_other_messages,
            can_add_web_page_previews: value.can_add_web_page_previews,
            can_react_to_messages: value.can_react_to_messages,
            can_edit_tag: value.can_edit_tag,
            can_change_info: value.can_change_info,
            can_invite_users: value.can_invite_users,
            can_pin_messages: value.can_pin_messages,
            can_manage_topics: value.can_manage_topics,
            until_date: value.until_date,
        }
    }
}

/// This object represents changes in the status of a chat member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberUpdated {
    /// Chat the user belongs to
    pub chat: Chat,
    /// Performer of the action, which resulted in the change
    pub from: User,
    /// Date the change was done in Unix time
    pub date: i64,
    /// Previous information about the chat member
    pub old_chat_member: Box<ChatMember>,
    /// New information about the chat member
    pub new_chat_member: Box<ChatMember>,
    /// Optional. Chat invite link, which was used by the user to join the chat; for joining by invite link
    /// events only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invite_link: Option<Box<ChatInviteLink>>,
    /// Optional. True, if the user joined the chat after sending a direct join request without using an
    /// invite link and being approved by an administrator
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_join_request: Option<bool>,
    /// Optional. True, if the user joined the chat via a chat folder invite link
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_chat_folder_invite_link: Option<bool>,
}

impl ChatMemberUpdated {
    /// Creates a `ChatMemberUpdated` with its required fields set.
    pub fn new(
        chat: Chat,
        from: User,
        date: i64,
        old_chat_member: ChatMember,
        new_chat_member: ChatMember,
    ) -> Self {
        Self {
            chat,
            from,
            date,
            old_chat_member: Box::new(old_chat_member),
            new_chat_member: Box::new(new_chat_member),
            invite_link: None,
            via_join_request: None,
            via_chat_folder_invite_link: None,
        }
    }
}

/// Describes a service message about an ownership change in the chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatOwnerChanged {
    /// The new owner of the chat
    pub new_owner: User,
}

impl ChatOwnerChanged {
    /// Creates a `ChatOwnerChanged` with its required fields set.
    pub fn new(new_owner: User) -> Self {
        Self { new_owner }
    }
}

/// Describes a service message about the chat owner leaving the chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatOwnerLeft {
    /// Optional. The user who will become the new owner of the chat if the previous owner does not return
    /// to the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_owner: Option<User>,
}

impl ChatOwnerLeft {
    /// Creates a `ChatOwnerLeft` with its required fields set.
    pub fn new() -> Self {
        Self { new_owner: None }
    }
}

/// Describes actions that a non-administrator user is allowed to take in a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatPermissions {
    /// Optional. True, if the user is allowed to send text messages, rich messages, contacts, giveaways,
    /// giveaway winners, invoices, locations and venues
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_messages: Option<bool>,
    /// Optional. True, if the user is allowed to send audios
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_audios: Option<bool>,
    /// Optional. True, if the user is allowed to send documents
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_documents: Option<bool>,
    /// Optional. True, if the user is allowed to send photos
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_photos: Option<bool>,
    /// Optional. True, if the user is allowed to send videos
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_videos: Option<bool>,
    /// Optional. True, if the user is allowed to send video notes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_video_notes: Option<bool>,
    /// Optional. True, if the user is allowed to send voice notes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_voice_notes: Option<bool>,
    /// Optional. True, if the user is allowed to send polls and checklists
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_polls: Option<bool>,
    /// Optional. True, if the user is allowed to send animations, games, stickers, widgets and use inline
    /// bots
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_other_messages: Option<bool>,
    /// Optional. True, if the user is allowed to add web page previews to their messages
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_add_web_page_previews: Option<bool>,
    /// Optional. True, if the user is allowed to react to messages. If omitted, defaults to the value of
    /// can_send_messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_react_to_messages: Option<bool>,
    /// Optional. True, if the user is allowed to edit their own tag. If omitted, defaults to the value of
    /// can_pin_messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_tag: Option<bool>,
    /// Optional. True, if the user is allowed to change the chat title, photo and other settings. Ignored
    /// in public supergroups.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_change_info: Option<bool>,
    /// Optional. True, if the user is allowed to invite new users to the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_invite_users: Option<bool>,
    /// Optional. True, if the user is allowed to pin messages. Ignored in public supergroups.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_pin_messages: Option<bool>,
    /// Optional. True, if the user is allowed to create forum topics. If omitted, defaults to the value of
    /// can_pin_messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_topics: Option<bool>,
}

impl ChatPermissions {
    /// Creates a `ChatPermissions` with its required fields set.
    pub fn new() -> Self {
        Self {
            can_send_messages: None,
            can_send_audios: None,
            can_send_documents: None,
            can_send_photos: None,
            can_send_videos: None,
            can_send_video_notes: None,
            can_send_voice_notes: None,
            can_send_polls: None,
            can_send_other_messages: None,
            can_add_web_page_previews: None,
            can_react_to_messages: None,
            can_edit_tag: None,
            can_change_info: None,
            can_invite_users: None,
            can_pin_messages: None,
            can_manage_topics: None,
        }
    }
}

/// This object represents a chat photo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatPhoto {
    /// File identifier of small (160x160) chat photo. This file_id can be used only for photo download and
    /// only for as long as the photo is not changed.
    pub small_file_id: String,
    /// Unique file identifier of small (160x160) chat photo, which is supposed to be the same over time and
    /// for different bots. Can't be used to download or reuse the file.
    pub small_file_unique_id: String,
    /// File identifier of big (640x640) chat photo. This file_id can be used only for photo download and
    /// only for as long as the photo is not changed.
    pub big_file_id: String,
    /// Unique file identifier of big (640x640) chat photo, which is supposed to be the same over time and
    /// for different bots. Can't be used to download or reuse the file.
    pub big_file_unique_id: String,
}

impl ChatPhoto {
    /// Creates a `ChatPhoto` with its required fields set.
    pub fn new(
        small_file_id: impl Into<String>,
        small_file_unique_id: impl Into<String>,
        big_file_id: impl Into<String>,
        big_file_unique_id: impl Into<String>,
    ) -> Self {
        Self {
            small_file_id: small_file_id.into(),
            small_file_unique_id: small_file_unique_id.into(),
            big_file_id: big_file_id.into(),
            big_file_unique_id: big_file_unique_id.into(),
        }
    }
}

/// This object describes the theme of the screen for sharing a link to a user or a chat. Currently, it
/// can be one of - ChatShareThemeEmoji - ChatShareThemeUniqueGift
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ChatShareTheme {
    /// The theme with emoji placed on a background.
    #[serde(rename = "emoji")]
    Emoji {
        /// The emoji; 0-6 regular or custom emoji
        emojis: Vec<EmojiType>,
        /// Optional. Identifier of the backdrop used as the background; omitted if the default background is
        /// used. Use getChatShareThemeBackdrops to get details about the backdrop.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        background_backdrop_id: Option<i64>,
    },
    /// The theme based on a unique gift owned by the user or the chat.
    #[serde(rename = "unique_gift")]
    UniqueGift {
        /// The gift
        gift: Box<UniqueGift>,
    },
}

/// This object describes a backdrop, which can be used as the background of a theme of the screen for
/// sharing a link to a user or a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatShareThemeBackdrop {
    /// Unique identifier of the backdrop
    pub id: i64,
    /// Name of the backdrop
    pub name: String,
    /// Colors of the backdrop
    pub colors: UniqueGiftBackdropColors,
}

impl ChatShareThemeBackdrop {
    /// Creates a `ChatShareThemeBackdrop` with its required fields set.
    pub fn new(id: i64, name: impl Into<String>, colors: UniqueGiftBackdropColors) -> Self {
        Self {
            id,
            name: name.into(),
            colors,
        }
    }
}

/// This object contains a list of backdrops, which can be used as the background of a theme of the
/// screen for sharing a link to a user or a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatShareThemeBackdrops {
    /// The list of backdrops
    pub backdrops: Vec<ChatShareThemeBackdrop>,
}

impl ChatShareThemeBackdrops {
    /// Creates a `ChatShareThemeBackdrops` with its required fields set.
    pub fn new(backdrops: Vec<ChatShareThemeBackdrop>) -> Self {
        Self { backdrops }
    }
}

/// The theme with emoji placed on a background.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatShareThemeEmoji {
    /// Type of the theme, always "emoji"
    #[serde(rename = "type")]
    pub type_: String,
    /// The emoji; 0-6 regular or custom emoji
    pub emojis: Vec<EmojiType>,
    /// Optional. Identifier of the backdrop used as the background; omitted if the default background is
    /// used. Use getChatShareThemeBackdrops to get details about the backdrop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_backdrop_id: Option<i64>,
}

impl ChatShareThemeEmoji {
    /// Creates a `ChatShareThemeEmoji` with its required fields set.
    pub fn new(emojis: Vec<EmojiType>) -> Self {
        Self {
            type_: "emoji".to_owned(),
            emojis,
            background_backdrop_id: None,
        }
    }
}

impl From<ChatShareThemeEmoji> for ChatShareTheme {
    fn from(value: ChatShareThemeEmoji) -> Self {
        ChatShareTheme::Emoji {
            emojis: value.emojis,
            background_backdrop_id: value.background_backdrop_id,
        }
    }
}

/// The theme based on a unique gift owned by the user or the chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatShareThemeUniqueGift {
    /// Type of the theme, always "unique_gift"
    #[serde(rename = "type")]
    pub type_: String,
    /// The gift
    pub gift: Box<UniqueGift>,
}

impl ChatShareThemeUniqueGift {
    /// Creates a `ChatShareThemeUniqueGift` with its required fields set.
    pub fn new(gift: UniqueGift) -> Self {
        Self {
            type_: "unique_gift".to_owned(),
            gift: Box::new(gift),
        }
    }
}

impl From<ChatShareThemeUniqueGift> for ChatShareTheme {
    fn from(value: ChatShareThemeUniqueGift) -> Self {
        ChatShareTheme::UniqueGift { gift: value.gift }
    }
}

/// This object contains information about a chat that was shared with the bot using a
/// KeyboardButtonRequestChat button.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatShared {
    /// Identifier of the request
    pub request_id: i64,
    /// Identifier of the shared chat. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so a 64-bit integer or double-precision float type are safe for storing this
    /// identifier. The bot may not have access to the chat and could be unable to use this identifier,
    /// unless the chat is already known to the bot by some other means.
    pub chat_id: i64,
    /// Optional. Title of the chat, if the title was requested by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional. Username of the chat, if the username was requested by the bot and available
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Optional. Available sizes of the chat photo, if the photo was requested by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
}

impl ChatShared {
    /// Creates a `ChatShared` with its required fields set.
    pub fn new(request_id: i64, chat_id: i64) -> Self {
        Self {
            request_id,
            chat_id,
            title: None,
            username: None,
            photo: None,
        }
    }
}

/// Describes a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Checklist {
    /// Title of the checklist
    pub title: String,
    /// Optional. Special entities that appear in the checklist title
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_entities: Option<Vec<MessageEntity>>,
    /// List of tasks in the checklist
    pub tasks: Vec<ChecklistTask>,
    /// Optional. True, if users other than the creator of the list can add tasks to the list
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub others_can_add_tasks: Option<bool>,
    /// Optional. True, if users other than the creator of the list can mark tasks as done or not done
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub others_can_mark_tasks_as_done: Option<bool>,
}

impl Checklist {
    /// Creates a `Checklist` with its required fields set.
    pub fn new(title: impl Into<String>, tasks: Vec<ChecklistTask>) -> Self {
        Self {
            title: title.into(),
            title_entities: None,
            tasks,
            others_can_add_tasks: None,
            others_can_mark_tasks_as_done: None,
        }
    }
}

/// Describes a task in a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChecklistTask {
    /// Unique identifier of the task
    pub id: i64,
    /// Text of the task
    pub text: String,
    /// Optional. Special entities that appear in the task text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<MessageEntity>>,
    /// Optional. User that completed the task; omitted if the task wasn't completed by a user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_by_user: Option<User>,
    /// Optional. Chat that completed the task; omitted if the task wasn't completed by a chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_by_chat: Option<Chat>,
    /// Optional. Point in time (Unix timestamp) when the task was completed; 0 if the task wasn't completed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completion_date: Option<i64>,
}

impl ChecklistTask {
    /// Creates a `ChecklistTask` with its required fields set.
    pub fn new(id: i64, text: impl Into<String>) -> Self {
        Self {
            id,
            text: text.into(),
            text_entities: None,
            completed_by_user: None,
            completed_by_chat: None,
            completion_date: None,
        }
    }
}

/// Describes a service message about tasks added to a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChecklistTasksAdded {
    /// Optional. Message containing the checklist to which the tasks were added. Note that the Message
    /// object in this field will not contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_message: Option<Box<Message>>,
    /// List of tasks added to the checklist
    pub tasks: Vec<ChecklistTask>,
}

impl ChecklistTasksAdded {
    /// Creates a `ChecklistTasksAdded` with its required fields set.
    pub fn new(tasks: Vec<ChecklistTask>) -> Self {
        Self {
            checklist_message: None,
            tasks,
        }
    }
}

/// Describes a service message about checklist tasks marked as done or not done.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChecklistTasksDone {
    /// Optional. Message containing the checklist whose tasks were marked as done or not done. Note that
    /// the Message object in this field will not contain the reply_to_message field even if it itself is a
    /// reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_message: Option<Box<Message>>,
    /// Optional. Identifiers of the tasks that were marked as done
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marked_as_done_task_ids: Option<Vec<i64>>,
    /// Optional. Identifiers of the tasks that were marked as not done
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marked_as_not_done_task_ids: Option<Vec<i64>>,
}

impl ChecklistTasksDone {
    /// Creates a `ChecklistTasksDone` with its required fields set.
    pub fn new() -> Self {
        Self {
            checklist_message: None,
            marked_as_done_task_ids: None,
            marked_as_not_done_task_ids: None,
        }
    }
}

/// Represents a result of an inline query that was chosen by the user and sent to their chat partner.
/// Note: It is necessary to enable inline feedback via @BotFather or using the parameter
/// inline_feedback_share_denominator of the method setMySettings in order to receive these objects in
/// updates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChosenInlineResult {
    /// The unique identifier for the result that was chosen
    pub result_id: String,
    /// The user that chose the result
    pub from: User,
    /// Optional. Sender location, only for bots that enabled user location requests via @BotFather or using
    /// the parameter needs_inline_query_location of the method setMySettings
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Optional. Identifier of the sent inline message. Available only if there is an inline keyboard
    /// attached to the message. Will be also received in callback queries and can be used to edit the
    /// message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// The query that was used to obtain the result
    pub query: String,
}

impl ChosenInlineResult {
    /// Creates a `ChosenInlineResult` with its required fields set.
    pub fn new(result_id: impl Into<String>, from: User, query: impl Into<String>) -> Self {
        Self {
            result_id: result_id.into(),
            from,
            location: None,
            inline_message_id: None,
            query: query.into(),
        }
    }
}

/// Represents a community (a group of chats).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Community {
    /// Unique identifier for this community. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so a signed 64-bit integer or double-precision float type are safe for storing
    /// this identifier.
    pub id: i64,
    /// Name of the community
    pub name: String,
}

impl Community {
    /// Creates a `Community` with its required fields set.
    pub fn new(id: i64, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
        }
    }
}

/// Describes a service message about a chat or a bot being added to a community.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommunityChatAdded {
    /// The new community to which the chat or the bot belongs
    pub community: Community,
}

impl CommunityChatAdded {
    /// Creates a `CommunityChatAdded` with its required fields set.
    pub fn new(community: Community) -> Self {
        Self { community }
    }
}

/// Describes a service message about a chat being joined by a user from a community.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommunityChatJoined {
    /// The community from which the chat was joined
    pub community: Community,
}

impl CommunityChatJoined {
    /// Creates a `CommunityChatJoined` with its required fields set.
    pub fn new(community: Community) -> Self {
        Self { community }
    }
}

/// Describes a service message about a chat or a bot being removed from a community. Currently holds no
/// information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommunityChatRemoved {}

impl CommunityChatRemoved {
    /// Creates a `CommunityChatRemoved` with its required fields set.
    pub fn new() -> Self {
        Self {}
    }
}

/// This object represents a phone contact.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Contact {
    /// Contact's phone number
    pub phone_number: String,
    /// Contact's first name
    pub first_name: String,
    /// Optional. Contact's last name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional. Contact's user identifier in Telegram. This number may have more than 32 significant bits
    /// and some programming languages may have difficulty/silent defects in interpreting it. But it has at
    /// most 52 significant bits, so a 64-bit integer or double-precision float type are safe for storing
    /// this identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// Optional. Additional data about the contact in the form of a vCard
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vcard: Option<String>,
}

impl Contact {
    /// Creates a `Contact` with its required fields set.
    pub fn new(phone_number: impl Into<String>, first_name: impl Into<String>) -> Self {
        Self {
            phone_number: phone_number.into(),
            first_name: first_name.into(),
            last_name: None,
            user_id: None,
            vcard: None,
        }
    }
}

/// This object represents an inline keyboard button that copies specified text to the clipboard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CopyTextButton {
    /// The text to be copied to the clipboard; 1-256 characters
    pub text: String,
}

impl CopyTextButton {
    /// Creates a `CopyTextButton` with its required fields set.
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

/// This object represents an animated emoji that displays a random value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dice {
    /// Emoji on which the dice throw animation is based
    pub emoji: String,
    /// Value of the dice, 1-6 for "🎲", "🎯" and "🎳" base emoji, 1-5 for "🏀" and "⚽" base emoji, 1-64 for "🎰"
    /// base emoji
    pub value: i64,
}

impl Dice {
    /// Creates a `Dice` with its required fields set.
    pub fn new(emoji: impl Into<String>, value: i64) -> Self {
        Self {
            emoji: emoji.into(),
            value,
        }
    }
}

/// Describes a service message about a change in the price of direct messages sent to a channel chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DirectMessagePriceChanged {
    /// True, if direct messages are enabled for the channel chat; False otherwise
    pub are_direct_messages_enabled: bool,
    /// Optional. The new number of Telegram Stars that must be paid by users for each direct message sent
    /// to the channel. Does not apply to users who have been exempted by administrators. Defaults to 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_message_star_count: Option<i64>,
}

impl DirectMessagePriceChanged {
    /// Creates a `DirectMessagePriceChanged` with its required fields set.
    pub fn new(are_direct_messages_enabled: bool) -> Self {
        Self {
            are_direct_messages_enabled,
            direct_message_star_count: None,
        }
    }
}

/// Describes a topic of a direct messages chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DirectMessagesTopic {
    /// Unique identifier of the topic. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so a 64-bit integer or double-precision float type are safe for storing this
    /// identifier.
    pub topic_id: i64,
    /// Optional. Information about the user that created the topic. Currently, it is always present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
}

impl DirectMessagesTopic {
    /// Creates a `DirectMessagesTopic` with its required fields set.
    pub fn new(topic_id: i64) -> Self {
        Self {
            topic_id,
            user: None,
        }
    }
}

/// This object represents a disabled button which does nothing. Currently holds no information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisabledButton {}

impl DisabledButton {
    /// Creates a `DisabledButton` with its required fields set.
    pub fn new() -> Self {
        Self {}
    }
}

/// This object represents a general file (as opposed to photos, voice messages and audio files).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Document {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots.
    /// Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Optional. Document thumbnail as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
    /// Optional. Original filename as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Optional. MIME type of the file as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Optional. File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

impl Document {
    /// Creates a `Document` with its required fields set.
    pub fn new(file_id: impl Into<String>, file_unique_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            thumbnail: None,
            file_name: None,
            mime_type: None,
            file_size: None,
        }
    }
}

/// This object describes an emoji. Currently, it can be one of - EmojiTypeEmoji - EmojiTypeCustomEmoji
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EmojiType {
    /// A regular emoji.
    #[serde(rename = "emoji")]
    Emoji {
        /// The emoji
        emoji: String,
    },
    /// A custom emoji.
    #[serde(rename = "custom_emoji")]
    CustomEmoji {
        /// Identifier of the custom emoji. Use getCustomEmojiStickers to get full information about the
        /// sticker.
        custom_emoji_id: String,
    },
}

/// A custom emoji.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmojiTypeCustomEmoji {
    /// Type of the emoji, always "custom_emoji"
    #[serde(rename = "type")]
    pub type_: String,
    /// Identifier of the custom emoji. Use getCustomEmojiStickers to get full information about the
    /// sticker.
    pub custom_emoji_id: String,
}

impl EmojiTypeCustomEmoji {
    /// Creates a `EmojiTypeCustomEmoji` with its required fields set.
    pub fn new(custom_emoji_id: impl Into<String>) -> Self {
        Self {
            type_: "custom_emoji".to_owned(),
            custom_emoji_id: custom_emoji_id.into(),
        }
    }
}

impl From<EmojiTypeCustomEmoji> for EmojiType {
    fn from(value: EmojiTypeCustomEmoji) -> Self {
        EmojiType::CustomEmoji {
            custom_emoji_id: value.custom_emoji_id,
        }
    }
}

/// A regular emoji.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmojiTypeEmoji {
    /// Type of the emoji, always "emoji"
    #[serde(rename = "type")]
    pub type_: String,
    /// The emoji
    pub emoji: String,
}

impl EmojiTypeEmoji {
    /// Creates a `EmojiTypeEmoji` with its required fields set.
    pub fn new(emoji: impl Into<String>) -> Self {
        Self {
            type_: "emoji".to_owned(),
            emoji: emoji.into(),
        }
    }
}

impl From<EmojiTypeEmoji> for EmojiType {
    fn from(value: EmojiTypeEmoji) -> Self {
        EmojiType::Emoji { emoji: value.emoji }
    }
}

/// Describes data required for decrypting and authenticating EncryptedPassportElement. See the Telegram
/// Passport Documentation for a complete description of the data decryption and authentication
/// processes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EncryptedCredentials {
    /// Base64-encoded encrypted JSON-serialized data with unique user's payload, data hashes and secrets
    /// required for EncryptedPassportElement decryption and authentication
    pub data: String,
    /// Base64-encoded data hash for data authentication
    pub hash: String,
    /// Base64-encoded secret, encrypted with the bot's public RSA key, required for data decryption
    pub secret: String,
}

impl EncryptedCredentials {
    /// Creates a `EncryptedCredentials` with its required fields set.
    pub fn new(
        data: impl Into<String>,
        hash: impl Into<String>,
        secret: impl Into<String>,
    ) -> Self {
        Self {
            data: data.into(),
            hash: hash.into(),
            secret: secret.into(),
        }
    }
}

/// Describes documents or other Telegram Passport elements shared with the bot by the user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EncryptedPassportElement {
    /// Element type. One of "personal_details", "passport", "driver_license", "identity_card",
    /// "internal_passport", "address", "utility_bill", "bank_statement", "rental_agreement",
    /// "passport_registration", "temporary_registration", "phone_number", "email".
    #[serde(rename = "type")]
    pub type_: String,
    /// Optional. Base64-encoded encrypted Telegram Passport element data provided by the user; available
    /// only for "personal_details", "passport", "driver_license", "identity_card", "internal_passport" and
    /// "address" types. Can be decrypted and verified using the accompanying EncryptedCredentials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// Optional. User's verified phone number; available only for "phone_number" type
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Optional. User's verified email address; available only for "email" type
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Optional. Array of encrypted files with documents provided by the user; available only for
    /// "utility_bill", "bank_statement", "rental_agreement", "passport_registration" and
    /// "temporary_registration" types. Files can be decrypted and verified using the accompanying
    /// EncryptedCredentials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<PassportFile>>,
    /// Optional. Encrypted file with the front side of the document, provided by the user; available only
    /// for "passport", "driver_license", "identity_card" and "internal_passport". The file can be decrypted
    /// and verified using the accompanying EncryptedCredentials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub front_side: Option<PassportFile>,
    /// Optional. Encrypted file with the reverse side of the document, provided by the user; available only
    /// for "driver_license" and "identity_card". The file can be decrypted and verified using the
    /// accompanying EncryptedCredentials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reverse_side: Option<PassportFile>,
    /// Optional. Encrypted file with the selfie of the user holding a document, provided by the user;
    /// available if requested for "passport", "driver_license", "identity_card" and "internal_passport".
    /// The file can be decrypted and verified using the accompanying EncryptedCredentials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selfie: Option<PassportFile>,
    /// Optional. Array of encrypted files with translated versions of documents provided by the user;
    /// available if requested for "passport", "driver_license", "identity_card", "internal_passport",
    /// "utility_bill", "bank_statement", "rental_agreement", "passport_registration" and
    /// "temporary_registration" types. Files can be decrypted and verified using the accompanying
    /// EncryptedCredentials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translation: Option<Vec<PassportFile>>,
    /// Base64-encoded element hash for using in PassportElementErrorUnspecified
    pub hash: String,
}

impl EncryptedPassportElement {
    /// Creates a `EncryptedPassportElement` with its required fields set.
    pub fn new(type_: impl Into<String>, hash: impl Into<String>) -> Self {
        Self {
            type_: type_.into(),
            data: None,
            phone_number: None,
            email: None,
            files: None,
            front_side: None,
            reverse_side: None,
            selfie: None,
            translation: None,
            hash: hash.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EphemeralMessageParameters {
    /// Optional. Identifier of the user who will receive the message; required unless the message is sent
    /// as an ephemeral reply to a callback query. If omitted, then the parameter chat_id of the method is
    /// ignored. If specified together with callback_query_id, then it must be the identifier of the user
    /// who pressed the button. Must be omitted for messages sent in chats where the bot isn't a member,
    /// unless the message is a reply to an ephemeral message. It is not guaranteed that the user will
    /// receive the message, especially if they are offline. See here for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receiver_user_id: Option<i64>,
    /// Optional. Identifier of the callback query which triggered the message, if any. If specified and
    /// receiver_user_id is omitted, then the message is sent as an ephemeral reply to the callback query
    /// and will be shown only to the user who pressed the button. Ephemeral replies can't be sent to
    /// callback queries from messages in channel direct messages chats. The bot must still answer the
    /// callback query using answerCallbackQuery.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_query_id: Option<String>,
    /// Optional. Pass True if the ephemeral message must be shown in place of the original message. Must be
    /// False for callback queries from ephemeral messages, which must be edited using regular
    /// editEphemeralMessage... methods.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replace_callback_query_message: Option<bool>,
}

impl EphemeralMessageParameters {
    /// Creates a `EphemeralMessageParameters` with its required fields set.
    pub fn new() -> Self {
        Self {
            receiver_user_id: None,
            callback_query_id: None,
            replace_callback_query_message: None,
        }
    }
}

/// This object contains information about a message that is being replied to, which may come from
/// another chat or forum topic.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExternalReplyInfo {
    /// Origin of the message replied to by the given message
    pub origin: Box<MessageOrigin>,
    /// Optional. Chat the original message belongs to. Available only if the chat is a supergroup or a
    /// channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat: Option<Chat>,
    /// Optional. Unique message identifier inside the original chat. Available only if the original chat is
    /// a supergroup or a channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Optional. Options used for link preview generation for the original message, if it is a text message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<LinkPreviewOptions>,
    /// Optional. Message is an animation, information about the animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
    /// Optional. Message is an audio file, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Box<Audio>>,
    /// Optional. Message is a general file, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
    /// Optional. Message is a live photo, information about the live photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_photo: Option<LivePhoto>,
    /// Optional. Message contains paid media; information about the paid media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media: Option<PaidMediaInfo>,
    /// Optional. Message is a photo, available sizes of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
    /// Optional. Message is a sticker, information about the sticker
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<Box<Sticker>>,
    /// Optional. Message is a forwarded story
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<Story>,
    /// Optional. Message is a video, information about the video
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<Box<Video>>,
    /// Optional. Message is a video note, information about the video message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_note: Option<VideoNote>,
    /// Optional. Message is a voice message, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<Voice>,
    /// Optional. Message is an HTML widget, information about the widget
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget: Option<Widget>,
    /// Optional. True, if the message media is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_media_spoiler: Option<bool>,
    /// Optional. Message is a checklist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist: Option<Checklist>,
    /// Optional. Message is a shared contact, information about the contact
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<Contact>,
    /// Optional. Message is a dice with random value
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dice: Option<Dice>,
    /// Optional. Message is a game, information about the game. More about games:
    /// https://core.telegram.org/bots/api#games
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<Box<Game>>,
    /// Optional. Message is a scheduled giveaway, information about the giveaway
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway: Option<Giveaway>,
    /// Optional. A giveaway with public winners was completed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_winners: Option<Box<GiveawayWinners>>,
    /// Optional. Message is an invoice for a payment, information about the invoice. More about payments:
    /// https://core.telegram.org/bots/api#payments
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice: Option<Invoice>,
    /// Optional. Message is a shared location, information about the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Optional. Message is a native poll, information about the poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<Box<Poll>>,
    /// Optional. Message is a venue, information about the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<Venue>,
}

impl ExternalReplyInfo {
    /// Creates a `ExternalReplyInfo` with its required fields set.
    pub fn new(origin: MessageOrigin) -> Self {
        Self {
            origin: Box::new(origin),
            chat: None,
            message_id: None,
            link_preview_options: None,
            animation: None,
            audio: None,
            document: None,
            live_photo: None,
            paid_media: None,
            photo: None,
            sticker: None,
            story: None,
            video: None,
            video_note: None,
            voice: None,
            widget: None,
            has_media_spoiler: None,
            checklist: None,
            contact: None,
            dice: None,
            game: None,
            giveaway: None,
            giveaway_winners: None,
            invoice: None,
            location: None,
            poll: None,
            venue: None,
        }
    }
}

/// This object represents a file ready to be downloaded. The file can be downloaded via the link
/// https://api.telegram.org/file/bot<token>/<file_path>. It is guaranteed that the link will be valid
/// for at least 1 hour. When the link expires, a new one can be requested by calling getFile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct File {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots.
    /// Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Optional. File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
    /// Optional. File path. Use https://api.telegram.org/file/bot<token>/<file_path> to get the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
}

impl File {
    /// Creates a `File` with its required fields set.
    pub fn new(file_id: impl Into<String>, file_unique_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            file_size: None,
            file_path: None,
        }
    }
}

/// Upon receiving a message with this object, Telegram clients will display a reply interface to the
/// user (act as if the user has selected the bot's message and tapped 'Reply'). This can be extremely
/// useful if you want to create user-friendly step-by-step interfaces without having to sacrifice
/// privacy mode. Not supported in channels and for messages sent on behalf of a user account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForceReply {
    /// Shows reply interface to the user, as if they had manually selected the bot's message and tapped
    /// 'Reply'
    pub force_reply: bool,
    /// Optional. The placeholder to be shown in the input field when the reply is active; 1-64 characters
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_field_placeholder: Option<String>,
    /// Optional. Use this parameter if you want to force reply from specific users only. Targets: 1) users
    /// that are @mentioned in the text of the Message object; 2) if the bot's message is a reply to a
    /// message in the same chat and forum topic, sender of the original message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selective: Option<bool>,
}

impl ForceReply {
    /// Creates a `ForceReply` with its required fields set.
    pub fn new(force_reply: bool) -> Self {
        Self {
            force_reply,
            input_field_placeholder: None,
            selective: None,
        }
    }
}

/// This object represents a forum topic.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForumTopic {
    /// Unique identifier of the forum topic
    pub message_thread_id: i64,
    /// Name of the topic
    pub name: String,
    /// Color of the topic icon in RGB format
    pub icon_color: i64,
    /// Optional. Unique identifier of the custom emoji shown as the topic icon
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
    /// Optional. True, if the name of the topic wasn't specified explicitly by its creator and likely needs
    /// to be changed by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_name_implicit: Option<bool>,
}

impl ForumTopic {
    /// Creates a `ForumTopic` with its required fields set.
    pub fn new(message_thread_id: i64, name: impl Into<String>, icon_color: i64) -> Self {
        Self {
            message_thread_id,
            name: name.into(),
            icon_color,
            icon_custom_emoji_id: None,
            is_name_implicit: None,
        }
    }
}

/// This object represents a service message about a forum topic closed in the chat. Currently holds no
/// information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForumTopicClosed {}

impl ForumTopicClosed {
    /// Creates a `ForumTopicClosed` with its required fields set.
    pub fn new() -> Self {
        Self {}
    }
}

/// This object represents a service message about a new forum topic created in the chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForumTopicCreated {
    /// Name of the topic
    pub name: String,
    /// Color of the topic icon in RGB format
    pub icon_color: i64,
    /// Optional. Unique identifier of the custom emoji shown as the topic icon
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
    /// Optional. True, if the name of the topic wasn't specified explicitly by its creator and likely needs
    /// to be changed by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_name_implicit: Option<bool>,
}

impl ForumTopicCreated {
    /// Creates a `ForumTopicCreated` with its required fields set.
    pub fn new(name: impl Into<String>, icon_color: i64) -> Self {
        Self {
            name: name.into(),
            icon_color,
            icon_custom_emoji_id: None,
            is_name_implicit: None,
        }
    }
}

/// This object represents a service message about an edited forum topic.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForumTopicEdited {
    /// Optional. New name of the topic, if it was edited
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional. New identifier of the custom emoji shown as the topic icon, if it was edited; an empty
    /// string if the icon was removed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
}

impl ForumTopicEdited {
    /// Creates a `ForumTopicEdited` with its required fields set.
    pub fn new() -> Self {
        Self {
            name: None,
            icon_custom_emoji_id: None,
        }
    }
}

/// This object represents a service message about a forum topic reopened in the chat. Currently holds
/// no information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForumTopicReopened {}

impl ForumTopicReopened {
    /// Creates a `ForumTopicReopened` with its required fields set.
    pub fn new() -> Self {
        Self {}
    }
}

/// This object represents a game. Use BotFather to create and edit games, their short names will act as
/// unique identifiers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Game {
    /// Title of the game
    pub title: String,
    /// Description of the game
    pub description: String,
    /// Photo that will be displayed in the game message in chats
    pub photo: Vec<PhotoSize>,
    /// Optional. Brief description of the game or high scores included in the game message. Can be
    /// automatically edited to include current high scores for the game when the bot calls setGameScore, or
    /// manually edited using editMessageText. 0-4096 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Optional. Special entities that appear in text, such as usernames, URLs, bot commands, etc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<MessageEntity>>,
    /// Optional. Animation that will be displayed in the game message in chats. Upload via BotFather.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
}

impl Game {
    /// Creates a `Game` with its required fields set.
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        photo: Vec<PhotoSize>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            photo,
            text: None,
            text_entities: None,
            animation: None,
        }
    }
}

/// This object represents one row of the high scores table for a game.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameHighScore {
    /// Position in high score table for the game
    pub position: i64,
    /// User
    pub user: User,
    /// Score
    pub score: i64,
}

impl GameHighScore {
    /// Creates a `GameHighScore` with its required fields set.
    pub fn new(position: i64, user: User, score: i64) -> Self {
        Self {
            position,
            user,
            score,
        }
    }
}

/// This object represents a service message about General forum topic hidden in the chat. Currently
/// holds no information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeneralForumTopicHidden {}

impl GeneralForumTopicHidden {
    /// Creates a `GeneralForumTopicHidden` with its required fields set.
    pub fn new() -> Self {
        Self {}
    }
}

/// This object represents a service message about General forum topic unhidden in the chat. Currently
/// holds no information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeneralForumTopicUnhidden {}

impl GeneralForumTopicUnhidden {
    /// Creates a `GeneralForumTopicUnhidden` with its required fields set.
    pub fn new() -> Self {
        Self {}
    }
}

/// This object represents a gift that can be sent by the bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gift {
    /// Unique identifier of the gift
    pub id: String,
    /// The sticker that represents the gift
    pub sticker: Box<Sticker>,
    /// The number of Telegram Stars that must be paid to send the sticker
    pub star_count: i64,
    /// Optional. The number of Telegram Stars that must be paid to upgrade the gift to a unique one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upgrade_star_count: Option<i64>,
    /// Optional. True, if the gift can only be purchased by Telegram Premium subscribers
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_premium: Option<bool>,
    /// Optional. True, if the gift can be used (after being upgraded) to customize a user's appearance
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_colors: Option<bool>,
    /// Optional. The total number of gifts of this type that can be sent by all users; for limited gifts
    /// only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// Optional. The number of remaining gifts of this type that can be sent by all users; for limited
    /// gifts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining_count: Option<i64>,
    /// Optional. The total number of gifts of this type that can be sent by the bot; for limited gifts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_total_count: Option<i64>,
    /// Optional. The number of remaining gifts of this type that can be sent by the bot; for limited gifts
    /// only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_remaining_count: Option<i64>,
    /// Optional. Background of the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<GiftBackground>,
    /// Optional. The total number of different unique gifts that can be obtained by upgrading the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift_variant_count: Option<i64>,
    /// Optional. Information about the chat that published the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher_chat: Option<Chat>,
}

impl Gift {
    /// Creates a `Gift` with its required fields set.
    pub fn new(id: impl Into<String>, sticker: Sticker, star_count: i64) -> Self {
        Self {
            id: id.into(),
            sticker: Box::new(sticker),
            star_count,
            upgrade_star_count: None,
            is_premium: None,
            has_colors: None,
            total_count: None,
            remaining_count: None,
            personal_total_count: None,
            personal_remaining_count: None,
            background: None,
            unique_gift_variant_count: None,
            publisher_chat: None,
        }
    }
}

/// This object describes the background of a gift.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GiftBackground {
    /// Center color of the background in RGB format
    pub center_color: i64,
    /// Edge color of the background in RGB format
    pub edge_color: i64,
    /// Text color of the background in RGB format
    pub text_color: i64,
}

impl GiftBackground {
    /// Creates a `GiftBackground` with its required fields set.
    pub fn new(center_color: i64, edge_color: i64, text_color: i64) -> Self {
        Self {
            center_color,
            edge_color,
            text_color,
        }
    }
}

/// Describes a service message about a regular gift that was sent or received.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GiftInfo {
    /// Information about the gift
    pub gift: Box<Gift>,
    /// Optional. Unique identifier of the received gift for the bot; only present for gifts received on
    /// behalf of business accounts
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_gift_id: Option<String>,
    /// Optional. Number of Telegram Stars that can be claimed by the receiver by converting the gift;
    /// omitted if conversion to Telegram Stars is impossible
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_star_count: Option<i64>,
    /// Optional. Number of Telegram Stars that were prepaid for the ability to upgrade the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prepaid_upgrade_star_count: Option<i64>,
    /// Optional. True, if the gift's upgrade was purchased after the gift was sent
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_upgrade_separate: Option<bool>,
    /// Optional. True, if the gift can be upgraded to a unique gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_be_upgraded: Option<bool>,
    /// Optional. Text of the message that was added to the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Optional. Special entities that appear in the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Optional. True, if the sender and gift text are shown only to the gift receiver; otherwise, everyone
    /// will be able to see them
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
    /// Optional. Unique number reserved for this gift when upgraded. See the number field in UniqueGift.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift_number: Option<i64>,
}

impl GiftInfo {
    /// Creates a `GiftInfo` with its required fields set.
    pub fn new(gift: Gift) -> Self {
        Self {
            gift: Box::new(gift),
            owned_gift_id: None,
            convert_star_count: None,
            prepaid_upgrade_star_count: None,
            is_upgrade_separate: None,
            can_be_upgraded: None,
            text: None,
            entities: None,
            is_private: None,
            unique_gift_number: None,
        }
    }
}

/// This object represent a list of gifts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gifts {
    /// The list of gifts
    pub gifts: Vec<Gift>,
}

impl Gifts {
    /// Creates a `Gifts` with its required fields set.
    pub fn new(gifts: Vec<Gift>) -> Self {
        Self { gifts }
    }
}

/// This object represents a message about a scheduled giveaway.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Giveaway {
    /// The list of chats which the user must join to participate in the giveaway
    pub chats: Vec<Chat>,
    /// Point in time (Unix timestamp) when winners of the giveaway will be selected
    pub winners_selection_date: i64,
    /// The number of users which are supposed to be selected as winners of the giveaway
    pub winner_count: i64,
    /// Optional. True, if only users who join the chats after the giveaway started should be eligible to
    /// win
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_new_members: Option<bool>,
    /// Optional. True, if the list of giveaway winners will be visible to everyone
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_public_winners: Option<bool>,
    /// Optional. Description of additional giveaway prize
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_description: Option<String>,
    /// Optional. A list of two-letter ISO 3166-1 alpha-2 country codes indicating the countries from which
    /// eligible users for the giveaway must come. If empty, then all users can participate in the giveaway.
    /// Users with a phone number that was bought on Fragment can always participate in giveaways.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_codes: Option<Vec<String>>,
    /// Optional. The number of Telegram Stars to be split between giveaway winners; for Telegram Star
    /// giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_star_count: Option<i64>,
    /// Optional. The number of months the Telegram Premium subscription won from the giveaway will be
    /// active for; for Telegram Premium giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_subscription_month_count: Option<i64>,
}

impl Giveaway {
    /// Creates a `Giveaway` with its required fields set.
    pub fn new(chats: Vec<Chat>, winners_selection_date: i64, winner_count: i64) -> Self {
        Self {
            chats,
            winners_selection_date,
            winner_count,
            only_new_members: None,
            has_public_winners: None,
            prize_description: None,
            country_codes: None,
            prize_star_count: None,
            premium_subscription_month_count: None,
        }
    }
}

/// This object represents a service message about the completion of a giveaway without public winners.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GiveawayCompleted {
    /// Number of winners in the giveaway
    pub winner_count: i64,
    /// Optional. Number of undistributed prizes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unclaimed_prize_count: Option<i64>,
    /// Optional. Message with the giveaway that was completed, if it wasn't deleted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_message: Option<Box<Message>>,
    /// Optional. True, if the giveaway is a Telegram Star giveaway. Otherwise, currently, the giveaway is a
    /// Telegram Premium giveaway.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_star_giveaway: Option<bool>,
}

impl GiveawayCompleted {
    /// Creates a `GiveawayCompleted` with its required fields set.
    pub fn new(winner_count: i64) -> Self {
        Self {
            winner_count,
            unclaimed_prize_count: None,
            giveaway_message: None,
            is_star_giveaway: None,
        }
    }
}

/// This object represents a service message about the creation of a scheduled giveaway.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GiveawayCreated {
    /// Optional. The number of Telegram Stars to be split between giveaway winners; for Telegram Star
    /// giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_star_count: Option<i64>,
}

impl GiveawayCreated {
    /// Creates a `GiveawayCreated` with its required fields set.
    pub fn new() -> Self {
        Self {
            prize_star_count: None,
        }
    }
}

/// This object represents a message about the completion of a giveaway with public winners.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GiveawayWinners {
    /// The chat that created the giveaway
    pub chat: Chat,
    /// Identifier of the message with the giveaway in the chat
    pub giveaway_message_id: i64,
    /// Point in time (Unix timestamp) when winners of the giveaway were selected
    pub winners_selection_date: i64,
    /// Total number of winners in the giveaway
    pub winner_count: i64,
    /// List of up to 100 winners of the giveaway
    pub winners: Vec<User>,
    /// Optional. The number of other chats the user had to join in order to be eligible for the giveaway
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional_chat_count: Option<i64>,
    /// Optional. The number of Telegram Stars that were split between giveaway winners; for Telegram Star
    /// giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_star_count: Option<i64>,
    /// Optional. The number of months the Telegram Premium subscription won from the giveaway will be
    /// active for; for Telegram Premium giveaways only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_subscription_month_count: Option<i64>,
    /// Optional. Number of undistributed prizes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unclaimed_prize_count: Option<i64>,
    /// Optional. True, if only users who had joined the chats after the giveaway started were eligible to
    /// win
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_new_members: Option<bool>,
    /// Optional. True, if the giveaway was canceled because the payment for it was refunded
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was_refunded: Option<bool>,
    /// Optional. Description of additional giveaway prize
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_description: Option<String>,
}

impl GiveawayWinners {
    /// Creates a `GiveawayWinners` with its required fields set.
    pub fn new(
        chat: Chat,
        giveaway_message_id: i64,
        winners_selection_date: i64,
        winner_count: i64,
        winners: Vec<User>,
    ) -> Self {
        Self {
            chat,
            giveaway_message_id,
            winners_selection_date,
            winner_count,
            winners,
            additional_chat_count: None,
            prize_star_count: None,
            premium_subscription_month_count: None,
            unclaimed_prize_count: None,
            only_new_members: None,
            was_refunded: None,
            prize_description: None,
        }
    }
}

/// This object describes a message that was deleted or is otherwise inaccessible to the bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InaccessibleMessage {
    /// Chat the message belonged to
    pub chat: Chat,
    /// Unique message identifier inside the chat
    pub message_id: i64,
    /// Always 0. The field can be used to differentiate regular and inaccessible messages.
    pub date: i64,
}

impl InaccessibleMessage {
    /// Creates a `InaccessibleMessage` with its required fields set.
    pub fn new(chat: Chat, message_id: i64, date: i64) -> Self {
        Self {
            chat,
            message_id,
            date,
        }
    }
}

/// This object represents one button of an inline keyboard. Exactly one of the fields other than text,
/// icon_custom_emoji_id, and style must be used to specify the type of the button.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineKeyboardButton {
    /// Label text on the button
    pub text: String,
    /// Optional. Unique identifier of the custom emoji shown before the text of the button. Can only be
    /// used by bots that purchased additional usernames on Fragment or in the messages directly sent by the
    /// bot to private, group and supergroup chats if the owner of the bot has a Telegram Premium
    /// subscription.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
    /// Optional. Style of the button. Must be one of "danger" (red), "success" (green) or "primary" (blue).
    /// If omitted, then an app-specific style is used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Optional. HTTP or tg:// URL to be opened when the button is pressed. Links tg://user?id=<user_id>
    /// can be used to mention a user by their identifier without using a username, if this is allowed by
    /// their privacy settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional. Data to be sent in a callback query to the bot when the button is pressed, 1-64 bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_data: Option<String>,
    /// Optional. Description of the Web App that will be launched when the user presses the button. The Web
    /// App will be able to send an arbitrary message on behalf of the user using the method
    /// answerWebAppQuery. Available only in private chats between a user and the bot. Not supported for
    /// messages sent on behalf of a business account and ephemeral messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app: Option<WebAppInfo>,
    /// Optional. An HTTPS URL used to automatically authorize the user. Can be used as a replacement for
    /// the Telegram Login Widget. Not supported for ephemeral messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_url: Option<LoginUrl>,
    /// Optional. If set, pressing the button will prompt the user to select one of their chats, open that
    /// chat and insert the bot's username and the specified inline query in the input field. May be empty,
    /// in which case just the bot's username will be inserted. Not supported for messages sent in channel
    /// direct messages chats and on behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query: Option<String>,
    /// Optional. If set, pressing the button will insert the bot's username and the specified inline query
    /// in the current chat's input field. May be empty, in which case only the bot's username will be
    /// inserted. This offers a quick way for the user to open your bot in inline mode in the same chat -
    /// good for selecting something from multiple options. Not supported in channels and for messages sent
    /// in channel direct messages chats and on behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_current_chat: Option<String>,
    /// Optional. If set, pressing the button will prompt the user to select one of their chats of the
    /// specified type, open that chat and insert the bot's username and the specified inline query in the
    /// input field. Not supported for messages sent in channel direct messages chats and on behalf of a
    /// business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_chosen_chat: Option<SwitchInlineQueryChosenChat>,
    /// Optional. Description of the button that copies the specified text to the clipboard
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_text: Option<CopyTextButton>,
    /// Optional. Description of the game that will be launched when the user presses the button. NOTE: This
    /// type of button must always be the first button in the first row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_game: Option<CallbackGame>,
    /// Optional. Specify True, to send a Pay button. Substrings "⭐" and "XTR" in the buttons's text will be
    /// replaced with a Telegram Star icon. NOTE: This type of button must always be the first button in the
    /// first row and can only be used in invoice messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pay: Option<bool>,
    /// Optional. If set, then the button is disabled and does nothing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<DisabledButton>,
}

impl InlineKeyboardButton {
    /// Creates a `InlineKeyboardButton` with its required fields set.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            icon_custom_emoji_id: None,
            style: None,
            url: None,
            callback_data: None,
            web_app: None,
            login_url: None,
            switch_inline_query: None,
            switch_inline_query_current_chat: None,
            switch_inline_query_chosen_chat: None,
            copy_text: None,
            callback_game: None,
            pay: None,
            disabled: None,
        }
    }
}

/// This object represents an inline keyboard that appears right next to the message it belongs to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineKeyboardMarkup {
    /// Array of button rows, each represented by an Array of InlineKeyboardButton objects
    pub inline_keyboard: Vec<Vec<InlineKeyboardButton>>,
    /// Optional. Pass True if the reply interface must be shown to the user, as if they had manually
    /// selected the bot's message and tapped 'Reply'. The value of the field can't be changed when the
    /// inline keyboard is edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub force_reply: Option<bool>,
}

impl InlineKeyboardMarkup {
    /// Creates a `InlineKeyboardMarkup` with its required fields set.
    pub fn new(inline_keyboard: Vec<Vec<InlineKeyboardButton>>) -> Self {
        Self {
            inline_keyboard,
            force_reply: None,
        }
    }
}

/// This object represents an incoming inline query. When the user sends an empty query, your bot could
/// return some default or trending results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQuery {
    /// Unique identifier for this query
    pub id: String,
    /// Sender
    pub from: User,
    /// Text of the query (up to 256 characters)
    pub query: String,
    /// Offset of the results to be returned, can be controlled by the bot
    pub offset: String,
    /// Optional. Type of the chat from which the inline query was sent. Can be either "sender" for a
    /// private chat with the inline query sender, "private", "group", "supergroup", or "channel". The chat
    /// type should be always known for requests sent from official clients and most third-party clients,
    /// unless the request was sent from a secret chat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_type: Option<String>,
    /// Optional. Sender location, only for bots that enabled user location requests via @BotFather or using
    /// the parameter needs_inline_query_location of the method setMySettings
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
}

impl InlineQuery {
    /// Creates a `InlineQuery` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        from: User,
        query: impl Into<String>,
        offset: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            from,
            query: query.into(),
            offset: offset.into(),
            chat_type: None,
            location: None,
        }
    }
}

/// This object represents one result of an inline query. Telegram clients currently support results of
/// the following 20 types: - InlineQueryResultCachedAudio - InlineQueryResultCachedDocument -
/// InlineQueryResultCachedGif - InlineQueryResultCachedMpeg4Gif - InlineQueryResultCachedPhoto -
/// InlineQueryResultCachedSticker - InlineQueryResultCachedVideo - InlineQueryResultCachedVoice -
/// InlineQueryResultArticle - InlineQueryResultAudio - InlineQueryResultContact - InlineQueryResultGame
/// - InlineQueryResultDocument - InlineQueryResultGif - InlineQueryResultLocation -
/// InlineQueryResultMpeg4Gif - InlineQueryResultPhoto - InlineQueryResultVenue - InlineQueryResultVideo
/// - InlineQueryResultVoice Note: All URLs passed in inline query results will be available to end
/// users and therefore must be assumed to be public.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InlineQueryResult {
    InlineQueryResultVenue(Box<InlineQueryResultVenue>),
    InlineQueryResultVideo(Box<InlineQueryResultVideo>),
    InlineQueryResultDocument(Box<InlineQueryResultDocument>),
    InlineQueryResultLocation(Box<InlineQueryResultLocation>),
    InlineQueryResultArticle(Box<InlineQueryResultArticle>),
    InlineQueryResultAudio(Box<InlineQueryResultAudio>),
    InlineQueryResultCachedDocument(Box<InlineQueryResultCachedDocument>),
    InlineQueryResultCachedVideo(Box<InlineQueryResultCachedVideo>),
    InlineQueryResultCachedVoice(Box<InlineQueryResultCachedVoice>),
    InlineQueryResultContact(Box<InlineQueryResultContact>),
    InlineQueryResultGif(Box<InlineQueryResultGif>),
    InlineQueryResultMpeg4Gif(Box<InlineQueryResultMpeg4Gif>),
    InlineQueryResultPhoto(Box<InlineQueryResultPhoto>),
    InlineQueryResultVoice(Box<InlineQueryResultVoice>),
    InlineQueryResultCachedAudio(Box<InlineQueryResultCachedAudio>),
    InlineQueryResultCachedGif(Box<InlineQueryResultCachedGif>),
    InlineQueryResultCachedMpeg4Gif(Box<InlineQueryResultCachedMpeg4Gif>),
    InlineQueryResultCachedPhoto(Box<InlineQueryResultCachedPhoto>),
    InlineQueryResultCachedSticker(Box<InlineQueryResultCachedSticker>),
    InlineQueryResultGame(Box<InlineQueryResultGame>),
}

/// Represents a link to an article or web page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultArticle {
    /// Type of the result, must be article
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 Bytes
    pub id: String,
    /// Title of the result
    pub title: String,
    /// Content of the message to be sent
    pub input_message_content: Box<InputMessageContent>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. URL of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional. Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional. Url of the thumbnail for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Optional. Thumbnail width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// Optional. Thumbnail height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}

impl InlineQueryResultArticle {
    /// Creates a `InlineQueryResultArticle` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        input_message_content: InputMessageContent,
    ) -> Self {
        Self {
            type_: "article".to_owned(),
            id: id.into(),
            title: title.into(),
            input_message_content: Box::new(input_message_content),
            reply_markup: None,
            url: None,
            description: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
}

/// Represents a link to an MP3 audio file. By default, this audio file will be sent by the user.
/// Alternatively, you can use input_message_content to send a message with the specified content
/// instead of the audio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultAudio {
    /// Type of the result, must be audio
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid URL for the audio file
    pub audio_url: String,
    /// Title
    pub title: String,
    /// Optional. Caption, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the audio caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Performer
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performer: Option<String>,
    /// Optional. Audio duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_duration: Option<i64>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the audio
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultAudio {
    /// Creates a `InlineQueryResultAudio` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        audio_url: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            type_: "audio".to_owned(),
            id: id.into(),
            audio_url: audio_url.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            performer: None,
            audio_duration: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a link to an MP3 audio file stored on the Telegram servers. By default, this audio file
/// will be sent by the user. Alternatively, you can use input_message_content to send a message with
/// the specified content instead of the audio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedAudio {
    /// Type of the result, must be audio
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier for the audio file
    pub audio_file_id: String,
    /// Optional. Caption, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the audio caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the audio
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultCachedAudio {
    /// Creates a `InlineQueryResultCachedAudio` with its required fields set.
    pub fn new(id: impl Into<String>, audio_file_id: impl Into<String>) -> Self {
        Self {
            type_: "audio".to_owned(),
            id: id.into(),
            audio_file_id: audio_file_id.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a link to a file stored on the Telegram servers. By default, this file will be sent by
/// the user with an optional caption. Alternatively, you can use input_message_content to send a
/// message with the specified content instead of the file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedDocument {
    /// Type of the result, must be document
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// Title for the result
    pub title: String,
    /// A valid file identifier for the file
    pub document_file_id: String,
    /// Optional. Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional. Caption of the document to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the document caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultCachedDocument {
    /// Creates a `InlineQueryResultCachedDocument` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        document_file_id: impl Into<String>,
    ) -> Self {
        Self {
            type_: "document".to_owned(),
            id: id.into(),
            title: title.into(),
            document_file_id: document_file_id.into(),
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a link to an animated GIF file stored on the Telegram servers. By default, this animated
/// GIF file will be sent by the user with an optional caption. Alternatively, you can use
/// input_message_content to send a message with specified content instead of the animation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedGif {
    /// Type of the result, must be gif
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier for the GIF file
    pub gif_file_id: String,
    /// Optional. Title for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional. Caption of the GIF file to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the GIF animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultCachedGif {
    /// Creates a `InlineQueryResultCachedGif` with its required fields set.
    pub fn new(id: impl Into<String>, gif_file_id: impl Into<String>) -> Self {
        Self {
            type_: "gif".to_owned(),
            id: id.into(),
            gif_file_id: gif_file_id.into(),
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a link to a video animation (H.264/MPEG-4 AVC video without sound) stored on the Telegram
/// servers. By default, this animated MPEG-4 file will be sent by the user with an optional caption.
/// Alternatively, you can use input_message_content to send a message with the specified content
/// instead of the animation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedMpeg4Gif {
    /// Type of the result, must be mpeg4_gif
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier for the MPEG4 file
    pub mpeg4_file_id: String,
    /// Optional. Title for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional. Caption of the MPEG-4 file to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the video animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultCachedMpeg4Gif {
    /// Creates a `InlineQueryResultCachedMpeg4Gif` with its required fields set.
    pub fn new(id: impl Into<String>, mpeg4_file_id: impl Into<String>) -> Self {
        Self {
            type_: "mpeg4_gif".to_owned(),
            id: id.into(),
            mpeg4_file_id: mpeg4_file_id.into(),
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a link to a photo stored on the Telegram servers. By default, this photo will be sent by
/// the user with an optional caption. Alternatively, you can use input_message_content to send a
/// message with the specified content instead of the photo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedPhoto {
    /// Type of the result, must be photo
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier of the photo
    pub photo_file_id: String,
    /// Optional. Title for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional. Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional. Caption of the photo to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the photo caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultCachedPhoto {
    /// Creates a `InlineQueryResultCachedPhoto` with its required fields set.
    pub fn new(id: impl Into<String>, photo_file_id: impl Into<String>) -> Self {
        Self {
            type_: "photo".to_owned(),
            id: id.into(),
            photo_file_id: photo_file_id.into(),
            title: None,
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a link to a sticker stored on the Telegram servers. By default, this sticker will be sent
/// by the user. Alternatively, you can use input_message_content to send a message with the specified
/// content instead of the sticker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedSticker {
    /// Type of the result, must be sticker
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier of the sticker
    pub sticker_file_id: String,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the sticker
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultCachedSticker {
    /// Creates a `InlineQueryResultCachedSticker` with its required fields set.
    pub fn new(id: impl Into<String>, sticker_file_id: impl Into<String>) -> Self {
        Self {
            type_: "sticker".to_owned(),
            id: id.into(),
            sticker_file_id: sticker_file_id.into(),
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a link to a video file stored on the Telegram servers. By default, this video file will
/// be sent by the user with an optional caption. Alternatively, you can use input_message_content to
/// send a message with the specified content instead of the video.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedVideo {
    /// Type of the result, must be video
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier for the video file
    pub video_file_id: String,
    /// Title for the result
    pub title: String,
    /// Optional. Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional. Caption of the video to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the video caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the video
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultCachedVideo {
    /// Creates a `InlineQueryResultCachedVideo` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        video_file_id: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            type_: "video".to_owned(),
            id: id.into(),
            video_file_id: video_file_id.into(),
            title: title.into(),
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a link to a voice message stored on the Telegram servers. By default, this voice message
/// will be sent by the user. Alternatively, you can use input_message_content to send a message with
/// the specified content instead of the voice message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedVoice {
    /// Type of the result, must be voice
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid file identifier for the voice message
    pub voice_file_id: String,
    /// Voice message title
    pub title: String,
    /// Optional. Caption, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the voice message caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the voice message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultCachedVoice {
    /// Creates a `InlineQueryResultCachedVoice` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        voice_file_id: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            type_: "voice".to_owned(),
            id: id.into(),
            voice_file_id: voice_file_id.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a contact with a phone number. By default, this contact will be sent by the user.
/// Alternatively, you can use input_message_content to send a message with the specified content
/// instead of the contact.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultContact {
    /// Type of the result, must be contact
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 Bytes
    pub id: String,
    /// Contact's phone number
    pub phone_number: String,
    /// Contact's first name
    pub first_name: String,
    /// Optional. Contact's last name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional. Additional data about the contact in the form of a vCard, 0-2048 bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vcard: Option<String>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the contact
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
    /// Optional. Url of the thumbnail for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Optional. Thumbnail width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// Optional. Thumbnail height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}

impl InlineQueryResultContact {
    /// Creates a `InlineQueryResultContact` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> Self {
        Self {
            type_: "contact".to_owned(),
            id: id.into(),
            phone_number: phone_number.into(),
            first_name: first_name.into(),
            last_name: None,
            vcard: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
}

/// Represents a link to a file. By default, this file will be sent by the user with an optional
/// caption. Alternatively, you can use input_message_content to send a message with the specified
/// content instead of the file. Currently, only .PDF and .ZIP files can be sent using this method.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultDocument {
    /// Type of the result, must be document
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// Title for the result
    pub title: String,
    /// Optional. Caption of the document to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the document caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// A valid URL for the file
    pub document_url: String,
    /// MIME type of the content of the file, either "application/pdf" or "application/zip"
    pub mime_type: String,
    /// Optional. Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
    /// Optional. URL of the thumbnail (JPEG only) for the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Optional. Thumbnail width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// Optional. Thumbnail height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}

impl InlineQueryResultDocument {
    /// Creates a `InlineQueryResultDocument` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        document_url: impl Into<String>,
        mime_type: impl Into<String>,
    ) -> Self {
        Self {
            type_: "document".to_owned(),
            id: id.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            document_url: document_url.into(),
            mime_type: mime_type.into(),
            description: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
}

/// Represents a Game.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultGame {
    /// Type of the result, must be game
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// Short name of the game
    pub game_short_name: String,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl InlineQueryResultGame {
    /// Creates a `InlineQueryResultGame` with its required fields set.
    pub fn new(id: impl Into<String>, game_short_name: impl Into<String>) -> Self {
        Self {
            type_: "game".to_owned(),
            id: id.into(),
            game_short_name: game_short_name.into(),
            reply_markup: None,
        }
    }
}

/// Represents a link to an animated GIF file. By default, this animated GIF file will be sent by the
/// user with optional caption. Alternatively, you can use input_message_content to send a message with
/// the specified content instead of the animation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultGif {
    /// Type of the result, must be gif
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid URL for the GIF file
    pub gif_url: String,
    /// Optional. Width of the GIF
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gif_width: Option<i64>,
    /// Optional. Height of the GIF
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gif_height: Option<i64>,
    /// Optional. Duration of the GIF in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gif_duration: Option<i64>,
    /// URL of the static (JPEG or GIF) or animated (MPEG4) thumbnail for the result
    pub thumbnail_url: String,
    /// Optional. MIME type of the thumbnail, must be one of "image/jpeg", "image/gif", or "video/mp4".
    /// Defaults to "image/jpeg".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_mime_type: Option<String>,
    /// Optional. Title for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional. Caption of the GIF file to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the GIF animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultGif {
    /// Creates a `InlineQueryResultGif` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        gif_url: impl Into<String>,
        thumbnail_url: impl Into<String>,
    ) -> Self {
        Self {
            type_: "gif".to_owned(),
            id: id.into(),
            gif_url: gif_url.into(),
            gif_width: None,
            gif_height: None,
            gif_duration: None,
            thumbnail_url: thumbnail_url.into(),
            thumbnail_mime_type: None,
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a location on a map. By default, the location will be sent by the user. Alternatively,
/// you can use input_message_content to send a message with the specified content instead of the
/// location.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultLocation {
    /// Type of the result, must be location
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 Bytes
    pub id: String,
    /// Location latitude in degrees
    pub latitude: f64,
    /// Location longitude in degrees
    pub longitude: f64,
    /// Location title
    pub title: String,
    /// Optional. The radius of uncertainty for the location, measured in meters; 0-1500
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
    /// Optional. Period in seconds during which the location can be updated, must be between 60 and 86400,
    /// or 0x7FFFFFFF for live locations that can be edited indefinitely
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_period: Option<i64>,
    /// Optional. For live locations, a direction in which the user is moving, in degrees. Must be between 1
    /// and 360 if specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<i64>,
    /// Optional. For live locations, a maximum distance for proximity alerts about approaching another chat
    /// member, in meters. Must be between 1 and 100000 if specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_radius: Option<i64>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
    /// Optional. Url of the thumbnail for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Optional. Thumbnail width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// Optional. Thumbnail height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}

impl InlineQueryResultLocation {
    /// Creates a `InlineQueryResultLocation` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
    ) -> Self {
        Self {
            type_: "location".to_owned(),
            id: id.into(),
            latitude,
            longitude,
            title: title.into(),
            horizontal_accuracy: None,
            live_period: None,
            heading: None,
            proximity_alert_radius: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
}

/// Represents a link to a video animation (H.264/MPEG-4 AVC video without sound). By default, this
/// animated MPEG-4 file will be sent by the user with optional caption. Alternatively, you can use
/// input_message_content to send a message with the specified content instead of the animation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultMpeg4Gif {
    /// Type of the result, must be mpeg4_gif
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid URL for the MPEG4 file
    pub mpeg4_url: String,
    /// Optional. Video width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mpeg4_width: Option<i64>,
    /// Optional. Video height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mpeg4_height: Option<i64>,
    /// Optional. Video duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mpeg4_duration: Option<i64>,
    /// URL of the static (JPEG or GIF) or animated (MPEG4) thumbnail for the result
    pub thumbnail_url: String,
    /// Optional. MIME type of the thumbnail, must be one of "image/jpeg", "image/gif", or "video/mp4".
    /// Defaults to "image/jpeg".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_mime_type: Option<String>,
    /// Optional. Title for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional. Caption of the MPEG-4 file to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the video animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultMpeg4Gif {
    /// Creates a `InlineQueryResultMpeg4Gif` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        mpeg4_url: impl Into<String>,
        thumbnail_url: impl Into<String>,
    ) -> Self {
        Self {
            type_: "mpeg4_gif".to_owned(),
            id: id.into(),
            mpeg4_url: mpeg4_url.into(),
            mpeg4_width: None,
            mpeg4_height: None,
            mpeg4_duration: None,
            thumbnail_url: thumbnail_url.into(),
            thumbnail_mime_type: None,
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a link to a photo. By default, this photo will be sent by the user with optional caption.
/// Alternatively, you can use input_message_content to send a message with the specified content
/// instead of the photo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultPhoto {
    /// Type of the result, must be photo
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid URL of the photo. Photo must be in JPEG format. Photo size must not exceed 5MB.
    pub photo_url: String,
    /// URL of the thumbnail for the photo
    pub thumbnail_url: String,
    /// Optional. Width of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_width: Option<i64>,
    /// Optional. Height of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_height: Option<i64>,
    /// Optional. Title for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional. Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional. Caption of the photo to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the photo caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultPhoto {
    /// Creates a `InlineQueryResultPhoto` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        photo_url: impl Into<String>,
        thumbnail_url: impl Into<String>,
    ) -> Self {
        Self {
            type_: "photo".to_owned(),
            id: id.into(),
            photo_url: photo_url.into(),
            thumbnail_url: thumbnail_url.into(),
            photo_width: None,
            photo_height: None,
            title: None,
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a venue. By default, the venue will be sent by the user. Alternatively, you can use
/// input_message_content to send a message with the specified content instead of the venue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultVenue {
    /// Type of the result, must be venue
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 Bytes
    pub id: String,
    /// Latitude of the venue location in degrees
    pub latitude: f64,
    /// Longitude of the venue location in degrees
    pub longitude: f64,
    /// Title of the venue
    pub title: String,
    /// Address of the venue
    pub address: String,
    /// Optional. Foursquare identifier of the venue if known
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// Optional. Foursquare type of the venue, if known. (For example, "arts_entertainment/default",
    /// "arts_entertainment/aquarium" or "food/icecream".)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// Optional. Google Places identifier of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// Optional. Google Places type of the venue. (See supported types.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
    /// Optional. Url of the thumbnail for the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Optional. Thumbnail width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// Optional. Thumbnail height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}

impl InlineQueryResultVenue {
    /// Creates a `InlineQueryResultVenue` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            type_: "venue".to_owned(),
            id: id.into(),
            latitude,
            longitude,
            title: title.into(),
            address: address.into(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
}

/// Represents a link to a page containing an embedded video player or a video file. By default, this
/// video file will be sent by the user with an optional caption. Alternatively, you can use
/// input_message_content to send a message with the specified content instead of the video.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultVideo {
    /// Type of the result, must be video
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid URL for the embedded video player or video file
    pub video_url: String,
    /// MIME type of the content of the video URL, "text/html" or "video/mp4"
    pub mime_type: String,
    /// URL of the thumbnail (JPEG only) for the video
    pub thumbnail_url: String,
    /// Title for the result
    pub title: String,
    /// Optional. Caption of the video to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the video caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Video width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_width: Option<i64>,
    /// Optional. Video height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_height: Option<i64>,
    /// Optional. Video duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_duration: Option<i64>,
    /// Optional. Short description of the result
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the video. This field is required if
    /// InlineQueryResultVideo is used to send an HTML-page as a result (e.g., a YouTube video).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultVideo {
    /// Creates a `InlineQueryResultVideo` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        video_url: impl Into<String>,
        mime_type: impl Into<String>,
        thumbnail_url: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            type_: "video".to_owned(),
            id: id.into(),
            video_url: video_url.into(),
            mime_type: mime_type.into(),
            thumbnail_url: thumbnail_url.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            video_width: None,
            video_height: None,
            video_duration: None,
            description: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// Represents a link to a voice recording in an .OGG container encoded with OPUS. By default, this
/// voice recording will be sent by the user. Alternatively, you can use input_message_content to send a
/// message with the specified content instead of the the voice message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultVoice {
    /// Type of the result, must be voice
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier for this result, 1-64 bytes
    pub id: String,
    /// A valid URL for the voice recording
    pub voice_url: String,
    /// Recording title
    pub title: String,
    /// Optional. Caption, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the voice message caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Recording duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_duration: Option<i64>,
    /// Optional. Inline keyboard attached to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    /// Optional. Content of the message to be sent instead of the voice recording
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<Box<InputMessageContent>>,
}

impl InlineQueryResultVoice {
    /// Creates a `InlineQueryResultVoice` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        voice_url: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            type_: "voice".to_owned(),
            id: id.into(),
            voice_url: voice_url.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            voice_duration: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
}

/// This object represents a button to be shown above inline query results. You must use exactly one of
/// the optional fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultsButton {
    /// Label text on the button
    pub text: String,
    /// Optional. Description of the Web App that will be launched when the user presses the button. The Web
    /// App will be able to switch back to the inline mode using the method switchInlineQuery inside the Web
    /// App.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app: Option<WebAppInfo>,
    /// Optional. Deep-linking parameter for the /start message sent to the bot when a user presses the
    /// button. 1-64 characters, only A-Z, a-z, 0-9, _ and - are allowed. Example: An inline bot that sends
    /// YouTube videos can ask the user to connect the bot to their YouTube account to adapt search results
    /// accordingly. To do this, it displays a 'Connect your YouTube account' button above the results, or
    /// even before showing any. The user presses the button, switches to a private chat with the bot and,
    /// in doing so, passes a start parameter that instructs the bot to return an OAuth link. Once done, the
    /// bot can offer a switch_inline button so that the user can easily return to the chat where they
    /// wanted to use the bot's inline capabilities.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_parameter: Option<String>,
}

impl InlineQueryResultsButton {
    /// Creates a `InlineQueryResultsButton` with its required fields set.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            web_app: None,
            start_parameter: None,
        }
    }
}

/// Describes a checklist to create.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputChecklist {
    /// Title of the checklist; 1-255 characters after entities parsing
    pub title: String,
    /// Optional. Mode for parsing entities in the title. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the title, which can be specified instead of
    /// parse_mode. Currently, only bold, italic, underline, strikethrough, spoiler, custom_emoji, and
    /// date_time entities are allowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_entities: Option<Vec<MessageEntity>>,
    /// List of 1-30 tasks in the checklist
    pub tasks: Vec<InputChecklistTask>,
    /// Optional. Pass True if other users can add tasks to the checklist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub others_can_add_tasks: Option<bool>,
    /// Optional. Pass True if other users can mark tasks as done or not done in the checklist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub others_can_mark_tasks_as_done: Option<bool>,
}

impl InputChecklist {
    /// Creates a `InputChecklist` with its required fields set.
    pub fn new(title: impl Into<String>, tasks: Vec<InputChecklistTask>) -> Self {
        Self {
            title: title.into(),
            parse_mode: None,
            title_entities: None,
            tasks,
            others_can_add_tasks: None,
            others_can_mark_tasks_as_done: None,
        }
    }
}

/// Describes a task to add to a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputChecklistTask {
    /// Unique identifier of the task; must be positive and unique among all task identifiers currently
    /// present in the checklist
    pub id: i64,
    /// Text of the task; 1-100 characters after entities parsing
    pub text: String,
    /// Optional. Mode for parsing entities in the text. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the text, which can be specified instead of
    /// parse_mode. Currently, only bold, italic, underline, strikethrough, spoiler, custom_emoji, and
    /// date_time entities are allowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<MessageEntity>>,
}

impl InputChecklistTask {
    /// Creates a `InputChecklistTask` with its required fields set.
    pub fn new(id: i64, text: impl Into<String>) -> Self {
        Self {
            id,
            text: text.into(),
            parse_mode: None,
            text_entities: None,
        }
    }
}

/// Represents the content of a contact message to be sent as the result of an inline query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputContactMessageContent {
    /// Contact's phone number
    pub phone_number: String,
    /// Contact's first name
    pub first_name: String,
    /// Optional. Contact's last name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional. Additional data about the contact in the form of a vCard, 0-2048 bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vcard: Option<String>,
}

impl InputContactMessageContent {
    /// Creates a `InputContactMessageContent` with its required fields set.
    pub fn new(phone_number: impl Into<String>, first_name: impl Into<String>) -> Self {
        Self {
            phone_number: phone_number.into(),
            first_name: first_name.into(),
            last_name: None,
            vcard: None,
        }
    }
}

/// Represents the content of an invoice message to be sent as the result of an inline query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputInvoiceMessageContent {
    /// Product name, 1-32 characters
    pub title: String,
    /// Product description, 1-255 characters
    pub description: String,
    /// Bot-defined invoice payload, 1-128 bytes. This will not be displayed to the user, use it for your
    /// internal processes.
    pub payload: String,
    /// Optional. Payment provider token, obtained via @BotFather. Pass an empty string for payments in
    /// Telegram Stars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_token: Option<String>,
    /// Three-letter ISO 4217 currency code, see more on currencies. Pass "XTR" for payments in Telegram
    /// Stars.
    pub currency: String,
    /// Price breakdown, a JSON-serialized list of components (e.g. product price, tax, discount, delivery
    /// cost, delivery tax, bonus, etc.). Must contain exactly one item for payments in Telegram Stars.
    pub prices: Vec<LabeledPrice>,
    /// Optional. The maximum accepted amount for tips in the smallest units of the currency (integer, not
    /// float/double). For example, for a maximum tip of US$ 1.45 pass max_tip_amount = 145. See the exp
    /// parameter in currencies.json, it shows the number of digits past the decimal point for each currency
    /// (2 for the majority of currencies). Defaults to 0. Not supported for payments in Telegram Stars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tip_amount: Option<i64>,
    /// Optional. A JSON-serialized Array of suggested amounts of tip in the smallest units of the currency
    /// (integer, not float/double). At most 4 suggested tip amounts can be specified. The suggested tip
    /// amounts must be positive, passed in a strictly increased order and must not exceed max_tip_amount.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_tip_amounts: Option<Vec<i64>>,
    /// Optional. A JSON-serialized object for data about the invoice, which will be shared with the payment
    /// provider. A detailed description of the required fields should be provided by the payment provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<String>,
    /// Optional. URL of the product photo for the invoice. Can be a photo of the goods or a marketing image
    /// for a service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_url: Option<String>,
    /// Optional. Photo size in bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_size: Option<i64>,
    /// Optional. Photo width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_width: Option<i64>,
    /// Optional. Photo height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_height: Option<i64>,
    /// Optional. Pass True if you require the user's full name to complete the order. Ignored for payments
    /// in Telegram Stars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_name: Option<bool>,
    /// Optional. Pass True if you require the user's phone number to complete the order. Ignored for
    /// payments in Telegram Stars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_phone_number: Option<bool>,
    /// Optional. Pass True if you require the user's email address to complete the order. Ignored for
    /// payments in Telegram Stars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_email: Option<bool>,
    /// Optional. Pass True if you require the user's shipping address to complete the order. Ignored for
    /// payments in Telegram Stars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_shipping_address: Option<bool>,
    /// Optional. Pass True if the user's phone number should be sent to the provider. Ignored for payments
    /// in Telegram Stars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_phone_number_to_provider: Option<bool>,
    /// Optional. Pass True if the user's email address should be sent to the provider. Ignored for payments
    /// in Telegram Stars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_email_to_provider: Option<bool>,
    /// Optional. Pass True if the final price depends on the shipping method. Ignored for payments in
    /// Telegram Stars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_flexible: Option<bool>,
}

impl InputInvoiceMessageContent {
    /// Creates a `InputInvoiceMessageContent` with its required fields set.
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: Vec<LabeledPrice>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            payload: payload.into(),
            provider_token: None,
            currency: currency.into(),
            prices,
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
        }
    }
}

/// Represents the content of a location message to be sent as the result of an inline query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputLocationMessageContent {
    /// Latitude of the location in degrees
    pub latitude: f64,
    /// Longitude of the location in degrees
    pub longitude: f64,
    /// Optional. The radius of uncertainty for the location, measured in meters; 0-1500
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
    /// Optional. Period in seconds during which the location can be updated, must be between 60 and 86400,
    /// or 0x7FFFFFFF for live locations that can be edited indefinitely
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_period: Option<i64>,
    /// Optional. For live locations, a direction in which the user is moving, in degrees. Must be between 1
    /// and 360 if specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<i64>,
    /// Optional. For live locations, a maximum distance for proximity alerts about approaching another chat
    /// member, in meters. Must be between 1 and 100000 if specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_radius: Option<i64>,
}

impl InputLocationMessageContent {
    /// Creates a `InputLocationMessageContent` with its required fields set.
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self {
            latitude,
            longitude,
            horizontal_accuracy: None,
            live_period: None,
            heading: None,
            proximity_alert_radius: None,
        }
    }
}

/// This object represents the content of a media message to be sent. It should be one of -
/// InputMediaAnimation - InputMediaAudio - InputMediaDocument - InputMediaLivePhoto - InputMediaPhoto -
/// InputMediaVideo
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InputMedia {
    /// Represents an animation file (GIF or H.264/MPEG-4 AVC video without sound) to be sent.
    #[serde(rename = "animation")]
    Animation {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Caption of the animation to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the animation caption. See formatting options for more
        /// details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Animation width
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<i64>,
        /// Optional. Animation height
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<i64>,
        /// Optional. Animation duration in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
        /// Optional. Pass True if the animation needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
    /// Represents an audio file to be treated as music to be sent.
    #[serde(rename = "audio")]
    Audio {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Caption of the audio to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the audio caption. See formatting options for more details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Duration of the audio in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
        /// Optional. Performer of the audio
        #[serde(default, skip_serializing_if = "Option::is_none")]
        performer: Option<String>,
        /// Optional. Title of the audio
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
    },
    /// Represents a general file to be sent.
    #[serde(rename = "document")]
    Document {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Caption of the document to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the document caption. See formatting options for more
        /// details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Disables automatic server-side content type detection for files uploaded using
        /// multipart/form-data. Always True, if the document is sent as part of an album.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        disable_content_type_detection: Option<bool>,
    },
    /// Represents a live photo to be sent.
    #[serde(rename = "live_photo")]
    LivePhoto {
        /// Video of the live photo to send. Pass a file_id to send a file that exists on the Telegram servers
        /// (recommended) or pass "attach://<file_attach_name>" to upload a new one using multipart/form-data
        /// under <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files. Sending live photos by a URL is currently
        /// unsupported.
        media: String,
        /// The static photo to send. Pass a file_id to send a file that exists on the Telegram servers
        /// (recommended) or pass "attach://<file_attach_name>" to upload a new one using multipart/form-data
        /// under <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files. Sending live photos by a URL is currently
        /// unsupported.
        photo: String,
        /// Optional. Caption of the live photo to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the live photo caption. See formatting options for more
        /// details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Pass True if the live photo needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
    /// Represents a photo to be sent.
    #[serde(rename = "photo")]
    Photo {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Caption of the photo to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the photo caption. See formatting options for more details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Pass True if the photo needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
    /// Represents a video to be sent.
    #[serde(rename = "video")]
    Video {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Cover for the video in the message. Pass a file_id to send a file that exists on the
        /// Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or
        /// pass "attach://<file_attach_name>" to upload a new one using multipart/form-data under
        /// <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cover: Option<String>,
        /// Optional. Start timestamp for the video in the message
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start_timestamp: Option<i64>,
        /// Optional. Caption of the video to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the video caption. See formatting options for more details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Video width
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<i64>,
        /// Optional. Video height
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<i64>,
        /// Optional. Video duration in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
        /// Optional. Pass True if the uploaded video is suitable for streaming
        #[serde(default, skip_serializing_if = "Option::is_none")]
        supports_streaming: Option<bool>,
        /// Optional. Pass True if the video needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
}

/// Represents an animation file (GIF or H.264/MPEG-4 AVC video without sound) to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputMediaAnimation {
    /// Type of the media, must be animation
    #[serde(rename = "type")]
    pub type_: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
    /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
    /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
    /// Sending Files: https://core.telegram.org/bots/api#sending-files
    pub media: String,
    /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
    /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
    /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    /// Optional. Caption of the animation to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the animation caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Animation width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Optional. Animation height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Optional. Animation duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Optional. Pass True if the animation needs to be covered with a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
}

impl InputMediaAnimation {
    /// Creates a `InputMediaAnimation` with its required fields set.
    pub fn new(media: impl Into<String>) -> Self {
        Self {
            type_: "animation".to_owned(),
            media: media.into(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            width: None,
            height: None,
            duration: None,
            has_spoiler: None,
        }
    }
}

impl From<InputMediaAnimation> for InputMedia {
    fn from(value: InputMediaAnimation) -> Self {
        InputMedia::Animation {
            media: value.media,
            thumbnail: value.thumbnail,
            caption: value.caption,
            parse_mode: value.parse_mode,
            caption_entities: value.caption_entities,
            show_caption_above_media: value.show_caption_above_media,
            width: value.width,
            height: value.height,
            duration: value.duration,
            has_spoiler: value.has_spoiler,
        }
    }
}

/// Represents an audio file to be treated as music to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputMediaAudio {
    /// Type of the media, must be audio
    #[serde(rename = "type")]
    pub type_: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
    /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
    /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
    /// Sending Files: https://core.telegram.org/bots/api#sending-files
    pub media: String,
    /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
    /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
    /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    /// Optional. Caption of the audio to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the audio caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Duration of the audio in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Optional. Performer of the audio
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performer: Option<String>,
    /// Optional. Title of the audio
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl InputMediaAudio {
    /// Creates a `InputMediaAudio` with its required fields set.
    pub fn new(media: impl Into<String>) -> Self {
        Self {
            type_: "audio".to_owned(),
            media: media.into(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            duration: None,
            performer: None,
            title: None,
        }
    }
}

impl From<InputMediaAudio> for InputMedia {
    fn from(value: InputMediaAudio) -> Self {
        InputMedia::Audio {
            media: value.media,
            thumbnail: value.thumbnail,
            caption: value.caption,
            parse_mode: value.parse_mode,
            caption_entities: value.caption_entities,
            duration: value.duration,
            performer: value.performer,
            title: value.title,
        }
    }
}

/// Represents a general file to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputMediaDocument {
    /// Type of the media, must be document
    #[serde(rename = "type")]
    pub type_: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
    /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
    /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
    /// Sending Files: https://core.telegram.org/bots/api#sending-files
    pub media: String,
    /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
    /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
    /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    /// Optional. Caption of the document to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the document caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Disables automatic server-side content type detection for files uploaded using
    /// multipart/form-data. Always True, if the document is sent as part of an album.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disable_content_type_detection: Option<bool>,
}

impl InputMediaDocument {
    /// Creates a `InputMediaDocument` with its required fields set.
    pub fn new(media: impl Into<String>) -> Self {
        Self {
            type_: "document".to_owned(),
            media: media.into(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            disable_content_type_detection: None,
        }
    }
}

impl From<InputMediaDocument> for InputMedia {
    fn from(value: InputMediaDocument) -> Self {
        InputMedia::Document {
            media: value.media,
            thumbnail: value.thumbnail,
            caption: value.caption,
            parse_mode: value.parse_mode,
            caption_entities: value.caption_entities,
            disable_content_type_detection: value.disable_content_type_detection,
        }
    }
}

/// Represents an HTTP link to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputMediaLink {
    /// Type of the media, must be link
    #[serde(rename = "type")]
    pub type_: String,
    /// HTTP URL of the link
    pub url: String,
}

impl InputMediaLink {
    /// Creates a `InputMediaLink` with its required fields set.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            type_: "link".to_owned(),
            url: url.into(),
        }
    }
}

impl From<InputMediaLink> for InputPollOptionMedia {
    fn from(value: InputMediaLink) -> Self {
        InputPollOptionMedia::Link { url: value.url }
    }
}

/// Represents a live photo to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputMediaLivePhoto {
    /// Type of the media, must be live_photo
    #[serde(rename = "type")]
    pub type_: String,
    /// Video of the live photo to send. Pass a file_id to send a file that exists on the Telegram servers
    /// (recommended) or pass "attach://<file_attach_name>" to upload a new one using multipart/form-data
    /// under <file_attach_name> name. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files. Sending live photos by a URL is currently
    /// unsupported.
    pub media: String,
    /// The static photo to send. Pass a file_id to send a file that exists on the Telegram servers
    /// (recommended) or pass "attach://<file_attach_name>" to upload a new one using multipart/form-data
    /// under <file_attach_name> name. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files. Sending live photos by a URL is currently
    /// unsupported.
    pub photo: String,
    /// Optional. Caption of the live photo to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the live photo caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Pass True if the live photo needs to be covered with a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
}

impl InputMediaLivePhoto {
    /// Creates a `InputMediaLivePhoto` with its required fields set.
    pub fn new(media: impl Into<String>, photo: impl Into<String>) -> Self {
        Self {
            type_: "live_photo".to_owned(),
            media: media.into(),
            photo: photo.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
        }
    }
}

impl From<InputMediaLivePhoto> for InputMedia {
    fn from(value: InputMediaLivePhoto) -> Self {
        InputMedia::LivePhoto {
            media: value.media,
            photo: value.photo,
            caption: value.caption,
            parse_mode: value.parse_mode,
            caption_entities: value.caption_entities,
            show_caption_above_media: value.show_caption_above_media,
            has_spoiler: value.has_spoiler,
        }
    }
}

/// Represents a location to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputMediaLocation {
    /// Type of the media, must be location
    #[serde(rename = "type")]
    pub type_: String,
    /// Latitude of the location
    pub latitude: f64,
    /// Longitude of the location
    pub longitude: f64,
    /// Optional. The radius of uncertainty for the location, measured in meters; 0-1500
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
}

impl InputMediaLocation {
    /// Creates a `InputMediaLocation` with its required fields set.
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self {
            type_: "location".to_owned(),
            latitude,
            longitude,
            horizontal_accuracy: None,
        }
    }
}

impl From<InputMediaLocation> for InputPollOptionMedia {
    fn from(value: InputMediaLocation) -> Self {
        InputPollOptionMedia::Location {
            latitude: value.latitude,
            longitude: value.longitude,
            horizontal_accuracy: value.horizontal_accuracy,
        }
    }
}

/// Represents a photo to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputMediaPhoto {
    /// Type of the media, must be photo
    #[serde(rename = "type")]
    pub type_: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
    /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
    /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
    /// Sending Files: https://core.telegram.org/bots/api#sending-files
    pub media: String,
    /// Optional. Caption of the photo to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the photo caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Pass True if the photo needs to be covered with a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
}

impl InputMediaPhoto {
    /// Creates a `InputMediaPhoto` with its required fields set.
    pub fn new(media: impl Into<String>) -> Self {
        Self {
            type_: "photo".to_owned(),
            media: media.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
        }
    }
}

impl From<InputMediaPhoto> for InputMedia {
    fn from(value: InputMediaPhoto) -> Self {
        InputMedia::Photo {
            media: value.media,
            caption: value.caption,
            parse_mode: value.parse_mode,
            caption_entities: value.caption_entities,
            show_caption_above_media: value.show_caption_above_media,
            has_spoiler: value.has_spoiler,
        }
    }
}

/// Represents a sticker file to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputMediaSticker {
    /// Type of the media, must be sticker
    #[serde(rename = "type")]
    pub type_: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
    /// an HTTP URL for Telegram to get a .WEBP sticker from the Internet, or pass
    /// "attach://<file_attach_name>" to upload a new .WEBP, .TGS, or .WEBM sticker using
    /// multipart/form-data under <file_attach_name> name. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    pub media: String,
    /// Optional. Emoji associated with the sticker; only for just uploaded stickers
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
}

impl InputMediaSticker {
    /// Creates a `InputMediaSticker` with its required fields set.
    pub fn new(media: impl Into<String>) -> Self {
        Self {
            type_: "sticker".to_owned(),
            media: media.into(),
            emoji: None,
        }
    }
}

impl From<InputMediaSticker> for InputPollOptionMedia {
    fn from(value: InputMediaSticker) -> Self {
        InputPollOptionMedia::Sticker {
            media: value.media,
            emoji: value.emoji,
        }
    }
}

/// Represents a venue to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputMediaVenue {
    /// Type of the media, must be venue
    #[serde(rename = "type")]
    pub type_: String,
    /// Latitude of the location
    pub latitude: f64,
    /// Longitude of the location
    pub longitude: f64,
    /// Name of the venue
    pub title: String,
    /// Address of the venue
    pub address: String,
    /// Optional. Foursquare identifier of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// Optional. Foursquare type of the venue, if known. (For example, "arts_entertainment/default",
    /// "arts_entertainment/aquarium" or "food/icecream".)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// Optional. Google Places identifier of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// Optional. Google Places type of the venue. (See supported types.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
}

impl InputMediaVenue {
    /// Creates a `InputMediaVenue` with its required fields set.
    pub fn new(
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            type_: "venue".to_owned(),
            latitude,
            longitude,
            title: title.into(),
            address: address.into(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
        }
    }
}

impl From<InputMediaVenue> for InputPollOptionMedia {
    fn from(value: InputMediaVenue) -> Self {
        InputPollOptionMedia::Venue {
            latitude: value.latitude,
            longitude: value.longitude,
            title: value.title,
            address: value.address,
            foursquare_id: value.foursquare_id,
            foursquare_type: value.foursquare_type,
            google_place_id: value.google_place_id,
            google_place_type: value.google_place_type,
        }
    }
}

/// Represents a video to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputMediaVideo {
    /// Type of the media, must be video
    #[serde(rename = "type")]
    pub type_: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
    /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
    /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
    /// Sending Files: https://core.telegram.org/bots/api#sending-files
    pub media: String,
    /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
    /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
    /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    /// Optional. Cover for the video in the message. Pass a file_id to send a file that exists on the
    /// Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or
    /// pass "attach://<file_attach_name>" to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    /// Optional. Start timestamp for the video in the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_timestamp: Option<i64>,
    /// Optional. Caption of the video to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the video caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the message media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Video width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Optional. Video height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Optional. Video duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Optional. Pass True if the uploaded video is suitable for streaming
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_streaming: Option<bool>,
    /// Optional. Pass True if the video needs to be covered with a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
}

impl InputMediaVideo {
    /// Creates a `InputMediaVideo` with its required fields set.
    pub fn new(media: impl Into<String>) -> Self {
        Self {
            type_: "video".to_owned(),
            media: media.into(),
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            width: None,
            height: None,
            duration: None,
            supports_streaming: None,
            has_spoiler: None,
        }
    }
}

impl From<InputMediaVideo> for InputMedia {
    fn from(value: InputMediaVideo) -> Self {
        InputMedia::Video {
            media: value.media,
            thumbnail: value.thumbnail,
            cover: value.cover,
            start_timestamp: value.start_timestamp,
            caption: value.caption,
            parse_mode: value.parse_mode,
            caption_entities: value.caption_entities,
            show_caption_above_media: value.show_caption_above_media,
            width: value.width,
            height: value.height,
            duration: value.duration,
            supports_streaming: value.supports_streaming,
            has_spoiler: value.has_spoiler,
        }
    }
}

/// Represents a voice message file to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputMediaVoiceNote {
    /// Type of the media, must be voice_note
    #[serde(rename = "type")]
    pub type_: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
    /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
    /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
    /// Sending Files: https://core.telegram.org/bots/api#sending-files
    pub media: String,
    /// Optional. Caption of the voice message to be sent, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the voice message caption. See formatting options for more
    /// details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Duration of the voice message in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
}

impl InputMediaVoiceNote {
    /// Creates a `InputMediaVoiceNote` with its required fields set.
    pub fn new(media: impl Into<String>) -> Self {
        Self {
            type_: "voice_note".to_owned(),
            media: media.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            duration: None,
        }
    }
}

/// This object represents the content of a message to be sent as a result of an inline query. Telegram
/// clients currently support the following types: - InputTextMessageContent - InputRichMessageContent -
/// InputLocationMessageContent - InputVenueMessageContent - InputContactMessageContent -
/// InputInvoiceMessageContent - InputWidgetMessageContent - InputSharedWidgetMessageContent
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InputMessageContent {
    InputInvoiceMessageContent(Box<InputInvoiceMessageContent>),
    InputVenueMessageContent(Box<InputVenueMessageContent>),
    InputContactMessageContent(Box<InputContactMessageContent>),
    InputLocationMessageContent(Box<InputLocationMessageContent>),
    InputRichMessageContent(Box<InputRichMessageContent>),
    InputSharedWidgetMessageContent(Box<InputSharedWidgetMessageContent>),
    InputTextMessageContent(Box<InputTextMessageContent>),
    InputWidgetMessageContent(Box<InputWidgetMessageContent>),
}

/// This object describes the paid media to be sent. Currently, it can be one of -
/// InputPaidMediaLivePhoto - InputPaidMediaPhoto - InputPaidMediaVideo
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InputPaidMedia {
    /// The paid media to send is a live photo.
    #[serde(rename = "live_photo")]
    LivePhoto {
        /// Video of the live photo to send. Pass a file_id to send a file that exists on the Telegram servers
        /// (recommended) or pass "attach://<file_attach_name>" to upload a new one using multipart/form-data
        /// under <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files. Sending live photos by a URL is currently
        /// unsupported.
        media: String,
        /// The static photo to send. Pass a file_id to send a file that exists on the Telegram servers
        /// (recommended) or pass "attach://<file_attach_name>" to upload a new one using multipart/form-data
        /// under <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files. Sending live photos by a URL is currently
        /// unsupported.
        photo: String,
    },
    /// The paid media to send is a photo.
    #[serde(rename = "photo")]
    Photo {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
    },
    /// The paid media to send is a video.
    #[serde(rename = "video")]
    Video {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Cover for the video in the message. Pass a file_id to send a file that exists on the
        /// Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or
        /// pass "attach://<file_attach_name>" to upload a new one using multipart/form-data under
        /// <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cover: Option<String>,
        /// Optional. Start timestamp for the video in the message
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start_timestamp: Option<i64>,
        /// Optional. Video width
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<i64>,
        /// Optional. Video height
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<i64>,
        /// Optional. Video duration in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
        /// Optional. Pass True if the uploaded video is suitable for streaming
        #[serde(default, skip_serializing_if = "Option::is_none")]
        supports_streaming: Option<bool>,
    },
}

/// The paid media to send is a live photo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputPaidMediaLivePhoto {
    /// Type of the media, must be live_photo
    #[serde(rename = "type")]
    pub type_: String,
    /// Video of the live photo to send. Pass a file_id to send a file that exists on the Telegram servers
    /// (recommended) or pass "attach://<file_attach_name>" to upload a new one using multipart/form-data
    /// under <file_attach_name> name. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files. Sending live photos by a URL is currently
    /// unsupported.
    pub media: String,
    /// The static photo to send. Pass a file_id to send a file that exists on the Telegram servers
    /// (recommended) or pass "attach://<file_attach_name>" to upload a new one using multipart/form-data
    /// under <file_attach_name> name. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files. Sending live photos by a URL is currently
    /// unsupported.
    pub photo: String,
}

impl InputPaidMediaLivePhoto {
    /// Creates a `InputPaidMediaLivePhoto` with its required fields set.
    pub fn new(media: impl Into<String>, photo: impl Into<String>) -> Self {
        Self {
            type_: "live_photo".to_owned(),
            media: media.into(),
            photo: photo.into(),
        }
    }
}

impl From<InputPaidMediaLivePhoto> for InputPaidMedia {
    fn from(value: InputPaidMediaLivePhoto) -> Self {
        InputPaidMedia::LivePhoto {
            media: value.media,
            photo: value.photo,
        }
    }
}

/// The paid media to send is a photo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputPaidMediaPhoto {
    /// Type of the media, must be photo
    #[serde(rename = "type")]
    pub type_: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
    /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
    /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
    /// Sending Files: https://core.telegram.org/bots/api#sending-files
    pub media: String,
}

impl InputPaidMediaPhoto {
    /// Creates a `InputPaidMediaPhoto` with its required fields set.
    pub fn new(media: impl Into<String>) -> Self {
        Self {
            type_: "photo".to_owned(),
            media: media.into(),
        }
    }
}

impl From<InputPaidMediaPhoto> for InputPaidMedia {
    fn from(value: InputPaidMediaPhoto) -> Self {
        InputPaidMedia::Photo { media: value.media }
    }
}

/// The paid media to send is a video.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputPaidMediaVideo {
    /// Type of the media, must be video
    #[serde(rename = "type")]
    pub type_: String,
    /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
    /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
    /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
    /// Sending Files: https://core.telegram.org/bots/api#sending-files
    pub media: String,
    /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
    /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
    /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
    /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
    /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    /// Optional. Cover for the video in the message. Pass a file_id to send a file that exists on the
    /// Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or
    /// pass "attach://<file_attach_name>" to upload a new one using multipart/form-data under
    /// <file_attach_name> name. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    /// Optional. Start timestamp for the video in the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_timestamp: Option<i64>,
    /// Optional. Video width
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Optional. Video height
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Optional. Video duration in seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Optional. Pass True if the uploaded video is suitable for streaming
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_streaming: Option<bool>,
}

impl InputPaidMediaVideo {
    /// Creates a `InputPaidMediaVideo` with its required fields set.
    pub fn new(media: impl Into<String>) -> Self {
        Self {
            type_: "video".to_owned(),
            media: media.into(),
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            width: None,
            height: None,
            duration: None,
            supports_streaming: None,
        }
    }
}

impl From<InputPaidMediaVideo> for InputPaidMedia {
    fn from(value: InputPaidMediaVideo) -> Self {
        InputPaidMedia::Video {
            media: value.media,
            thumbnail: value.thumbnail,
            cover: value.cover,
            start_timestamp: value.start_timestamp,
            width: value.width,
            height: value.height,
            duration: value.duration,
            supports_streaming: value.supports_streaming,
        }
    }
}

/// This object represents the content of a poll description or a quiz explanation to be sent. It should
/// be one of - InputMediaAnimation - InputMediaAudio - InputMediaDocument - InputMediaLivePhoto -
/// InputMediaLocation - InputMediaPhoto - InputMediaVenue - InputMediaVideo
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InputPollMedia {
    /// Represents an animation file (GIF or H.264/MPEG-4 AVC video without sound) to be sent.
    #[serde(rename = "animation")]
    Animation {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Caption of the animation to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the animation caption. See formatting options for more
        /// details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Animation width
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<i64>,
        /// Optional. Animation height
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<i64>,
        /// Optional. Animation duration in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
        /// Optional. Pass True if the animation needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
    /// Represents an audio file to be treated as music to be sent.
    #[serde(rename = "audio")]
    Audio {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Caption of the audio to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the audio caption. See formatting options for more details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Duration of the audio in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
        /// Optional. Performer of the audio
        #[serde(default, skip_serializing_if = "Option::is_none")]
        performer: Option<String>,
        /// Optional. Title of the audio
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
    },
    /// Represents a general file to be sent.
    #[serde(rename = "document")]
    Document {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Caption of the document to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the document caption. See formatting options for more
        /// details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Disables automatic server-side content type detection for files uploaded using
        /// multipart/form-data. Always True, if the document is sent as part of an album.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        disable_content_type_detection: Option<bool>,
    },
    /// Represents a live photo to be sent.
    #[serde(rename = "live_photo")]
    LivePhoto {
        /// Video of the live photo to send. Pass a file_id to send a file that exists on the Telegram servers
        /// (recommended) or pass "attach://<file_attach_name>" to upload a new one using multipart/form-data
        /// under <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files. Sending live photos by a URL is currently
        /// unsupported.
        media: String,
        /// The static photo to send. Pass a file_id to send a file that exists on the Telegram servers
        /// (recommended) or pass "attach://<file_attach_name>" to upload a new one using multipart/form-data
        /// under <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files. Sending live photos by a URL is currently
        /// unsupported.
        photo: String,
        /// Optional. Caption of the live photo to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the live photo caption. See formatting options for more
        /// details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Pass True if the live photo needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
    /// Represents a location to be sent.
    #[serde(rename = "location")]
    Location {
        /// Latitude of the location
        latitude: f64,
        /// Longitude of the location
        longitude: f64,
        /// Optional. The radius of uncertainty for the location, measured in meters; 0-1500
        #[serde(default, skip_serializing_if = "Option::is_none")]
        horizontal_accuracy: Option<f64>,
    },
    /// Represents a photo to be sent.
    #[serde(rename = "photo")]
    Photo {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Caption of the photo to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the photo caption. See formatting options for more details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Pass True if the photo needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
    /// Represents a venue to be sent.
    #[serde(rename = "venue")]
    Venue {
        /// Latitude of the location
        latitude: f64,
        /// Longitude of the location
        longitude: f64,
        /// Name of the venue
        title: String,
        /// Address of the venue
        address: String,
        /// Optional. Foursquare identifier of the venue
        #[serde(default, skip_serializing_if = "Option::is_none")]
        foursquare_id: Option<String>,
        /// Optional. Foursquare type of the venue, if known. (For example, "arts_entertainment/default",
        /// "arts_entertainment/aquarium" or "food/icecream".)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        foursquare_type: Option<String>,
        /// Optional. Google Places identifier of the venue
        #[serde(default, skip_serializing_if = "Option::is_none")]
        google_place_id: Option<String>,
        /// Optional. Google Places type of the venue. (See supported types.)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        google_place_type: Option<String>,
    },
    /// Represents a video to be sent.
    #[serde(rename = "video")]
    Video {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Cover for the video in the message. Pass a file_id to send a file that exists on the
        /// Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or
        /// pass "attach://<file_attach_name>" to upload a new one using multipart/form-data under
        /// <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cover: Option<String>,
        /// Optional. Start timestamp for the video in the message
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start_timestamp: Option<i64>,
        /// Optional. Caption of the video to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the video caption. See formatting options for more details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Video width
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<i64>,
        /// Optional. Video height
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<i64>,
        /// Optional. Video duration in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
        /// Optional. Pass True if the uploaded video is suitable for streaming
        #[serde(default, skip_serializing_if = "Option::is_none")]
        supports_streaming: Option<bool>,
        /// Optional. Pass True if the video needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
}

/// This object contains information about one answer option in a poll to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputPollOption {
    /// Option text, 1-100 characters
    pub text: String,
    /// Optional. Mode for parsing entities in the text. See formatting options for more details. Currently,
    /// only custom emoji entities are allowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_parse_mode: Option<String>,
    /// Optional. A JSON-serialized list of special entities that appear in the poll option text. It can be
    /// specified instead of text_parse_mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<MessageEntity>>,
    /// Optional. Media added to the poll option
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<Box<InputPollOptionMedia>>,
}

impl InputPollOption {
    /// Creates a `InputPollOption` with its required fields set.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            text_parse_mode: None,
            text_entities: None,
            media: None,
        }
    }
}

/// This object represents the content of a poll option to be sent. It should be one of -
/// InputMediaAnimation - InputMediaLink - InputMediaLivePhoto - InputMediaLocation - InputMediaPhoto -
/// InputMediaSticker - InputMediaVenue - InputMediaVideo
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InputPollOptionMedia {
    /// Represents an animation file (GIF or H.264/MPEG-4 AVC video without sound) to be sent.
    #[serde(rename = "animation")]
    Animation {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Caption of the animation to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the animation caption. See formatting options for more
        /// details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Animation width
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<i64>,
        /// Optional. Animation height
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<i64>,
        /// Optional. Animation duration in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
        /// Optional. Pass True if the animation needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
    /// Represents an HTTP link to be sent.
    #[serde(rename = "link")]
    Link {
        /// HTTP URL of the link
        url: String,
    },
    /// Represents a live photo to be sent.
    #[serde(rename = "live_photo")]
    LivePhoto {
        /// Video of the live photo to send. Pass a file_id to send a file that exists on the Telegram servers
        /// (recommended) or pass "attach://<file_attach_name>" to upload a new one using multipart/form-data
        /// under <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files. Sending live photos by a URL is currently
        /// unsupported.
        media: String,
        /// The static photo to send. Pass a file_id to send a file that exists on the Telegram servers
        /// (recommended) or pass "attach://<file_attach_name>" to upload a new one using multipart/form-data
        /// under <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files. Sending live photos by a URL is currently
        /// unsupported.
        photo: String,
        /// Optional. Caption of the live photo to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the live photo caption. See formatting options for more
        /// details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Pass True if the live photo needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
    /// Represents a location to be sent.
    #[serde(rename = "location")]
    Location {
        /// Latitude of the location
        latitude: f64,
        /// Longitude of the location
        longitude: f64,
        /// Optional. The radius of uncertainty for the location, measured in meters; 0-1500
        #[serde(default, skip_serializing_if = "Option::is_none")]
        horizontal_accuracy: Option<f64>,
    },
    /// Represents a photo to be sent.
    #[serde(rename = "photo")]
    Photo {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Caption of the photo to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the photo caption. See formatting options for more details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Pass True if the photo needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
    /// Represents a sticker file to be sent.
    #[serde(rename = "sticker")]
    Sticker {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a .WEBP sticker from the Internet, or pass
        /// "attach://<file_attach_name>" to upload a new .WEBP, .TGS, or .WEBM sticker using
        /// multipart/form-data under <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Emoji associated with the sticker; only for just uploaded stickers
        #[serde(default, skip_serializing_if = "Option::is_none")]
        emoji: Option<String>,
    },
    /// Represents a venue to be sent.
    #[serde(rename = "venue")]
    Venue {
        /// Latitude of the location
        latitude: f64,
        /// Longitude of the location
        longitude: f64,
        /// Name of the venue
        title: String,
        /// Address of the venue
        address: String,
        /// Optional. Foursquare identifier of the venue
        #[serde(default, skip_serializing_if = "Option::is_none")]
        foursquare_id: Option<String>,
        /// Optional. Foursquare type of the venue, if known. (For example, "arts_entertainment/default",
        /// "arts_entertainment/aquarium" or "food/icecream".)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        foursquare_type: Option<String>,
        /// Optional. Google Places identifier of the venue
        #[serde(default, skip_serializing_if = "Option::is_none")]
        google_place_id: Option<String>,
        /// Optional. Google Places type of the venue. (See supported types.)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        google_place_type: Option<String>,
    },
    /// Represents a video to be sent.
    #[serde(rename = "video")]
    Video {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Cover for the video in the message. Pass a file_id to send a file that exists on the
        /// Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or
        /// pass "attach://<file_attach_name>" to upload a new one using multipart/form-data under
        /// <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cover: Option<String>,
        /// Optional. Start timestamp for the video in the message
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start_timestamp: Option<i64>,
        /// Optional. Caption of the video to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the video caption. See formatting options for more details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Video width
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<i64>,
        /// Optional. Video height
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<i64>,
        /// Optional. Video duration in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
        /// Optional. Pass True if the uploaded video is suitable for streaming
        #[serde(default, skip_serializing_if = "Option::is_none")]
        supports_streaming: Option<bool>,
        /// Optional. Pass True if the video needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
}

/// This object describes a profile photo to set. Currently, it can be one of - InputProfilePhotoStatic
/// - InputProfilePhotoAnimated
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InputProfilePhoto {
    /// A static profile photo in the .JPG format.
    #[serde(rename = "static")]
    Static {
        /// The static profile photo. Profile photos can't be reused and can only be uploaded as a new file, so
        /// you can pass "attach://<file_attach_name>" if the photo was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        photo: String,
    },
    /// An animated profile photo in the MPEG4 format.
    #[serde(rename = "animated")]
    Animated {
        /// The animated profile photo. Profile photos can't be reused and can only be uploaded as a new file,
        /// so you can pass "attach://<file_attach_name>" if the photo was uploaded using multipart/form-data
        /// under <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        animation: String,
        /// Optional. Timestamp in seconds of the frame that will be used as the static profile photo. Defaults
        /// to 0.0.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        main_frame_timestamp: Option<f64>,
    },
}

/// An animated profile photo in the MPEG4 format.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputProfilePhotoAnimated {
    /// Type of the profile photo, must be animated
    #[serde(rename = "type")]
    pub type_: String,
    /// The animated profile photo. Profile photos can't be reused and can only be uploaded as a new file,
    /// so you can pass "attach://<file_attach_name>" if the photo was uploaded using multipart/form-data
    /// under <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    pub animation: String,
    /// Optional. Timestamp in seconds of the frame that will be used as the static profile photo. Defaults
    /// to 0.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_frame_timestamp: Option<f64>,
}

impl InputProfilePhotoAnimated {
    /// Creates a `InputProfilePhotoAnimated` with its required fields set.
    pub fn new(animation: impl Into<String>) -> Self {
        Self {
            type_: "animated".to_owned(),
            animation: animation.into(),
            main_frame_timestamp: None,
        }
    }
}

impl From<InputProfilePhotoAnimated> for InputProfilePhoto {
    fn from(value: InputProfilePhotoAnimated) -> Self {
        InputProfilePhoto::Animated {
            animation: value.animation,
            main_frame_timestamp: value.main_frame_timestamp,
        }
    }
}

/// A static profile photo in the .JPG format.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputProfilePhotoStatic {
    /// Type of the profile photo, must be static
    #[serde(rename = "type")]
    pub type_: String,
    /// The static profile photo. Profile photos can't be reused and can only be uploaded as a new file, so
    /// you can pass "attach://<file_attach_name>" if the photo was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    pub photo: String,
}

impl InputProfilePhotoStatic {
    /// Creates a `InputProfilePhotoStatic` with its required fields set.
    pub fn new(photo: impl Into<String>) -> Self {
        Self {
            type_: "static".to_owned(),
            photo: photo.into(),
        }
    }
}

impl From<InputProfilePhotoStatic> for InputProfilePhoto {
    fn from(value: InputProfilePhotoStatic) -> Self {
        InputProfilePhoto::Static { photo: value.photo }
    }
}

/// This object represents a block in a rich formatted message to be sent. Currently, it can be any of
/// the following types: - InputRichBlockParagraph - InputRichBlockSectionHeading -
/// InputRichBlockPreformatted - InputRichBlockFooter - InputRichBlockDivider -
/// InputRichBlockMathematicalExpression - InputRichBlockAnchor - InputRichBlockList -
/// InputRichBlockBlockQuotation - InputRichBlockExpandableBlockQuotation - InputRichBlockPullQuotation
/// - InputRichBlockCollage - InputRichBlockSlideshow - InputRichBlockTable - InputRichBlockDetails -
/// InputRichBlockMap - InputRichBlockButtons - InputRichBlockAnimation - InputRichBlockAudio -
/// InputRichBlockDocument - InputRichBlockPhoto - InputRichBlockVideo - InputRichBlockVoiceNote -
/// InputRichBlockThinking
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InputRichBlock {
    /// A text paragraph, corresponding to the HTML tag <p>.
    #[serde(rename = "paragraph")]
    Paragraph {
        /// Text of the block
        text: RichText,
    },
    /// A section heading, corresponding to the HTML tags <h1>, <h2>, <h3>, <h4>, <h5>, or <h6>.
    #[serde(rename = "heading")]
    Heading {
        /// Text of the block
        text: RichText,
        /// Relative size of the text font; 1-6, 1 is the largest, 6 is the smallest
        size: i64,
    },
    /// A preformatted text block, corresponding to the nested HTML tags <pre> and <code>.
    #[serde(rename = "pre")]
    Pre {
        /// Text of the block
        text: RichText,
        /// Optional. The programming language of the text
        #[serde(default, skip_serializing_if = "Option::is_none")]
        language: Option<String>,
    },
    /// A footer, corresponding to the HTML tag <footer>.
    #[serde(rename = "footer")]
    Footer {
        /// Text of the block
        text: RichText,
    },
    /// A divider, corresponding to the HTML tag <hr/>.
    #[serde(rename = "divider")]
    Divider,
    /// A block with a mathematical expression in LaTeX format, corresponding to the custom HTML tag
    /// <tg-math-block>.
    #[serde(rename = "mathematical_expression")]
    MathematicalExpression {
        /// The mathematical expression in LaTeX format
        expression: String,
    },
    /// A block with an anchor, corresponding to the HTML tag <a> with the attribute name.
    #[serde(rename = "anchor")]
    Anchor {
        /// The name of the anchor
        name: String,
    },
    /// A list of blocks, corresponding to the HTML tag <ul> or <ol> with multiple nested tags <li>.
    #[serde(rename = "list")]
    List {
        /// Items of the list
        items: Vec<InputRichBlockListItem>,
    },
    /// A block quotation, corresponding to the HTML tag <blockquote>.
    #[serde(rename = "blockquote")]
    Blockquote {
        /// Content of the block
        blocks: Vec<InputRichBlock>,
        /// Optional. Credit of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        credit: Option<RichText>,
    },
    /// A block quotation, corresponding to the HTML tag <blockquote> with custom attribute "expandable".
    #[serde(rename = "expandable_blockquote")]
    ExpandableBlockquote {
        /// Content of the block
        blocks: Vec<InputRichBlock>,
        /// Optional. Credit of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        credit: Option<RichText>,
    },
    /// A quotation with centered text, loosely corresponding to the HTML tag <aside>.
    #[serde(rename = "pullquote")]
    Pullquote {
        /// Text of the block
        text: RichText,
        /// Optional. Credit of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        credit: Option<RichText>,
    },
    /// A collage, corresponding to the custom HTML tag <tg-collage>.
    #[serde(rename = "collage")]
    Collage {
        /// Elements of the collage
        blocks: Vec<InputRichBlock>,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A slideshow, corresponding to the custom HTML tag <tg-slideshow>.
    #[serde(rename = "slideshow")]
    Slideshow {
        /// Elements of the slideshow
        blocks: Vec<InputRichBlock>,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A table, corresponding to the HTML tag <table>.
    #[serde(rename = "table")]
    Table {
        /// Cells of the table
        cells: Vec<Vec<RichBlockTableCell>>,
        /// Optional. Pass True if the table has borders
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_bordered: Option<bool>,
        /// Optional. Pass True if the table is striped
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_striped: Option<bool>,
        /// Optional. Pass True if table cells must have smaller indents
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_compact: Option<bool>,
        /// Optional. Caption of the table
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichText>,
    },
    /// An expandable block for details disclosure, corresponding to the HTML tag <details>.
    #[serde(rename = "details")]
    Details {
        /// Always shown summary of the block
        summary: RichText,
        /// Content of the block
        blocks: Vec<InputRichBlock>,
        /// Optional. Pass True if the content of the block is visible by default
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_open: Option<bool>,
    },
    /// A block with a map, corresponding to the custom HTML tag <tg-map>. The map's width and height must
    /// not exceed 10000 in total. The width and height ratio must be at most 20.
    #[serde(rename = "map")]
    Map {
        /// Location of the center of the map
        location: Location,
        /// Optional. Map zoom level; 0-24
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zoom: Option<i64>,
        /// Optional. Map width; 0-10000
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<i64>,
        /// Optional. Map height; 0-10000
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<i64>,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block containing a list of buttons that are shown in one row, corresponding to the custom HTML tag
    /// <tg-button-row>.
    #[serde(rename = "buttons")]
    Buttons {
        /// List of 1-8 buttons to send
        buttons: Vec<RichMessageButton>,
        /// Optional. Horizontal alignment of the buttons. Currently, must be one of "left", "center", or
        /// "right".
        #[serde(default, skip_serializing_if = "Option::is_none")]
        align: Option<String>,
    },
    /// A block with an animation, corresponding to the HTML tag <video>.
    #[serde(rename = "animation")]
    Animation {
        /// The animation. Caption is ignored.
        animation: InputMediaAnimation,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block with a music file, corresponding to the HTML tag <audio>.
    #[serde(rename = "audio")]
    Audio {
        /// The audio. Caption is ignored.
        audio: InputMediaAudio,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block with a general file, corresponding to the custom HTML tag <tg-document>.
    #[serde(rename = "document")]
    Document {
        /// The document. Caption is ignored.
        document: InputMediaDocument,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block with a photo, corresponding to the HTML tag <img>.
    #[serde(rename = "photo")]
    Photo {
        /// The photo. Caption is ignored.
        photo: InputMediaPhoto,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block with a video, corresponding to the HTML tag <video>.
    #[serde(rename = "video")]
    Video {
        /// The video. Caption is ignored.
        video: Box<InputMediaVideo>,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block with a voice note, corresponding to the HTML tag <audio>.
    #[serde(rename = "voice_note")]
    VoiceNote {
        /// The voice note. Caption is ignored.
        voice_note: InputMediaVoiceNote,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block with a "Thinking..." placeholder, corresponding to the custom HTML tag <tg-thinking>. The
    /// block may be used only in sendRichMessageDraft, therefore it can't be received in messages. See
    /// https://t.me/addemoji/AIActions for examples of custom emoji that are recommended for usage in the
    /// block.
    #[serde(rename = "thinking")]
    Thinking {
        /// Text of the block. See https://t.me/addemoji/AIActions for examples of custom emoji that are
        /// recommended for usage in the block.
        text: RichText,
    },
}

/// A block with an anchor, corresponding to the HTML tag <a> with the attribute name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockAnchor {
    /// Type of the block, always "anchor"
    #[serde(rename = "type")]
    pub type_: String,
    /// The name of the anchor
    pub name: String,
}

impl InputRichBlockAnchor {
    /// Creates a `InputRichBlockAnchor` with its required fields set.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            type_: "anchor".to_owned(),
            name: name.into(),
        }
    }
}

impl From<InputRichBlockAnchor> for InputRichBlock {
    fn from(value: InputRichBlockAnchor) -> Self {
        InputRichBlock::Anchor { name: value.name }
    }
}

/// A block with an animation, corresponding to the HTML tag <video>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockAnimation {
    /// Type of the block, always "animation"
    #[serde(rename = "type")]
    pub type_: String,
    /// The animation. Caption is ignored.
    pub animation: InputMediaAnimation,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockAnimation {
    /// Creates a `InputRichBlockAnimation` with its required fields set.
    pub fn new(animation: InputMediaAnimation) -> Self {
        Self {
            type_: "animation".to_owned(),
            animation,
            caption: None,
        }
    }
}

impl From<InputRichBlockAnimation> for InputRichBlock {
    fn from(value: InputRichBlockAnimation) -> Self {
        InputRichBlock::Animation {
            animation: value.animation,
            caption: value.caption,
        }
    }
}

/// A block with a music file, corresponding to the HTML tag <audio>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockAudio {
    /// Type of the block, always "audio"
    #[serde(rename = "type")]
    pub type_: String,
    /// The audio. Caption is ignored.
    pub audio: InputMediaAudio,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockAudio {
    /// Creates a `InputRichBlockAudio` with its required fields set.
    pub fn new(audio: InputMediaAudio) -> Self {
        Self {
            type_: "audio".to_owned(),
            audio,
            caption: None,
        }
    }
}

impl From<InputRichBlockAudio> for InputRichBlock {
    fn from(value: InputRichBlockAudio) -> Self {
        InputRichBlock::Audio {
            audio: value.audio,
            caption: value.caption,
        }
    }
}

/// A block quotation, corresponding to the HTML tag <blockquote>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockBlockQuotation {
    /// Type of the block, always "blockquote"
    #[serde(rename = "type")]
    pub type_: String,
    /// Content of the block
    pub blocks: Vec<InputRichBlock>,
    /// Optional. Credit of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

impl InputRichBlockBlockQuotation {
    /// Creates a `InputRichBlockBlockQuotation` with its required fields set.
    pub fn new(blocks: Vec<InputRichBlock>) -> Self {
        Self {
            type_: "blockquote".to_owned(),
            blocks,
            credit: None,
        }
    }
}

impl From<InputRichBlockBlockQuotation> for InputRichBlock {
    fn from(value: InputRichBlockBlockQuotation) -> Self {
        InputRichBlock::Blockquote {
            blocks: value.blocks,
            credit: value.credit,
        }
    }
}

/// A block containing a list of buttons that are shown in one row, corresponding to the custom HTML tag
/// <tg-button-row>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockButtons {
    /// Type of the block, always "buttons"
    #[serde(rename = "type")]
    pub type_: String,
    /// List of 1-8 buttons to send
    pub buttons: Vec<RichMessageButton>,
    /// Optional. Horizontal alignment of the buttons. Currently, must be one of "left", "center", or
    /// "right".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<String>,
}

impl InputRichBlockButtons {
    /// Creates a `InputRichBlockButtons` with its required fields set.
    pub fn new(buttons: Vec<RichMessageButton>) -> Self {
        Self {
            type_: "buttons".to_owned(),
            buttons,
            align: None,
        }
    }
}

impl From<InputRichBlockButtons> for InputRichBlock {
    fn from(value: InputRichBlockButtons) -> Self {
        InputRichBlock::Buttons {
            buttons: value.buttons,
            align: value.align,
        }
    }
}

/// A collage, corresponding to the custom HTML tag <tg-collage>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockCollage {
    /// Type of the block, always "collage"
    #[serde(rename = "type")]
    pub type_: String,
    /// Elements of the collage
    pub blocks: Vec<InputRichBlock>,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockCollage {
    /// Creates a `InputRichBlockCollage` with its required fields set.
    pub fn new(blocks: Vec<InputRichBlock>) -> Self {
        Self {
            type_: "collage".to_owned(),
            blocks,
            caption: None,
        }
    }
}

impl From<InputRichBlockCollage> for InputRichBlock {
    fn from(value: InputRichBlockCollage) -> Self {
        InputRichBlock::Collage {
            blocks: value.blocks,
            caption: value.caption,
        }
    }
}

/// An expandable block for details disclosure, corresponding to the HTML tag <details>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockDetails {
    /// Type of the block, always "details"
    #[serde(rename = "type")]
    pub type_: String,
    /// Always shown summary of the block
    pub summary: RichText,
    /// Content of the block
    pub blocks: Vec<InputRichBlock>,
    /// Optional. Pass True if the content of the block is visible by default
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_open: Option<bool>,
}

impl InputRichBlockDetails {
    /// Creates a `InputRichBlockDetails` with its required fields set.
    pub fn new(summary: RichText, blocks: Vec<InputRichBlock>) -> Self {
        Self {
            type_: "details".to_owned(),
            summary,
            blocks,
            is_open: None,
        }
    }
}

impl From<InputRichBlockDetails> for InputRichBlock {
    fn from(value: InputRichBlockDetails) -> Self {
        InputRichBlock::Details {
            summary: value.summary,
            blocks: value.blocks,
            is_open: value.is_open,
        }
    }
}

/// A divider, corresponding to the HTML tag <hr/>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockDivider {
    /// Type of the block, always "divider"
    #[serde(rename = "type")]
    pub type_: String,
}

impl InputRichBlockDivider {
    /// Creates a `InputRichBlockDivider` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "divider".to_owned(),
        }
    }
}

impl From<InputRichBlockDivider> for InputRichBlock {
    fn from(_value: InputRichBlockDivider) -> Self {
        InputRichBlock::Divider {}
    }
}

/// A block with a general file, corresponding to the custom HTML tag <tg-document>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockDocument {
    /// Type of the block, always "document"
    #[serde(rename = "type")]
    pub type_: String,
    /// The document. Caption is ignored.
    pub document: InputMediaDocument,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockDocument {
    /// Creates a `InputRichBlockDocument` with its required fields set.
    pub fn new(document: InputMediaDocument) -> Self {
        Self {
            type_: "document".to_owned(),
            document,
            caption: None,
        }
    }
}

impl From<InputRichBlockDocument> for InputRichBlock {
    fn from(value: InputRichBlockDocument) -> Self {
        InputRichBlock::Document {
            document: value.document,
            caption: value.caption,
        }
    }
}

/// A block quotation, corresponding to the HTML tag <blockquote> with custom attribute "expandable".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockExpandableBlockQuotation {
    /// Type of the block, always "expandable_blockquote"
    #[serde(rename = "type")]
    pub type_: String,
    /// Content of the block
    pub blocks: Vec<InputRichBlock>,
    /// Optional. Credit of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

impl InputRichBlockExpandableBlockQuotation {
    /// Creates a `InputRichBlockExpandableBlockQuotation` with its required fields set.
    pub fn new(blocks: Vec<InputRichBlock>) -> Self {
        Self {
            type_: "expandable_blockquote".to_owned(),
            blocks,
            credit: None,
        }
    }
}

impl From<InputRichBlockExpandableBlockQuotation> for InputRichBlock {
    fn from(value: InputRichBlockExpandableBlockQuotation) -> Self {
        InputRichBlock::ExpandableBlockquote {
            blocks: value.blocks,
            credit: value.credit,
        }
    }
}

/// A footer, corresponding to the HTML tag <footer>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockFooter {
    /// Type of the block, always "footer"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the block
    pub text: RichText,
}

impl InputRichBlockFooter {
    /// Creates a `InputRichBlockFooter` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "footer".to_owned(),
            text,
        }
    }
}

impl From<InputRichBlockFooter> for InputRichBlock {
    fn from(value: InputRichBlockFooter) -> Self {
        InputRichBlock::Footer { text: value.text }
    }
}

/// A list of blocks, corresponding to the HTML tag <ul> or <ol> with multiple nested tags <li>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockList {
    /// Type of the block, always "list"
    #[serde(rename = "type")]
    pub type_: String,
    /// Items of the list
    pub items: Vec<InputRichBlockListItem>,
}

impl InputRichBlockList {
    /// Creates a `InputRichBlockList` with its required fields set.
    pub fn new(items: Vec<InputRichBlockListItem>) -> Self {
        Self {
            type_: "list".to_owned(),
            items,
        }
    }
}

impl From<InputRichBlockList> for InputRichBlock {
    fn from(value: InputRichBlockList) -> Self {
        InputRichBlock::List { items: value.items }
    }
}

/// An item of a list to be sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockListItem {
    /// The content of the item
    pub blocks: Vec<InputRichBlock>,
    /// Optional. Pass True if the item has a checkbox
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_checkbox: Option<bool>,
    /// Optional. Pass True if the item has a checked checkbox
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_checked: Option<bool>,
    /// Optional. For ordered lists, the numeric value of the item label
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<i64>,
    /// Optional. For ordered lists, the type of the item label; must be one of "a" for lowercase letters,
    /// "A" for uppercase letters, "i" for lowercase Roman numerals, "I" for uppercase Roman numerals, or
    /// "1" for decimal numbers
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "type")]
    pub type_: Option<String>,
}

impl InputRichBlockListItem {
    /// Creates a `InputRichBlockListItem` with its required fields set.
    pub fn new(blocks: Vec<InputRichBlock>) -> Self {
        Self {
            blocks,
            has_checkbox: None,
            is_checked: None,
            value: None,
            type_: Some("one".to_owned()),
        }
    }
}

/// A block with a map, corresponding to the custom HTML tag <tg-map>. The map's width and height must
/// not exceed 10000 in total. The width and height ratio must be at most 20.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockMap {
    /// Type of the block, always "map"
    #[serde(rename = "type")]
    pub type_: String,
    /// Location of the center of the map
    pub location: Location,
    /// Optional. Map zoom level; 0-24
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<i64>,
    /// Optional. Map width; 0-10000
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Optional. Map height; 0-10000
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockMap {
    /// Creates a `InputRichBlockMap` with its required fields set.
    pub fn new(location: Location) -> Self {
        Self {
            type_: "map".to_owned(),
            location,
            zoom: None,
            width: None,
            height: None,
            caption: None,
        }
    }
}

impl From<InputRichBlockMap> for InputRichBlock {
    fn from(value: InputRichBlockMap) -> Self {
        InputRichBlock::Map {
            location: value.location,
            zoom: value.zoom,
            width: value.width,
            height: value.height,
            caption: value.caption,
        }
    }
}

/// A block with a mathematical expression in LaTeX format, corresponding to the custom HTML tag
/// <tg-math-block>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockMathematicalExpression {
    /// Type of the block, always "mathematical_expression"
    #[serde(rename = "type")]
    pub type_: String,
    /// The mathematical expression in LaTeX format
    pub expression: String,
}

impl InputRichBlockMathematicalExpression {
    /// Creates a `InputRichBlockMathematicalExpression` with its required fields set.
    pub fn new(expression: impl Into<String>) -> Self {
        Self {
            type_: "mathematical_expression".to_owned(),
            expression: expression.into(),
        }
    }
}

impl From<InputRichBlockMathematicalExpression> for InputRichBlock {
    fn from(value: InputRichBlockMathematicalExpression) -> Self {
        InputRichBlock::MathematicalExpression {
            expression: value.expression,
        }
    }
}

/// A text paragraph, corresponding to the HTML tag <p>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockParagraph {
    /// Type of the block, always "paragraph"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the block
    pub text: RichText,
}

impl InputRichBlockParagraph {
    /// Creates a `InputRichBlockParagraph` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "paragraph".to_owned(),
            text,
        }
    }
}

impl From<InputRichBlockParagraph> for InputRichBlock {
    fn from(value: InputRichBlockParagraph) -> Self {
        InputRichBlock::Paragraph { text: value.text }
    }
}

/// A block with a photo, corresponding to the HTML tag <img>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockPhoto {
    /// Type of the block, always "photo"
    #[serde(rename = "type")]
    pub type_: String,
    /// The photo. Caption is ignored.
    pub photo: InputMediaPhoto,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockPhoto {
    /// Creates a `InputRichBlockPhoto` with its required fields set.
    pub fn new(photo: InputMediaPhoto) -> Self {
        Self {
            type_: "photo".to_owned(),
            photo,
            caption: None,
        }
    }
}

impl From<InputRichBlockPhoto> for InputRichBlock {
    fn from(value: InputRichBlockPhoto) -> Self {
        InputRichBlock::Photo {
            photo: value.photo,
            caption: value.caption,
        }
    }
}

/// A preformatted text block, corresponding to the nested HTML tags <pre> and <code>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockPreformatted {
    /// Type of the block, always "pre"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the block
    pub text: RichText,
    /// Optional. The programming language of the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl InputRichBlockPreformatted {
    /// Creates a `InputRichBlockPreformatted` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "pre".to_owned(),
            text,
            language: None,
        }
    }
}

impl From<InputRichBlockPreformatted> for InputRichBlock {
    fn from(value: InputRichBlockPreformatted) -> Self {
        InputRichBlock::Pre {
            text: value.text,
            language: value.language,
        }
    }
}

/// A quotation with centered text, loosely corresponding to the HTML tag <aside>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockPullQuotation {
    /// Type of the block, always "pullquote"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the block
    pub text: RichText,
    /// Optional. Credit of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

impl InputRichBlockPullQuotation {
    /// Creates a `InputRichBlockPullQuotation` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "pullquote".to_owned(),
            text,
            credit: None,
        }
    }
}

impl From<InputRichBlockPullQuotation> for InputRichBlock {
    fn from(value: InputRichBlockPullQuotation) -> Self {
        InputRichBlock::Pullquote {
            text: value.text,
            credit: value.credit,
        }
    }
}

/// A section heading, corresponding to the HTML tags <h1>, <h2>, <h3>, <h4>, <h5>, or <h6>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockSectionHeading {
    /// Type of the block, always "heading"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the block
    pub text: RichText,
    /// Relative size of the text font; 1-6, 1 is the largest, 6 is the smallest
    pub size: i64,
}

impl InputRichBlockSectionHeading {
    /// Creates a `InputRichBlockSectionHeading` with its required fields set.
    pub fn new(text: RichText, size: i64) -> Self {
        Self {
            type_: "heading".to_owned(),
            text,
            size,
        }
    }
}

impl From<InputRichBlockSectionHeading> for InputRichBlock {
    fn from(value: InputRichBlockSectionHeading) -> Self {
        InputRichBlock::Heading {
            text: value.text,
            size: value.size,
        }
    }
}

/// A slideshow, corresponding to the custom HTML tag <tg-slideshow>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockSlideshow {
    /// Type of the block, always "slideshow"
    #[serde(rename = "type")]
    pub type_: String,
    /// Elements of the slideshow
    pub blocks: Vec<InputRichBlock>,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockSlideshow {
    /// Creates a `InputRichBlockSlideshow` with its required fields set.
    pub fn new(blocks: Vec<InputRichBlock>) -> Self {
        Self {
            type_: "slideshow".to_owned(),
            blocks,
            caption: None,
        }
    }
}

impl From<InputRichBlockSlideshow> for InputRichBlock {
    fn from(value: InputRichBlockSlideshow) -> Self {
        InputRichBlock::Slideshow {
            blocks: value.blocks,
            caption: value.caption,
        }
    }
}

/// A table, corresponding to the HTML tag <table>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockTable {
    /// Type of the block, always "table"
    #[serde(rename = "type")]
    pub type_: String,
    /// Cells of the table
    pub cells: Vec<Vec<RichBlockTableCell>>,
    /// Optional. Pass True if the table has borders
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_bordered: Option<bool>,
    /// Optional. Pass True if the table is striped
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_striped: Option<bool>,
    /// Optional. Pass True if table cells must have smaller indents
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_compact: Option<bool>,
    /// Optional. Caption of the table
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichText>,
}

impl InputRichBlockTable {
    /// Creates a `InputRichBlockTable` with its required fields set.
    pub fn new(cells: Vec<Vec<RichBlockTableCell>>) -> Self {
        Self {
            type_: "table".to_owned(),
            cells,
            is_bordered: None,
            is_striped: None,
            is_compact: None,
            caption: None,
        }
    }
}

impl From<InputRichBlockTable> for InputRichBlock {
    fn from(value: InputRichBlockTable) -> Self {
        InputRichBlock::Table {
            cells: value.cells,
            is_bordered: value.is_bordered,
            is_striped: value.is_striped,
            is_compact: value.is_compact,
            caption: value.caption,
        }
    }
}

/// A block with a "Thinking..." placeholder, corresponding to the custom HTML tag <tg-thinking>. The
/// block may be used only in sendRichMessageDraft, therefore it can't be received in messages. See
/// https://t.me/addemoji/AIActions for examples of custom emoji that are recommended for usage in the
/// block.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockThinking {
    /// Type of the block, always "thinking"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the block. See https://t.me/addemoji/AIActions for examples of custom emoji that are
    /// recommended for usage in the block.
    pub text: RichText,
}

impl InputRichBlockThinking {
    /// Creates a `InputRichBlockThinking` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "thinking".to_owned(),
            text,
        }
    }
}

impl From<InputRichBlockThinking> for InputRichBlock {
    fn from(value: InputRichBlockThinking) -> Self {
        InputRichBlock::Thinking { text: value.text }
    }
}

/// A block with a video, corresponding to the HTML tag <video>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockVideo {
    /// Type of the block, always "video"
    #[serde(rename = "type")]
    pub type_: String,
    /// The video. Caption is ignored.
    pub video: Box<InputMediaVideo>,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockVideo {
    /// Creates a `InputRichBlockVideo` with its required fields set.
    pub fn new(video: InputMediaVideo) -> Self {
        Self {
            type_: "video".to_owned(),
            video: Box::new(video),
            caption: None,
        }
    }
}

impl From<InputRichBlockVideo> for InputRichBlock {
    fn from(value: InputRichBlockVideo) -> Self {
        InputRichBlock::Video {
            video: value.video,
            caption: value.caption,
        }
    }
}

/// A block with a voice note, corresponding to the HTML tag <audio>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockVoiceNote {
    /// Type of the block, always "voice_note"
    #[serde(rename = "type")]
    pub type_: String,
    /// The voice note. Caption is ignored.
    pub voice_note: InputMediaVoiceNote,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockVoiceNote {
    /// Creates a `InputRichBlockVoiceNote` with its required fields set.
    pub fn new(voice_note: InputMediaVoiceNote) -> Self {
        Self {
            type_: "voice_note".to_owned(),
            voice_note,
            caption: None,
        }
    }
}

impl From<InputRichBlockVoiceNote> for InputRichBlock {
    fn from(value: InputRichBlockVoiceNote) -> Self {
        InputRichBlock::VoiceNote {
            voice_note: value.voice_note,
            caption: value.caption,
        }
    }
}

/// Describes a rich message to be sent. Exactly one of the fields html, markdown, or blocks must be
/// used.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichMessage {
    /// Optional. Content of the rich message to send described as a list of blocks
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Vec<InputRichBlock>>,
    /// Optional. Content of the rich message to send described using HTML formatting. See rich message
    /// formatting options for more details. Use media field to specify the media used in the message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Optional. Content of the rich message to send described using Markdown formatting. See rich message
    /// formatting options for more details. Use media field to specify the media used in the message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub markdown: Option<String>,
    /// Optional. List of media that are specified in the markdown or html fields using tg://photo?id=,
    /// tg://video?id=, tg://document?id=, and tg://audio?id= links
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<Vec<InputRichMessageMedia>>,
    /// Optional. Pass True if the rich message must be shown right-to-left
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_rtl: Option<bool>,
    /// Optional. Pass True to skip automatic detection of entities (e.g., URLs, email addresses, username
    /// mentions, hashtags, cashtags, bot commands, or phone numbers) in the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_entity_detection: Option<bool>,
}

impl InputRichMessage {
    /// Creates a `InputRichMessage` with its required fields set.
    pub fn new() -> Self {
        Self {
            blocks: None,
            html: None,
            markdown: None,
            media: None,
            is_rtl: None,
            skip_entity_detection: None,
        }
    }
}

/// Represents the content of a rich message to be sent as the result of an inline query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichMessageContent {
    /// The message to be sent. Only previously uploaded files may be used in the message.
    pub rich_message: InputRichMessage,
}

impl InputRichMessageContent {
    /// Creates a `InputRichMessageContent` with its required fields set.
    pub fn new(rich_message: InputRichMessage) -> Self {
        Self { rich_message }
    }
}

/// Describes a media element embedded in an outgoing rich message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputRichMessageMedia {
    /// Unique identifier of the media used in a tg://photo?id=, tg://video?id=, tg://document?id=, or
    /// tg://audio?id= link. 1-64 characters, only A-Z, a-z, 0-9, _ and - are allowed.
    pub id: String,
    /// The media to be sent. Everything except the media itself and its properties is ignored.
    pub media: Box<InputRichMessageMediaMedia>,
}

impl InputRichMessageMedia {
    /// Creates a `InputRichMessageMedia` with its required fields set.
    pub fn new(id: impl Into<String>, media: InputRichMessageMediaMedia) -> Self {
        Self {
            id: id.into(),
            media: Box::new(media),
        }
    }
}

/// Represents the content of a message with a shared widget to be sent as the result of an inline
/// query. Currently, widgets can't be sent in response to inline queries in the production environment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputSharedWidgetMessageContent {
    /// Unique identifier of the shared widget created by the bot
    pub widget_id: String,
    /// Optional. Data of the widget, which is specific to the message, 0-1024 bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_data: Option<String>,
    /// Optional. Widget caption, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the widget caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the widget
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
}

impl InputSharedWidgetMessageContent {
    /// Creates a `InputSharedWidgetMessageContent` with its required fields set.
    pub fn new(widget_id: impl Into<String>) -> Self {
        Self {
            widget_id: widget_id.into(),
            chat_data: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
        }
    }
}

/// This object describes a sticker to be added to a sticker set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputSticker {
    /// The added sticker. Pass a file_id as a String to send a file that already exists on the Telegram
    /// servers, pass an HTTP URL as a String for Telegram to get a file from the Internet, or pass
    /// "attach://<file_attach_name>" to upload a new file using multipart/form-data under
    /// <file_attach_name> name. Animated and video stickers can't be uploaded via HTTP URL. More
    /// information on Sending Files: https://core.telegram.org/bots/api#sending-files
    pub sticker: String,
    /// Format of the added sticker, must be one of "static" for a .WEBP or .PNG image, "animated" for a
    /// .TGS animation, "video" for a .WEBM video
    pub format: String,
    /// List of 1-20 emoji associated with the sticker
    pub emoji_list: Vec<String>,
    /// Optional. Position where the mask should be placed on faces. For "mask" stickers only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask_position: Option<MaskPosition>,
    /// Optional. List of 0-20 search keywords for the sticker with total length of up to 64 characters. For
    /// "regular" and "custom_emoji" stickers only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
}

impl InputSticker {
    /// Creates a `InputSticker` with its required fields set.
    pub fn new(
        sticker: impl Into<String>,
        format: impl Into<String>,
        emoji_list: Vec<String>,
    ) -> Self {
        Self {
            sticker: sticker.into(),
            format: format.into(),
            emoji_list,
            mask_position: None,
            keywords: None,
        }
    }
}

/// This object describes the content of a story to post. Currently, it can be one of -
/// InputStoryContentPhoto - InputStoryContentVideo
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InputStoryContent {
    /// Describes a photo to post as a story.
    #[serde(rename = "photo")]
    Photo {
        /// The photo to post as a story. The photo must be of the size 1080x1920 and must not exceed 10 MB. The
        /// photo can't be reused and can only be uploaded as a new file, so you can pass
        /// "attach://<file_attach_name>" if the photo was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        photo: String,
    },
    /// Describes a video to post as a story.
    #[serde(rename = "video")]
    Video {
        /// The video to post as a story. The video must be of the size 720x1280, streamable, encoded with H.265
        /// codec, with key frames added each second in the MPEG4 format, and must not exceed 30 MB. The video
        /// can't be reused and can only be uploaded as a new file, so you can pass
        /// "attach://<file_attach_name>" if the video was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        video: String,
        /// Optional. Precise duration of the video in seconds; 0-60
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<f64>,
        /// Optional. Timestamp in seconds of the frame that will be used as the static cover for the story.
        /// Defaults to 0.0.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cover_frame_timestamp: Option<f64>,
        /// Optional. Pass True if the video has no sound
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_animation: Option<bool>,
    },
}

/// Describes a photo to post as a story.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputStoryContentPhoto {
    /// Type of the content, must be photo
    #[serde(rename = "type")]
    pub type_: String,
    /// The photo to post as a story. The photo must be of the size 1080x1920 and must not exceed 10 MB. The
    /// photo can't be reused and can only be uploaded as a new file, so you can pass
    /// "attach://<file_attach_name>" if the photo was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    pub photo: String,
}

impl InputStoryContentPhoto {
    /// Creates a `InputStoryContentPhoto` with its required fields set.
    pub fn new(photo: impl Into<String>) -> Self {
        Self {
            type_: "photo".to_owned(),
            photo: photo.into(),
        }
    }
}

impl From<InputStoryContentPhoto> for InputStoryContent {
    fn from(value: InputStoryContentPhoto) -> Self {
        InputStoryContent::Photo { photo: value.photo }
    }
}

/// Describes a video to post as a story.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputStoryContentVideo {
    /// Type of the content, must be video
    #[serde(rename = "type")]
    pub type_: String,
    /// The video to post as a story. The video must be of the size 720x1280, streamable, encoded with H.265
    /// codec, with key frames added each second in the MPEG4 format, and must not exceed 30 MB. The video
    /// can't be reused and can only be uploaded as a new file, so you can pass
    /// "attach://<file_attach_name>" if the video was uploaded using multipart/form-data under
    /// <file_attach_name>. More information on Sending Files:
    /// https://core.telegram.org/bots/api#sending-files
    pub video: String,
    /// Optional. Precise duration of the video in seconds; 0-60
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    /// Optional. Timestamp in seconds of the frame that will be used as the static cover for the story.
    /// Defaults to 0.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_frame_timestamp: Option<f64>,
    /// Optional. Pass True if the video has no sound
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_animation: Option<bool>,
}

impl InputStoryContentVideo {
    /// Creates a `InputStoryContentVideo` with its required fields set.
    pub fn new(video: impl Into<String>) -> Self {
        Self {
            type_: "video".to_owned(),
            video: video.into(),
            duration: None,
            cover_frame_timestamp: None,
            is_animation: None,
        }
    }
}

impl From<InputStoryContentVideo> for InputStoryContent {
    fn from(value: InputStoryContentVideo) -> Self {
        InputStoryContent::Video {
            video: value.video,
            duration: value.duration,
            cover_frame_timestamp: value.cover_frame_timestamp,
            is_animation: value.is_animation,
        }
    }
}

/// Represents the content of a text message to be sent as the result of an inline query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputTextMessageContent {
    /// Text of the message to be sent, 1-4096 characters
    pub message_text: String,
    /// Optional. Mode for parsing entities in the message text. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in message text, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Optional. Link preview generation options for the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<LinkPreviewOptions>,
}

impl InputTextMessageContent {
    /// Creates a `InputTextMessageContent` with its required fields set.
    pub fn new(message_text: impl Into<String>) -> Self {
        Self {
            message_text: message_text.into(),
            parse_mode: None,
            entities: None,
            link_preview_options: None,
        }
    }
}

/// Represents the content of a venue message to be sent as the result of an inline query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputVenueMessageContent {
    /// Latitude of the venue in degrees
    pub latitude: f64,
    /// Longitude of the venue in degrees
    pub longitude: f64,
    /// Name of the venue
    pub title: String,
    /// Address of the venue
    pub address: String,
    /// Optional. Foursquare identifier of the venue, if known
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// Optional. Foursquare type of the venue, if known. (For example, "arts_entertainment/default",
    /// "arts_entertainment/aquarium" or "food/icecream".)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// Optional. Google Places identifier of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// Optional. Google Places type of the venue. (See supported types.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
}

impl InputVenueMessageContent {
    /// Creates a `InputVenueMessageContent` with its required fields set.
    pub fn new(
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            latitude,
            longitude,
            title: title.into(),
            address: address.into(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
        }
    }
}

/// Represents the content of a message with an HTML widget to be sent as the result of an inline query.
/// Currently, widgets can't be sent in response to inline queries in the production environment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputWidgetMessageContent {
    /// HTML code of the widget, 1-32768 bytes. The code must not exceed 4096 bytes when compressed by zlib
    /// with the maximum compression level.
    pub html: String,
    /// Optional. Width of the widget in logical pixels; omit if the widget must occupy the whole width of
    /// the message bubble. The width is clamped by the app to the range from 200 to the maximum width of
    /// the message bubble.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Optional. Height of the widget in logical pixels; omit if the height of the widget isn't fixed. The
    /// height is clamped by the app to the range 50-600.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Optional. Public data of the widget, 0-1024 bytes, which will be available wherever the widget is
    /// shown. If the widget is shared, then all messages with it will have the same public data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_data: Option<String>,
    /// Optional. Data of the widget, which is specific to the message, 0-1024 bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_data: Option<String>,
    /// Optional. Widget caption, 0-1024 characters after entities parsing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. Mode for parsing entities in the widget caption. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<String>,
    /// Optional. List of special entities that appear in the caption, which can be specified instead of
    /// parse_mode
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. Pass True if the caption must be shown above the widget
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. Pass True to allow the widget to send queries to the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_queries: Option<bool>,
    /// Optional. Pass True to create a shared widget. Each message sent from the result creates a separate
    /// shared widget, whose identifier is received by the bot only in the field widget_id of queries from
    /// the widget. To send an existing shared widget in response to an inline query, use
    /// InputSharedWidgetMessageContent instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_shared: Option<bool>,
}

impl InputWidgetMessageContent {
    /// Creates a `InputWidgetMessageContent` with its required fields set.
    pub fn new(html: impl Into<String>) -> Self {
        Self {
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
        }
    }
}

/// This object contains basic information about an invoice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Invoice {
    /// Product name
    pub title: String,
    /// Product description
    pub description: String,
    /// Unique bot deep-linking parameter that can be used to generate this invoice
    pub start_parameter: String,
    /// Three-letter ISO 4217 currency code, or "XTR" for payments in Telegram Stars
    pub currency: String,
    /// Total price in the smallest units of the currency (integer, not float/double). For example, for a
    /// price of US$ 1.45 pass amount = 145. See the exp parameter in currencies.json, it shows the number
    /// of digits past the decimal point for each currency (2 for the majority of currencies).
    pub total_amount: i64,
}

impl Invoice {
    /// Creates a `Invoice` with its required fields set.
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        start_parameter: impl Into<String>,
        currency: impl Into<String>,
        total_amount: i64,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            start_parameter: start_parameter.into(),
            currency: currency.into(),
            total_amount,
        }
    }
}

/// This object represents one button of the reply keyboard. At most one of the fields other than text,
/// icon_custom_emoji_id, and style must be used to specify the type of the button. For simple text
/// buttons, String can be used instead of this object to specify the button text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyboardButton {
    /// Text of the button. If none of the fields other than text, icon_custom_emoji_id, and style are used,
    /// it will be sent as a message when the button is pressed.
    pub text: String,
    /// Optional. Unique identifier of the custom emoji shown before the text of the button. Can only be
    /// used by bots that purchased additional usernames on Fragment or in the messages directly sent by the
    /// bot to private, group and supergroup chats if the owner of the bot has a Telegram Premium
    /// subscription.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
    /// Optional. Style of the button. Must be one of "danger" (red), "success" (green) or "primary" (blue).
    /// If omitted, then an app-specific style is used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Optional. If specified, pressing the button will open a list of suitable users. Identifiers of
    /// selected users will be sent to the bot in a "users_shared" service message. Available in private
    /// chats only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_users: Option<KeyboardButtonRequestUsers>,
    /// Optional. If specified, pressing the button will open a list of suitable chats. Tapping on a chat
    /// will send its identifier to the bot in a "chat_shared" service message. Available in private chats
    /// only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_chat: Option<Box<KeyboardButtonRequestChat>>,
    /// Optional. If specified, pressing the button will ask the user to create and share a bot that will be
    /// managed by the current bot. Available for bots that enabled management of other bots in the
    /// @BotFather Mini App or using the parameter can_manage_bots of the method setMySettings. Available in
    /// private chats only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_managed_bot: Option<KeyboardButtonRequestManagedBot>,
    /// Optional. If True, the user's phone number will be sent as a contact when the button is pressed.
    /// Available in private chats only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_contact: Option<bool>,
    /// Optional. If True, the user's current location will be sent when the button is pressed. Available in
    /// private chats only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_location: Option<bool>,
    /// Optional. If specified, the user will be asked to create a poll and send it to the bot when the
    /// button is pressed. Available in private chats only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_poll: Option<KeyboardButtonPollType>,
    /// Optional. If specified, the described Web App will be launched when the button is pressed. The Web
    /// App will be able to send a "web_app_data" service message. Available in private chats only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app: Option<WebAppInfo>,
}

impl KeyboardButton {
    /// Creates a `KeyboardButton` with its required fields set.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            icon_custom_emoji_id: None,
            style: None,
            request_users: None,
            request_chat: None,
            request_managed_bot: None,
            request_contact: None,
            request_location: None,
            request_poll: None,
            web_app: None,
        }
    }
}

/// This object represents type of a poll, which is allowed to be created and sent when the
/// corresponding button is pressed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyboardButtonPollType {
    /// Optional. If quiz is passed, the user will be allowed to create only polls in the quiz mode. If
    /// regular is passed, only regular polls will be allowed. Otherwise, the user will be allowed to create
    /// a poll of any type.
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "type")]
    pub type_: Option<String>,
}

impl KeyboardButtonPollType {
    /// Creates a `KeyboardButtonPollType` with its required fields set.
    pub fn new() -> Self {
        Self { type_: None }
    }
}

/// This object defines the criteria used to request a suitable chat. Information about the selected
/// chat will be shared with the bot when the corresponding button is pressed. The bot will be granted
/// requested rights in the chat if appropriate. More about requesting chats:
/// https://core.telegram.org/bots/features#chat-and-user-selection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyboardButtonRequestChat {
    /// Signed 32-bit identifier of the request, which will be received back in the ChatShared object. Must
    /// be unique within the message.
    pub request_id: i64,
    /// Pass True to request a channel chat, pass False to request a group or a supergroup chat
    pub chat_is_channel: bool,
    /// Optional. Pass True to request a forum supergroup, pass False to request a non-forum chat. If not
    /// specified, no additional restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_is_forum: Option<bool>,
    /// Optional. Pass True to request a supergroup or a channel with a username, pass False to request a
    /// chat without a username. If not specified, no additional restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_has_username: Option<bool>,
    /// Optional. Pass True to request a chat owned by the user. Otherwise, no additional restrictions are
    /// applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_is_created: Option<bool>,
    /// Optional. A JSON-serialized object listing the required administrator rights of the user in the
    /// chat. The rights must be a superset of bot_administrator_rights. If not specified, no additional
    /// restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_administrator_rights: Option<ChatAdministratorRights>,
    /// Optional. A JSON-serialized object listing the required administrator rights of the bot in the chat.
    /// The rights must be a subset of user_administrator_rights. If not specified, no additional
    /// restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_administrator_rights: Option<ChatAdministratorRights>,
    /// Optional. Pass True to request a chat with the bot as a member. Otherwise, no additional
    /// restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_is_member: Option<bool>,
    /// Optional. Pass True to request the chat's title
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_title: Option<bool>,
    /// Optional. Pass True to request the chat's username
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_username: Option<bool>,
    /// Optional. Pass True to request the chat's photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_photo: Option<bool>,
}

impl KeyboardButtonRequestChat {
    /// Creates a `KeyboardButtonRequestChat` with its required fields set.
    pub fn new(request_id: i64, chat_is_channel: bool) -> Self {
        Self {
            request_id,
            chat_is_channel,
            chat_is_forum: None,
            chat_has_username: None,
            chat_is_created: None,
            user_administrator_rights: None,
            bot_administrator_rights: None,
            bot_is_member: None,
            request_title: None,
            request_username: None,
            request_photo: None,
        }
    }
}

/// This object defines the parameters for the creation of a managed bot. Information about the created
/// bot will be shared with the bot using the update managed_bot and a Message with the field
/// managed_bot_created.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyboardButtonRequestManagedBot {
    /// Signed 32-bit identifier of the request. Must be unique within the message.
    pub request_id: i64,
    /// Optional. Suggested name for the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_name: Option<String>,
    /// Optional. Suggested username for the bot. The username must end with "bot". If the user creating the
    /// bot has a Telegram Premium subscription, then the username can also end with "agent", "ai", "app",
    /// "game", or "gay"; in this case, the username will be assigned to the bot as a secondary username,
    /// and a regular username ending with "bot" will be assigned to the bot automatically.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_username: Option<String>,
}

impl KeyboardButtonRequestManagedBot {
    /// Creates a `KeyboardButtonRequestManagedBot` with its required fields set.
    pub fn new(request_id: i64) -> Self {
        Self {
            request_id,
            suggested_name: None,
            suggested_username: None,
        }
    }
}

/// This object defines the criteria used to request suitable users. Information about the selected
/// users will be shared with the bot when the corresponding button is pressed. More about requesting
/// users: https://core.telegram.org/bots/features#chat-and-user-selection
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyboardButtonRequestUsers {
    /// Signed 32-bit identifier of the request that will be received back in the UsersShared object. Must
    /// be unique within the message.
    pub request_id: i64,
    /// Optional. Pass True to request bots, pass False to request regular users. If not specified, no
    /// additional restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_is_bot: Option<bool>,
    /// Optional. Pass True to request premium users, pass False to request non-premium users. If not
    /// specified, no additional restrictions are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_is_premium: Option<bool>,
    /// Optional. The maximum number of users to be selected; 1-10. Defaults to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_quantity: Option<i64>,
    /// Optional. Pass True to request the users' first and last names
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_name: Option<bool>,
    /// Optional. Pass True to request the users' usernames
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_username: Option<bool>,
    /// Optional. Pass True to request the users' photos
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_photo: Option<bool>,
}

impl KeyboardButtonRequestUsers {
    /// Creates a `KeyboardButtonRequestUsers` with its required fields set.
    pub fn new(request_id: i64) -> Self {
        Self {
            request_id,
            user_is_bot: None,
            user_is_premium: None,
            max_quantity: None,
            request_name: None,
            request_username: None,
            request_photo: None,
        }
    }
}

/// This object represents a portion of the price for goods or services.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LabeledPrice {
    /// Portion label
    pub label: String,
    /// Price of the product in the smallest units of the currency (integer, not float/double). For example,
    /// for a price of US$ 1.45 pass amount = 145. See the exp parameter in currencies.json, it shows the
    /// number of digits past the decimal point for each currency (2 for the majority of currencies).
    pub amount: i64,
}

impl LabeledPrice {
    /// Creates a `LabeledPrice` with its required fields set.
    pub fn new(label: impl Into<String>, amount: i64) -> Self {
        Self {
            label: label.into(),
            amount,
        }
    }
}

/// Represents an HTTP link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Link {
    /// URL of the link
    pub url: String,
}

impl Link {
    /// Creates a `Link` with its required fields set.
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into() }
    }
}

/// Describes the options used for link preview generation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinkPreviewOptions {
    /// Optional. True, if the link preview is disabled
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_disabled: Option<bool>,
    /// Optional. URL to use for the link preview. If empty, then the first URL found in the message text
    /// will be used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional. True, if the media in the link preview is supposed to be shrunk; ignored if the URL isn't
    /// explicitly specified or media size change isn't supported for the preview
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefer_small_media: Option<bool>,
    /// Optional. True, if the media in the link preview is supposed to be enlarged; ignored if the URL
    /// isn't explicitly specified or media size change isn't supported for the preview
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefer_large_media: Option<bool>,
    /// Optional. True, if the link preview must be shown above the message text; otherwise, the link
    /// preview will be shown below the message text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_above_text: Option<bool>,
}

impl LinkPreviewOptions {
    /// Creates a `LinkPreviewOptions` with its required fields set.
    pub fn new() -> Self {
        Self {
            is_disabled: None,
            url: None,
            prefer_small_media: None,
            prefer_large_media: None,
            show_above_text: None,
        }
    }
}

/// This object represents a live photo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LivePhoto {
    /// Optional. Available sizes of the corresponding static photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
    /// Identifier for the video file which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for the video file which is supposed to be the same over time and for different
    /// bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Video width as defined by the sender
    pub width: i64,
    /// Video height as defined by the sender
    pub height: i64,
    /// Duration of the video in seconds as defined by the sender
    pub duration: i64,
    /// Optional. MIME type of the file as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Optional. File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

impl LivePhoto {
    /// Creates a `LivePhoto` with its required fields set.
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        width: i64,
        height: i64,
        duration: i64,
    ) -> Self {
        Self {
            photo: None,
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            width,
            height,
            duration,
            mime_type: None,
            file_size: None,
        }
    }
}

/// This object represents a point on the map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Location {
    /// Latitude as defined by the sender
    pub latitude: f64,
    /// Longitude as defined by the sender
    pub longitude: f64,
    /// Optional. The radius of uncertainty for the location, measured in meters; 0-1500
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
    /// Optional. Time relative to the message sending date, during which the location can be updated; in
    /// seconds. For active live locations only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_period: Option<i64>,
    /// Optional. The direction in which user is moving, in degrees; 1-360. For active live locations only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<i64>,
    /// Optional. The maximum distance for proximity alerts about approaching another chat member, in
    /// meters. For sent live locations only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_radius: Option<i64>,
}

impl Location {
    /// Creates a `Location` with its required fields set.
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self {
            latitude,
            longitude,
            horizontal_accuracy: None,
            live_period: None,
            heading: None,
            proximity_alert_radius: None,
        }
    }
}

/// Describes the physical address of a location.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocationAddress {
    /// The two-letter ISO 3166-1 alpha-2 country code of the country where the location is located
    pub country_code: String,
    /// Optional. State of the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Optional. City of the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Optional. Street address of the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
}

impl LocationAddress {
    /// Creates a `LocationAddress` with its required fields set.
    pub fn new(country_code: impl Into<String>) -> Self {
        Self {
            country_code: country_code.into(),
            state: None,
            city: None,
            street: None,
        }
    }
}

/// This object represents a parameter of the inline keyboard button used to automatically authorize a
/// user. It serves as a great replacement for the Telegram Login Widget when the user is coming from
/// Telegram. All the user needs to do is tap/click a button and confirm that they want to log in:
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoginUrl {
    /// An HTTPS URL to be opened with user authorization data added to the query string when the button is
    /// pressed. If the user refuses to provide authorization data, the original URL without information
    /// about the user will be opened. The data added is the same as described in Receiving authorization
    /// data. NOTE: You must always check the hash of the received data to verify the authentication and the
    /// integrity of the data as described in Checking authorization.
    pub url: String,
    /// Optional. New text of the button in forwarded messages
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forward_text: Option<String>,
    /// Optional. Username of a bot, which will be used for user authorization; not supported in
    /// RichMessageButton. See Setting up a bot for more details. If not specified, the current bot's
    /// username will be assumed. The url's domain must be the same as the domain linked with the bot. See
    /// Linking your domain to the bot for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_username: Option<String>,
    /// Optional. Pass True to request the permission for your bot to send messages to the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_write_access: Option<bool>,
}

impl LoginUrl {
    /// Creates a `LoginUrl` with its required fields set.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            forward_text: None,
            bot_username: None,
            request_write_access: None,
        }
    }
}

/// This object contains information about the bot that was created to be managed by the current bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManagedBotCreated {
    /// Information about the bot. The bot's token can be fetched using the method getManagedBotToken.
    pub bot: User,
}

impl ManagedBotCreated {
    /// Creates a `ManagedBotCreated` with its required fields set.
    pub fn new(bot: User) -> Self {
        Self { bot }
    }
}

/// This object contains information about the creation, token update, or owner update of a bot that is
/// managed by the current bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManagedBotUpdated {
    /// User that created the bot
    pub user: User,
    /// Information about the bot. Token of the bot can be fetched using the method getManagedBotToken.
    pub bot: User,
}

impl ManagedBotUpdated {
    /// Creates a `ManagedBotUpdated` with its required fields set.
    pub fn new(user: User, bot: User) -> Self {
        Self { user, bot }
    }
}

/// This object describes the position on faces where a mask should be placed by default.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaskPosition {
    /// The part of the face relative to which the mask should be placed. One of "forehead", "eyes",
    /// "mouth", or "chin".
    pub point: String,
    /// Shift by X-axis measured in widths of the mask scaled to the face size, from left to right. For
    /// example, choosing -1.0 will place mask just to the left of the default mask position.
    pub x_shift: f64,
    /// Shift by Y-axis measured in heights of the mask scaled to the face size, from top to bottom. For
    /// example, 1.0 will place the mask just below the default mask position.
    pub y_shift: f64,
    /// Mask scaling coefficient. For example, 2.0 means double size.
    pub scale: f64,
}

impl MaskPosition {
    /// Creates a `MaskPosition` with its required fields set.
    pub fn new(point: impl Into<String>, x_shift: f64, y_shift: f64, scale: f64) -> Self {
        Self {
            point: point.into(),
            x_shift,
            y_shift,
            scale,
        }
    }
}

/// This object describes the bot's menu button in a private chat. It should be one of -
/// MenuButtonCommands - MenuButtonWebApp - MenuButtonDefault If a menu button other than
/// MenuButtonDefault is set for a private chat, then it is applied in the chat. Otherwise the default
/// menu button is applied. By default, the menu button opens the list of bot commands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum MenuButton {
    /// Represents a menu button, which opens the bot's list of commands.
    #[serde(rename = "commands")]
    Commands,
    /// Represents a menu button, which launches a Web App.
    #[serde(rename = "web_app")]
    WebApp {
        /// Text on the button
        text: String,
        /// Description of the Web App that will be launched when the user presses the button. The Web App will
        /// be able to send an arbitrary message on behalf of the user using the method answerWebAppQuery.
        /// Alternatively, a t.me link to a Web App of the bot can be specified in the object instead of the Web
        /// App's URL, in which case the Web App will be opened as if the user pressed the link.
        web_app: WebAppInfo,
    },
    /// Describes that no specific value for the menu button was set.
    #[serde(rename = "default")]
    Default,
}

/// Represents a menu button, which opens the bot's list of commands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MenuButtonCommands {
    /// Type of the button, must be commands
    #[serde(rename = "type")]
    pub type_: String,
}

impl MenuButtonCommands {
    /// Creates a `MenuButtonCommands` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "commands".to_owned(),
        }
    }
}

impl From<MenuButtonCommands> for MenuButton {
    fn from(_value: MenuButtonCommands) -> Self {
        MenuButton::Commands {}
    }
}

/// Describes that no specific value for the menu button was set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MenuButtonDefault {
    /// Type of the button, must be default
    #[serde(rename = "type")]
    pub type_: String,
}

impl MenuButtonDefault {
    /// Creates a `MenuButtonDefault` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "default".to_owned(),
        }
    }
}

impl From<MenuButtonDefault> for MenuButton {
    fn from(_value: MenuButtonDefault) -> Self {
        MenuButton::Default {}
    }
}

/// Represents a menu button, which launches a Web App.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MenuButtonWebApp {
    /// Type of the button, must be web_app
    #[serde(rename = "type")]
    pub type_: String,
    /// Text on the button
    pub text: String,
    /// Description of the Web App that will be launched when the user presses the button. The Web App will
    /// be able to send an arbitrary message on behalf of the user using the method answerWebAppQuery.
    /// Alternatively, a t.me link to a Web App of the bot can be specified in the object instead of the Web
    /// App's URL, in which case the Web App will be opened as if the user pressed the link.
    pub web_app: WebAppInfo,
}

impl MenuButtonWebApp {
    /// Creates a `MenuButtonWebApp` with its required fields set.
    pub fn new(text: impl Into<String>, web_app: WebAppInfo) -> Self {
        Self {
            type_: "web_app".to_owned(),
            text: text.into(),
            web_app,
        }
    }
}

impl From<MenuButtonWebApp> for MenuButton {
    fn from(value: MenuButtonWebApp) -> Self {
        MenuButton::WebApp {
            text: value.text,
            web_app: value.web_app,
        }
    }
}

/// This object represents a message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    /// Unique message identifier inside this chat; 0 for ephemeral messages. In specific instances (e.g., a
    /// message containing a video sent to a big chat), the server might automatically schedule a message
    /// instead of sending it immediately. In such cases, this field will be 0 and the relevant message will
    /// be unusable until it is actually sent.
    pub message_id: i64,
    /// Optional. Unique identifier of a message thread or forum topic to which the message belongs; for
    /// supergroups and private chats only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Optional. Information about the direct messages chat topic that contains the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic: Option<DirectMessagesTopic>,
    /// Optional. Sender of the message; may be empty for messages sent to channels. For backward
    /// compatibility, if the message was sent on behalf of a chat, the field contains a fake sender user in
    /// non-channel chats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<User>,
    /// Optional. Sender of the message when sent on behalf of a chat. For example, the supergroup itself
    /// for messages sent by its anonymous administrators or a linked channel for messages automatically
    /// forwarded to the channel's discussion group. For backward compatibility, if the message was sent on
    /// behalf of a chat, the field from contains a fake sender user in non-channel chats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_chat: Option<Chat>,
    /// Optional. If the sender of the message boosted the chat, the number of boosts added by the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_boost_count: Option<i64>,
    /// Optional. The bot that actually sent the message on behalf of the business account. Available only
    /// for outgoing messages sent on behalf of the connected business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_business_bot: Option<User>,
    /// Optional. Tag or custom title of the sender of the message; for supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_tag: Option<String>,
    /// Optional. For ephemeral messages, the user who received the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receiver_user: Option<User>,
    /// Optional. For ephemeral messages, identifier of the ephemeral message inside this chat. The
    /// identifier may be reused for another ephemeral message after the message is deleted or expires.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_id: Option<i64>,
    /// Date the message was sent in Unix time. It is always a positive number, representing a valid date.
    pub date: i64,
    /// Optional. The unique identifier for the guest query. Use this identifier with the method
    /// answerGuestQuery to send a response message. If non-empty, the message belongs to the chat where the
    /// guest bot was summoned, which may not coincide with other existing bot chats sharing the same
    /// identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_query_id: Option<String>,
    /// Optional. Unique identifier of the business connection from which the message was received. If
    /// non-empty, the message belongs to a chat of the corresponding business account that is independent
    /// from any potential bot chat which might share the same identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Chat the message belongs to
    pub chat: Chat,
    /// Optional. Information about the original message for forwarded messages
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forward_origin: Option<Box<MessageOrigin>>,
    /// Optional. True, if the message is sent to a topic in a forum supergroup or a private chat with the
    /// bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_topic_message: Option<bool>,
    /// Optional. True, if the message is a channel post that was automatically forwarded to the connected
    /// discussion group
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_automatic_forward: Option<bool>,
    /// Optional. For replies in the same chat and message thread, the original message. Note that the
    /// Message object in this field will not contain further reply_to_message fields even if it itself is a
    /// reply. If the message is a reply to an ephemeral message, then this field may be omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_message: Option<Box<Message>>,
    /// Optional. Information about the message that is being replied to, which may come from another chat
    /// or forum topic
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_reply: Option<Box<ExternalReplyInfo>>,
    /// Optional. For replies that quote part of the original message, the quoted part of the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<TextQuote>,
    /// Optional. For replies to a story, the original story
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_story: Option<Story>,
    /// Optional. Identifier of the specific checklist task that is being replied to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_checklist_task_id: Option<i64>,
    /// Optional. Persistent identifier of the specific poll option that is being replied to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_poll_option_id: Option<String>,
    /// Optional. Bot through which the message was sent
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_bot: Option<User>,
    /// Optional. For a message sent by a guest bot, this is the user whose original message triggered the
    /// bot's response
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_bot_caller_user: Option<User>,
    /// Optional. For a message sent by a guest bot, this is the chat whose original message triggered the
    /// bot's response
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_bot_caller_chat: Option<Chat>,
    /// Optional. Date the message was last edited in Unix time
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit_date: Option<i64>,
    /// Optional. True, if the message can't be forwarded
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_protected_content: Option<bool>,
    /// Optional. True, if the message was sent by an implicit action, for example, as an away or a greeting
    /// business message, or as a scheduled message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_from_offline: Option<bool>,
    /// Optional. True, if the message is a paid post. Note that such posts must not be deleted for 24 hours
    /// to receive the payment and can't be edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_paid_post: Option<bool>,
    /// Optional. The unique identifier inside this chat of a media message group this message belongs to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_group_id: Option<String>,
    /// Optional. Signature of the post author for messages in channels, or the custom title of an anonymous
    /// group administrator
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_signature: Option<String>,
    /// Optional. The number of Telegram Stars that were paid by the sender of the message to send it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_star_count: Option<i64>,
    /// Optional. For text messages, the actual UTF-8 text of the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Optional. For text messages, special entities like usernames, URLs, bot commands, etc. that appear
    /// in the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Optional. Options used for link preview generation for the message, if it is a text message and link
    /// preview options were changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<LinkPreviewOptions>,
    /// Optional. Information about suggested post parameters if the message is a suggested post in a
    /// channel direct messages chat. If the message is an approved or declined suggested post, then it
    /// can't be edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_info: Option<SuggestedPostInfo>,
    /// Optional. Unique identifier of the message effect added to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_id: Option<String>,
    /// Optional. Message is a rich formatted message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rich_message: Option<RichMessage>,
    /// Optional. Message is an animation, information about the animation. For backward compatibility, when
    /// this field is set, the document field will also be set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
    /// Optional. Message is an audio file, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Box<Audio>>,
    /// Optional. Message is a general file, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
    /// Optional. Message is a live photo, information about the live photo. For backward compatibility,
    /// when this field is set, the photo field will also be set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_photo: Option<LivePhoto>,
    /// Optional. Message contains paid media; information about the paid media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media: Option<PaidMediaInfo>,
    /// Optional. Message is a photo, available sizes of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
    /// Optional. Message is a sticker, information about the sticker
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<Box<Sticker>>,
    /// Optional. Message is a forwarded story
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<Story>,
    /// Optional. Message is a video, information about the video
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<Box<Video>>,
    /// Optional. Message is a video note, information about the video message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_note: Option<VideoNote>,
    /// Optional. Message is a voice message, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<Voice>,
    /// Optional. Message is an HTML widget, information about the widget
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget: Option<Widget>,
    /// Optional. Caption for the animation, audio, document, live photo, paid media, photo, video, voice,
    /// or widget
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Optional. For messages with a caption, special entities like usernames, URLs, bot commands, etc.
    /// that appear in the caption
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// Optional. True, if the caption must be shown above the message media or the widget
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// Optional. True, if the message media is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_media_spoiler: Option<bool>,
    /// Optional. Message is a checklist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist: Option<Checklist>,
    /// Optional. Message is a shared contact, information about the contact
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<Contact>,
    /// Optional. Message is a dice with random value
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dice: Option<Dice>,
    /// Optional. Message is a game, information about the game. More about games:
    /// https://core.telegram.org/bots/api#games
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<Box<Game>>,
    /// Optional. Message is a native poll, information about the poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<Box<Poll>>,
    /// Optional. Message is a venue, information about the venue. For backward compatibility, when this
    /// field is set, the location field will also be set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<Venue>,
    /// Optional. Message is a shared location, information about the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Optional. New members that were added to the group or supergroup and information about them (the bot
    /// itself may be one of these members)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_chat_members: Option<Vec<User>>,
    /// Optional. A member was removed from the group, information about them (this member may be the bot
    /// itself)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_chat_member: Option<User>,
    /// Optional. Service message: chat owner has left
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_owner_left: Option<ChatOwnerLeft>,
    /// Optional. Service message: chat owner has changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_owner_changed: Option<ChatOwnerChanged>,
    /// Optional. A chat title was changed to this value
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_chat_title: Option<String>,
    /// Optional. A chat photo was change to this value
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_chat_photo: Option<Vec<PhotoSize>>,
    /// Optional. Service message: the chat photo was deleted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete_chat_photo: Option<bool>,
    /// Optional. Service message: the group has been created
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_chat_created: Option<bool>,
    /// Optional. Service message: the supergroup has been created. This field can't be received in a
    /// message coming through updates, because bot can't be a member of a supergroup when it is created. It
    /// can only be found in reply_to_message if someone replies to a very first message in a directly
    /// created supergroup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supergroup_chat_created: Option<bool>,
    /// Optional. Service message: the channel has been created. This field can't be received in a message
    /// coming through updates, because bot can't be a member of a channel when it is created. It can only
    /// be found in reply_to_message if someone replies to a very first message in a channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_chat_created: Option<bool>,
    /// Optional. Service message: auto-delete timer settings changed in the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_auto_delete_timer_changed: Option<MessageAutoDeleteTimerChanged>,
    /// Optional. The group has been migrated to a supergroup with the specified identifier. This number may
    /// have more than 32 significant bits and some programming languages may have difficulty/silent defects
    /// in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or
    /// double-precision float type are safe for storing this identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_to_chat_id: Option<i64>,
    /// Optional. The supergroup has been migrated from a group with the specified identifier. This number
    /// may have more than 32 significant bits and some programming languages may have difficulty/silent
    /// defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or
    /// double-precision float type are safe for storing this identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_from_chat_id: Option<i64>,
    /// Optional. Specified message was pinned. Note that the Message object in this field will not contain
    /// further reply_to_message fields even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_message: Option<Box<MaybeInaccessibleMessage>>,
    /// Optional. Message is an invoice for a payment, information about the invoice. More about payments:
    /// https://core.telegram.org/bots/api#payments
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice: Option<Invoice>,
    /// Optional. Message is a service message about a successful payment, information about the payment.
    /// More about payments: https://core.telegram.org/bots/api#payments
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successful_payment: Option<Box<SuccessfulPayment>>,
    /// Optional. Message is a service message about a refunded payment, information about the payment. More
    /// about payments: https://core.telegram.org/bots/api#payments
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refunded_payment: Option<RefundedPayment>,
    /// Optional. Service message: users were shared with the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub users_shared: Option<UsersShared>,
    /// Optional. Service message: a chat was shared with the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_shared: Option<ChatShared>,
    /// Optional. Service message: a regular gift was sent or received
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<GiftInfo>,
    /// Optional. Service message: a unique gift was sent or received
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift: Option<UniqueGiftInfo>,
    /// Optional. Service message: upgrade of a gift was purchased after the gift was sent
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift_upgrade_sent: Option<GiftInfo>,
    /// Optional. The domain name of the website on which the user has logged in. More about Telegram Login:
    /// https://core.telegram.org/widgets/login
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connected_website: Option<String>,
    /// Optional. Service message: the user allowed the bot to write messages after adding it to the
    /// attachment or side menu, launching a Web App from a link, or accepting an explicit request from a
    /// Web App sent by the method requestWriteAccess, or the user was invited to the private chat with the
    /// bot by the owner of the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write_access_allowed: Option<WriteAccessAllowed>,
    /// Optional. Telegram Passport data
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passport_data: Option<PassportData>,
    /// Optional. Service message: a user in the chat triggered another user's proximity alert while sharing
    /// Live Location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_triggered: Option<Box<ProximityAlertTriggered>>,
    /// Optional. Service message: user boosted the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boost_added: Option<ChatBoostAdded>,
    /// Optional. Service message: chat background set
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_background_set: Option<ChatBackground>,
    /// Optional. Service message: some tasks in a checklist were marked as done or not done
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_tasks_done: Option<Box<ChecklistTasksDone>>,
    /// Optional. Service message: tasks were added to a checklist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_tasks_added: Option<Box<ChecklistTasksAdded>>,
    /// Optional. Service message: chat or bot added to a Community
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_added: Option<CommunityChatAdded>,
    /// Optional. Service message: chat was joined by a user from a Community
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_joined: Option<CommunityChatJoined>,
    /// Optional. Service message: chat or bot removed from a Community
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_removed: Option<CommunityChatRemoved>,
    /// Optional. Service message: the price for paid messages in the corresponding direct messages chat of
    /// a channel has changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_message_price_changed: Option<DirectMessagePriceChanged>,
    /// Optional. Service message: forum topic created
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_created: Option<ForumTopicCreated>,
    /// Optional. Service message: forum topic edited
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_edited: Option<ForumTopicEdited>,
    /// Optional. Service message: forum topic closed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_closed: Option<ForumTopicClosed>,
    /// Optional. Service message: forum topic reopened
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_reopened: Option<ForumTopicReopened>,
    /// Optional. Service message: the 'General' forum topic hidden
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general_forum_topic_hidden: Option<GeneralForumTopicHidden>,
    /// Optional. Service message: the 'General' forum topic unhidden
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general_forum_topic_unhidden: Option<GeneralForumTopicUnhidden>,
    /// Optional. Service message: a scheduled giveaway was created
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_created: Option<GiveawayCreated>,
    /// Optional. The message is a scheduled giveaway message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway: Option<Giveaway>,
    /// Optional. A giveaway with public winners was completed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_winners: Option<Box<GiveawayWinners>>,
    /// Optional. Service message: a giveaway without public winners was completed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_completed: Option<Box<GiveawayCompleted>>,
    /// Optional. Service message: user created a bot that will be managed by the current bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub managed_bot_created: Option<ManagedBotCreated>,
    /// Optional. Service message: the price for paid messages has changed in the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_message_price_changed: Option<PaidMessagePriceChanged>,
    /// Optional. Service message: the sender of the message used a link of the other user, which allows
    /// sending messages to the user without paying Telegram Stars
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_messages_waived: Option<PaidMessagesWaived>,
    /// Optional. Service message: answer option was added to a poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_added: Option<Box<PollOptionAdded>>,
    /// Optional. Service message: answer option was deleted from a poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_deleted: Option<Box<PollOptionDeleted>>,
    /// Optional. Service message: a suggested post was approved
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_approved: Option<Box<SuggestedPostApproved>>,
    /// Optional. Service message: approval of a suggested post has failed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_approval_failed: Option<Box<SuggestedPostApprovalFailed>>,
    /// Optional. Service message: a suggested post was declined
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_declined: Option<Box<SuggestedPostDeclined>>,
    /// Optional. Service message: payment for a suggested post was received
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_paid: Option<Box<SuggestedPostPaid>>,
    /// Optional. Service message: payment for a suggested post was refunded
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_refunded: Option<Box<SuggestedPostRefunded>>,
    /// Optional. Service message: a transfer with a TON wallet
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ton_wallet_transfer: Option<TonWalletTransfer>,
    /// Optional. Service message: video chat scheduled
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_scheduled: Option<VideoChatScheduled>,
    /// Optional. Service message: video chat started
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_started: Option<VideoChatStarted>,
    /// Optional. Service message: video chat ended
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_ended: Option<VideoChatEnded>,
    /// Optional. Service message: new participants invited to a video chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_participants_invited: Option<VideoChatParticipantsInvited>,
    /// Optional. Service message: data sent by a Web App
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app_data: Option<WebAppData>,
    /// Optional. Inline keyboard attached to the message. login_url buttons are represented as ordinary url
    /// buttons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

impl Message {
    /// Creates a `Message` with its required fields set.
    pub fn new(message_id: i64, date: i64, chat: Chat) -> Self {
        Self {
            message_id,
            message_thread_id: None,
            direct_messages_topic: None,
            from: None,
            sender_chat: None,
            sender_boost_count: None,
            sender_business_bot: None,
            sender_tag: None,
            receiver_user: None,
            ephemeral_message_id: None,
            date,
            guest_query_id: None,
            business_connection_id: None,
            chat,
            forward_origin: None,
            is_topic_message: None,
            is_automatic_forward: None,
            reply_to_message: None,
            external_reply: None,
            quote: None,
            reply_to_story: None,
            reply_to_checklist_task_id: None,
            reply_to_poll_option_id: None,
            via_bot: None,
            guest_bot_caller_user: None,
            guest_bot_caller_chat: None,
            edit_date: None,
            has_protected_content: None,
            is_from_offline: None,
            is_paid_post: None,
            media_group_id: None,
            author_signature: None,
            paid_star_count: None,
            text: None,
            entities: None,
            link_preview_options: None,
            suggested_post_info: None,
            effect_id: None,
            rich_message: None,
            animation: None,
            audio: None,
            document: None,
            live_photo: None,
            paid_media: None,
            photo: None,
            sticker: None,
            story: None,
            video: None,
            video_note: None,
            voice: None,
            widget: None,
            caption: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_media_spoiler: None,
            checklist: None,
            contact: None,
            dice: None,
            game: None,
            poll: None,
            venue: None,
            location: None,
            new_chat_members: None,
            left_chat_member: None,
            chat_owner_left: None,
            chat_owner_changed: None,
            new_chat_title: None,
            new_chat_photo: None,
            delete_chat_photo: None,
            group_chat_created: None,
            supergroup_chat_created: None,
            channel_chat_created: None,
            message_auto_delete_timer_changed: None,
            migrate_to_chat_id: None,
            migrate_from_chat_id: None,
            pinned_message: None,
            invoice: None,
            successful_payment: None,
            refunded_payment: None,
            users_shared: None,
            chat_shared: None,
            gift: None,
            unique_gift: None,
            gift_upgrade_sent: None,
            connected_website: None,
            write_access_allowed: None,
            passport_data: None,
            proximity_alert_triggered: None,
            boost_added: None,
            chat_background_set: None,
            checklist_tasks_done: None,
            checklist_tasks_added: None,
            community_chat_added: None,
            community_chat_joined: None,
            community_chat_removed: None,
            direct_message_price_changed: None,
            forum_topic_created: None,
            forum_topic_edited: None,
            forum_topic_closed: None,
            forum_topic_reopened: None,
            general_forum_topic_hidden: None,
            general_forum_topic_unhidden: None,
            giveaway_created: None,
            giveaway: None,
            giveaway_winners: None,
            giveaway_completed: None,
            managed_bot_created: None,
            paid_message_price_changed: None,
            paid_messages_waived: None,
            poll_option_added: None,
            poll_option_deleted: None,
            suggested_post_approved: None,
            suggested_post_approval_failed: None,
            suggested_post_declined: None,
            suggested_post_paid: None,
            suggested_post_refunded: None,
            ton_wallet_transfer: None,
            video_chat_scheduled: None,
            video_chat_started: None,
            video_chat_ended: None,
            video_chat_participants_invited: None,
            web_app_data: None,
            reply_markup: None,
        }
    }
}

/// This object represents a service message about a change in auto-delete timer settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageAutoDeleteTimerChanged {
    /// New auto-delete time for messages in the chat; in seconds
    pub message_auto_delete_time: i64,
}

impl MessageAutoDeleteTimerChanged {
    /// Creates a `MessageAutoDeleteTimerChanged` with its required fields set.
    pub fn new(message_auto_delete_time: i64) -> Self {
        Self {
            message_auto_delete_time,
        }
    }
}

/// This object represents one special entity in a text message. For example, hashtags, usernames, URLs,
/// etc.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageEntity {
    /// Type of the entity. Currently, can be "mention" (@username), "hashtag" (#hashtag or
    /// #hashtag@chatusername), "cashtag" ($USD or $USD@chatusername), "bot_command" (/start@jobs_bot),
    /// "url" (https://telegram.org), "email" (do-not-reply@telegram.org), "phone_number" (+1-212-555-0123),
    /// "bank_card_number" (bank card number), "ton_address" (address in the TON blockchain), "bold" (bold
    /// text), "italic" (italic text), "underline" (underlined text), "strikethrough" (strikethrough text),
    /// "spoiler" (spoiler message), "blockquote" (block quotation), "expandable_blockquote"
    /// (collapsed-by-default block quotation), "code" (monowidth string), "pre" (monowidth block),
    /// "text_link" (for clickable text URLs), "text_mention" (for users without usernames), "custom_emoji"
    /// (for inline custom emoji stickers), or "date_time" (for formatted date and time).
    #[serde(rename = "type")]
    pub type_: String,
    /// Offset in UTF-16 code units to the start of the entity
    pub offset: i64,
    /// Length of the entity in UTF-16 code units
    pub length: i64,
    /// Optional. For "text_link" only, URL that will be opened after user taps on the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional. For "text_mention" only, the mentioned user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// Optional. For "pre" only, the programming language of the entity text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Optional. For "custom_emoji" only, unique identifier of the custom emoji. Use getCustomEmojiStickers
    /// to get full information about the sticker.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_emoji_id: Option<String>,
    /// Optional. For "date_time" only, the Unix time associated with the entity
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unix_time: Option<i64>,
    /// Optional. For "date_time" only, the string that defines the formatting of the date and time. See
    /// date-time entity formatting for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_time_format: Option<String>,
}

impl MessageEntity {
    /// Creates a `MessageEntity` with its required fields set.
    pub fn new(type_: impl Into<String>, offset: i64, length: i64) -> Self {
        Self {
            type_: type_.into(),
            offset,
            length,
            url: None,
            user: None,
            language: None,
            custom_emoji_id: None,
            unix_time: None,
            date_time_format: None,
        }
    }
}

/// This object describes an update about a user stopping message generation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageGenerationStopped {
    /// Chat in which the message is generated
    pub chat: Chat,
    /// Optional. Unique identifier of the message thread in which the message is generated
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Unique identifier of the message draft which was stopped
    pub draft_id: i64,
}

impl MessageGenerationStopped {
    /// Creates a `MessageGenerationStopped` with its required fields set.
    pub fn new(chat: Chat, draft_id: i64) -> Self {
        Self {
            chat,
            message_thread_id: None,
            draft_id,
        }
    }
}

/// This object represents a unique message identifier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageId {
    /// Unique message identifier. In specific instances (e.g., message containing a video sent to a big
    /// chat), the server might automatically schedule a message instead of sending it immediately. In such
    /// cases, this field will be 0 and the relevant message will be unusable until it is actually sent.
    pub message_id: i64,
}

impl MessageId {
    /// Creates a `MessageId` with its required fields set.
    pub fn new(message_id: i64) -> Self {
        Self { message_id }
    }
}

/// This object describes the origin of a message. It can be one of - MessageOriginUser -
/// MessageOriginHiddenUser - MessageOriginChat - MessageOriginChannel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum MessageOrigin {
    /// The message was originally sent by a known user.
    #[serde(rename = "user")]
    User {
        /// Date the message was sent originally in Unix time
        date: i64,
        /// User that sent the message originally
        sender_user: User,
    },
    /// The message was originally sent by an unknown user.
    #[serde(rename = "hidden_user")]
    HiddenUser {
        /// Date the message was sent originally in Unix time
        date: i64,
        /// Name of the user that sent the message originally
        sender_user_name: String,
    },
    /// The message was originally sent on behalf of a chat to a group chat.
    #[serde(rename = "chat")]
    Chat {
        /// Date the message was sent originally in Unix time
        date: i64,
        /// Chat that sent the message originally
        sender_chat: Chat,
        /// Optional. For messages originally sent by an anonymous chat administrator, original message author
        /// signature
        #[serde(default, skip_serializing_if = "Option::is_none")]
        author_signature: Option<String>,
    },
    /// The message was originally sent to a channel chat.
    #[serde(rename = "channel")]
    Channel {
        /// Date the message was sent originally in Unix time
        date: i64,
        /// Channel chat to which the message was originally sent
        chat: Chat,
        /// Unique message identifier inside the chat
        message_id: i64,
        /// Optional. Signature of the original post author
        #[serde(default, skip_serializing_if = "Option::is_none")]
        author_signature: Option<String>,
    },
}

/// The message was originally sent to a channel chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageOriginChannel {
    /// Type of the message origin, always "channel"
    #[serde(rename = "type")]
    pub type_: String,
    /// Date the message was sent originally in Unix time
    pub date: i64,
    /// Channel chat to which the message was originally sent
    pub chat: Chat,
    /// Unique message identifier inside the chat
    pub message_id: i64,
    /// Optional. Signature of the original post author
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_signature: Option<String>,
}

impl MessageOriginChannel {
    /// Creates a `MessageOriginChannel` with its required fields set.
    pub fn new(date: i64, chat: Chat, message_id: i64) -> Self {
        Self {
            type_: "channel".to_owned(),
            date,
            chat,
            message_id,
            author_signature: None,
        }
    }
}

impl From<MessageOriginChannel> for MessageOrigin {
    fn from(value: MessageOriginChannel) -> Self {
        MessageOrigin::Channel {
            date: value.date,
            chat: value.chat,
            message_id: value.message_id,
            author_signature: value.author_signature,
        }
    }
}

/// The message was originally sent on behalf of a chat to a group chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageOriginChat {
    /// Type of the message origin, always "chat"
    #[serde(rename = "type")]
    pub type_: String,
    /// Date the message was sent originally in Unix time
    pub date: i64,
    /// Chat that sent the message originally
    pub sender_chat: Chat,
    /// Optional. For messages originally sent by an anonymous chat administrator, original message author
    /// signature
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_signature: Option<String>,
}

impl MessageOriginChat {
    /// Creates a `MessageOriginChat` with its required fields set.
    pub fn new(date: i64, sender_chat: Chat) -> Self {
        Self {
            type_: "chat".to_owned(),
            date,
            sender_chat,
            author_signature: None,
        }
    }
}

impl From<MessageOriginChat> for MessageOrigin {
    fn from(value: MessageOriginChat) -> Self {
        MessageOrigin::Chat {
            date: value.date,
            sender_chat: value.sender_chat,
            author_signature: value.author_signature,
        }
    }
}

/// The message was originally sent by an unknown user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageOriginHiddenUser {
    /// Type of the message origin, always "hidden_user"
    #[serde(rename = "type")]
    pub type_: String,
    /// Date the message was sent originally in Unix time
    pub date: i64,
    /// Name of the user that sent the message originally
    pub sender_user_name: String,
}

impl MessageOriginHiddenUser {
    /// Creates a `MessageOriginHiddenUser` with its required fields set.
    pub fn new(date: i64, sender_user_name: impl Into<String>) -> Self {
        Self {
            type_: "hidden_user".to_owned(),
            date,
            sender_user_name: sender_user_name.into(),
        }
    }
}

impl From<MessageOriginHiddenUser> for MessageOrigin {
    fn from(value: MessageOriginHiddenUser) -> Self {
        MessageOrigin::HiddenUser {
            date: value.date,
            sender_user_name: value.sender_user_name,
        }
    }
}

/// The message was originally sent by a known user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageOriginUser {
    /// Type of the message origin, always "user"
    #[serde(rename = "type")]
    pub type_: String,
    /// Date the message was sent originally in Unix time
    pub date: i64,
    /// User that sent the message originally
    pub sender_user: User,
}

impl MessageOriginUser {
    /// Creates a `MessageOriginUser` with its required fields set.
    pub fn new(date: i64, sender_user: User) -> Self {
        Self {
            type_: "user".to_owned(),
            date,
            sender_user,
        }
    }
}

impl From<MessageOriginUser> for MessageOrigin {
    fn from(value: MessageOriginUser) -> Self {
        MessageOrigin::User {
            date: value.date,
            sender_user: value.sender_user,
        }
    }
}

/// This object represents reaction changes on a message with anonymous reactions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageReactionCountUpdated {
    /// The chat containing the message
    pub chat: Chat,
    /// Unique message identifier inside the chat
    pub message_id: i64,
    /// Date of the change in Unix time
    pub date: i64,
    /// List of reactions that are present on the message
    pub reactions: Vec<ReactionCount>,
}

impl MessageReactionCountUpdated {
    /// Creates a `MessageReactionCountUpdated` with its required fields set.
    pub fn new(chat: Chat, message_id: i64, date: i64, reactions: Vec<ReactionCount>) -> Self {
        Self {
            chat,
            message_id,
            date,
            reactions,
        }
    }
}

/// This object represents a change of a reaction on a message performed by a user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageReactionUpdated {
    /// The chat containing the message the user reacted to
    pub chat: Chat,
    /// Unique identifier of the message inside the chat
    pub message_id: i64,
    /// Optional. The user that changed the reaction, if the user isn't anonymous
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// Optional. The chat on behalf of which the reaction was changed, if the user is anonymous
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_chat: Option<Chat>,
    /// Date of the change in Unix time
    pub date: i64,
    /// Previous list of reaction types that were set by the user
    pub old_reaction: Vec<ReactionType>,
    /// New list of reaction types that have been set by the user
    pub new_reaction: Vec<ReactionType>,
}

impl MessageReactionUpdated {
    /// Creates a `MessageReactionUpdated` with its required fields set.
    pub fn new(
        chat: Chat,
        message_id: i64,
        date: i64,
        old_reaction: Vec<ReactionType>,
        new_reaction: Vec<ReactionType>,
    ) -> Self {
        Self {
            chat,
            message_id,
            user: None,
            actor_chat: None,
            date,
            old_reaction,
            new_reaction,
        }
    }
}

/// This object represents information about an order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderInfo {
    /// Optional. User name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional. User's phone number
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Optional. User email
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Optional. User shipping address
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_address: Option<ShippingAddress>,
}

impl OrderInfo {
    /// Creates a `OrderInfo` with its required fields set.
    pub fn new() -> Self {
        Self {
            name: None,
            phone_number: None,
            email: None,
            shipping_address: None,
        }
    }
}

/// This object describes a gift received and owned by a user or a chat. Currently, it can be one of -
/// OwnedGiftRegular - OwnedGiftUnique
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum OwnedGift {
    /// Describes a regular gift owned by a user or a chat.
    #[serde(rename = "regular")]
    Regular {
        /// Information about the regular gift
        gift: Box<Gift>,
        /// Optional. Unique identifier of the gift for the bot; for gifts received on behalf of business
        /// accounts only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        owned_gift_id: Option<String>,
        /// Optional. Sender of the gift if it is a known user
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sender_user: Option<User>,
        /// Date the gift was sent in Unix time
        send_date: i64,
        /// Optional. Text of the message that was added to the gift
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        /// Optional. Special entities that appear in the text
        #[serde(default, skip_serializing_if = "Option::is_none")]
        entities: Option<Vec<MessageEntity>>,
        /// Optional. True, if the sender and gift text are shown only to the gift receiver; otherwise, everyone
        /// will be able to see them
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_private: Option<bool>,
        /// Optional. True, if the gift is displayed on the account's profile page; for gifts received on behalf
        /// of business accounts only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_saved: Option<bool>,
        /// Optional. True, if the gift can be upgraded to a unique gift; for gifts received on behalf of
        /// business accounts only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        can_be_upgraded: Option<bool>,
        /// Optional. True, if the gift was refunded and isn't available anymore
        #[serde(default, skip_serializing_if = "Option::is_none")]
        was_refunded: Option<bool>,
        /// Optional. Number of Telegram Stars that can be claimed by the receiver instead of the gift; omitted
        /// if the gift cannot be converted to Telegram Stars; for gifts received on behalf of business accounts
        /// only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        convert_star_count: Option<i64>,
        /// Optional. Number of Telegram Stars that were paid for the ability to upgrade the gift
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prepaid_upgrade_star_count: Option<i64>,
        /// Optional. True, if the gift's upgrade was purchased after the gift was sent; for gifts received on
        /// behalf of business accounts only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_upgrade_separate: Option<bool>,
        /// Optional. Unique number reserved for this gift when upgraded. See the number field in UniqueGift.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unique_gift_number: Option<i64>,
    },
    /// Describes a unique gift received and owned by a user or a chat.
    #[serde(rename = "unique")]
    Unique {
        /// Information about the unique gift
        gift: Box<UniqueGift>,
        /// Optional. Unique identifier of the received gift for the bot; for gifts received on behalf of
        /// business accounts only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        owned_gift_id: Option<String>,
        /// Optional. Sender of the gift if it is a known user
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sender_user: Option<User>,
        /// Date the gift was sent in Unix time
        send_date: i64,
        /// Optional. True, if the gift is displayed on the account's profile page; for gifts received on behalf
        /// of business accounts only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_saved: Option<bool>,
        /// Optional. True, if the gift can be transferred to another owner; for gifts received on behalf of
        /// business accounts only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        can_be_transferred: Option<bool>,
        /// Optional. Number of Telegram Stars that must be paid to transfer the gift; omitted if the bot cannot
        /// transfer the gift
        #[serde(default, skip_serializing_if = "Option::is_none")]
        transfer_star_count: Option<i64>,
        /// Optional. Point in time (Unix timestamp) when the gift can be transferred. If it is in the past,
        /// then the gift can be transferred now.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        next_transfer_date: Option<i64>,
    },
}

/// Describes a regular gift owned by a user or a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OwnedGiftRegular {
    /// Type of the gift, always "regular"
    #[serde(rename = "type")]
    pub type_: String,
    /// Information about the regular gift
    pub gift: Box<Gift>,
    /// Optional. Unique identifier of the gift for the bot; for gifts received on behalf of business
    /// accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_gift_id: Option<String>,
    /// Optional. Sender of the gift if it is a known user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_user: Option<User>,
    /// Date the gift was sent in Unix time
    pub send_date: i64,
    /// Optional. Text of the message that was added to the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Optional. Special entities that appear in the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Optional. True, if the sender and gift text are shown only to the gift receiver; otherwise, everyone
    /// will be able to see them
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
    /// Optional. True, if the gift is displayed on the account's profile page; for gifts received on behalf
    /// of business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_saved: Option<bool>,
    /// Optional. True, if the gift can be upgraded to a unique gift; for gifts received on behalf of
    /// business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_be_upgraded: Option<bool>,
    /// Optional. True, if the gift was refunded and isn't available anymore
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was_refunded: Option<bool>,
    /// Optional. Number of Telegram Stars that can be claimed by the receiver instead of the gift; omitted
    /// if the gift cannot be converted to Telegram Stars; for gifts received on behalf of business accounts
    /// only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_star_count: Option<i64>,
    /// Optional. Number of Telegram Stars that were paid for the ability to upgrade the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prepaid_upgrade_star_count: Option<i64>,
    /// Optional. True, if the gift's upgrade was purchased after the gift was sent; for gifts received on
    /// behalf of business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_upgrade_separate: Option<bool>,
    /// Optional. Unique number reserved for this gift when upgraded. See the number field in UniqueGift.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift_number: Option<i64>,
}

impl OwnedGiftRegular {
    /// Creates a `OwnedGiftRegular` with its required fields set.
    pub fn new(gift: Gift, send_date: i64) -> Self {
        Self {
            type_: "regular".to_owned(),
            gift: Box::new(gift),
            owned_gift_id: None,
            sender_user: None,
            send_date,
            text: None,
            entities: None,
            is_private: None,
            is_saved: None,
            can_be_upgraded: None,
            was_refunded: None,
            convert_star_count: None,
            prepaid_upgrade_star_count: None,
            is_upgrade_separate: None,
            unique_gift_number: None,
        }
    }
}

impl From<OwnedGiftRegular> for OwnedGift {
    fn from(value: OwnedGiftRegular) -> Self {
        OwnedGift::Regular {
            gift: value.gift,
            owned_gift_id: value.owned_gift_id,
            sender_user: value.sender_user,
            send_date: value.send_date,
            text: value.text,
            entities: value.entities,
            is_private: value.is_private,
            is_saved: value.is_saved,
            can_be_upgraded: value.can_be_upgraded,
            was_refunded: value.was_refunded,
            convert_star_count: value.convert_star_count,
            prepaid_upgrade_star_count: value.prepaid_upgrade_star_count,
            is_upgrade_separate: value.is_upgrade_separate,
            unique_gift_number: value.unique_gift_number,
        }
    }
}

/// Describes a unique gift received and owned by a user or a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OwnedGiftUnique {
    /// Type of the gift, always "unique"
    #[serde(rename = "type")]
    pub type_: String,
    /// Information about the unique gift
    pub gift: Box<UniqueGift>,
    /// Optional. Unique identifier of the received gift for the bot; for gifts received on behalf of
    /// business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_gift_id: Option<String>,
    /// Optional. Sender of the gift if it is a known user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_user: Option<User>,
    /// Date the gift was sent in Unix time
    pub send_date: i64,
    /// Optional. True, if the gift is displayed on the account's profile page; for gifts received on behalf
    /// of business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_saved: Option<bool>,
    /// Optional. True, if the gift can be transferred to another owner; for gifts received on behalf of
    /// business accounts only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_be_transferred: Option<bool>,
    /// Optional. Number of Telegram Stars that must be paid to transfer the gift; omitted if the bot cannot
    /// transfer the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfer_star_count: Option<i64>,
    /// Optional. Point in time (Unix timestamp) when the gift can be transferred. If it is in the past,
    /// then the gift can be transferred now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_transfer_date: Option<i64>,
}

impl OwnedGiftUnique {
    /// Creates a `OwnedGiftUnique` with its required fields set.
    pub fn new(gift: UniqueGift, send_date: i64) -> Self {
        Self {
            type_: "unique".to_owned(),
            gift: Box::new(gift),
            owned_gift_id: None,
            sender_user: None,
            send_date,
            is_saved: None,
            can_be_transferred: None,
            transfer_star_count: None,
            next_transfer_date: None,
        }
    }
}

impl From<OwnedGiftUnique> for OwnedGift {
    fn from(value: OwnedGiftUnique) -> Self {
        OwnedGift::Unique {
            gift: value.gift,
            owned_gift_id: value.owned_gift_id,
            sender_user: value.sender_user,
            send_date: value.send_date,
            is_saved: value.is_saved,
            can_be_transferred: value.can_be_transferred,
            transfer_star_count: value.transfer_star_count,
            next_transfer_date: value.next_transfer_date,
        }
    }
}

/// Contains the list of gifts received and owned by a user or a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OwnedGifts {
    /// The total number of gifts owned by the user or the chat
    pub total_count: i64,
    /// The list of gifts
    pub gifts: Vec<OwnedGift>,
    /// Optional. Offset for the next request. If empty, then there are no more results.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<String>,
}

impl OwnedGifts {
    /// Creates a `OwnedGifts` with its required fields set.
    pub fn new(total_count: i64, gifts: Vec<OwnedGift>) -> Self {
        Self {
            total_count,
            gifts,
            next_offset: None,
        }
    }
}

/// This object describes paid media. Currently, it can be one of - PaidMediaLivePhoto - PaidMediaPhoto
/// - PaidMediaPreview - PaidMediaVideo
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum PaidMedia {
    /// The paid media is a live photo.
    #[serde(rename = "live_photo")]
    LivePhoto {
        /// The photo
        live_photo: LivePhoto,
    },
    /// The paid media is a photo.
    #[serde(rename = "photo")]
    Photo {
        /// The photo
        photo: Vec<PhotoSize>,
    },
    /// The paid media isn't available before the payment.
    #[serde(rename = "preview")]
    Preview {
        /// Optional. Media width as defined by the sender
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<i64>,
        /// Optional. Media height as defined by the sender
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<i64>,
        /// Optional. Duration of the media in seconds as defined by the sender
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
    },
    /// The paid media is a video.
    #[serde(rename = "video")]
    Video {
        /// The video
        video: Box<Video>,
    },
}

/// Describes the paid media added to a message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaInfo {
    /// The number of Telegram Stars that must be paid to buy access to the media
    pub star_count: i64,
    /// Information about the paid media
    pub paid_media: Vec<PaidMedia>,
}

impl PaidMediaInfo {
    /// Creates a `PaidMediaInfo` with its required fields set.
    pub fn new(star_count: i64, paid_media: Vec<PaidMedia>) -> Self {
        Self {
            star_count,
            paid_media,
        }
    }
}

/// The paid media is a live photo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaLivePhoto {
    /// Type of the paid media, always "live_photo"
    #[serde(rename = "type")]
    pub type_: String,
    /// The photo
    pub live_photo: LivePhoto,
}

impl PaidMediaLivePhoto {
    /// Creates a `PaidMediaLivePhoto` with its required fields set.
    pub fn new(live_photo: LivePhoto) -> Self {
        Self {
            type_: "live_photo".to_owned(),
            live_photo,
        }
    }
}

impl From<PaidMediaLivePhoto> for PaidMedia {
    fn from(value: PaidMediaLivePhoto) -> Self {
        PaidMedia::LivePhoto {
            live_photo: value.live_photo,
        }
    }
}

/// The paid media is a photo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaPhoto {
    /// Type of the paid media, always "photo"
    #[serde(rename = "type")]
    pub type_: String,
    /// The photo
    pub photo: Vec<PhotoSize>,
}

impl PaidMediaPhoto {
    /// Creates a `PaidMediaPhoto` with its required fields set.
    pub fn new(photo: Vec<PhotoSize>) -> Self {
        Self {
            type_: "photo".to_owned(),
            photo,
        }
    }
}

impl From<PaidMediaPhoto> for PaidMedia {
    fn from(value: PaidMediaPhoto) -> Self {
        PaidMedia::Photo { photo: value.photo }
    }
}

/// The paid media isn't available before the payment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaPreview {
    /// Type of the paid media, always "preview"
    #[serde(rename = "type")]
    pub type_: String,
    /// Optional. Media width as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Optional. Media height as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Optional. Duration of the media in seconds as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
}

impl PaidMediaPreview {
    /// Creates a `PaidMediaPreview` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "preview".to_owned(),
            width: None,
            height: None,
            duration: None,
        }
    }
}

impl From<PaidMediaPreview> for PaidMedia {
    fn from(value: PaidMediaPreview) -> Self {
        PaidMedia::Preview {
            width: value.width,
            height: value.height,
            duration: value.duration,
        }
    }
}

/// This object contains information about a paid media purchase.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaPurchased {
    /// User who purchased the media
    pub from: User,
    /// Bot-specified paid media payload
    pub paid_media_payload: String,
}

impl PaidMediaPurchased {
    /// Creates a `PaidMediaPurchased` with its required fields set.
    pub fn new(from: User, paid_media_payload: impl Into<String>) -> Self {
        Self {
            from,
            paid_media_payload: paid_media_payload.into(),
        }
    }
}

/// The paid media is a video.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaVideo {
    /// Type of the paid media, always "video"
    #[serde(rename = "type")]
    pub type_: String,
    /// The video
    pub video: Box<Video>,
}

impl PaidMediaVideo {
    /// Creates a `PaidMediaVideo` with its required fields set.
    pub fn new(video: Video) -> Self {
        Self {
            type_: "video".to_owned(),
            video: Box::new(video),
        }
    }
}

impl From<PaidMediaVideo> for PaidMedia {
    fn from(value: PaidMediaVideo) -> Self {
        PaidMedia::Video { video: value.video }
    }
}

/// Describes a service message about a change in the price of paid messages within a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaidMessagePriceChanged {
    /// The new number of Telegram Stars that must be paid by non-administrator users of the supergroup chat
    /// for each sent message
    pub paid_message_star_count: i64,
}

impl PaidMessagePriceChanged {
    /// Creates a `PaidMessagePriceChanged` with its required fields set.
    pub fn new(paid_message_star_count: i64) -> Self {
        Self {
            paid_message_star_count,
        }
    }
}

/// Describes a service message about the sender of the message using a link of the other user, which
/// allows sending messages to the user without paying Telegram Stars. Currently holds no information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaidMessagesWaived {}

impl PaidMessagesWaived {
    /// Creates a `PaidMessagesWaived` with its required fields set.
    pub fn new() -> Self {
        Self {}
    }
}

/// Describes Telegram Passport data shared with the bot by the user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassportData {
    /// Array with information about documents and other Telegram Passport elements that was shared with the
    /// bot
    pub data: Vec<EncryptedPassportElement>,
    /// Encrypted credentials required to decrypt the data
    pub credentials: EncryptedCredentials,
}

impl PassportData {
    /// Creates a `PassportData` with its required fields set.
    pub fn new(data: Vec<EncryptedPassportElement>, credentials: EncryptedCredentials) -> Self {
        Self { data, credentials }
    }
}

/// This object represents an error in the Telegram Passport element which was submitted that should be
/// resolved by the user. It should be one of: - PassportElementErrorDataField -
/// PassportElementErrorFrontSide - PassportElementErrorReverseSide - PassportElementErrorSelfie -
/// PassportElementErrorFile - PassportElementErrorFiles - PassportElementErrorTranslationFile -
/// PassportElementErrorTranslationFiles - PassportElementErrorUnspecified
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "source")]
pub enum PassportElementError {
    /// Represents an issue in one of the data fields that was provided by the user. The error is considered
    /// resolved when the field's value changes.
    #[serde(rename = "data")]
    Data {
        /// The section of the user's Telegram Passport which has the error, one of "personal_details",
        /// "passport", "driver_license", "identity_card", "internal_passport", "address"
        #[serde(rename = "type")]
        type_: String,
        /// Name of the data field which has the error
        field_name: String,
        /// Base64-encoded data hash
        data_hash: String,
        /// Error message
        message: String,
    },
    /// Represents an issue with the front side of a document. The error is considered resolved when the
    /// file with the front side of the document changes.
    #[serde(rename = "front_side")]
    FrontSide {
        /// The section of the user's Telegram Passport which has the issue, one of "passport",
        /// "driver_license", "identity_card", "internal_passport"
        #[serde(rename = "type")]
        type_: String,
        /// Base64-encoded hash of the file with the front side of the document
        file_hash: String,
        /// Error message
        message: String,
    },
    /// Represents an issue with the reverse side of a document. The error is considered resolved when the
    /// file with reverse side of the document changes.
    #[serde(rename = "reverse_side")]
    ReverseSide {
        /// The section of the user's Telegram Passport which has the issue, one of "driver_license",
        /// "identity_card"
        #[serde(rename = "type")]
        type_: String,
        /// Base64-encoded hash of the file with the reverse side of the document
        file_hash: String,
        /// Error message
        message: String,
    },
    /// Represents an issue with the selfie with a document. The error is considered resolved when the file
    /// with the selfie changes.
    #[serde(rename = "selfie")]
    Selfie {
        /// The section of the user's Telegram Passport which has the issue, one of "passport",
        /// "driver_license", "identity_card", "internal_passport"
        #[serde(rename = "type")]
        type_: String,
        /// Base64-encoded hash of the file with the selfie
        file_hash: String,
        /// Error message
        message: String,
    },
    /// Represents an issue with a document scan. The error is considered resolved when the file with the
    /// document scan changes.
    #[serde(rename = "file")]
    File {
        /// The section of the user's Telegram Passport which has the issue, one of "utility_bill",
        /// "bank_statement", "rental_agreement", "passport_registration", "temporary_registration"
        #[serde(rename = "type")]
        type_: String,
        /// Base64-encoded file hash
        file_hash: String,
        /// Error message
        message: String,
    },
    /// Represents an issue with a list of scans. The error is considered resolved when the list of files
    /// containing the scans changes.
    #[serde(rename = "files")]
    Files {
        /// The section of the user's Telegram Passport which has the issue, one of "utility_bill",
        /// "bank_statement", "rental_agreement", "passport_registration", "temporary_registration"
        #[serde(rename = "type")]
        type_: String,
        /// List of base64-encoded file hashes
        file_hashes: Vec<String>,
        /// Error message
        message: String,
    },
    /// Represents an issue with one of the files that constitute the translation of a document. The error
    /// is considered resolved when the file changes.
    #[serde(rename = "translation_file")]
    TranslationFile {
        /// Type of element of the user's Telegram Passport which has the issue, one of "passport",
        /// "driver_license", "identity_card", "internal_passport", "utility_bill", "bank_statement",
        /// "rental_agreement", "passport_registration", "temporary_registration"
        #[serde(rename = "type")]
        type_: String,
        /// Base64-encoded file hash
        file_hash: String,
        /// Error message
        message: String,
    },
    /// Represents an issue with the translated version of a document. The error is considered resolved when
    /// a file with the document translation change.
    #[serde(rename = "translation_files")]
    TranslationFiles {
        /// Type of element of the user's Telegram Passport which has the issue, one of "passport",
        /// "driver_license", "identity_card", "internal_passport", "utility_bill", "bank_statement",
        /// "rental_agreement", "passport_registration", "temporary_registration"
        #[serde(rename = "type")]
        type_: String,
        /// List of base64-encoded file hashes
        file_hashes: Vec<String>,
        /// Error message
        message: String,
    },
    /// Represents an issue in an unspecified place. The error is considered resolved when new data is
    /// added.
    #[serde(rename = "unspecified")]
    Unspecified {
        /// Type of element of the user's Telegram Passport which has the issue
        #[serde(rename = "type")]
        type_: String,
        /// Base64-encoded element hash
        element_hash: String,
        /// Error message
        message: String,
    },
}

/// Represents an issue in one of the data fields that was provided by the user. The error is considered
/// resolved when the field's value changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorDataField {
    /// Error source, must be data
    pub source: String,
    /// The section of the user's Telegram Passport which has the error, one of "personal_details",
    /// "passport", "driver_license", "identity_card", "internal_passport", "address"
    #[serde(rename = "type")]
    pub type_: String,
    /// Name of the data field which has the error
    pub field_name: String,
    /// Base64-encoded data hash
    pub data_hash: String,
    /// Error message
    pub message: String,
}

impl PassportElementErrorDataField {
    /// Creates a `PassportElementErrorDataField` with its required fields set.
    pub fn new(
        type_: impl Into<String>,
        field_name: impl Into<String>,
        data_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: "data".to_owned(),
            type_: type_.into(),
            field_name: field_name.into(),
            data_hash: data_hash.into(),
            message: message.into(),
        }
    }
}

impl From<PassportElementErrorDataField> for PassportElementError {
    fn from(value: PassportElementErrorDataField) -> Self {
        PassportElementError::Data {
            type_: value.type_,
            field_name: value.field_name,
            data_hash: value.data_hash,
            message: value.message,
        }
    }
}

/// Represents an issue with a document scan. The error is considered resolved when the file with the
/// document scan changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorFile {
    /// Error source, must be file
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of "utility_bill",
    /// "bank_statement", "rental_agreement", "passport_registration", "temporary_registration"
    #[serde(rename = "type")]
    pub type_: String,
    /// Base64-encoded file hash
    pub file_hash: String,
    /// Error message
    pub message: String,
}

impl PassportElementErrorFile {
    /// Creates a `PassportElementErrorFile` with its required fields set.
    pub fn new(
        type_: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: "file".to_owned(),
            type_: type_.into(),
            file_hash: file_hash.into(),
            message: message.into(),
        }
    }
}

impl From<PassportElementErrorFile> for PassportElementError {
    fn from(value: PassportElementErrorFile) -> Self {
        PassportElementError::File {
            type_: value.type_,
            file_hash: value.file_hash,
            message: value.message,
        }
    }
}

/// Represents an issue with a list of scans. The error is considered resolved when the list of files
/// containing the scans changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorFiles {
    /// Error source, must be files
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of "utility_bill",
    /// "bank_statement", "rental_agreement", "passport_registration", "temporary_registration"
    #[serde(rename = "type")]
    pub type_: String,
    /// List of base64-encoded file hashes
    pub file_hashes: Vec<String>,
    /// Error message
    pub message: String,
}

impl PassportElementErrorFiles {
    /// Creates a `PassportElementErrorFiles` with its required fields set.
    pub fn new(
        type_: impl Into<String>,
        file_hashes: Vec<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: "files".to_owned(),
            type_: type_.into(),
            file_hashes,
            message: message.into(),
        }
    }
}

impl From<PassportElementErrorFiles> for PassportElementError {
    fn from(value: PassportElementErrorFiles) -> Self {
        PassportElementError::Files {
            type_: value.type_,
            file_hashes: value.file_hashes,
            message: value.message,
        }
    }
}

/// Represents an issue with the front side of a document. The error is considered resolved when the
/// file with the front side of the document changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorFrontSide {
    /// Error source, must be front_side
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of "passport",
    /// "driver_license", "identity_card", "internal_passport"
    #[serde(rename = "type")]
    pub type_: String,
    /// Base64-encoded hash of the file with the front side of the document
    pub file_hash: String,
    /// Error message
    pub message: String,
}

impl PassportElementErrorFrontSide {
    /// Creates a `PassportElementErrorFrontSide` with its required fields set.
    pub fn new(
        type_: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: "front_side".to_owned(),
            type_: type_.into(),
            file_hash: file_hash.into(),
            message: message.into(),
        }
    }
}

impl From<PassportElementErrorFrontSide> for PassportElementError {
    fn from(value: PassportElementErrorFrontSide) -> Self {
        PassportElementError::FrontSide {
            type_: value.type_,
            file_hash: value.file_hash,
            message: value.message,
        }
    }
}

/// Represents an issue with the reverse side of a document. The error is considered resolved when the
/// file with reverse side of the document changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorReverseSide {
    /// Error source, must be reverse_side
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of "driver_license",
    /// "identity_card"
    #[serde(rename = "type")]
    pub type_: String,
    /// Base64-encoded hash of the file with the reverse side of the document
    pub file_hash: String,
    /// Error message
    pub message: String,
}

impl PassportElementErrorReverseSide {
    /// Creates a `PassportElementErrorReverseSide` with its required fields set.
    pub fn new(
        type_: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: "reverse_side".to_owned(),
            type_: type_.into(),
            file_hash: file_hash.into(),
            message: message.into(),
        }
    }
}

impl From<PassportElementErrorReverseSide> for PassportElementError {
    fn from(value: PassportElementErrorReverseSide) -> Self {
        PassportElementError::ReverseSide {
            type_: value.type_,
            file_hash: value.file_hash,
            message: value.message,
        }
    }
}

/// Represents an issue with the selfie with a document. The error is considered resolved when the file
/// with the selfie changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorSelfie {
    /// Error source, must be selfie
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of "passport",
    /// "driver_license", "identity_card", "internal_passport"
    #[serde(rename = "type")]
    pub type_: String,
    /// Base64-encoded hash of the file with the selfie
    pub file_hash: String,
    /// Error message
    pub message: String,
}

impl PassportElementErrorSelfie {
    /// Creates a `PassportElementErrorSelfie` with its required fields set.
    pub fn new(
        type_: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: "selfie".to_owned(),
            type_: type_.into(),
            file_hash: file_hash.into(),
            message: message.into(),
        }
    }
}

impl From<PassportElementErrorSelfie> for PassportElementError {
    fn from(value: PassportElementErrorSelfie) -> Self {
        PassportElementError::Selfie {
            type_: value.type_,
            file_hash: value.file_hash,
            message: value.message,
        }
    }
}

/// Represents an issue with one of the files that constitute the translation of a document. The error
/// is considered resolved when the file changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorTranslationFile {
    /// Error source, must be translation_file
    pub source: String,
    /// Type of element of the user's Telegram Passport which has the issue, one of "passport",
    /// "driver_license", "identity_card", "internal_passport", "utility_bill", "bank_statement",
    /// "rental_agreement", "passport_registration", "temporary_registration"
    #[serde(rename = "type")]
    pub type_: String,
    /// Base64-encoded file hash
    pub file_hash: String,
    /// Error message
    pub message: String,
}

impl PassportElementErrorTranslationFile {
    /// Creates a `PassportElementErrorTranslationFile` with its required fields set.
    pub fn new(
        type_: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: "translation_file".to_owned(),
            type_: type_.into(),
            file_hash: file_hash.into(),
            message: message.into(),
        }
    }
}

impl From<PassportElementErrorTranslationFile> for PassportElementError {
    fn from(value: PassportElementErrorTranslationFile) -> Self {
        PassportElementError::TranslationFile {
            type_: value.type_,
            file_hash: value.file_hash,
            message: value.message,
        }
    }
}

/// Represents an issue with the translated version of a document. The error is considered resolved when
/// a file with the document translation change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorTranslationFiles {
    /// Error source, must be translation_files
    pub source: String,
    /// Type of element of the user's Telegram Passport which has the issue, one of "passport",
    /// "driver_license", "identity_card", "internal_passport", "utility_bill", "bank_statement",
    /// "rental_agreement", "passport_registration", "temporary_registration"
    #[serde(rename = "type")]
    pub type_: String,
    /// List of base64-encoded file hashes
    pub file_hashes: Vec<String>,
    /// Error message
    pub message: String,
}

impl PassportElementErrorTranslationFiles {
    /// Creates a `PassportElementErrorTranslationFiles` with its required fields set.
    pub fn new(
        type_: impl Into<String>,
        file_hashes: Vec<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: "translation_files".to_owned(),
            type_: type_.into(),
            file_hashes,
            message: message.into(),
        }
    }
}

impl From<PassportElementErrorTranslationFiles> for PassportElementError {
    fn from(value: PassportElementErrorTranslationFiles) -> Self {
        PassportElementError::TranslationFiles {
            type_: value.type_,
            file_hashes: value.file_hashes,
            message: value.message,
        }
    }
}

/// Represents an issue in an unspecified place. The error is considered resolved when new data is
/// added.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorUnspecified {
    /// Error source, must be unspecified
    pub source: String,
    /// Type of element of the user's Telegram Passport which has the issue
    #[serde(rename = "type")]
    pub type_: String,
    /// Base64-encoded element hash
    pub element_hash: String,
    /// Error message
    pub message: String,
}

impl PassportElementErrorUnspecified {
    /// Creates a `PassportElementErrorUnspecified` with its required fields set.
    pub fn new(
        type_: impl Into<String>,
        element_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: "unspecified".to_owned(),
            type_: type_.into(),
            element_hash: element_hash.into(),
            message: message.into(),
        }
    }
}

impl From<PassportElementErrorUnspecified> for PassportElementError {
    fn from(value: PassportElementErrorUnspecified) -> Self {
        PassportElementError::Unspecified {
            type_: value.type_,
            element_hash: value.element_hash,
            message: value.message,
        }
    }
}

/// This object represents a file uploaded to Telegram Passport. Currently all Telegram Passport files
/// are in JPEG format when decrypted and don't exceed 10MB.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PassportFile {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots.
    /// Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// File size in bytes
    pub file_size: i64,
    /// Unix time when the file was uploaded
    pub file_date: i64,
}

impl PassportFile {
    /// Creates a `PassportFile` with its required fields set.
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        file_size: i64,
        file_date: i64,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            file_size,
            file_date,
        }
    }
}

/// This object represents one size of a photo or a file / sticker thumbnail.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhotoSize {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots.
    /// Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Photo width
    pub width: i64,
    /// Photo height
    pub height: i64,
    /// Optional. File size in bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

impl PhotoSize {
    /// Creates a `PhotoSize` with its required fields set.
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        width: i64,
        height: i64,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            width,
            height,
            file_size: None,
        }
    }
}

/// This object contains information about a poll.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Poll {
    /// Unique poll identifier
    pub id: String,
    /// Poll question, 1-300 characters
    pub question: String,
    /// Optional. Special entities that appear in the question. Currently, only custom emoji entities are
    /// allowed in poll questions
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question_entities: Option<Vec<MessageEntity>>,
    /// List of poll options
    pub options: Vec<PollOption>,
    /// Total number of users that voted in the poll
    pub total_voter_count: i64,
    /// True, if the poll is closed
    pub is_closed: bool,
    /// True, if the poll is anonymous
    pub is_anonymous: bool,
    /// Poll type, currently can be "regular" or "quiz"
    #[serde(rename = "type")]
    pub type_: String,
    /// True, if the poll allows multiple answers
    pub allows_multiple_answers: bool,
    /// True, if the poll allows to change the chosen answer options
    pub allows_revoting: bool,
    /// True if voting is limited to users who have been members of the chat where the poll was originally
    /// sent for more than 24 hours
    pub members_only: bool,
    /// Optional. A list of two-letter ISO 3166-1 alpha-2 country codes indicating the countries from which
    /// users can vote in the poll. The country code "FT" is used for users with anonymous numbers. If
    /// omitted, then users from any country can participate in the poll.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_codes: Option<Vec<String>>,
    /// Optional. Array of 0-based identifiers of the correct answer options. Available only for polls in
    /// quiz mode which are closed or were sent (not forwarded) by the bot or to the private chat with the
    /// bot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correct_option_ids: Option<Vec<i64>>,
    /// Optional. Text that is shown when a user chooses an incorrect answer or taps on the lamp icon in a
    /// quiz-style poll, 0-200 characters
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    /// Optional. Special entities like usernames, URLs, bot commands, etc. that appear in the explanation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation_entities: Option<Vec<MessageEntity>>,
    /// Optional. Media added to the quiz explanation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation_media: Option<Box<PollMedia>>,
    /// Optional. Amount of time in seconds the poll will be active after creation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_period: Option<i64>,
    /// Optional. Point in time (Unix timestamp) when the poll will be automatically closed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub close_date: Option<i64>,
    /// Optional. Description of the poll; for polls inside the Message object only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional. Special entities like usernames, URLs, bot commands, etc. that appear in the description
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_entities: Option<Vec<MessageEntity>>,
    /// Optional. Media added to the poll description; for polls inside the Message object only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<Box<PollMedia>>,
}

impl Poll {
    /// Creates a `Poll` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        question: impl Into<String>,
        options: Vec<PollOption>,
        total_voter_count: i64,
        is_closed: bool,
        is_anonymous: bool,
        type_: impl Into<String>,
        allows_multiple_answers: bool,
        allows_revoting: bool,
        members_only: bool,
    ) -> Self {
        Self {
            id: id.into(),
            question: question.into(),
            question_entities: None,
            options,
            total_voter_count,
            is_closed,
            is_anonymous,
            type_: type_.into(),
            allows_multiple_answers,
            allows_revoting,
            members_only,
            country_codes: None,
            correct_option_ids: None,
            explanation: None,
            explanation_entities: None,
            explanation_media: None,
            open_period: None,
            close_date: None,
            description: None,
            description_entities: None,
            media: None,
        }
    }
}

/// This object represents an answer of a user in a non-anonymous poll.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PollAnswer {
    /// Unique poll identifier
    pub poll_id: String,
    /// Optional. The chat that changed the answer to the poll, if the voter is anonymous
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voter_chat: Option<Chat>,
    /// Optional. The user that changed the answer to the poll, if the voter isn't anonymous
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// 0-based identifiers of chosen answer options. May be empty if the vote was retracted.
    pub option_ids: Vec<i64>,
    /// Persistent identifiers of the chosen answer options. May be empty if the vote was retracted.
    pub option_persistent_ids: Vec<String>,
}

impl PollAnswer {
    /// Creates a `PollAnswer` with its required fields set.
    pub fn new(
        poll_id: impl Into<String>,
        option_ids: Vec<i64>,
        option_persistent_ids: Vec<String>,
    ) -> Self {
        Self {
            poll_id: poll_id.into(),
            voter_chat: None,
            user: None,
            option_ids,
            option_persistent_ids,
        }
    }
}

/// At most one of the optional fields can be present in any given object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PollMedia {
    /// Optional. Media is an animation, information about the animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
    /// Optional. Media is an audio file, information about the file; currently, can't be received in a poll
    /// option
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Box<Audio>>,
    /// Optional. Media is a general file, information about the file; currently, can't be received in a
    /// poll option
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
    /// Optional. The HTTP link attached to the poll option
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<Link>,
    /// Optional. Media is a live photo, information about the live photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_photo: Option<LivePhoto>,
    /// Optional. Media is a shared location, information about the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Optional. Media is a photo, available sizes of the photo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
    /// Optional. Media is a sticker, information about the sticker; currently, for poll options only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<Box<Sticker>>,
    /// Optional. Media is a venue, information about the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<Venue>,
    /// Optional. Media is a video, information about the video
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<Box<Video>>,
}

impl PollMedia {
    /// Creates a `PollMedia` with its required fields set.
    pub fn new() -> Self {
        Self {
            animation: None,
            audio: None,
            document: None,
            link: None,
            live_photo: None,
            location: None,
            photo: None,
            sticker: None,
            venue: None,
            video: None,
        }
    }
}

/// This object contains information about one answer option in a poll.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PollOption {
    /// Unique identifier of the option, persistent on option addition and deletion
    pub persistent_id: String,
    /// Option text, 1-100 characters
    pub text: String,
    /// Optional. Special entities that appear in the option text. Currently, only custom emoji entities are
    /// allowed in poll option texts
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<MessageEntity>>,
    /// Optional. Media added to the poll option
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<Box<PollMedia>>,
    /// Number of users who voted for this option; may be 0 if unknown
    pub voter_count: i64,
    /// Optional. User who added the option; omitted if the option wasn't added by a user after poll
    /// creation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_by_user: Option<User>,
    /// Optional. Chat that added the option; omitted if the option wasn't added by a chat after poll
    /// creation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_by_chat: Option<Chat>,
    /// Optional. Point in time (Unix timestamp) when the option was added; omitted if the option existed in
    /// the original poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addition_date: Option<i64>,
}

impl PollOption {
    /// Creates a `PollOption` with its required fields set.
    pub fn new(
        persistent_id: impl Into<String>,
        text: impl Into<String>,
        voter_count: i64,
    ) -> Self {
        Self {
            persistent_id: persistent_id.into(),
            text: text.into(),
            text_entities: None,
            media: None,
            voter_count,
            added_by_user: None,
            added_by_chat: None,
            addition_date: None,
        }
    }
}

/// Describes a service message about an option added to a poll.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PollOptionAdded {
    /// Optional. Message containing the poll to which the option was added, if known. Note that the Message
    /// object in this field will not contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_message: Option<Box<MaybeInaccessibleMessage>>,
    /// Unique identifier of the added option
    pub option_persistent_id: String,
    /// Option text
    pub option_text: String,
    /// Optional. Special entities that appear in the option_text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option_text_entities: Option<Vec<MessageEntity>>,
}

impl PollOptionAdded {
    /// Creates a `PollOptionAdded` with its required fields set.
    pub fn new(option_persistent_id: impl Into<String>, option_text: impl Into<String>) -> Self {
        Self {
            poll_message: None,
            option_persistent_id: option_persistent_id.into(),
            option_text: option_text.into(),
            option_text_entities: None,
        }
    }
}

/// Describes a service message about an option deleted from a poll.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PollOptionDeleted {
    /// Optional. Message containing the poll from which the option was deleted, if known. Note that the
    /// Message object in this field will not contain the reply_to_message field even if it itself is a
    /// reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_message: Option<Box<MaybeInaccessibleMessage>>,
    /// Unique identifier of the deleted option
    pub option_persistent_id: String,
    /// Option text
    pub option_text: String,
    /// Optional. Special entities that appear in the option_text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option_text_entities: Option<Vec<MessageEntity>>,
}

impl PollOptionDeleted {
    /// Creates a `PollOptionDeleted` with its required fields set.
    pub fn new(option_persistent_id: impl Into<String>, option_text: impl Into<String>) -> Self {
        Self {
            poll_message: None,
            option_persistent_id: option_persistent_id.into(),
            option_text: option_text.into(),
            option_text_entities: None,
        }
    }
}

/// This object contains information about an incoming pre-checkout query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreCheckoutQuery {
    /// Unique query identifier
    pub id: String,
    /// User who sent the query
    pub from: User,
    /// Three-letter ISO 4217 currency code, or "XTR" for payments in Telegram Stars
    pub currency: String,
    /// Total price in the smallest units of the currency (integer, not float/double). For example, for a
    /// price of US$ 1.45 pass amount = 145. See the exp parameter in currencies.json, it shows the number
    /// of digits past the decimal point for each currency (2 for the majority of currencies).
    pub total_amount: i64,
    /// Bot-specified invoice payload
    pub invoice_payload: String,
    /// Optional. Identifier of the shipping option chosen by the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_option_id: Option<String>,
    /// Optional. Order information provided by the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_info: Option<OrderInfo>,
}

impl PreCheckoutQuery {
    /// Creates a `PreCheckoutQuery` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        from: User,
        currency: impl Into<String>,
        total_amount: i64,
        invoice_payload: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            from,
            currency: currency.into(),
            total_amount,
            invoice_payload: invoice_payload.into(),
            shipping_option_id: None,
            order_info: None,
        }
    }
}

/// Describes an inline message to be sent by a user of a Mini App.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreparedInlineMessage {
    /// Unique identifier of the prepared message
    pub id: String,
    /// Expiration date of the prepared message, in Unix time. Expired prepared messages can no longer be
    /// used.
    pub expiration_date: i64,
}

impl PreparedInlineMessage {
    /// Creates a `PreparedInlineMessage` with its required fields set.
    pub fn new(id: impl Into<String>, expiration_date: i64) -> Self {
        Self {
            id: id.into(),
            expiration_date,
        }
    }
}

/// Describes a keyboard button to be used by a user of a Mini App.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreparedKeyboardButton {
    /// Unique identifier of the keyboard button
    pub id: String,
}

impl PreparedKeyboardButton {
    /// Creates a `PreparedKeyboardButton` with its required fields set.
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }
}

/// This object represents the content of a service message, sent whenever a user in the chat triggers a
/// proximity alert set by another user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProximityAlertTriggered {
    /// User that triggered the alert
    pub traveler: User,
    /// User that set the alert
    pub watcher: User,
    /// The distance between the users
    pub distance: i64,
}

impl ProximityAlertTriggered {
    /// Creates a `ProximityAlertTriggered` with its required fields set.
    pub fn new(traveler: User, watcher: User, distance: i64) -> Self {
        Self {
            traveler,
            watcher,
            distance,
        }
    }
}

/// Represents a reaction added to a message along with the number of times it was added.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReactionCount {
    /// Type of the reaction
    #[serde(rename = "type")]
    pub type_: ReactionType,
    /// Number of times the reaction was added
    pub total_count: i64,
}

impl ReactionCount {
    /// Creates a `ReactionCount` with its required fields set.
    pub fn new(type_: ReactionType, total_count: i64) -> Self {
        Self { type_, total_count }
    }
}

/// This object describes the type of a reaction. Currently, it can be one of - ReactionTypeEmoji -
/// ReactionTypeCustomEmoji - ReactionTypePaid
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ReactionType {
    /// The reaction is based on an emoji.
    #[serde(rename = "emoji")]
    Emoji {
        /// Reaction emoji. Currently, it can be one of "❤", "👍", "👎", "🔥", "🥰", "👏", "😁", "🤔", "🤯", "😱", "🤬",
        /// "😢", "🎉", "🤩", "🤮", "💩", "🙏", "👌", "🕊", "🤡", "🥱", "🥴", "😍", "🐳", "❤‍🔥", "🌚", "🌭", "💯", "🤣", "⚡",
        /// "🍌", "🏆", "💔", "🤨", "😐", "🍓", "🍾", "💋", "🖕", "😈", "😴", "😭", "🤓", "👻", "👨‍💻", "👀", "🎃", "🙈", "😇",
        /// "😨", "🤝", "✍", "🤗", "🫡", "🎅", "🎄", "☃", "💅", "🤪", "🗿", "🆒", "💘", "🙉", "🦄", "😘", "💊", "🙊", "😎", "👾",
        /// "🤷‍♂", "🤷", "🤷‍♀", "😡".
        emoji: String,
    },
    /// The reaction is based on a custom emoji.
    #[serde(rename = "custom_emoji")]
    CustomEmoji {
        /// Custom emoji identifier
        custom_emoji_id: String,
    },
    /// The reaction is paid.
    #[serde(rename = "paid")]
    Paid,
}

/// The reaction is based on a custom emoji.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReactionTypeCustomEmoji {
    /// Type of the reaction, always "custom_emoji"
    #[serde(rename = "type")]
    pub type_: String,
    /// Custom emoji identifier
    pub custom_emoji_id: String,
}

impl ReactionTypeCustomEmoji {
    /// Creates a `ReactionTypeCustomEmoji` with its required fields set.
    pub fn new(custom_emoji_id: impl Into<String>) -> Self {
        Self {
            type_: "custom_emoji".to_owned(),
            custom_emoji_id: custom_emoji_id.into(),
        }
    }
}

impl From<ReactionTypeCustomEmoji> for ReactionType {
    fn from(value: ReactionTypeCustomEmoji) -> Self {
        ReactionType::CustomEmoji {
            custom_emoji_id: value.custom_emoji_id,
        }
    }
}

/// The reaction is based on an emoji.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReactionTypeEmoji {
    /// Type of the reaction, always "emoji"
    #[serde(rename = "type")]
    pub type_: String,
    /// Reaction emoji. Currently, it can be one of "❤", "👍", "👎", "🔥", "🥰", "👏", "😁", "🤔", "🤯", "😱", "🤬",
    /// "😢", "🎉", "🤩", "🤮", "💩", "🙏", "👌", "🕊", "🤡", "🥱", "🥴", "😍", "🐳", "❤‍🔥", "🌚", "🌭", "💯", "🤣", "⚡",
    /// "🍌", "🏆", "💔", "🤨", "😐", "🍓", "🍾", "💋", "🖕", "😈", "😴", "😭", "🤓", "👻", "👨‍💻", "👀", "🎃", "🙈", "😇",
    /// "😨", "🤝", "✍", "🤗", "🫡", "🎅", "🎄", "☃", "💅", "🤪", "🗿", "🆒", "💘", "🙉", "🦄", "😘", "💊", "🙊", "😎", "👾",
    /// "🤷‍♂", "🤷", "🤷‍♀", "😡".
    pub emoji: String,
}

impl ReactionTypeEmoji {
    /// Creates a `ReactionTypeEmoji` with its required fields set.
    pub fn new(emoji: impl Into<String>) -> Self {
        Self {
            type_: "emoji".to_owned(),
            emoji: emoji.into(),
        }
    }
}

impl From<ReactionTypeEmoji> for ReactionType {
    fn from(value: ReactionTypeEmoji) -> Self {
        ReactionType::Emoji { emoji: value.emoji }
    }
}

/// The reaction is paid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReactionTypePaid {
    /// Type of the reaction, always "paid"
    #[serde(rename = "type")]
    pub type_: String,
}

impl ReactionTypePaid {
    /// Creates a `ReactionTypePaid` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "paid".to_owned(),
        }
    }
}

impl From<ReactionTypePaid> for ReactionType {
    fn from(_value: ReactionTypePaid) -> Self {
        ReactionType::Paid {}
    }
}

/// This object contains basic information about a refunded payment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RefundedPayment {
    /// Three-letter ISO 4217 currency code, or "XTR" for payments in Telegram Stars. Currently, always
    /// "XTR".
    pub currency: String,
    /// Total refunded price in the smallest units of the currency (integer, not float/double). For example,
    /// for a price of US$ 1.45, total_amount = 145. See the exp parameter in currencies.json, it shows the
    /// number of digits past the decimal point for each currency (2 for the majority of currencies).
    pub total_amount: i64,
    /// Bot-specified invoice payload
    pub invoice_payload: String,
    /// Telegram payment identifier
    pub telegram_payment_charge_id: String,
    /// Optional. Provider payment identifier
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_payment_charge_id: Option<String>,
}

impl RefundedPayment {
    /// Creates a `RefundedPayment` with its required fields set.
    pub fn new(
        currency: impl Into<String>,
        total_amount: i64,
        invoice_payload: impl Into<String>,
        telegram_payment_charge_id: impl Into<String>,
    ) -> Self {
        Self {
            currency: currency.into(),
            total_amount,
            invoice_payload: invoice_payload.into(),
            telegram_payment_charge_id: telegram_payment_charge_id.into(),
            provider_payment_charge_id: None,
        }
    }
}

/// This object represents a custom keyboard with reply options (see Introduction to bots for details
/// and examples). Not supported in channels and for messages sent on behalf of a business account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplyKeyboardMarkup {
    /// Array of button rows, each represented by an Array of KeyboardButton objects
    pub keyboard: Vec<Vec<KeyboardButton>>,
    /// Optional. Requests clients to always show the keyboard when the regular keyboard is hidden. Defaults
    /// to False, in which case the custom keyboard can be hidden and opened with a keyboard icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_persistent: Option<bool>,
    /// Optional. Requests clients to resize the keyboard vertically for optimal fit (e.g., make the
    /// keyboard smaller if there are just two rows of buttons). Defaults to False, in which case the custom
    /// keyboard is always of the same height as the app's standard keyboard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resize_keyboard: Option<bool>,
    /// Optional. Requests clients to hide the keyboard as soon as it's been used. The keyboard will still
    /// be available, but clients will automatically display the usual letter-keyboard in the chat - the
    /// user can press a special button in the input field to see the custom keyboard again. Defaults to
    /// False.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub one_time_keyboard: Option<bool>,
    /// Optional. The placeholder to be shown in the input field when the keyboard is active; 1-64
    /// characters
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_field_placeholder: Option<String>,
    /// Optional. Use this parameter if you want to show the keyboard to specific users only. Targets: 1)
    /// users that are @mentioned in the text of the Message object; 2) if the bot's message is a reply to a
    /// message in the same chat and forum topic, sender of the original message. Example: A user requests
    /// to change the bot's language, bot replies to the request with a keyboard to select the new language.
    /// Other users in the group don't see the keyboard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selective: Option<bool>,
    /// Optional. Pass True if the reply interface must be shown to the user, as if they had manually
    /// selected the bot's message and tapped 'Reply'
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub force_reply: Option<bool>,
}

impl ReplyKeyboardMarkup {
    /// Creates a `ReplyKeyboardMarkup` with its required fields set.
    pub fn new(keyboard: Vec<Vec<KeyboardButton>>) -> Self {
        Self {
            keyboard,
            is_persistent: None,
            resize_keyboard: None,
            one_time_keyboard: None,
            input_field_placeholder: None,
            selective: None,
            force_reply: None,
        }
    }
}

/// Upon receiving a message with this object, Telegram clients will remove the current custom keyboard
/// and display the default letter-keyboard. By default, custom keyboards are displayed until a new
/// keyboard is sent by a bot. An exception is made for one-time keyboards that are hidden immediately
/// after the user presses a button (see ReplyKeyboardMarkup). Not supported in channels and for
/// messages sent on behalf of a business account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplyKeyboardRemove {
    /// Requests clients to remove the custom keyboard (user will not be able to summon this keyboard; if
    /// you want to hide the keyboard from sight but keep it accessible, use one_time_keyboard in
    /// ReplyKeyboardMarkup)
    pub remove_keyboard: bool,
    /// Optional. Use this parameter if you want to remove the keyboard for specific users only. Targets: 1)
    /// users that are @mentioned in the text of the Message object; 2) if the bot's message is a reply to a
    /// message in the same chat and forum topic, sender of the original message. Example: A user votes in a
    /// poll, bot returns confirmation message in reply to the vote and removes the keyboard for that user,
    /// while still showing the keyboard with poll options to users who haven't voted yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selective: Option<bool>,
}

impl ReplyKeyboardRemove {
    /// Creates a `ReplyKeyboardRemove` with its required fields set.
    pub fn new(remove_keyboard: bool) -> Self {
        Self {
            remove_keyboard,
            selective: None,
        }
    }
}

/// Describes reply parameters for the message that is being sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplyParameters {
    /// Optional. Identifier of the message that will be replied to in the current chat, or in the chat
    /// chat_id if it is specified. Required if ephemeral_message_id isn't specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Optional. If the message to be replied to is from a different chat, unique identifier for the chat
    /// or username of the bot, supergroup, or channel in the format @username. Not supported for messages
    /// sent on behalf of a business account, messages from channel direct messages chats and ephemeral
    /// messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<ChatId>,
    /// Optional. Identifier of the incoming ephemeral message that will be replied to in the current chat.
    /// A reply to an ephemeral message must itself be an ephemeral message. An ephemeral message may only
    /// be replied to within 15 seconds of being sent. Required if message_id isn't specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_id: Option<i64>,
    /// Optional. Pass True if the message should be sent even if the specified message to be replied to is
    /// not found. Always False for replies in another chat or forum topic, and sent ephemeral messages.
    /// Always True for messages sent on behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_sending_without_reply: Option<bool>,
    /// Optional. Quoted part of the message to be replied to; 0-1024 characters after entities parsing. The
    /// quote must be an exact substring of the message to be replied to, including bold, italic, underline,
    /// strikethrough, spoiler, custom_emoji, and date_time entities. The message will fail to send if the
    /// quote isn't found in the original message. Ignored for ephemeral messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    /// Optional. Mode for parsing entities in the quote. See formatting options for more details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_parse_mode: Option<String>,
    /// Optional. A JSON-serialized list of special entities that appear in the quote. It can be specified
    /// instead of quote_parse_mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_entities: Option<Vec<MessageEntity>>,
    /// Optional. A JSON-serialized list of quoted parts of the rich message to be replied to. Must contain
    /// one element for each quoted text of the message in the order of their appearance. Each of the
    /// following is a separate quoted text: the text of a paragraph, a heading, a preformatted block, a
    /// footer, or a mathematical expression; the text and the credit of a block quotation or a pull
    /// quotation; the summary of a details block; the caption and each cell of a table; the text and the
    /// credit of a caption of a media block, a collage, a slideshow, or a map. Texts of blocks nested in
    /// lists, block quotations, details, collages, and slideshows are separate quoted texts too. The first
    /// and the last elements can contain only a part of the corresponding text; all other elements must
    /// contain the whole text. Formatting of the quoted parts must be kept, and rich texts must be nested
    /// in the same way as in the message received from the server. Mathematical expressions must be quoted
    /// entirely. Buttons in RichBlockButtons, anchors and dividers can't be quoted. Up to 32 quoted texts
    /// with total length up to 1024 characters can be specified. Only plain text, RichTextBold,
    /// RichTextItalic, RichTextUnderline, RichTextStrikethrough, RichTextSpoiler, RichTextSubscript,
    /// RichTextSuperscript, RichTextDateTime, RichTextCustomEmoji, RichTextMathematicalExpression, and
    /// arrays of them are kept in the quote; other rich text types are replaced with their text. If
    /// non-empty, then quote, quote_parse_mode and quote_entities are ignored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_rich_texts: Option<Vec<RichText>>,
    /// Optional. Position of the quote in the original message in UTF-16 code units. For quotes from rich
    /// messages, it is the position in the text formed by joining plain texts of all quotable texts of the
    /// message, separated by line feeds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_position: Option<i64>,
    /// Optional. Identifier of the specific checklist task to be replied to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_task_id: Option<i64>,
    /// Optional. Persistent identifier of the specific poll option to be replied to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_id: Option<String>,
}

impl ReplyParameters {
    /// Creates a `ReplyParameters` with its required fields set.
    pub fn new() -> Self {
        Self {
            message_id: None,
            chat_id: None,
            ephemeral_message_id: None,
            allow_sending_without_reply: None,
            quote: None,
            quote_parse_mode: None,
            quote_entities: None,
            quote_rich_texts: None,
            quote_position: None,
            checklist_task_id: None,
            poll_option_id: None,
        }
    }
}

/// Describes why a request was unsuccessful.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResponseParameters {
    /// Optional. The group has been migrated to a supergroup with the specified identifier. This number may
    /// have more than 32 significant bits and some programming languages may have difficulty/silent defects
    /// in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or
    /// double-precision float type are safe for storing this identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_to_chat_id: Option<i64>,
    /// Optional. In case of exceeding flood control, the number of seconds left to wait before the request
    /// can be repeated
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<i64>,
}

impl ResponseParameters {
    /// Creates a `ResponseParameters` with its required fields set.
    pub fn new() -> Self {
        Self {
            migrate_to_chat_id: None,
            retry_after: None,
        }
    }
}

/// This object describes the state of a revenue withdrawal operation. Currently, it can be one of -
/// RevenueWithdrawalStatePending - RevenueWithdrawalStateSucceeded - RevenueWithdrawalStateFailed
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum RevenueWithdrawalState {
    /// The withdrawal is in progress.
    #[serde(rename = "pending")]
    Pending,
    /// The withdrawal succeeded.
    #[serde(rename = "succeeded")]
    Succeeded {
        /// Date the withdrawal was completed in Unix time
        date: i64,
        /// An HTTPS URL that can be used to see transaction details
        url: String,
    },
    /// The withdrawal failed and the transaction was refunded.
    #[serde(rename = "failed")]
    Failed,
}

/// The withdrawal failed and the transaction was refunded.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RevenueWithdrawalStateFailed {
    /// Type of the state, always "failed"
    #[serde(rename = "type")]
    pub type_: String,
}

impl RevenueWithdrawalStateFailed {
    /// Creates a `RevenueWithdrawalStateFailed` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "failed".to_owned(),
        }
    }
}

impl From<RevenueWithdrawalStateFailed> for RevenueWithdrawalState {
    fn from(_value: RevenueWithdrawalStateFailed) -> Self {
        RevenueWithdrawalState::Failed {}
    }
}

/// The withdrawal is in progress.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RevenueWithdrawalStatePending {
    /// Type of the state, always "pending"
    #[serde(rename = "type")]
    pub type_: String,
}

impl RevenueWithdrawalStatePending {
    /// Creates a `RevenueWithdrawalStatePending` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "pending".to_owned(),
        }
    }
}

impl From<RevenueWithdrawalStatePending> for RevenueWithdrawalState {
    fn from(_value: RevenueWithdrawalStatePending) -> Self {
        RevenueWithdrawalState::Pending {}
    }
}

/// The withdrawal succeeded.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RevenueWithdrawalStateSucceeded {
    /// Type of the state, always "succeeded"
    #[serde(rename = "type")]
    pub type_: String,
    /// Date the withdrawal was completed in Unix time
    pub date: i64,
    /// An HTTPS URL that can be used to see transaction details
    pub url: String,
}

impl RevenueWithdrawalStateSucceeded {
    /// Creates a `RevenueWithdrawalStateSucceeded` with its required fields set.
    pub fn new(date: i64, url: impl Into<String>) -> Self {
        Self {
            type_: "succeeded".to_owned(),
            date,
            url: url.into(),
        }
    }
}

impl From<RevenueWithdrawalStateSucceeded> for RevenueWithdrawalState {
    fn from(value: RevenueWithdrawalStateSucceeded) -> Self {
        RevenueWithdrawalState::Succeeded {
            date: value.date,
            url: value.url,
        }
    }
}

/// This object represents a block in a rich formatted message. Currently, it can be any of the
/// following types: - RichBlockParagraph - RichBlockSectionHeading - RichBlockPreformatted -
/// RichBlockFooter - RichBlockDivider - RichBlockMathematicalExpression - RichBlockAnchor -
/// RichBlockList - RichBlockBlockQuotation - RichBlockExpandableBlockQuotation - RichBlockPullQuotation
/// - RichBlockCollage - RichBlockSlideshow - RichBlockTable - RichBlockDetails - RichBlockMap -
/// RichBlockButtons - RichBlockAnimation - RichBlockAudio - RichBlockDocument - RichBlockPhoto -
/// RichBlockVideo - RichBlockVoiceNote - RichBlockThinking
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum RichBlock {
    /// A text paragraph, corresponding to the HTML tag <p>.
    #[serde(rename = "paragraph")]
    Paragraph {
        /// Text of the block
        text: RichText,
    },
    /// A section heading, corresponding to the HTML tags <h1>, <h2>, <h3>, <h4>, <h5>, or <h6>.
    #[serde(rename = "heading")]
    Heading {
        /// Text of the block
        text: RichText,
        /// Relative size of the text font; 1-6, 1 is the largest, 6 is the smallest
        size: i64,
    },
    /// A preformatted text block, corresponding to the nested HTML tags <pre> and <code>.
    #[serde(rename = "pre")]
    Pre {
        /// Text of the block
        text: RichText,
        /// Optional. The programming language of the text
        #[serde(default, skip_serializing_if = "Option::is_none")]
        language: Option<String>,
    },
    /// A footer, corresponding to the HTML tag <footer>.
    #[serde(rename = "footer")]
    Footer {
        /// Text of the block
        text: RichText,
    },
    /// A divider, corresponding to the HTML tag <hr/>.
    #[serde(rename = "divider")]
    Divider,
    /// A block with a mathematical expression in LaTeX format, corresponding to the custom HTML tag
    /// <tg-math-block>.
    #[serde(rename = "mathematical_expression")]
    MathematicalExpression {
        /// The mathematical expression in LaTeX format
        expression: String,
    },
    /// A block with an anchor, corresponding to the HTML tag <a> with the attribute name.
    #[serde(rename = "anchor")]
    Anchor {
        /// The name of the anchor
        name: String,
    },
    /// A list of blocks, corresponding to the HTML tag <ul> or <ol> with multiple nested tags <li>.
    #[serde(rename = "list")]
    List {
        /// Items of the list
        items: Vec<RichBlockListItem>,
    },
    /// A block quotation, corresponding to the HTML tag <blockquote>.
    #[serde(rename = "blockquote")]
    Blockquote {
        /// Content of the block
        blocks: Vec<RichBlock>,
        /// Optional. Credit of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        credit: Option<RichText>,
    },
    /// A block quotation, corresponding to the HTML tag <blockquote> with custom attribute "expandable".
    #[serde(rename = "expandable_blockquote")]
    ExpandableBlockquote {
        /// Content of the block
        blocks: Vec<RichBlock>,
        /// Optional. Credit of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        credit: Option<RichText>,
    },
    /// A quotation with centered text, loosely corresponding to the HTML tag <aside>.
    #[serde(rename = "pullquote")]
    Pullquote {
        /// Text of the block
        text: RichText,
        /// Optional. Credit of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        credit: Option<RichText>,
    },
    /// A collage, corresponding to the custom HTML tag <tg-collage>.
    #[serde(rename = "collage")]
    Collage {
        /// Elements of the collage
        blocks: Vec<RichBlock>,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A slideshow, corresponding to the custom HTML tag <tg-slideshow>.
    #[serde(rename = "slideshow")]
    Slideshow {
        /// Elements of the slideshow
        blocks: Vec<RichBlock>,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A table, corresponding to the HTML tag <table>.
    #[serde(rename = "table")]
    Table {
        /// Cells of the table
        cells: Vec<Vec<RichBlockTableCell>>,
        /// Optional. True, if the table has borders
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_bordered: Option<bool>,
        /// Optional. True, if the table is striped
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_striped: Option<bool>,
        /// Optional. True, if table cells have smaller indents
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_compact: Option<bool>,
        /// Optional. Caption of the table
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichText>,
    },
    /// An expandable block for details disclosure, corresponding to the HTML tag <details>.
    #[serde(rename = "details")]
    Details {
        /// Always shown summary of the block
        summary: RichText,
        /// Content of the block
        blocks: Vec<RichBlock>,
        /// Optional. True, if the content of the block is visible by default
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_open: Option<bool>,
    },
    /// A block with a map, corresponding to the custom HTML tag <tg-map>.
    #[serde(rename = "map")]
    Map {
        /// Location of the center of the map
        location: Location,
        /// Map zoom level
        zoom: i64,
        /// Expected width of the map
        width: i64,
        /// Expected height of the map
        height: i64,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block containing a list of buttons that are shown in one row, corresponding to the custom HTML tag
    /// <tg-button-row>.
    #[serde(rename = "buttons")]
    Buttons {
        /// The buttons
        buttons: Vec<RichMessageButton>,
        /// Optional. Horizontal alignment of the buttons. Currently, must be one of "left", "center", or
        /// "right".
        #[serde(default, skip_serializing_if = "Option::is_none")]
        align: Option<String>,
    },
    /// A block with an animation, corresponding to the HTML tag <video>.
    #[serde(rename = "animation")]
    Animation {
        /// The animation
        animation: Animation,
        /// Optional. True, if the media preview is covered by a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block with a music file, corresponding to the HTML tag <audio>.
    #[serde(rename = "audio")]
    Audio {
        /// The audio
        audio: Box<Audio>,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block with a general file, corresponding to the custom HTML tag <tg-document>.
    #[serde(rename = "document")]
    Document {
        /// The document
        document: Document,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block with a photo, corresponding to the HTML tag <img>.
    #[serde(rename = "photo")]
    Photo {
        /// Available sizes of the photo
        photo: Vec<PhotoSize>,
        /// Optional. True, if the media preview is covered by a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block with a video, corresponding to the HTML tag <video>.
    #[serde(rename = "video")]
    Video {
        /// The video
        video: Box<Video>,
        /// Optional. True, if the media preview is covered by a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block with a voice note, corresponding to the HTML tag <audio>.
    #[serde(rename = "voice_note")]
    VoiceNote {
        /// The voice note
        voice_note: Voice,
        /// Optional. Caption of the block
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<RichBlockCaption>,
    },
    /// A block with a "Thinking..." placeholder, corresponding to the custom HTML tag <tg-thinking>. The
    /// block may be used only in sendRichMessageDraft, therefore it can't be received in messages. See
    /// https://t.me/addemoji/AIActions for examples of custom emoji that are recommended for usage in the
    /// block.
    #[serde(rename = "thinking")]
    Thinking {
        /// Text of the block. See https://t.me/addemoji/AIActions for examples of custom emoji that are
        /// recommended for usage in the block.
        text: RichText,
    },
}

/// A block with an anchor, corresponding to the HTML tag <a> with the attribute name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockAnchor {
    /// Type of the block, always "anchor"
    #[serde(rename = "type")]
    pub type_: String,
    /// The name of the anchor
    pub name: String,
}

impl RichBlockAnchor {
    /// Creates a `RichBlockAnchor` with its required fields set.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            type_: "anchor".to_owned(),
            name: name.into(),
        }
    }
}

impl From<RichBlockAnchor> for RichBlock {
    fn from(value: RichBlockAnchor) -> Self {
        RichBlock::Anchor { name: value.name }
    }
}

/// A block with an animation, corresponding to the HTML tag <video>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockAnimation {
    /// Type of the block, always "animation"
    #[serde(rename = "type")]
    pub type_: String,
    /// The animation
    pub animation: Animation,
    /// Optional. True, if the media preview is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl RichBlockAnimation {
    /// Creates a `RichBlockAnimation` with its required fields set.
    pub fn new(animation: Animation) -> Self {
        Self {
            type_: "animation".to_owned(),
            animation,
            has_spoiler: None,
            caption: None,
        }
    }
}

impl From<RichBlockAnimation> for RichBlock {
    fn from(value: RichBlockAnimation) -> Self {
        RichBlock::Animation {
            animation: value.animation,
            has_spoiler: value.has_spoiler,
            caption: value.caption,
        }
    }
}

/// A block with a music file, corresponding to the HTML tag <audio>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockAudio {
    /// Type of the block, always "audio"
    #[serde(rename = "type")]
    pub type_: String,
    /// The audio
    pub audio: Box<Audio>,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl RichBlockAudio {
    /// Creates a `RichBlockAudio` with its required fields set.
    pub fn new(audio: Audio) -> Self {
        Self {
            type_: "audio".to_owned(),
            audio: Box::new(audio),
            caption: None,
        }
    }
}

impl From<RichBlockAudio> for RichBlock {
    fn from(value: RichBlockAudio) -> Self {
        RichBlock::Audio {
            audio: value.audio,
            caption: value.caption,
        }
    }
}

/// A block quotation, corresponding to the HTML tag <blockquote>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockBlockQuotation {
    /// Type of the block, always "blockquote"
    #[serde(rename = "type")]
    pub type_: String,
    /// Content of the block
    pub blocks: Vec<RichBlock>,
    /// Optional. Credit of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

impl RichBlockBlockQuotation {
    /// Creates a `RichBlockBlockQuotation` with its required fields set.
    pub fn new(blocks: Vec<RichBlock>) -> Self {
        Self {
            type_: "blockquote".to_owned(),
            blocks,
            credit: None,
        }
    }
}

impl From<RichBlockBlockQuotation> for RichBlock {
    fn from(value: RichBlockBlockQuotation) -> Self {
        RichBlock::Blockquote {
            blocks: value.blocks,
            credit: value.credit,
        }
    }
}

/// A block containing a list of buttons that are shown in one row, corresponding to the custom HTML tag
/// <tg-button-row>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockButtons {
    /// Type of the block, always "buttons"
    #[serde(rename = "type")]
    pub type_: String,
    /// The buttons
    pub buttons: Vec<RichMessageButton>,
    /// Optional. Horizontal alignment of the buttons. Currently, must be one of "left", "center", or
    /// "right".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<String>,
}

impl RichBlockButtons {
    /// Creates a `RichBlockButtons` with its required fields set.
    pub fn new(buttons: Vec<RichMessageButton>) -> Self {
        Self {
            type_: "buttons".to_owned(),
            buttons,
            align: None,
        }
    }
}

impl From<RichBlockButtons> for RichBlock {
    fn from(value: RichBlockButtons) -> Self {
        RichBlock::Buttons {
            buttons: value.buttons,
            align: value.align,
        }
    }
}

/// Caption of a rich formatted block.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockCaption {
    /// Block caption
    pub text: RichText,
    /// Optional. Block credit which corresponds to the HTML tag <cite>
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

impl RichBlockCaption {
    /// Creates a `RichBlockCaption` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self { text, credit: None }
    }
}

/// A collage, corresponding to the custom HTML tag <tg-collage>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockCollage {
    /// Type of the block, always "collage"
    #[serde(rename = "type")]
    pub type_: String,
    /// Elements of the collage
    pub blocks: Vec<RichBlock>,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl RichBlockCollage {
    /// Creates a `RichBlockCollage` with its required fields set.
    pub fn new(blocks: Vec<RichBlock>) -> Self {
        Self {
            type_: "collage".to_owned(),
            blocks,
            caption: None,
        }
    }
}

impl From<RichBlockCollage> for RichBlock {
    fn from(value: RichBlockCollage) -> Self {
        RichBlock::Collage {
            blocks: value.blocks,
            caption: value.caption,
        }
    }
}

/// An expandable block for details disclosure, corresponding to the HTML tag <details>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockDetails {
    /// Type of the block, always "details"
    #[serde(rename = "type")]
    pub type_: String,
    /// Always shown summary of the block
    pub summary: RichText,
    /// Content of the block
    pub blocks: Vec<RichBlock>,
    /// Optional. True, if the content of the block is visible by default
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_open: Option<bool>,
}

impl RichBlockDetails {
    /// Creates a `RichBlockDetails` with its required fields set.
    pub fn new(summary: RichText, blocks: Vec<RichBlock>) -> Self {
        Self {
            type_: "details".to_owned(),
            summary,
            blocks,
            is_open: None,
        }
    }
}

impl From<RichBlockDetails> for RichBlock {
    fn from(value: RichBlockDetails) -> Self {
        RichBlock::Details {
            summary: value.summary,
            blocks: value.blocks,
            is_open: value.is_open,
        }
    }
}

/// A divider, corresponding to the HTML tag <hr/>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockDivider {
    /// Type of the block, always "divider"
    #[serde(rename = "type")]
    pub type_: String,
}

impl RichBlockDivider {
    /// Creates a `RichBlockDivider` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "divider".to_owned(),
        }
    }
}

impl From<RichBlockDivider> for RichBlock {
    fn from(_value: RichBlockDivider) -> Self {
        RichBlock::Divider {}
    }
}

/// A block with a general file, corresponding to the custom HTML tag <tg-document>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockDocument {
    /// Type of the block, always "document"
    #[serde(rename = "type")]
    pub type_: String,
    /// The document
    pub document: Document,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl RichBlockDocument {
    /// Creates a `RichBlockDocument` with its required fields set.
    pub fn new(document: Document) -> Self {
        Self {
            type_: "document".to_owned(),
            document,
            caption: None,
        }
    }
}

impl From<RichBlockDocument> for RichBlock {
    fn from(value: RichBlockDocument) -> Self {
        RichBlock::Document {
            document: value.document,
            caption: value.caption,
        }
    }
}

/// A block quotation, corresponding to the HTML tag <blockquote> with custom attribute "expandable".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockExpandableBlockQuotation {
    /// Type of the block, always "expandable_blockquote"
    #[serde(rename = "type")]
    pub type_: String,
    /// Content of the block
    pub blocks: Vec<RichBlock>,
    /// Optional. Credit of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

impl RichBlockExpandableBlockQuotation {
    /// Creates a `RichBlockExpandableBlockQuotation` with its required fields set.
    pub fn new(blocks: Vec<RichBlock>) -> Self {
        Self {
            type_: "expandable_blockquote".to_owned(),
            blocks,
            credit: None,
        }
    }
}

impl From<RichBlockExpandableBlockQuotation> for RichBlock {
    fn from(value: RichBlockExpandableBlockQuotation) -> Self {
        RichBlock::ExpandableBlockquote {
            blocks: value.blocks,
            credit: value.credit,
        }
    }
}

/// A footer, corresponding to the HTML tag <footer>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockFooter {
    /// Type of the block, always "footer"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the block
    pub text: RichText,
}

impl RichBlockFooter {
    /// Creates a `RichBlockFooter` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "footer".to_owned(),
            text,
        }
    }
}

impl From<RichBlockFooter> for RichBlock {
    fn from(value: RichBlockFooter) -> Self {
        RichBlock::Footer { text: value.text }
    }
}

/// A list of blocks, corresponding to the HTML tag <ul> or <ol> with multiple nested tags <li>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockList {
    /// Type of the block, always "list"
    #[serde(rename = "type")]
    pub type_: String,
    /// Items of the list
    pub items: Vec<RichBlockListItem>,
}

impl RichBlockList {
    /// Creates a `RichBlockList` with its required fields set.
    pub fn new(items: Vec<RichBlockListItem>) -> Self {
        Self {
            type_: "list".to_owned(),
            items,
        }
    }
}

impl From<RichBlockList> for RichBlock {
    fn from(value: RichBlockList) -> Self {
        RichBlock::List { items: value.items }
    }
}

/// An item of a list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockListItem {
    /// Label of the item
    pub label: String,
    /// The content of the item
    pub blocks: Vec<RichBlock>,
    /// Optional. True, if the item has a checkbox
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_checkbox: Option<bool>,
    /// Optional. True, if the item has a checked checkbox
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_checked: Option<bool>,
    /// Optional. For ordered lists, the numeric value of the item label
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<i64>,
    /// Optional. For ordered lists, the type of the item label; must be one of "a" for lowercase letters,
    /// "A" for uppercase letters, "i" for lowercase Roman numerals, "I" for uppercase Roman numerals, or
    /// "1" for decimal numbers
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "type")]
    pub type_: Option<String>,
}

impl RichBlockListItem {
    /// Creates a `RichBlockListItem` with its required fields set.
    pub fn new(label: impl Into<String>, blocks: Vec<RichBlock>) -> Self {
        Self {
            label: label.into(),
            blocks,
            has_checkbox: None,
            is_checked: None,
            value: None,
            type_: Some("one".to_owned()),
        }
    }
}

/// A block with a map, corresponding to the custom HTML tag <tg-map>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockMap {
    /// Type of the block, always "map"
    #[serde(rename = "type")]
    pub type_: String,
    /// Location of the center of the map
    pub location: Location,
    /// Map zoom level
    pub zoom: i64,
    /// Expected width of the map
    pub width: i64,
    /// Expected height of the map
    pub height: i64,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl RichBlockMap {
    /// Creates a `RichBlockMap` with its required fields set.
    pub fn new(location: Location, zoom: i64, width: i64, height: i64) -> Self {
        Self {
            type_: "map".to_owned(),
            location,
            zoom,
            width,
            height,
            caption: None,
        }
    }
}

impl From<RichBlockMap> for RichBlock {
    fn from(value: RichBlockMap) -> Self {
        RichBlock::Map {
            location: value.location,
            zoom: value.zoom,
            width: value.width,
            height: value.height,
            caption: value.caption,
        }
    }
}

/// A block with a mathematical expression in LaTeX format, corresponding to the custom HTML tag
/// <tg-math-block>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockMathematicalExpression {
    /// Type of the block, always "mathematical_expression"
    #[serde(rename = "type")]
    pub type_: String,
    /// The mathematical expression in LaTeX format
    pub expression: String,
}

impl RichBlockMathematicalExpression {
    /// Creates a `RichBlockMathematicalExpression` with its required fields set.
    pub fn new(expression: impl Into<String>) -> Self {
        Self {
            type_: "mathematical_expression".to_owned(),
            expression: expression.into(),
        }
    }
}

impl From<RichBlockMathematicalExpression> for RichBlock {
    fn from(value: RichBlockMathematicalExpression) -> Self {
        RichBlock::MathematicalExpression {
            expression: value.expression,
        }
    }
}

/// A text paragraph, corresponding to the HTML tag <p>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockParagraph {
    /// Type of the block, always "paragraph"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the block
    pub text: RichText,
}

impl RichBlockParagraph {
    /// Creates a `RichBlockParagraph` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "paragraph".to_owned(),
            text,
        }
    }
}

impl From<RichBlockParagraph> for RichBlock {
    fn from(value: RichBlockParagraph) -> Self {
        RichBlock::Paragraph { text: value.text }
    }
}

/// A block with a photo, corresponding to the HTML tag <img>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockPhoto {
    /// Type of the block, always "photo"
    #[serde(rename = "type")]
    pub type_: String,
    /// Available sizes of the photo
    pub photo: Vec<PhotoSize>,
    /// Optional. True, if the media preview is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl RichBlockPhoto {
    /// Creates a `RichBlockPhoto` with its required fields set.
    pub fn new(photo: Vec<PhotoSize>) -> Self {
        Self {
            type_: "photo".to_owned(),
            photo,
            has_spoiler: None,
            caption: None,
        }
    }
}

impl From<RichBlockPhoto> for RichBlock {
    fn from(value: RichBlockPhoto) -> Self {
        RichBlock::Photo {
            photo: value.photo,
            has_spoiler: value.has_spoiler,
            caption: value.caption,
        }
    }
}

/// A preformatted text block, corresponding to the nested HTML tags <pre> and <code>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockPreformatted {
    /// Type of the block, always "pre"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the block
    pub text: RichText,
    /// Optional. The programming language of the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl RichBlockPreformatted {
    /// Creates a `RichBlockPreformatted` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "pre".to_owned(),
            text,
            language: None,
        }
    }
}

impl From<RichBlockPreformatted> for RichBlock {
    fn from(value: RichBlockPreformatted) -> Self {
        RichBlock::Pre {
            text: value.text,
            language: value.language,
        }
    }
}

/// A quotation with centered text, loosely corresponding to the HTML tag <aside>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockPullQuotation {
    /// Type of the block, always "pullquote"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the block
    pub text: RichText,
    /// Optional. Credit of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

impl RichBlockPullQuotation {
    /// Creates a `RichBlockPullQuotation` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "pullquote".to_owned(),
            text,
            credit: None,
        }
    }
}

impl From<RichBlockPullQuotation> for RichBlock {
    fn from(value: RichBlockPullQuotation) -> Self {
        RichBlock::Pullquote {
            text: value.text,
            credit: value.credit,
        }
    }
}

/// A section heading, corresponding to the HTML tags <h1>, <h2>, <h3>, <h4>, <h5>, or <h6>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockSectionHeading {
    /// Type of the block, always "heading"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the block
    pub text: RichText,
    /// Relative size of the text font; 1-6, 1 is the largest, 6 is the smallest
    pub size: i64,
}

impl RichBlockSectionHeading {
    /// Creates a `RichBlockSectionHeading` with its required fields set.
    pub fn new(text: RichText, size: i64) -> Self {
        Self {
            type_: "heading".to_owned(),
            text,
            size,
        }
    }
}

impl From<RichBlockSectionHeading> for RichBlock {
    fn from(value: RichBlockSectionHeading) -> Self {
        RichBlock::Heading {
            text: value.text,
            size: value.size,
        }
    }
}

/// A slideshow, corresponding to the custom HTML tag <tg-slideshow>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockSlideshow {
    /// Type of the block, always "slideshow"
    #[serde(rename = "type")]
    pub type_: String,
    /// Elements of the slideshow
    pub blocks: Vec<RichBlock>,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl RichBlockSlideshow {
    /// Creates a `RichBlockSlideshow` with its required fields set.
    pub fn new(blocks: Vec<RichBlock>) -> Self {
        Self {
            type_: "slideshow".to_owned(),
            blocks,
            caption: None,
        }
    }
}

impl From<RichBlockSlideshow> for RichBlock {
    fn from(value: RichBlockSlideshow) -> Self {
        RichBlock::Slideshow {
            blocks: value.blocks,
            caption: value.caption,
        }
    }
}

/// A table, corresponding to the HTML tag <table>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockTable {
    /// Type of the block, always "table"
    #[serde(rename = "type")]
    pub type_: String,
    /// Cells of the table
    pub cells: Vec<Vec<RichBlockTableCell>>,
    /// Optional. True, if the table has borders
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_bordered: Option<bool>,
    /// Optional. True, if the table is striped
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_striped: Option<bool>,
    /// Optional. True, if table cells have smaller indents
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_compact: Option<bool>,
    /// Optional. Caption of the table
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichText>,
}

impl RichBlockTable {
    /// Creates a `RichBlockTable` with its required fields set.
    pub fn new(cells: Vec<Vec<RichBlockTableCell>>) -> Self {
        Self {
            type_: "table".to_owned(),
            cells,
            is_bordered: None,
            is_striped: None,
            is_compact: None,
            caption: None,
        }
    }
}

impl From<RichBlockTable> for RichBlock {
    fn from(value: RichBlockTable) -> Self {
        RichBlock::Table {
            cells: value.cells,
            is_bordered: value.is_bordered,
            is_striped: value.is_striped,
            is_compact: value.is_compact,
            caption: value.caption,
        }
    }
}

/// Cell in a table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockTableCell {
    /// Optional. Text in the cell. If omitted, then the cell is invisible.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<RichText>,
    /// Optional. True, if the cell is a header cell
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_header: Option<bool>,
    /// Optional. The number of columns the cell spans if it is bigger than 1
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colspan: Option<i64>,
    /// Optional. The number of rows the cell spans if it is bigger than 1
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rowspan: Option<i64>,
    /// Horizontal cell content alignment. Currently, must be one of "left", "center", or "right".
    pub align: String,
    /// Vertical cell content alignment. Currently, must be one of "top", "middle", or "bottom".
    pub valign: String,
}

impl RichBlockTableCell {
    /// Creates a `RichBlockTableCell` with its required fields set.
    pub fn new(align: impl Into<String>, valign: impl Into<String>) -> Self {
        Self {
            text: None,
            is_header: None,
            colspan: None,
            rowspan: None,
            align: align.into(),
            valign: valign.into(),
        }
    }
}

/// A block with a "Thinking..." placeholder, corresponding to the custom HTML tag <tg-thinking>. The
/// block may be used only in sendRichMessageDraft, therefore it can't be received in messages. See
/// https://t.me/addemoji/AIActions for examples of custom emoji that are recommended for usage in the
/// block.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockThinking {
    /// Type of the block, always "thinking"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the block. See https://t.me/addemoji/AIActions for examples of custom emoji that are
    /// recommended for usage in the block.
    pub text: RichText,
}

impl RichBlockThinking {
    /// Creates a `RichBlockThinking` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "thinking".to_owned(),
            text,
        }
    }
}

impl From<RichBlockThinking> for RichBlock {
    fn from(value: RichBlockThinking) -> Self {
        RichBlock::Thinking { text: value.text }
    }
}

/// A block with a video, corresponding to the HTML tag <video>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockVideo {
    /// Type of the block, always "video"
    #[serde(rename = "type")]
    pub type_: String,
    /// The video
    pub video: Box<Video>,
    /// Optional. True, if the media preview is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl RichBlockVideo {
    /// Creates a `RichBlockVideo` with its required fields set.
    pub fn new(video: Video) -> Self {
        Self {
            type_: "video".to_owned(),
            video: Box::new(video),
            has_spoiler: None,
            caption: None,
        }
    }
}

impl From<RichBlockVideo> for RichBlock {
    fn from(value: RichBlockVideo) -> Self {
        RichBlock::Video {
            video: value.video,
            has_spoiler: value.has_spoiler,
            caption: value.caption,
        }
    }
}

/// A block with a voice note, corresponding to the HTML tag <audio>.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichBlockVoiceNote {
    /// Type of the block, always "voice_note"
    #[serde(rename = "type")]
    pub type_: String,
    /// The voice note
    pub voice_note: Voice,
    /// Optional. Caption of the block
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl RichBlockVoiceNote {
    /// Creates a `RichBlockVoiceNote` with its required fields set.
    pub fn new(voice_note: Voice) -> Self {
        Self {
            type_: "voice_note".to_owned(),
            voice_note,
            caption: None,
        }
    }
}

impl From<RichBlockVoiceNote> for RichBlock {
    fn from(value: RichBlockVoiceNote) -> Self {
        RichBlock::VoiceNote {
            voice_note: value.voice_note,
            caption: value.caption,
        }
    }
}

/// Rich formatted message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichMessage {
    /// Content of the message
    pub blocks: Vec<RichBlock>,
    /// Optional. True, if the rich message must be shown right-to-left
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_rtl: Option<bool>,
}

impl RichMessage {
    /// Creates a `RichMessage` with its required fields set.
    pub fn new(blocks: Vec<RichBlock>) -> Self {
        Self {
            blocks,
            is_rtl: None,
        }
    }
}

/// This object represents a button in a RichMessage. Exactly one of the fields other than text and
/// style must be used to specify the type of the button.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichMessageButton {
    /// Text of the button. May contain only plain text, RichTextCustomEmoji and RichTextDateTime entities.
    pub text: Box<RichText>,
    /// Optional. Style of the button. Must be one of "danger", "success", "primary", or "link" (the button
    /// is shown as a regular link without borders). Apps may use theme-specific colors for the button
    /// background and text based on the style. The style "link" is allowed only for callback buttons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Optional. HTTP or tg:// URL to be opened when the button is pressed. Links tg://user?id=<user_id>
    /// can be used to mention a user by their identifier without using a username, if this is allowed by
    /// their privacy settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional. Data to be sent in a callback query to the bot when the button is pressed, 1-64 bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_data: Option<String>,
    /// Optional. Description of the Web App that will be launched when the user presses the button. The Web
    /// App will be able to send an arbitrary message on behalf of the user using the method
    /// answerWebAppQuery. Available only in private chats between a user and the bot. Not supported for
    /// messages sent on behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app: Option<WebAppInfo>,
    /// Optional. An HTTPS URL used to automatically authorize the user. Can be used as a replacement for
    /// the Telegram Login Widget. Not supported for ephemeral messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_url: Option<LoginUrl>,
    /// Optional. If set, pressing the button will prompt the user to select one of their chats, open that
    /// chat and insert the bot's username and the specified inline query in the input field. May be empty,
    /// in which case just the bot's username will be inserted. Not supported for messages sent in channel
    /// direct messages chats and on behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query: Option<String>,
    /// Optional. If set, pressing the button will insert the bot's username and the specified inline query
    /// in the current chat's input field. May be empty, in which case only the bot's username will be
    /// inserted. Not supported in channels and for messages sent in channel direct messages chats and on
    /// behalf of a business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_current_chat: Option<String>,
    /// Optional. If set, pressing the button will prompt the user to select one of their chats of the
    /// specified type, open that chat and insert the bot's username and the specified inline query in the
    /// input field. Not supported for messages sent in channel direct messages chats and on behalf of a
    /// business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_chosen_chat: Option<SwitchInlineQueryChosenChat>,
    /// Optional. A button that copies the specified text to the clipboard
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_text: Option<CopyTextButton>,
    /// Optional. If set, then the button is disabled and does nothing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<DisabledButton>,
}

impl RichMessageButton {
    /// Creates a `RichMessageButton` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            text: Box::new(text),
            style: None,
            url: None,
            callback_data: None,
            web_app: None,
            login_url: None,
            switch_inline_query: None,
            switch_inline_query_current_chat: None,
            switch_inline_query_chosen_chat: None,
            copy_text: None,
            disabled: None,
        }
    }
}

/// An anchor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextAnchor {
    /// Type of the rich text, always "anchor"
    #[serde(rename = "type")]
    pub type_: String,
    /// The name of the anchor
    pub name: String,
}

impl RichTextAnchor {
    /// Creates a `RichTextAnchor` with its required fields set.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            type_: "anchor".to_owned(),
            name: name.into(),
        }
    }
}

/// A link to an anchor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextAnchorLink {
    /// Type of the rich text, always "anchor_link"
    #[serde(rename = "type")]
    pub type_: String,
    /// The link text
    pub text: Box<RichText>,
    /// The name of the anchor. If the name is empty, then the link brings back to the top of the message.
    pub anchor_name: String,
}

impl RichTextAnchorLink {
    /// Creates a `RichTextAnchorLink` with its required fields set.
    pub fn new(text: RichText, anchor_name: impl Into<String>) -> Self {
        Self {
            type_: "anchor_link".to_owned(),
            text: Box::new(text),
            anchor_name: anchor_name.into(),
        }
    }
}

/// A text with a bank card number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextBankCardNumber {
    /// Type of the rich text, always "bank_card_number"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
    /// The bank card number
    pub bank_card_number: String,
}

impl RichTextBankCardNumber {
    /// Creates a `RichTextBankCardNumber` with its required fields set.
    pub fn new(text: RichText, bank_card_number: impl Into<String>) -> Self {
        Self {
            type_: "bank_card_number".to_owned(),
            text: Box::new(text),
            bank_card_number: bank_card_number.into(),
        }
    }
}

/// A bold text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextBold {
    /// Type of the rich text, always "bold"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
}

impl RichTextBold {
    /// Creates a `RichTextBold` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "bold".to_owned(),
            text: Box::new(text),
        }
    }
}

/// A bot command.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextBotCommand {
    /// Type of the rich text, always "bot_command"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
    /// The bot command
    pub bot_command: String,
}

impl RichTextBotCommand {
    /// Creates a `RichTextBotCommand` with its required fields set.
    pub fn new(text: RichText, bot_command: impl Into<String>) -> Self {
        Self {
            type_: "bot_command".to_owned(),
            text: Box::new(text),
            bot_command: bot_command.into(),
        }
    }
}

/// A button.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextButton {
    /// Type of the rich text, always "button"
    #[serde(rename = "type")]
    pub type_: String,
    /// The button
    pub button: Box<RichMessageButton>,
}

impl RichTextButton {
    /// Creates a `RichTextButton` with its required fields set.
    pub fn new(button: RichMessageButton) -> Self {
        Self {
            type_: "button".to_owned(),
            button: Box::new(button),
        }
    }
}

/// A cashtag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextCashtag {
    /// Type of the rich text, always "cashtag"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
    /// The cashtag
    pub cashtag: String,
}

impl RichTextCashtag {
    /// Creates a `RichTextCashtag` with its required fields set.
    pub fn new(text: RichText, cashtag: impl Into<String>) -> Self {
        Self {
            type_: "cashtag".to_owned(),
            text: Box::new(text),
            cashtag: cashtag.into(),
        }
    }
}

/// A monowidth text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextCode {
    /// Type of the rich text, always "code"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
}

impl RichTextCode {
    /// Creates a `RichTextCode` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "code".to_owned(),
            text: Box::new(text),
        }
    }
}

/// A custom emoji.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextCustomEmoji {
    /// Type of the rich text, always "custom_emoji"
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique identifier of the custom emoji. Use getCustomEmojiStickers to get full information about the
    /// sticker.
    pub custom_emoji_id: String,
    /// Alternative emoji for the custom emoji
    pub alternative_text: String,
}

impl RichTextCustomEmoji {
    /// Creates a `RichTextCustomEmoji` with its required fields set.
    pub fn new(custom_emoji_id: impl Into<String>, alternative_text: impl Into<String>) -> Self {
        Self {
            type_: "custom_emoji".to_owned(),
            custom_emoji_id: custom_emoji_id.into(),
            alternative_text: alternative_text.into(),
        }
    }
}

/// Formatted date and time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextDateTime {
    /// Type of the rich text, always "date_time"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
    /// The Unix time associated with the entity
    pub unix_time: i64,
    /// The string that defines the formatting of the date and time. See date-time entity formatting for
    /// more details.
    pub date_time_format: String,
}

impl RichTextDateTime {
    /// Creates a `RichTextDateTime` with its required fields set.
    pub fn new(text: RichText, unix_time: i64, date_time_format: impl Into<String>) -> Self {
        Self {
            type_: "date_time".to_owned(),
            text: Box::new(text),
            unix_time,
            date_time_format: date_time_format.into(),
        }
    }
}

/// A text with an email address.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextEmailAddress {
    /// Type of the rich text, always "email_address"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
    /// The email address
    pub email_address: String,
}

impl RichTextEmailAddress {
    /// Creates a `RichTextEmailAddress` with its required fields set.
    pub fn new(text: RichText, email_address: impl Into<String>) -> Self {
        Self {
            type_: "email_address".to_owned(),
            text: Box::new(text),
            email_address: email_address.into(),
        }
    }
}

/// A hashtag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextHashtag {
    /// Type of the rich text, always "hashtag"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
    /// The hashtag
    pub hashtag: String,
}

impl RichTextHashtag {
    /// Creates a `RichTextHashtag` with its required fields set.
    pub fn new(text: RichText, hashtag: impl Into<String>) -> Self {
        Self {
            type_: "hashtag".to_owned(),
            text: Box::new(text),
            hashtag: hashtag.into(),
        }
    }
}

/// An italicized text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextItalic {
    /// Type of the rich text, always "italic"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
}

impl RichTextItalic {
    /// Creates a `RichTextItalic` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "italic".to_owned(),
            text: Box::new(text),
        }
    }
}

/// A marked text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextMarked {
    /// Type of the rich text, always "marked"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
}

impl RichTextMarked {
    /// Creates a `RichTextMarked` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "marked".to_owned(),
            text: Box::new(text),
        }
    }
}

/// A mathematical expression.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextMathematicalExpression {
    /// Type of the rich text, always "mathematical_expression"
    #[serde(rename = "type")]
    pub type_: String,
    /// The expression in LaTeX format
    pub expression: String,
}

impl RichTextMathematicalExpression {
    /// Creates a `RichTextMathematicalExpression` with its required fields set.
    pub fn new(expression: impl Into<String>) -> Self {
        Self {
            type_: "mathematical_expression".to_owned(),
            expression: expression.into(),
        }
    }
}

/// A mention by a username.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextMention {
    /// Type of the rich text, always "mention"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
    /// The username
    pub username: String,
}

impl RichTextMention {
    /// Creates a `RichTextMention` with its required fields set.
    pub fn new(text: RichText, username: impl Into<String>) -> Self {
        Self {
            type_: "mention".to_owned(),
            text: Box::new(text),
            username: username.into(),
        }
    }
}

/// A text with a phone number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextPhoneNumber {
    /// Type of the rich text, always "phone_number"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
    /// The phone number
    pub phone_number: String,
}

impl RichTextPhoneNumber {
    /// Creates a `RichTextPhoneNumber` with its required fields set.
    pub fn new(text: RichText, phone_number: impl Into<String>) -> Self {
        Self {
            type_: "phone_number".to_owned(),
            text: Box::new(text),
            phone_number: phone_number.into(),
        }
    }
}

/// A reference.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextReference {
    /// Type of the rich text, always "reference"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the reference
    pub text: Box<RichText>,
    /// The name of the reference
    pub name: String,
}

impl RichTextReference {
    /// Creates a `RichTextReference` with its required fields set.
    pub fn new(text: RichText, name: impl Into<String>) -> Self {
        Self {
            type_: "reference".to_owned(),
            text: Box::new(text),
            name: name.into(),
        }
    }
}

/// A link to a reference.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextReferenceLink {
    /// Type of the rich text, always "reference_link"
    #[serde(rename = "type")]
    pub type_: String,
    /// The link text
    pub text: Box<RichText>,
    /// The name of the reference
    pub reference_name: String,
}

impl RichTextReferenceLink {
    /// Creates a `RichTextReferenceLink` with its required fields set.
    pub fn new(text: RichText, reference_name: impl Into<String>) -> Self {
        Self {
            type_: "reference_link".to_owned(),
            text: Box::new(text),
            reference_name: reference_name.into(),
        }
    }
}

/// A text covered by a spoiler.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextSpoiler {
    /// Type of the rich text, always "spoiler"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
}

impl RichTextSpoiler {
    /// Creates a `RichTextSpoiler` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "spoiler".to_owned(),
            text: Box::new(text),
        }
    }
}

/// A strikethrough text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextStrikethrough {
    /// Type of the rich text, always "strikethrough"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
}

impl RichTextStrikethrough {
    /// Creates a `RichTextStrikethrough` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "strikethrough".to_owned(),
            text: Box::new(text),
        }
    }
}

/// A subscript text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextSubscript {
    /// Type of the rich text, always "subscript"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
}

impl RichTextSubscript {
    /// Creates a `RichTextSubscript` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "subscript".to_owned(),
            text: Box::new(text),
        }
    }
}

/// A superscript text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextSuperscript {
    /// Type of the rich text, always "superscript"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
}

impl RichTextSuperscript {
    /// Creates a `RichTextSuperscript` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "superscript".to_owned(),
            text: Box::new(text),
        }
    }
}

/// A mention of a Telegram user by their identifier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextTextMention {
    /// Type of the rich text, always "text_mention"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
    /// The mentioned user
    pub user: User,
}

impl RichTextTextMention {
    /// Creates a `RichTextTextMention` with its required fields set.
    pub fn new(text: RichText, user: User) -> Self {
        Self {
            type_: "text_mention".to_owned(),
            text: Box::new(text),
            user,
        }
    }
}

/// An address in the TON blockchain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextTonAddress {
    /// Type of the rich text, always "ton_address"
    #[serde(rename = "type")]
    pub type_: String,
    /// Text of the address
    pub text: Box<RichText>,
    /// The address
    pub address: String,
}

impl RichTextTonAddress {
    /// Creates a `RichTextTonAddress` with its required fields set.
    pub fn new(text: RichText, address: impl Into<String>) -> Self {
        Self {
            type_: "ton_address".to_owned(),
            text: Box::new(text),
            address: address.into(),
        }
    }
}

/// An underlined text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextUnderline {
    /// Type of the rich text, always "underline"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
}

impl RichTextUnderline {
    /// Creates a `RichTextUnderline` with its required fields set.
    pub fn new(text: RichText) -> Self {
        Self {
            type_: "underline".to_owned(),
            text: Box::new(text),
        }
    }
}

/// A text with a link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextUrl {
    /// Type of the rich text, always "url"
    #[serde(rename = "type")]
    pub type_: String,
    /// The text
    pub text: Box<RichText>,
    /// URL of the link
    pub url: String,
}

impl RichTextUrl {
    /// Creates a `RichTextUrl` with its required fields set.
    pub fn new(text: RichText, url: impl Into<String>) -> Self {
        Self {
            type_: "url".to_owned(),
            text: Box::new(text),
            url: url.into(),
        }
    }
}

/// Describes an inline message sent by a guest bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SentGuestMessage {
    /// Identifier of the sent inline message
    pub inline_message_id: String,
}

impl SentGuestMessage {
    /// Creates a `SentGuestMessage` with its required fields set.
    pub fn new(inline_message_id: impl Into<String>) -> Self {
        Self {
            inline_message_id: inline_message_id.into(),
        }
    }
}

/// Describes an inline message sent by a Web App on behalf of a user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SentWebAppMessage {
    /// Optional. Identifier of the sent inline message. Available only if there is an inline keyboard
    /// attached to the message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
}

impl SentWebAppMessage {
    /// Creates a `SentWebAppMessage` with its required fields set.
    pub fn new() -> Self {
        Self {
            inline_message_id: None,
        }
    }
}

/// This object contains information about a user that was shared with the bot using a
/// KeyboardButtonRequestUsers button.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedUser {
    /// Identifier of the shared user. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so 64-bit integers or double-precision float types are safe for storing these
    /// identifiers. The bot may not have access to the user and could be unable to use this identifier,
    /// unless the user is already known to the bot by some other means.
    pub user_id: i64,
    /// Optional. First name of the user, if the name was requested by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Optional. Last name of the user, if the name was requested by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional. Username of the user, if the username was requested by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Optional. Available sizes of the chat photo, if the photo was requested by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
}

impl SharedUser {
    /// Creates a `SharedUser` with its required fields set.
    pub fn new(user_id: i64) -> Self {
        Self {
            user_id,
            first_name: None,
            last_name: None,
            username: None,
            photo: None,
        }
    }
}

/// This object represents an incoming query from a forwarded message with a shared widget created by
/// the bot. Use answerWidgetQuery to answer the query. Each user can send at most 5 queries per 5
/// seconds to the bot from all its widgets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedWidgetQuery {
    /// Unique identifier for this query
    pub id: String,
    /// Sender
    pub from: User,
    /// Type of the query
    #[serde(rename = "type")]
    pub type_: WidgetQueryType,
    /// Data of the query, 1-64 bytes
    pub data: String,
    /// Unique identifier of the shared widget, which sent the query
    pub widget_id: String,
}

impl SharedWidgetQuery {
    /// Creates a `SharedWidgetQuery` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        from: User,
        type_: WidgetQueryType,
        data: impl Into<String>,
        widget_id: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            from,
            type_,
            data: data.into(),
            widget_id: widget_id.into(),
        }
    }
}

/// This object represents a shipping address.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShippingAddress {
    /// Two-letter ISO 3166-1 alpha-2 country code
    pub country_code: String,
    /// State, if applicable
    pub state: String,
    /// City
    pub city: String,
    /// First line for the address
    pub street_line1: String,
    /// Second line for the address
    pub street_line2: String,
    /// Address post code
    pub post_code: String,
}

impl ShippingAddress {
    /// Creates a `ShippingAddress` with its required fields set.
    pub fn new(
        country_code: impl Into<String>,
        state: impl Into<String>,
        city: impl Into<String>,
        street_line1: impl Into<String>,
        street_line2: impl Into<String>,
        post_code: impl Into<String>,
    ) -> Self {
        Self {
            country_code: country_code.into(),
            state: state.into(),
            city: city.into(),
            street_line1: street_line1.into(),
            street_line2: street_line2.into(),
            post_code: post_code.into(),
        }
    }
}

/// This object represents one shipping option.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShippingOption {
    /// Shipping option identifier
    pub id: String,
    /// Option title
    pub title: String,
    /// List of price portions
    pub prices: Vec<LabeledPrice>,
}

impl ShippingOption {
    /// Creates a `ShippingOption` with its required fields set.
    pub fn new(id: impl Into<String>, title: impl Into<String>, prices: Vec<LabeledPrice>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            prices,
        }
    }
}

/// This object contains information about an incoming shipping query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShippingQuery {
    /// Unique query identifier
    pub id: String,
    /// User who sent the query
    pub from: User,
    /// Bot-specified invoice payload
    pub invoice_payload: String,
    /// User specified shipping address
    pub shipping_address: ShippingAddress,
}

impl ShippingQuery {
    /// Creates a `ShippingQuery` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        from: User,
        invoice_payload: impl Into<String>,
        shipping_address: ShippingAddress,
    ) -> Self {
        Self {
            id: id.into(),
            from,
            invoice_payload: invoice_payload.into(),
            shipping_address,
        }
    }
}

/// Describes an amount of Telegram Stars.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StarAmount {
    /// Integer amount of Telegram Stars, rounded to 0; can be negative
    pub amount: i64,
    /// Optional. The number of 1/1000000000 shares of Telegram Stars; from -999999999 to 999999999; can be
    /// negative if and only if amount is non-positive
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nanostar_amount: Option<i64>,
}

impl StarAmount {
    /// Creates a `StarAmount` with its required fields set.
    pub fn new(amount: i64) -> Self {
        Self {
            amount,
            nanostar_amount: None,
        }
    }
}

/// Describes a Telegram Star transaction. Note that if the buyer initiates a chargeback with the
/// payment provider from whom they acquired Stars (e.g., Apple, Google) following this transaction, the
/// refunded Stars will be deducted from the bot's balance. This is outside of Telegram's control.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StarTransaction {
    /// Unique identifier of the transaction. Coincides with the identifier of the original transaction for
    /// refund transactions. Coincides with SuccessfulPayment.telegram_payment_charge_id for successful
    /// incoming payments from users.
    pub id: String,
    /// Integer amount of Telegram Stars transferred by the transaction
    pub amount: i64,
    /// Optional. The number of 1/1000000000 shares of Telegram Stars transferred by the transaction; from 0
    /// to 999999999
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nanostar_amount: Option<i64>,
    /// Date the transaction was created in Unix time
    pub date: i64,
    /// Optional. Source of an incoming transaction (e.g., a user purchasing goods or services, Fragment
    /// refunding a failed withdrawal). Only for incoming transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Box<TransactionPartner>>,
    /// Optional. Receiver of an outgoing transaction (e.g., a user for a purchase refund, Fragment for a
    /// withdrawal). Only for outgoing transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receiver: Option<Box<TransactionPartner>>,
}

impl StarTransaction {
    /// Creates a `StarTransaction` with its required fields set.
    pub fn new(id: impl Into<String>, amount: i64, date: i64) -> Self {
        Self {
            id: id.into(),
            amount,
            nanostar_amount: None,
            date,
            source: None,
            receiver: None,
        }
    }
}

/// Contains a list of Telegram Star transactions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StarTransactions {
    /// The list of transactions
    pub transactions: Vec<StarTransaction>,
}

impl StarTransactions {
    /// Creates a `StarTransactions` with its required fields set.
    pub fn new(transactions: Vec<StarTransaction>) -> Self {
        Self { transactions }
    }
}

/// This object represents a sticker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sticker {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots.
    /// Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Type of the sticker, currently one of "regular", "mask", "custom_emoji". The type of the sticker is
    /// independent from its format, which is determined by the fields is_animated and is_video.
    #[serde(rename = "type")]
    pub type_: String,
    /// Sticker width
    pub width: i64,
    /// Sticker height
    pub height: i64,
    /// True, if the sticker is animated
    pub is_animated: bool,
    /// True, if the sticker is a video sticker
    pub is_video: bool,
    /// Optional. Sticker thumbnail in the .WEBP or .JPG format
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
    /// Optional. Emoji associated with the sticker
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
    /// Optional. Name of the sticker set to which the sticker belongs
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_name: Option<String>,
    /// Optional. For premium regular stickers, premium animation for the sticker
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_animation: Option<File>,
    /// Optional. For mask stickers, the position where the mask should be placed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask_position: Option<MaskPosition>,
    /// Optional. For custom emoji stickers, unique identifier of the custom emoji
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_emoji_id: Option<String>,
    /// Optional. True, if the sticker must be repainted to a text color in messages, the color of the
    /// Telegram Premium badge in emoji status, white color on chat photos, or another appropriate color in
    /// other places
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_repainting: Option<bool>,
    /// Optional. File size in bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

impl Sticker {
    /// Creates a `Sticker` with its required fields set.
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        type_: impl Into<String>,
        width: i64,
        height: i64,
        is_animated: bool,
        is_video: bool,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            type_: type_.into(),
            width,
            height,
            is_animated,
            is_video,
            thumbnail: None,
            emoji: None,
            set_name: None,
            premium_animation: None,
            mask_position: None,
            custom_emoji_id: None,
            needs_repainting: None,
            file_size: None,
        }
    }
}

/// This object represents a sticker set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StickerSet {
    /// Sticker set name
    pub name: String,
    /// Sticker set title
    pub title: String,
    /// Type of stickers in the set, currently one of "regular", "mask", "custom_emoji"
    pub sticker_type: String,
    /// List of all set stickers
    pub stickers: Vec<Sticker>,
    /// Optional. Sticker set thumbnail in the .WEBP, .TGS, or .WEBM format
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
}

impl StickerSet {
    /// Creates a `StickerSet` with its required fields set.
    pub fn new(
        name: impl Into<String>,
        title: impl Into<String>,
        sticker_type: impl Into<String>,
        stickers: Vec<Sticker>,
    ) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            sticker_type: sticker_type.into(),
            stickers,
            thumbnail: None,
        }
    }
}

/// This object represents a story.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Story {
    /// Chat that posted the story
    pub chat: Chat,
    /// Unique identifier for the story in the chat
    pub id: i64,
}

impl Story {
    /// Creates a `Story` with its required fields set.
    pub fn new(chat: Chat, id: i64) -> Self {
        Self { chat, id }
    }
}

/// Describes a clickable area on a story media.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoryArea {
    /// Position of the area
    pub position: AreaPosition,
    /// Type of the area
    #[serde(rename = "type")]
    pub type_: StoryAreaType,
}

impl StoryArea {
    /// Creates a `StoryArea` with its required fields set.
    pub fn new(position: AreaPosition, type_: StoryAreaType) -> Self {
        Self { position, type_ }
    }
}

/// Describes the type of a clickable area on a story. Currently, it can be one of -
/// StoryAreaTypeLocation - StoryAreaTypeSuggestedReaction - StoryAreaTypeLink - StoryAreaTypeWeather -
/// StoryAreaTypeUniqueGift
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum StoryAreaType {
    /// Describes a story area pointing to a location. Currently, a story can have up to 10 location areas.
    #[serde(rename = "location")]
    Location {
        /// Location latitude in degrees
        latitude: f64,
        /// Location longitude in degrees
        longitude: f64,
        /// Optional. Address of the location
        #[serde(default, skip_serializing_if = "Option::is_none")]
        address: Option<LocationAddress>,
    },
    /// Describes a story area pointing to a suggested reaction. Currently, a story can have up to 5
    /// suggested reaction areas.
    #[serde(rename = "suggested_reaction")]
    SuggestedReaction {
        /// Type of the reaction
        reaction_type: ReactionType,
        /// Optional. Pass True if the reaction area has a dark background
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_dark: Option<bool>,
        /// Optional. Pass True if reaction area corner is flipped
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_flipped: Option<bool>,
    },
    /// Describes a story area pointing to an HTTP or tg:// link. Currently, a story can have up to 3 link
    /// areas.
    #[serde(rename = "link")]
    Link {
        /// HTTP or tg:// URL to be opened when the area is clicked
        url: String,
    },
    /// Describes a story area containing weather information. Currently, a story can have up to 3 weather
    /// areas.
    #[serde(rename = "weather")]
    Weather {
        /// Temperature, in degree Celsius
        temperature: f64,
        /// Emoji representing the weather
        emoji: String,
        /// A color of the area background in the ARGB format
        background_color: i64,
    },
    /// Describes a story area pointing to a unique gift. Currently, a story can have at most 1 unique gift
    /// area.
    #[serde(rename = "unique_gift")]
    UniqueGift {
        /// Unique name of the gift
        name: String,
    },
}

/// Describes a story area pointing to an HTTP or tg:// link. Currently, a story can have up to 3 link
/// areas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeLink {
    /// Type of the area, always "link"
    #[serde(rename = "type")]
    pub type_: String,
    /// HTTP or tg:// URL to be opened when the area is clicked
    pub url: String,
}

impl StoryAreaTypeLink {
    /// Creates a `StoryAreaTypeLink` with its required fields set.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            type_: "link".to_owned(),
            url: url.into(),
        }
    }
}

impl From<StoryAreaTypeLink> for StoryAreaType {
    fn from(value: StoryAreaTypeLink) -> Self {
        StoryAreaType::Link { url: value.url }
    }
}

/// Describes a story area pointing to a location. Currently, a story can have up to 10 location areas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeLocation {
    /// Type of the area, always "location"
    #[serde(rename = "type")]
    pub type_: String,
    /// Location latitude in degrees
    pub latitude: f64,
    /// Location longitude in degrees
    pub longitude: f64,
    /// Optional. Address of the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<LocationAddress>,
}

impl StoryAreaTypeLocation {
    /// Creates a `StoryAreaTypeLocation` with its required fields set.
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self {
            type_: "location".to_owned(),
            latitude,
            longitude,
            address: None,
        }
    }
}

impl From<StoryAreaTypeLocation> for StoryAreaType {
    fn from(value: StoryAreaTypeLocation) -> Self {
        StoryAreaType::Location {
            latitude: value.latitude,
            longitude: value.longitude,
            address: value.address,
        }
    }
}

/// Describes a story area pointing to a suggested reaction. Currently, a story can have up to 5
/// suggested reaction areas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeSuggestedReaction {
    /// Type of the area, always "suggested_reaction"
    #[serde(rename = "type")]
    pub type_: String,
    /// Type of the reaction
    pub reaction_type: ReactionType,
    /// Optional. Pass True if the reaction area has a dark background
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_dark: Option<bool>,
    /// Optional. Pass True if reaction area corner is flipped
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_flipped: Option<bool>,
}

impl StoryAreaTypeSuggestedReaction {
    /// Creates a `StoryAreaTypeSuggestedReaction` with its required fields set.
    pub fn new(reaction_type: ReactionType) -> Self {
        Self {
            type_: "suggested_reaction".to_owned(),
            reaction_type,
            is_dark: None,
            is_flipped: None,
        }
    }
}

impl From<StoryAreaTypeSuggestedReaction> for StoryAreaType {
    fn from(value: StoryAreaTypeSuggestedReaction) -> Self {
        StoryAreaType::SuggestedReaction {
            reaction_type: value.reaction_type,
            is_dark: value.is_dark,
            is_flipped: value.is_flipped,
        }
    }
}

/// Describes a story area pointing to a unique gift. Currently, a story can have at most 1 unique gift
/// area.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeUniqueGift {
    /// Type of the area, always "unique_gift"
    #[serde(rename = "type")]
    pub type_: String,
    /// Unique name of the gift
    pub name: String,
}

impl StoryAreaTypeUniqueGift {
    /// Creates a `StoryAreaTypeUniqueGift` with its required fields set.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            type_: "unique_gift".to_owned(),
            name: name.into(),
        }
    }
}

impl From<StoryAreaTypeUniqueGift> for StoryAreaType {
    fn from(value: StoryAreaTypeUniqueGift) -> Self {
        StoryAreaType::UniqueGift { name: value.name }
    }
}

/// Describes a story area containing weather information. Currently, a story can have up to 3 weather
/// areas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeWeather {
    /// Type of the area, always "weather"
    #[serde(rename = "type")]
    pub type_: String,
    /// Temperature, in degree Celsius
    pub temperature: f64,
    /// Emoji representing the weather
    pub emoji: String,
    /// A color of the area background in the ARGB format
    pub background_color: i64,
}

impl StoryAreaTypeWeather {
    /// Creates a `StoryAreaTypeWeather` with its required fields set.
    pub fn new(temperature: f64, emoji: impl Into<String>, background_color: i64) -> Self {
        Self {
            type_: "weather".to_owned(),
            temperature,
            emoji: emoji.into(),
            background_color,
        }
    }
}

impl From<StoryAreaTypeWeather> for StoryAreaType {
    fn from(value: StoryAreaTypeWeather) -> Self {
        StoryAreaType::Weather {
            temperature: value.temperature,
            emoji: value.emoji,
            background_color: value.background_color,
        }
    }
}

/// This object contains basic information about a successful payment. Note that if the buyer initiates
/// a chargeback with the relevant payment provider following this transaction, the funds may be debited
/// from your balance. This is outside of Telegram's control.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuccessfulPayment {
    /// Three-letter ISO 4217 currency code, or "XTR" for payments in Telegram Stars
    pub currency: String,
    /// Total price in the smallest units of the currency (integer, not float/double). For example, for a
    /// price of US$ 1.45 pass amount = 145. See the exp parameter in currencies.json, it shows the number
    /// of digits past the decimal point for each currency (2 for the majority of currencies).
    pub total_amount: i64,
    /// Bot-specified invoice payload
    pub invoice_payload: String,
    /// Optional. Expiration date of the subscription, in Unix time; for recurring payments only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_expiration_date: Option<i64>,
    /// Optional. True, if the payment is a recurring payment for a subscription
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_recurring: Option<bool>,
    /// Optional. True, if the payment is the first payment for a subscription
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_first_recurring: Option<bool>,
    /// Optional. Identifier of the shipping option chosen by the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_option_id: Option<String>,
    /// Optional. Order information provided by the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_info: Option<OrderInfo>,
    /// Telegram payment identifier
    pub telegram_payment_charge_id: String,
    /// Provider payment identifier
    pub provider_payment_charge_id: String,
}

impl SuccessfulPayment {
    /// Creates a `SuccessfulPayment` with its required fields set.
    pub fn new(
        currency: impl Into<String>,
        total_amount: i64,
        invoice_payload: impl Into<String>,
        telegram_payment_charge_id: impl Into<String>,
        provider_payment_charge_id: impl Into<String>,
    ) -> Self {
        Self {
            currency: currency.into(),
            total_amount,
            invoice_payload: invoice_payload.into(),
            subscription_expiration_date: None,
            is_recurring: None,
            is_first_recurring: None,
            shipping_option_id: None,
            order_info: None,
            telegram_payment_charge_id: telegram_payment_charge_id.into(),
            provider_payment_charge_id: provider_payment_charge_id.into(),
        }
    }
}

/// Describes a service message about the failed approval of a suggested post. Currently, only caused by
/// insufficient user funds at the time of approval.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostApprovalFailed {
    /// Optional. Message containing the suggested post whose approval has failed. Note that the Message
    /// object in this field will not contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_message: Option<Box<Message>>,
    /// Expected price of the post
    pub price: SuggestedPostPrice,
}

impl SuggestedPostApprovalFailed {
    /// Creates a `SuggestedPostApprovalFailed` with its required fields set.
    pub fn new(price: SuggestedPostPrice) -> Self {
        Self {
            suggested_post_message: None,
            price,
        }
    }
}

/// Describes a service message about the approval of a suggested post.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostApproved {
    /// Optional. Message containing the suggested post. Note that the Message object in this field will not
    /// contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_message: Option<Box<Message>>,
    /// Optional. Amount paid for the post
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<SuggestedPostPrice>,
    /// Date when the post will be published
    pub send_date: i64,
}

impl SuggestedPostApproved {
    /// Creates a `SuggestedPostApproved` with its required fields set.
    pub fn new(send_date: i64) -> Self {
        Self {
            suggested_post_message: None,
            price: None,
            send_date,
        }
    }
}

/// Describes a service message about the rejection of a suggested post.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostDeclined {
    /// Optional. Message containing the suggested post. Note that the Message object in this field will not
    /// contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_message: Option<Box<Message>>,
    /// Optional. Comment with which the post was declined
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

impl SuggestedPostDeclined {
    /// Creates a `SuggestedPostDeclined` with its required fields set.
    pub fn new() -> Self {
        Self {
            suggested_post_message: None,
            comment: None,
        }
    }
}

/// Contains information about a suggested post.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostInfo {
    /// State of the suggested post. Currently, it can be one of "pending", "approved", "declined".
    pub state: String,
    /// Optional. Proposed price of the post. If the field is omitted, then the post is unpaid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<SuggestedPostPrice>,
    /// Optional. Proposed send date of the post. If the field is omitted, then the post can be published at
    /// any time within 30 days at the sole discretion of the user or administrator who approves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_date: Option<i64>,
}

impl SuggestedPostInfo {
    /// Creates a `SuggestedPostInfo` with its required fields set.
    pub fn new(state: impl Into<String>) -> Self {
        Self {
            state: state.into(),
            price: None,
            send_date: None,
        }
    }
}

/// Describes a service message about a successful payment for a suggested post.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostPaid {
    /// Optional. Message containing the suggested post. Note that the Message object in this field will not
    /// contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_message: Option<Box<Message>>,
    /// Currency in which the payment was made. Currently, one of "XTR" for Telegram Stars or "TON" for TON
    /// grams.
    pub currency: String,
    /// Optional. The amount of the currency that was received by the channel in nanograms; for payments in
    /// TON grams only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    /// Optional. The amount of Telegram Stars that was received by the channel; for payments in Telegram
    /// Stars only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub star_amount: Option<StarAmount>,
}

impl SuggestedPostPaid {
    /// Creates a `SuggestedPostPaid` with its required fields set.
    pub fn new(currency: impl Into<String>) -> Self {
        Self {
            suggested_post_message: None,
            currency: currency.into(),
            amount: None,
            star_amount: None,
        }
    }
}

/// Contains parameters of a post that is being suggested by the bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostParameters {
    /// Optional. Proposed price for the post. If the field is omitted, then the post is unpaid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<SuggestedPostPrice>,
    /// Optional. Proposed send date of the post. If specified, then the date must be between 300 second and
    /// 2678400 seconds (30 days) in the future. If the field is omitted, then the post can be published at
    /// any time within 30 days at the sole discretion of the user who approves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_date: Option<i64>,
}

impl SuggestedPostParameters {
    /// Creates a `SuggestedPostParameters` with its required fields set.
    pub fn new() -> Self {
        Self {
            price: None,
            send_date: None,
        }
    }
}

/// Describes the price of a suggested post.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostPrice {
    /// Currency in which the post will be paid. Currently, must be one of "XTR" for Telegram Stars or "TON"
    /// for TON grams.
    pub currency: String,
    /// The amount of the currency that will be paid for the post in the smallest units of the currency,
    /// i.e. Telegram Stars or nanograms. Currently, price in Telegram Stars must be between 5 and 100000,
    /// and price in nanograms must be between 10000000 and 10000000000000.
    pub amount: i64,
}

impl SuggestedPostPrice {
    /// Creates a `SuggestedPostPrice` with its required fields set.
    pub fn new(currency: impl Into<String>, amount: i64) -> Self {
        Self {
            currency: currency.into(),
            amount,
        }
    }
}

/// Describes a service message about a payment refund for a suggested post.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostRefunded {
    /// Optional. Message containing the suggested post. Note that the Message object in this field will not
    /// contain the reply_to_message field even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_message: Option<Box<Message>>,
    /// Reason for the refund. Currently, one of "post_deleted" if the post was deleted within 24 hours of
    /// being posted or removed from scheduled messages without being posted, or "payment_refunded" if the
    /// payer refunded their payment.
    pub reason: String,
}

impl SuggestedPostRefunded {
    /// Creates a `SuggestedPostRefunded` with its required fields set.
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            suggested_post_message: None,
            reason: reason.into(),
        }
    }
}

/// This object represents an inline button that switches the current user to inline mode in a chosen
/// chat, with an optional default inline query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SwitchInlineQueryChosenChat {
    /// Optional. The default inline query to be inserted in the input field. If left empty, only the bot's
    /// username will be inserted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Optional. True, if private chats with users can be chosen
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_user_chats: Option<bool>,
    /// Optional. True, if private chats with bots can be chosen
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_bot_chats: Option<bool>,
    /// Optional. True, if group and supergroup chats can be chosen
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_group_chats: Option<bool>,
    /// Optional. True, if channel chats can be chosen
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_channel_chats: Option<bool>,
}

impl SwitchInlineQueryChosenChat {
    /// Creates a `SwitchInlineQueryChosenChat` with its required fields set.
    pub fn new() -> Self {
        Self {
            query: None,
            allow_user_chats: None,
            allow_bot_chats: None,
            allow_group_chats: None,
            allow_channel_chats: None,
        }
    }
}

/// This object contains information about the quoted part of a message that is replied to by the given
/// message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextQuote {
    /// Text of the quoted part of a message that is replied to by the given message; may be empty if the
    /// quote was chosen from a rich message
    pub text: String,
    /// Optional. Special entities that appear in the quote. Currently, only bold, italic, underline,
    /// strikethrough, spoiler, custom_emoji, and date_time entities are kept in quotes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Optional. Rich text of the quote if it was chosen from a rich message. May contain only plain text,
    /// RichTextBold, RichTextItalic, RichTextUnderline, RichTextStrikethrough, RichTextSpoiler,
    /// RichTextSubscript, RichTextSuperscript, RichTextDateTime, RichTextCustomEmoji,
    /// RichTextMathematicalExpression, and arrays of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rich_texts: Option<Vec<RichText>>,
    /// Approximate quote position in the original message in UTF-16 code units as specified by the sender.
    /// For quotes from rich messages, it is the position in the text formed by joining plain texts of all
    /// quotable texts of the message, separated by line feeds.
    pub position: i64,
    /// Optional. True, if the quote was chosen manually by the message sender. Otherwise, the quote was
    /// added automatically by the server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_manual: Option<bool>,
}

impl TextQuote {
    /// Creates a `TextQuote` with its required fields set.
    pub fn new(text: impl Into<String>, position: i64) -> Self {
        Self {
            text: text.into(),
            entities: None,
            rich_texts: None,
            position,
            is_manual: None,
        }
    }
}

/// This object represents an NFT in the TON blockchain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TonNft {
    /// Address of the NFT
    pub address: String,
    /// Optional. Address of the collection to which the NFT belongs; omitted if unknown
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_address: Option<String>,
    /// Index of the NFT among all NFTs from the collection as a decimal number
    pub index: String,
    /// Name of the NFT
    pub name: String,
    /// Description of the NFT
    pub description: String,
    /// Optional. Attributes of the NFT
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Vec<TonNftAttribute>>,
    /// Optional. The unique gift corresponding to the NFT
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<Box<UniqueGift>>,
}

impl TonNft {
    /// Creates a `TonNft` with its required fields set.
    pub fn new(
        address: impl Into<String>,
        index: impl Into<String>,
        name: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            address: address.into(),
            collection_address: None,
            index: index.into(),
            name: name.into(),
            description: description.into(),
            attributes: None,
            gift: None,
        }
    }
}

/// This object represents an attribute of an NFT in the TON blockchain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TonNftAttribute {
    /// Trait type of the attribute
    pub trait_type: String,
    /// Value of the attribute
    pub value: String,
}

impl TonNftAttribute {
    /// Creates a `TonNftAttribute` with its required fields set.
    pub fn new(trait_type: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            trait_type: trait_type.into(),
            value: value.into(),
        }
    }
}

/// This object describes a TON wallet card, which is shown on the profile page of a user to everyone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TonWalletCard {
    /// Address of the wallet
    pub address: String,
    /// Balance of the wallet, in the smallest units of the cryptocurrency, as a decimal number
    pub amount: String,
    /// Stickers placed on the card
    pub stickers: Vec<TonWalletCardSticker>,
    /// Optional. Address of the NFT of one of the stickers, whose colors must be used for the card
    /// background; omitted if the default background must be used
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_nft_address: Option<String>,
}

impl TonWalletCard {
    /// Creates a `TonWalletCard` with its required fields set.
    pub fn new(
        address: impl Into<String>,
        amount: impl Into<String>,
        stickers: Vec<TonWalletCardSticker>,
    ) -> Self {
        Self {
            address: address.into(),
            amount: amount.into(),
            stickers,
            background_nft_address: None,
        }
    }
}

/// This object describes a sticker on a TON wallet card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TonWalletCardSticker {
    /// Position of the sticker on the card
    pub position: AreaPosition,
    /// The NFT shown as the sticker
    pub nft: TonNft,
}

impl TonWalletCardSticker {
    /// Creates a `TonWalletCardSticker` with its required fields set.
    pub fn new(position: AreaPosition, nft: TonNft) -> Self {
        Self { position, nft }
    }
}

/// Describes a service message about a transfer with a TON wallet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TonWalletTransfer {
    /// Unique identifier of the transaction; may be empty if the transfer hasn't been sent yet
    pub transaction_id: String,
    /// Address of the transfer peer in the TON blockchain
    pub peer_address: String,
    /// The amount of transferred cryptocurrency, in the smallest units of the cryptocurrency, as a decimal
    /// number; negative for outgoing transfers
    pub amount: String,
    /// Optional. Comment added to the transfer; omitted if the comment is encrypted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

impl TonWalletTransfer {
    /// Creates a `TonWalletTransfer` with its required fields set.
    pub fn new(
        transaction_id: impl Into<String>,
        peer_address: impl Into<String>,
        amount: impl Into<String>,
    ) -> Self {
        Self {
            transaction_id: transaction_id.into(),
            peer_address: peer_address.into(),
            amount: amount.into(),
            comment: None,
        }
    }
}

/// This object describes the source of a transaction, or its recipient for outgoing transactions.
/// Currently, it can be one of - TransactionPartnerUser - TransactionPartnerChat -
/// TransactionPartnerAffiliateProgram - TransactionPartnerFragment - TransactionPartnerTelegramAds -
/// TransactionPartnerTelegramApi - TransactionPartnerOther
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum TransactionPartner {
    /// Describes a transaction with a user.
    #[serde(rename = "user")]
    User {
        /// Type of the transaction, currently one of "invoice_payment" for payments via invoices,
        /// "paid_media_payment" for payments for paid media, "gift_purchase" for gifts sent by the bot,
        /// "premium_purchase" for Telegram Premium subscriptions gifted by the bot, "business_account_transfer"
        /// for direct transfers from managed business accounts
        transaction_type: String,
        /// Information about the user
        user: User,
        /// Optional. Information about the affiliate that received a commission via this transaction. Can be
        /// available only for "invoice_payment" and "paid_media_payment" transactions.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        affiliate: Option<Box<AffiliateInfo>>,
        /// Optional. Bot-specified invoice payload. Can be available only for "invoice_payment" transactions.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        invoice_payload: Option<String>,
        /// Optional. The duration of the paid subscription. Can be available only for "invoice_payment"
        /// transactions.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subscription_period: Option<i64>,
        /// Optional. Information about the paid media bought by the user; for "paid_media_payment" transactions
        /// only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        paid_media: Option<Vec<PaidMedia>>,
        /// Optional. Bot-specified paid media payload. Can be available only for "paid_media_payment"
        /// transactions.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        paid_media_payload: Option<String>,
        /// Optional. The gift sent to the user by the bot; for "gift_purchase" transactions only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        gift: Option<Box<Gift>>,
        /// Optional. Number of months the gifted Telegram Premium subscription will be active for; for
        /// "premium_purchase" transactions only
        #[serde(default, skip_serializing_if = "Option::is_none")]
        premium_subscription_duration: Option<i64>,
    },
    /// Describes a transaction with a chat.
    #[serde(rename = "chat")]
    Chat {
        /// Information about the chat
        chat: Chat,
        /// Optional. The gift sent to the chat by the bot
        #[serde(default, skip_serializing_if = "Option::is_none")]
        gift: Option<Box<Gift>>,
    },
    /// Describes the affiliate program that issued the affiliate commission received via this transaction.
    #[serde(rename = "affiliate_program")]
    AffiliateProgram {
        /// Optional. Information about the bot that sponsored the affiliate program
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sponsor_user: Option<User>,
        /// The number of Telegram Stars received by the bot for each 1000 Telegram Stars received by the
        /// affiliate program sponsor from referred users
        commission_per_mille: i64,
    },
    /// Describes a withdrawal transaction with Fragment.
    #[serde(rename = "fragment")]
    Fragment {
        /// Optional. State of the transaction if the transaction is outgoing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        withdrawal_state: Option<RevenueWithdrawalState>,
    },
    /// Describes a withdrawal transaction to the Telegram Ads platform.
    #[serde(rename = "telegram_ads")]
    TelegramAds,
    /// Describes a transaction with payment for paid broadcasting.
    #[serde(rename = "telegram_api")]
    TelegramApi {
        /// The number of successful requests that exceeded regular limits and were therefore billed
        request_count: i64,
    },
    /// Describes a transaction with an unknown source or recipient.
    #[serde(rename = "other")]
    Other,
}

/// Describes the affiliate program that issued the affiliate commission received via this transaction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerAffiliateProgram {
    /// Type of the transaction partner, always "affiliate_program"
    #[serde(rename = "type")]
    pub type_: String,
    /// Optional. Information about the bot that sponsored the affiliate program
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sponsor_user: Option<User>,
    /// The number of Telegram Stars received by the bot for each 1000 Telegram Stars received by the
    /// affiliate program sponsor from referred users
    pub commission_per_mille: i64,
}

impl TransactionPartnerAffiliateProgram {
    /// Creates a `TransactionPartnerAffiliateProgram` with its required fields set.
    pub fn new(commission_per_mille: i64) -> Self {
        Self {
            type_: "affiliate_program".to_owned(),
            sponsor_user: None,
            commission_per_mille,
        }
    }
}

impl From<TransactionPartnerAffiliateProgram> for TransactionPartner {
    fn from(value: TransactionPartnerAffiliateProgram) -> Self {
        TransactionPartner::AffiliateProgram {
            sponsor_user: value.sponsor_user,
            commission_per_mille: value.commission_per_mille,
        }
    }
}

/// Describes a transaction with a chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerChat {
    /// Type of the transaction partner, always "chat"
    #[serde(rename = "type")]
    pub type_: String,
    /// Information about the chat
    pub chat: Chat,
    /// Optional. The gift sent to the chat by the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<Box<Gift>>,
}

impl TransactionPartnerChat {
    /// Creates a `TransactionPartnerChat` with its required fields set.
    pub fn new(chat: Chat) -> Self {
        Self {
            type_: "chat".to_owned(),
            chat,
            gift: None,
        }
    }
}

impl From<TransactionPartnerChat> for TransactionPartner {
    fn from(value: TransactionPartnerChat) -> Self {
        TransactionPartner::Chat {
            chat: value.chat,
            gift: value.gift,
        }
    }
}

/// Describes a withdrawal transaction with Fragment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerFragment {
    /// Type of the transaction partner, always "fragment"
    #[serde(rename = "type")]
    pub type_: String,
    /// Optional. State of the transaction if the transaction is outgoing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawal_state: Option<RevenueWithdrawalState>,
}

impl TransactionPartnerFragment {
    /// Creates a `TransactionPartnerFragment` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "fragment".to_owned(),
            withdrawal_state: None,
        }
    }
}

impl From<TransactionPartnerFragment> for TransactionPartner {
    fn from(value: TransactionPartnerFragment) -> Self {
        TransactionPartner::Fragment {
            withdrawal_state: value.withdrawal_state,
        }
    }
}

/// Describes a transaction with an unknown source or recipient.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerOther {
    /// Type of the transaction partner, always "other"
    #[serde(rename = "type")]
    pub type_: String,
}

impl TransactionPartnerOther {
    /// Creates a `TransactionPartnerOther` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "other".to_owned(),
        }
    }
}

impl From<TransactionPartnerOther> for TransactionPartner {
    fn from(_value: TransactionPartnerOther) -> Self {
        TransactionPartner::Other {}
    }
}

/// Describes a withdrawal transaction to the Telegram Ads platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerTelegramAds {
    /// Type of the transaction partner, always "telegram_ads"
    #[serde(rename = "type")]
    pub type_: String,
}

impl TransactionPartnerTelegramAds {
    /// Creates a `TransactionPartnerTelegramAds` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "telegram_ads".to_owned(),
        }
    }
}

impl From<TransactionPartnerTelegramAds> for TransactionPartner {
    fn from(_value: TransactionPartnerTelegramAds) -> Self {
        TransactionPartner::TelegramAds {}
    }
}

/// Describes a transaction with payment for paid broadcasting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerTelegramApi {
    /// Type of the transaction partner, always "telegram_api"
    #[serde(rename = "type")]
    pub type_: String,
    /// The number of successful requests that exceeded regular limits and were therefore billed
    pub request_count: i64,
}

impl TransactionPartnerTelegramApi {
    /// Creates a `TransactionPartnerTelegramApi` with its required fields set.
    pub fn new(request_count: i64) -> Self {
        Self {
            type_: "telegram_api".to_owned(),
            request_count,
        }
    }
}

impl From<TransactionPartnerTelegramApi> for TransactionPartner {
    fn from(value: TransactionPartnerTelegramApi) -> Self {
        TransactionPartner::TelegramApi {
            request_count: value.request_count,
        }
    }
}

/// Describes a transaction with a user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerUser {
    /// Type of the transaction partner, always "user"
    #[serde(rename = "type")]
    pub type_: String,
    /// Type of the transaction, currently one of "invoice_payment" for payments via invoices,
    /// "paid_media_payment" for payments for paid media, "gift_purchase" for gifts sent by the bot,
    /// "premium_purchase" for Telegram Premium subscriptions gifted by the bot, "business_account_transfer"
    /// for direct transfers from managed business accounts
    pub transaction_type: String,
    /// Information about the user
    pub user: User,
    /// Optional. Information about the affiliate that received a commission via this transaction. Can be
    /// available only for "invoice_payment" and "paid_media_payment" transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliate: Option<Box<AffiliateInfo>>,
    /// Optional. Bot-specified invoice payload. Can be available only for "invoice_payment" transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice_payload: Option<String>,
    /// Optional. The duration of the paid subscription. Can be available only for "invoice_payment"
    /// transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_period: Option<i64>,
    /// Optional. Information about the paid media bought by the user; for "paid_media_payment" transactions
    /// only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media: Option<Vec<PaidMedia>>,
    /// Optional. Bot-specified paid media payload. Can be available only for "paid_media_payment"
    /// transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media_payload: Option<String>,
    /// Optional. The gift sent to the user by the bot; for "gift_purchase" transactions only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<Box<Gift>>,
    /// Optional. Number of months the gifted Telegram Premium subscription will be active for; for
    /// "premium_purchase" transactions only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_subscription_duration: Option<i64>,
}

impl TransactionPartnerUser {
    /// Creates a `TransactionPartnerUser` with its required fields set.
    pub fn new(transaction_type: impl Into<String>, user: User) -> Self {
        Self {
            type_: "user".to_owned(),
            transaction_type: transaction_type.into(),
            user,
            affiliate: None,
            invoice_payload: None,
            subscription_period: None,
            paid_media: None,
            paid_media_payload: None,
            gift: None,
            premium_subscription_duration: None,
        }
    }
}

impl From<TransactionPartnerUser> for TransactionPartner {
    fn from(value: TransactionPartnerUser) -> Self {
        TransactionPartner::User {
            transaction_type: value.transaction_type,
            user: value.user,
            affiliate: value.affiliate,
            invoice_payload: value.invoice_payload,
            subscription_period: value.subscription_period,
            paid_media: value.paid_media,
            paid_media_payload: value.paid_media_payload,
            gift: value.gift,
            premium_subscription_duration: value.premium_subscription_duration,
        }
    }
}

/// This object describes a unique gift that was upgraded from a regular gift.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniqueGift {
    /// Identifier of the regular gift from which the gift was upgraded
    pub gift_id: String,
    /// Human-readable name of the regular gift from which this unique gift was upgraded
    pub base_name: String,
    /// Unique name of the gift. This name can be used in https://t.me/nft/... links and story areas.
    pub name: String,
    /// Unique number of the upgraded gift among gifts upgraded from the same regular gift
    pub number: i64,
    /// Model of the gift
    pub model: UniqueGiftModel,
    /// Symbol of the gift
    pub symbol: UniqueGiftSymbol,
    /// Backdrop of the gift
    pub backdrop: UniqueGiftBackdrop,
    /// Optional. True, if the original regular gift was exclusively purchaseable by Telegram Premium
    /// subscribers
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_premium: Option<bool>,
    /// Optional. True, if the gift was used to craft another gift and isn't available anymore
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_burned: Option<bool>,
    /// Optional. True, if the gift is assigned from the TON blockchain and can't be resold or transferred
    /// in Telegram
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_from_blockchain: Option<bool>,
    /// Optional. The color scheme that can be used by the gift's owner for the chat's name, replies to
    /// messages and link previews; for business account gifts and gifts that are currently on sale only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colors: Option<UniqueGiftColors>,
    /// Optional. Information about the chat that published the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher_chat: Option<Chat>,
}

impl UniqueGift {
    /// Creates a `UniqueGift` with its required fields set.
    pub fn new(
        gift_id: impl Into<String>,
        base_name: impl Into<String>,
        name: impl Into<String>,
        number: i64,
        model: UniqueGiftModel,
        symbol: UniqueGiftSymbol,
        backdrop: UniqueGiftBackdrop,
    ) -> Self {
        Self {
            gift_id: gift_id.into(),
            base_name: base_name.into(),
            name: name.into(),
            number,
            model,
            symbol,
            backdrop,
            is_premium: None,
            is_burned: None,
            is_from_blockchain: None,
            colors: None,
            publisher_chat: None,
        }
    }
}

/// This object describes the backdrop of a unique gift.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftBackdrop {
    /// Name of the backdrop
    pub name: String,
    /// Colors of the backdrop
    pub colors: UniqueGiftBackdropColors,
    /// The number of unique gifts that receive this backdrop for every 1000 gifts upgraded
    pub rarity_per_mille: i64,
}

impl UniqueGiftBackdrop {
    /// Creates a `UniqueGiftBackdrop` with its required fields set.
    pub fn new(
        name: impl Into<String>,
        colors: UniqueGiftBackdropColors,
        rarity_per_mille: i64,
    ) -> Self {
        Self {
            name: name.into(),
            colors,
            rarity_per_mille,
        }
    }
}

/// This object describes the colors of the backdrop of a unique gift.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftBackdropColors {
    /// The color in the center of the backdrop in RGB format
    pub center_color: i64,
    /// The color on the edges of the backdrop in RGB format
    pub edge_color: i64,
    /// The color to be applied to the symbol in RGB format
    pub symbol_color: i64,
    /// The color for the text on the backdrop in RGB format
    pub text_color: i64,
}

impl UniqueGiftBackdropColors {
    /// Creates a `UniqueGiftBackdropColors` with its required fields set.
    pub fn new(center_color: i64, edge_color: i64, symbol_color: i64, text_color: i64) -> Self {
        Self {
            center_color,
            edge_color,
            symbol_color,
            text_color,
        }
    }
}

/// This object contains information about the color scheme for a user's name, message replies and link
/// previews based on a unique gift.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftColors {
    /// Custom emoji identifier of the unique gift's model
    pub model_custom_emoji_id: String,
    /// Custom emoji identifier of the unique gift's symbol
    pub symbol_custom_emoji_id: String,
    /// Main color used in light themes; RGB format
    pub light_theme_main_color: i64,
    /// List of 1-3 additional colors used in light themes; RGB format
    pub light_theme_other_colors: Vec<i64>,
    /// Main color used in dark themes; RGB format
    pub dark_theme_main_color: i64,
    /// List of 1-3 additional colors used in dark themes; RGB format
    pub dark_theme_other_colors: Vec<i64>,
}

impl UniqueGiftColors {
    /// Creates a `UniqueGiftColors` with its required fields set.
    pub fn new(
        model_custom_emoji_id: impl Into<String>,
        symbol_custom_emoji_id: impl Into<String>,
        light_theme_main_color: i64,
        light_theme_other_colors: Vec<i64>,
        dark_theme_main_color: i64,
        dark_theme_other_colors: Vec<i64>,
    ) -> Self {
        Self {
            model_custom_emoji_id: model_custom_emoji_id.into(),
            symbol_custom_emoji_id: symbol_custom_emoji_id.into(),
            light_theme_main_color,
            light_theme_other_colors,
            dark_theme_main_color,
            dark_theme_other_colors,
        }
    }
}

/// Describes a service message about a unique gift that was sent or received.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftInfo {
    /// Information about the gift
    pub gift: Box<UniqueGift>,
    /// Origin of the gift. Currently, either "upgrade" for gifts upgraded from regular gifts, "transfer"
    /// for gifts transferred from other users or channels, "resale" for gifts bought from other users,
    /// "gifted_upgrade" for upgrades purchased after the gift was sent, or "offer" for gifts bought or sold
    /// through gift purchase offers.
    pub origin: String,
    /// Optional. Text of the message that was added to the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Optional. Special entities that appear in the text
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<MessageEntity>>,
    /// Optional. True, if the sender and gift text are shown only to the gift receiver; otherwise, everyone
    /// will be able to see them
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
    /// Optional. For gifts bought from other users, the currency in which the payment for the gift was
    /// done. Currently, one of "XTR" for Telegram Stars or "TON" for TON grams.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_resale_currency: Option<String>,
    /// Optional. For gifts bought from other users, the price paid for the gift in either Telegram Stars or
    /// nanograms
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_resale_amount: Option<i64>,
    /// Optional. Unique identifier of the received gift for the bot; only present for gifts received on
    /// behalf of business accounts
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_gift_id: Option<String>,
    /// Optional. Number of Telegram Stars that must be paid to transfer the gift; omitted if the bot cannot
    /// transfer the gift
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfer_star_count: Option<i64>,
    /// Optional. Point in time (Unix timestamp) when the gift can be transferred. If it is in the past,
    /// then the gift can be transferred now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_transfer_date: Option<i64>,
}

impl UniqueGiftInfo {
    /// Creates a `UniqueGiftInfo` with its required fields set.
    pub fn new(gift: UniqueGift, origin: impl Into<String>) -> Self {
        Self {
            gift: Box::new(gift),
            origin: origin.into(),
            text: None,
            entities: None,
            is_private: None,
            last_resale_currency: None,
            last_resale_amount: None,
            owned_gift_id: None,
            transfer_star_count: None,
            next_transfer_date: None,
        }
    }
}

/// This object describes the model of a unique gift.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftModel {
    /// Name of the model
    pub name: String,
    /// The sticker that represents the unique gift
    pub sticker: Box<Sticker>,
    /// The number of unique gifts that receive this model for every 1000 gift upgrades. Always 0 for
    /// crafted gifts.
    pub rarity_per_mille: i64,
    /// Optional. Rarity of the model if it is a crafted model. Currently, can be "uncommon", "rare",
    /// "epic", or "legendary".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rarity: Option<String>,
}

impl UniqueGiftModel {
    /// Creates a `UniqueGiftModel` with its required fields set.
    pub fn new(name: impl Into<String>, sticker: Sticker, rarity_per_mille: i64) -> Self {
        Self {
            name: name.into(),
            sticker: Box::new(sticker),
            rarity_per_mille,
            rarity: None,
        }
    }
}

/// This object describes the symbol shown on the pattern of a unique gift.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftSymbol {
    /// Name of the symbol
    pub name: String,
    /// The sticker that represents the unique gift
    pub sticker: Box<Sticker>,
    /// The number of unique gifts that receive this model for every 1000 gifts upgraded
    pub rarity_per_mille: i64,
}

impl UniqueGiftSymbol {
    /// Creates a `UniqueGiftSymbol` with its required fields set.
    pub fn new(name: impl Into<String>, sticker: Sticker, rarity_per_mille: i64) -> Self {
        Self {
            name: name.into(),
            sticker: Box::new(sticker),
            rarity_per_mille,
        }
    }
}

/// This object represents an incoming update. At most one of the optional fields can be present in any
/// given update.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Update {
    /// The update's unique identifier. Update identifiers start from a certain positive number and increase
    /// sequentially. This identifier becomes especially handy if you're using webhooks, since it allows you
    /// to ignore repeated updates or to restore the correct update sequence, should they get out of order.
    /// If there are no new updates for at least a week, then identifier of the next update will be chosen
    /// randomly instead of sequentially.
    pub update_id: i64,
    /// Optional. New incoming message of any kind - text, photo, sticker, etc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<Box<Message>>,
    /// Optional. New version of a message that is known to the bot and was edited. This update may at times
    /// be triggered by changes to message fields that are either unavailable or not actively used by your
    /// bot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_message: Option<Box<Message>>,
    /// Optional. New incoming channel post of any kind - text, photo, sticker, etc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_post: Option<Box<Message>>,
    /// Optional. New version of a channel post that is known to the bot and was edited. This update may at
    /// times be triggered by changes to message fields that are either unavailable or not actively used by
    /// your bot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_channel_post: Option<Box<Message>>,
    /// Optional. The bot was connected to or disconnected from a business account, or a user edited an
    /// existing connection with the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_connection: Option<Box<BusinessConnection>>,
    /// Optional. New message from a connected business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_message: Option<Box<Message>>,
    /// Optional. New version of a message from a connected business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_business_message: Option<Box<Message>>,
    /// Optional. Messages were deleted from a connected business account
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_business_messages: Option<BusinessMessagesDeleted>,
    /// Optional. New guest message. The bot can use the field Message.guest_query_id and the method
    /// answerGuestQuery to send a message in response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_message: Option<Box<Message>>,
    /// Optional. A reaction to a message was changed by a user. The bot must be an administrator in the
    /// chat and must explicitly specify "message_reaction" in the list of allowed_updates to receive these
    /// updates. The update isn't received for reactions set by bots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_reaction: Option<Box<MessageReactionUpdated>>,
    /// Optional. Reactions to a message with anonymous reactions were changed. The bot must be an
    /// administrator in the chat and must explicitly specify "message_reaction_count" in the list of
    /// allowed_updates to receive these updates. The updates are grouped and can be sent with delay up to a
    /// few minutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_reaction_count: Option<MessageReactionCountUpdated>,
    /// Optional. New incoming inline query
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_query: Option<Box<InlineQuery>>,
    /// Optional. The result of an inline query that was chosen by a user and sent to their chat partner.
    /// Please see our documentation on the feedback collecting for details on how to enable these updates
    /// for your bot. The updates can also be enabled using the parameter inline_feedback_share_denominator
    /// of the method setMySettings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_inline_result: Option<Box<ChosenInlineResult>>,
    /// Optional. New incoming callback query
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_query: Option<Box<CallbackQuery>>,
    /// Optional. New incoming query from a widget in a message sent by the bot or via the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget_query: Option<Box<WidgetQuery>>,
    /// Optional. New incoming query from a forwarded message with a shared widget
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_widget_query: Option<Box<SharedWidgetQuery>>,
    /// Optional. New incoming shipping query. Only for invoices with flexible price.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_query: Option<Box<ShippingQuery>>,
    /// Optional. New incoming pre-checkout query. Contains full information about checkout.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre_checkout_query: Option<Box<PreCheckoutQuery>>,
    /// Optional. A user purchased paid media with a non-empty payload sent by the bot in a non-channel chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchased_paid_media: Option<PaidMediaPurchased>,
    /// Optional. New poll state. Bots receive only updates about manually stopped polls and polls, which
    /// are sent by the bot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<Box<Poll>>,
    /// Optional. A user changed their answer in a non-anonymous poll. Bots receive new votes only in polls
    /// that were sent by the bot itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_answer: Option<Box<PollAnswer>>,
    /// Optional. The bot's chat member status was updated in a chat. For private chats, this update is
    /// received only when the bot is blocked or unblocked by the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub my_chat_member: Option<Box<ChatMemberUpdated>>,
    /// Optional. A chat member's status was updated in a chat. The bot must be an administrator in the chat
    /// and must explicitly specify "chat_member" in the list of allowed_updates to receive these updates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_member: Option<Box<ChatMemberUpdated>>,
    /// Optional. A request to join the chat has been sent. The bot must have the can_invite_users
    /// administrator right in the chat to receive these updates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_join_request: Option<Box<ChatJoinRequest>>,
    /// Optional. A chat boost was added or changed. The bot must be an administrator in the chat to receive
    /// these updates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_boost: Option<ChatBoostUpdated>,
    /// Optional. A boost was removed from a chat. The bot must be an administrator in the chat to receive
    /// these updates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_chat_boost: Option<Box<ChatBoostRemoved>>,
    /// Optional. A new bot was created to be managed by the bot, or token or owner of a managed bot was
    /// changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub managed_bot: Option<Box<ManagedBotUpdated>>,
    /// Optional. User payment subscription has changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription: Option<BotSubscriptionUpdated>,
    /// Optional. A user asked the bot to stop the generation of a message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped_message_generation: Option<MessageGenerationStopped>,
}

impl Update {
    /// Creates a `Update` with its required fields set.
    pub fn new(update_id: i64) -> Self {
        Self {
            update_id,
            message: None,
            edited_message: None,
            channel_post: None,
            edited_channel_post: None,
            business_connection: None,
            business_message: None,
            edited_business_message: None,
            deleted_business_messages: None,
            guest_message: None,
            message_reaction: None,
            message_reaction_count: None,
            inline_query: None,
            chosen_inline_result: None,
            callback_query: None,
            widget_query: None,
            shared_widget_query: None,
            shipping_query: None,
            pre_checkout_query: None,
            purchased_paid_media: None,
            poll: None,
            poll_answer: None,
            my_chat_member: None,
            chat_member: None,
            chat_join_request: None,
            chat_boost: None,
            removed_chat_boost: None,
            managed_bot: None,
            subscription: None,
            stopped_message_generation: None,
        }
    }
}

/// This object represents a Telegram user or bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct User {
    /// Unique identifier for this user or bot. This number may have more than 32 significant bits and some
    /// programming languages may have difficulty/silent defects in interpreting it. But it has at most 52
    /// significant bits, so a 64-bit integer or double-precision float type are safe for storing this
    /// identifier.
    pub id: i64,
    /// True, if this user is a bot
    pub is_bot: bool,
    /// User's or bot's first name
    pub first_name: String,
    /// Optional. User's or bot's last name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Optional. User's or bot's username
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Optional. IETF language tag of the user's language
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
    /// Optional. True, if this user is a Telegram Premium user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_premium: Option<bool>,
    /// Optional. True, if this user added the bot to the attachment menu
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_to_attachment_menu: Option<bool>,
}

impl User {
    /// Creates a `User` with its required fields set.
    pub fn new(id: i64, is_bot: bool, first_name: impl Into<String>) -> Self {
        Self {
            id,
            is_bot,
            first_name: first_name.into(),
            last_name: None,
            username: None,
            language_code: None,
            is_premium: None,
            added_to_attachment_menu: None,
        }
    }
}

/// This object represents a list of boosts added to a chat by a user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserChatBoosts {
    /// The list of boosts added to the chat by the user
    pub boosts: Vec<ChatBoost>,
}

impl UserChatBoosts {
    /// Creates a `UserChatBoosts` with its required fields set.
    pub fn new(boosts: Vec<ChatBoost>) -> Self {
        Self { boosts }
    }
}

/// This object represents the audios displayed on a user's profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserProfileAudios {
    /// Total number of profile audios for the target user
    pub total_count: i64,
    /// Requested profile audios
    pub audios: Vec<Audio>,
}

impl UserProfileAudios {
    /// Creates a `UserProfileAudios` with its required fields set.
    pub fn new(total_count: i64, audios: Vec<Audio>) -> Self {
        Self {
            total_count,
            audios,
        }
    }
}

/// This object represent a user's profile pictures.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserProfilePhotos {
    /// Total number of profile pictures the target user has
    pub total_count: i64,
    /// Requested profile pictures (in up to 4 sizes each)
    pub photos: Vec<Vec<PhotoSize>>,
}

impl UserProfilePhotos {
    /// Creates a `UserProfilePhotos` with its required fields set.
    pub fn new(total_count: i64, photos: Vec<Vec<PhotoSize>>) -> Self {
        Self {
            total_count,
            photos,
        }
    }
}

/// This object describes the rating of a user based on their Telegram Star spendings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserRating {
    /// Current level of the user, indicating their reliability when purchasing digital goods and services.
    /// A higher level suggests a more trustworthy customer; a negative level is likely reason for concern.
    pub level: i64,
    /// Numerical value of the user's rating; the higher the rating, the better
    pub rating: i64,
    /// The rating value required to get the current level
    pub current_level_rating: i64,
    /// Optional. The rating value required to get to the next level; omitted if the maximum level was
    /// reached
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_level_rating: Option<i64>,
}

impl UserRating {
    /// Creates a `UserRating` with its required fields set.
    pub fn new(level: i64, rating: i64, current_level_rating: i64) -> Self {
        Self {
            level,
            rating,
            current_level_rating,
            next_level_rating: None,
        }
    }
}

/// This object contains information about the users whose identifiers were shared with the bot using a
/// KeyboardButtonRequestUsers button.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsersShared {
    /// Identifier of the request
    pub request_id: i64,
    /// Information about users shared with the bot
    pub users: Vec<SharedUser>,
}

impl UsersShared {
    /// Creates a `UsersShared` with its required fields set.
    pub fn new(request_id: i64, users: Vec<SharedUser>) -> Self {
        Self { request_id, users }
    }
}

/// This object represents a venue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Venue {
    /// Venue location. Can't be a live location.
    pub location: Location,
    /// Name of the venue
    pub title: String,
    /// Address of the venue
    pub address: String,
    /// Optional. Foursquare identifier of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// Optional. Foursquare type of the venue. (For example, "arts_entertainment/default",
    /// "arts_entertainment/aquarium" or "food/icecream".)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// Optional. Google Places identifier of the venue
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// Optional. Google Places type of the venue. (See supported types.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
}

impl Venue {
    /// Creates a `Venue` with its required fields set.
    pub fn new(location: Location, title: impl Into<String>, address: impl Into<String>) -> Self {
        Self {
            location,
            title: title.into(),
            address: address.into(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
        }
    }
}

/// This object represents a video file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Video {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots.
    /// Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Video width as defined by the sender
    pub width: i64,
    /// Video height as defined by the sender
    pub height: i64,
    /// Duration of the video in seconds as defined by the sender
    pub duration: i64,
    /// Optional. Video thumbnail
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
    /// Optional. Available sizes of the cover of the video in the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<Vec<PhotoSize>>,
    /// Optional. Timestamp in seconds from which the video will play in the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_timestamp: Option<i64>,
    /// Optional. List of available qualities of the video
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qualities: Option<Vec<VideoQuality>>,
    /// Optional. Original filename as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Optional. MIME type of the file as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Optional. File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

impl Video {
    /// Creates a `Video` with its required fields set.
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        width: i64,
        height: i64,
        duration: i64,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            width,
            height,
            duration,
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            qualities: None,
            file_name: None,
            mime_type: None,
            file_size: None,
        }
    }
}

/// This object represents a service message about a video chat ended in the chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoChatEnded {
    /// Video chat duration in seconds
    pub duration: i64,
}

impl VideoChatEnded {
    /// Creates a `VideoChatEnded` with its required fields set.
    pub fn new(duration: i64) -> Self {
        Self { duration }
    }
}

/// This object represents a service message about new members invited to a video chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoChatParticipantsInvited {
    /// New members that were invited to the video chat
    pub users: Vec<User>,
}

impl VideoChatParticipantsInvited {
    /// Creates a `VideoChatParticipantsInvited` with its required fields set.
    pub fn new(users: Vec<User>) -> Self {
        Self { users }
    }
}

/// This object represents a service message about a video chat scheduled in the chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoChatScheduled {
    /// Point in time (Unix timestamp) when the video chat is supposed to be started by a chat administrator
    pub start_date: i64,
}

impl VideoChatScheduled {
    /// Creates a `VideoChatScheduled` with its required fields set.
    pub fn new(start_date: i64) -> Self {
        Self { start_date }
    }
}

/// This object represents a service message about a video chat started in the chat. Currently holds no
/// information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoChatStarted {}

impl VideoChatStarted {
    /// Creates a `VideoChatStarted` with its required fields set.
    pub fn new() -> Self {
        Self {}
    }
}

/// This object represents a video message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoNote {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots.
    /// Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Video width and height (diameter of the video message) as defined by the sender
    pub length: i64,
    /// Duration of the video in seconds as defined by the sender
    pub duration: i64,
    /// Optional. Video thumbnail
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
    /// Optional. File size in bytes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

impl VideoNote {
    /// Creates a `VideoNote` with its required fields set.
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        length: i64,
        duration: i64,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            length,
            duration,
            thumbnail: None,
            file_size: None,
        }
    }
}

/// This object represents a video file of a specific quality.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoQuality {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots.
    /// Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Video width
    pub width: i64,
    /// Video height
    pub height: i64,
    /// Codec that was used to encode the video, for example, "h264", "h265", or "av01"
    pub codec: String,
    /// Optional. File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

impl VideoQuality {
    /// Creates a `VideoQuality` with its required fields set.
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        width: i64,
        height: i64,
        codec: impl Into<String>,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            width,
            height,
            codec: codec.into(),
            file_size: None,
        }
    }
}

/// This object represents a voice note.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Voice {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots.
    /// Can't be used to download or reuse the file.
    pub file_unique_id: String,
    /// Duration of the audio in seconds as defined by the sender
    pub duration: i64,
    /// Optional. MIME type of the file as defined by the sender
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Optional. File size in bytes. It can be bigger than 2^31 and some programming languages may have
    /// difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed
    /// 64-bit integer or double-precision float type are safe for storing this value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

impl Voice {
    /// Creates a `Voice` with its required fields set.
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        duration: i64,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            duration,
            mime_type: None,
            file_size: None,
        }
    }
}

/// Describes data sent from a Web App to the bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebAppData {
    /// The data. Be aware that a bad client can send arbitrary data in this field.
    pub data: String,
    /// Text of the web_app keyboard button from which the Web App was opened. Be aware that a bad client
    /// can send arbitrary data in this field.
    pub button_text: String,
}

impl WebAppData {
    /// Creates a `WebAppData` with its required fields set.
    pub fn new(data: impl Into<String>, button_text: impl Into<String>) -> Self {
        Self {
            data: data.into(),
            button_text: button_text.into(),
        }
    }
}

/// Describes a Web App.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebAppInfo {
    /// An HTTPS URL of a Web App to be opened with additional data as specified in Initializing Web Apps
    pub url: String,
}

impl WebAppInfo {
    /// Creates a `WebAppInfo` with its required fields set.
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into() }
    }
}

/// Describes the current status of a webhook.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebhookInfo {
    /// Webhook URL, may be empty if webhook is not set up
    pub url: String,
    /// True, if a custom certificate was provided for webhook certificate checks
    pub has_custom_certificate: bool,
    /// Number of updates awaiting delivery
    pub pending_update_count: i64,
    /// Optional. Currently used webhook IP address
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// Optional. Unix time for the most recent error that happened when trying to deliver an update via
    /// webhook
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error_date: Option<i64>,
    /// Optional. Error message in human-readable format for the most recent error that happened when trying
    /// to deliver an update via webhook
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error_message: Option<String>,
    /// Optional. Unix time of the most recent error that happened when trying to synchronize available
    /// updates with Telegram datacenters
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_synchronization_error_date: Option<i64>,
    /// Optional. The maximum allowed number of simultaneous HTTPS connections to the webhook for update
    /// delivery
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_connections: Option<i64>,
    /// Optional. A list of update types the bot is subscribed to. Defaults to all update types except
    /// chat_member, message_reaction, and message_reaction_count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_updates: Option<Vec<String>>,
}

impl WebhookInfo {
    /// Creates a `WebhookInfo` with its required fields set.
    pub fn new(
        url: impl Into<String>,
        has_custom_certificate: bool,
        pending_update_count: i64,
    ) -> Self {
        Self {
            url: url.into(),
            has_custom_certificate,
            pending_update_count,
            ip_address: None,
            last_error_date: None,
            last_error_message: None,
            last_synchronization_error_date: None,
            max_connections: None,
            allowed_updates: None,
        }
    }
}

/// This object describes an HTML widget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Widget {
    /// Optional. Unique identifier of the shared widget, which can be used to send the widget again using
    /// the method sendSharedWidget; omitted if the widget isn't shared
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Optional. Width of the widget in logical pixels; omitted if the widget must occupy the whole width
    /// of the message bubble
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Optional. Height of the widget in logical pixels; omitted if the height of the widget isn't fixed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// HTML code of the widget
    pub html: String,
    /// Optional. Public data of the widget, which is available wherever the widget is shown. All messages
    /// with a shared widget have the same public data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_data: Option<String>,
    /// Optional. Data of the widget, which is specific to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_data: Option<String>,
}

impl Widget {
    /// Creates a `Widget` with its required fields set.
    pub fn new(html: impl Into<String>) -> Self {
        Self {
            id: None,
            width: None,
            height: None,
            html: html.into(),
            public_data: None,
            chat_data: None,
        }
    }
}

/// This object represents an incoming query from a widget in a message sent by the bot or via the bot.
/// Use answerWidgetQuery to answer the query. Each user can send at most 5 queries per 5 seconds to the
/// bot from all its widgets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WidgetQuery {
    /// Unique identifier for this query
    pub id: String,
    /// Sender
    pub from: User,
    /// Optional. Chat with the message containing the widget; omitted if the widget is in an inline message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat: Option<Chat>,
    /// Optional. Identifier of the message containing the widget; omitted if the widget is in an inline
    /// message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Optional. Identifier of the inline message containing the widget
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// Global identifier, uniquely corresponding to the chat to which the message with the widget was sent
    pub chat_instance: String,
    /// Optional. For widgets in inline messages, type of the chat to which the message was sent. Can be
    /// either "sender" for a private chat with the inline query sender, "private", "group", "supergroup",
    /// or "channel".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_type: Option<String>,
    /// Type of the query
    #[serde(rename = "type")]
    pub type_: WidgetQueryType,
    /// Data of the query, 1-64 bytes
    pub data: String,
    /// Optional. Unique identifier of the shared widget, which sent the query; omitted if the widget isn't
    /// shared
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget_id: Option<String>,
}

impl WidgetQuery {
    /// Creates a `WidgetQuery` with its required fields set.
    pub fn new(
        id: impl Into<String>,
        from: User,
        chat_instance: impl Into<String>,
        type_: WidgetQueryType,
        data: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            from,
            chat: None,
            message_id: None,
            inline_message_id: None,
            chat_instance: chat_instance.into(),
            chat_type: None,
            type_,
            data: data.into(),
            widget_id: None,
        }
    }
}

/// This object describes the type of a query from a widget. Currently, it can be one of -
/// WidgetQueryTypeData - WidgetQueryTypeSignData - WidgetQueryTypeSentTransaction
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WidgetQueryType {
    /// The query contains data for the bot.
    #[serde(rename = "data")]
    Data {
        /// Optional. TON wallet card of the user who sent the query, if it was sent to the bot along with the
        /// query
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wallet_card: Option<TonWalletCard>,
    },
    /// The query contains data signed by a TON wallet of the user who sent the query. The data is signed
    /// for the domain bot<bot_id>, where <bot_id> is the identifier of the bot.
    #[serde(rename = "sign_data")]
    SignData {
        /// The wallet that signed the data
        wallet: WidgetQueryWallet,
        /// JSON-serialized signed data
        sign_data: String,
    },
    /// The query notifies the bot about a transaction sent from a TON wallet of the user who sent the
    /// query.
    #[serde(rename = "sent_transaction")]
    SentTransaction {
        /// The wallet from which the transaction was sent
        wallet: WidgetQueryWallet,
        /// Value of msg_hash of the transaction
        msg_hash: String,
    },
}

/// The query contains data for the bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WidgetQueryTypeData {
    /// Type of the query, always "data"
    #[serde(rename = "type")]
    pub type_: String,
    /// Optional. TON wallet card of the user who sent the query, if it was sent to the bot along with the
    /// query
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wallet_card: Option<TonWalletCard>,
}

impl WidgetQueryTypeData {
    /// Creates a `WidgetQueryTypeData` with its required fields set.
    pub fn new() -> Self {
        Self {
            type_: "data".to_owned(),
            wallet_card: None,
        }
    }
}

impl From<WidgetQueryTypeData> for WidgetQueryType {
    fn from(value: WidgetQueryTypeData) -> Self {
        WidgetQueryType::Data {
            wallet_card: value.wallet_card,
        }
    }
}

/// The query notifies the bot about a transaction sent from a TON wallet of the user who sent the
/// query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WidgetQueryTypeSentTransaction {
    /// Type of the query, always "sent_transaction"
    #[serde(rename = "type")]
    pub type_: String,
    /// The wallet from which the transaction was sent
    pub wallet: WidgetQueryWallet,
    /// Value of msg_hash of the transaction
    pub msg_hash: String,
}

impl WidgetQueryTypeSentTransaction {
    /// Creates a `WidgetQueryTypeSentTransaction` with its required fields set.
    pub fn new(wallet: WidgetQueryWallet, msg_hash: impl Into<String>) -> Self {
        Self {
            type_: "sent_transaction".to_owned(),
            wallet,
            msg_hash: msg_hash.into(),
        }
    }
}

impl From<WidgetQueryTypeSentTransaction> for WidgetQueryType {
    fn from(value: WidgetQueryTypeSentTransaction) -> Self {
        WidgetQueryType::SentTransaction {
            wallet: value.wallet,
            msg_hash: value.msg_hash,
        }
    }
}

/// The query contains data signed by a TON wallet of the user who sent the query. The data is signed
/// for the domain bot<bot_id>, where <bot_id> is the identifier of the bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WidgetQueryTypeSignData {
    /// Type of the query, always "sign_data"
    #[serde(rename = "type")]
    pub type_: String,
    /// The wallet that signed the data
    pub wallet: WidgetQueryWallet,
    /// JSON-serialized signed data
    pub sign_data: String,
}

impl WidgetQueryTypeSignData {
    /// Creates a `WidgetQueryTypeSignData` with its required fields set.
    pub fn new(wallet: WidgetQueryWallet, sign_data: impl Into<String>) -> Self {
        Self {
            type_: "sign_data".to_owned(),
            wallet,
            sign_data: sign_data.into(),
        }
    }
}

impl From<WidgetQueryTypeSignData> for WidgetQueryType {
    fn from(value: WidgetQueryTypeSignData) -> Self {
        WidgetQueryType::SignData {
            wallet: value.wallet,
            sign_data: value.sign_data,
        }
    }
}

/// This object describes a TON wallet of the user, which is used in a query from a widget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WidgetQueryWallet {
    /// Address of the wallet
    pub address: String,
    /// Balance of the wallet, in the smallest units of the cryptocurrency, as a decimal number
    pub amount: String,
    /// Optional. Hex-encoded public key of the wallet; omitted if unknown
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    /// Optional. Base64-encoded serialized StateInit of the wallet contract; omitted if and only if
    /// public_key is omitted
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_init: Option<String>,
}

impl WidgetQueryWallet {
    /// Creates a `WidgetQueryWallet` with its required fields set.
    pub fn new(address: impl Into<String>, amount: impl Into<String>) -> Self {
        Self {
            address: address.into(),
            amount: amount.into(),
            public_key: None,
            state_init: None,
        }
    }
}

/// This object represents a service message about a user allowing a bot to write messages after adding
/// it to the attachment menu, launching a Web App from a link, or accepting an explicit request from a
/// Web App sent by the method requestWriteAccess, or about a user being invited to the private chat
/// with the bot by the owner of the bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WriteAccessAllowed {
    /// Optional. True, if the access was granted after the user accepted an explicit request from a Web App
    /// sent by the method requestWriteAccess
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_request: Option<bool>,
    /// Optional. Name of the Web App, if the access was granted when the Web App was launched from a link
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app_name: Option<String>,
    /// Optional. True, if the access was granted when the bot was added to the attachment or side menu
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_attachment_menu: Option<bool>,
    /// Optional. The owner of the bot, if the access was granted when the owner invited the user to the
    /// private chat with the bot. Bot owners can invite up to 10 users at once by pressing the link
    /// https://t.me/botinvite/<bot_username>.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inviter: Option<User>,
}

impl WriteAccessAllowed {
    /// Creates a `WriteAccessAllowed` with its required fields set.
    pub fn new() -> Self {
        Self {
            from_request: None,
            web_app_name: None,
            from_attachment_menu: None,
            inviter: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InputRichMessageMediaMedia {
    /// Represents an animation file (GIF or H.264/MPEG-4 AVC video without sound) to be sent.
    #[serde(rename = "animation")]
    Animation {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Caption of the animation to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the animation caption. See formatting options for more
        /// details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Animation width
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<i64>,
        /// Optional. Animation height
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<i64>,
        /// Optional. Animation duration in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
        /// Optional. Pass True if the animation needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
    /// Represents an audio file to be treated as music to be sent.
    #[serde(rename = "audio")]
    Audio {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Caption of the audio to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the audio caption. See formatting options for more details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Duration of the audio in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
        /// Optional. Performer of the audio
        #[serde(default, skip_serializing_if = "Option::is_none")]
        performer: Option<String>,
        /// Optional. Title of the audio
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
    },
    /// Represents a general file to be sent.
    #[serde(rename = "document")]
    Document {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Caption of the document to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the document caption. See formatting options for more
        /// details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Disables automatic server-side content type detection for files uploaded using
        /// multipart/form-data. Always True, if the document is sent as part of an album.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        disable_content_type_detection: Option<bool>,
    },
    /// Represents a photo to be sent.
    #[serde(rename = "photo")]
    Photo {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Caption of the photo to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the photo caption. See formatting options for more details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Pass True if the photo needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
    /// Represents a video to be sent.
    #[serde(rename = "video")]
    Video {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is
        /// supported server-side. The thumbnail should be in JPEG format and less than 200 kB in size. A
        /// thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using
        /// multipart/form-data. Thumbnails can't be reused and can be only uploaded as a new file, so you can
        /// pass "attach://<file_attach_name>" if the thumbnail was uploaded using multipart/form-data under
        /// <file_attach_name>. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        /// Optional. Cover for the video in the message. Pass a file_id to send a file that exists on the
        /// Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or
        /// pass "attach://<file_attach_name>" to upload a new one using multipart/form-data under
        /// <file_attach_name> name. More information on Sending Files:
        /// https://core.telegram.org/bots/api#sending-files
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cover: Option<String>,
        /// Optional. Start timestamp for the video in the message
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start_timestamp: Option<i64>,
        /// Optional. Caption of the video to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the video caption. See formatting options for more details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Pass True if the caption must be shown above the message media
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show_caption_above_media: Option<bool>,
        /// Optional. Video width
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<i64>,
        /// Optional. Video height
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<i64>,
        /// Optional. Video duration in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
        /// Optional. Pass True if the uploaded video is suitable for streaming
        #[serde(default, skip_serializing_if = "Option::is_none")]
        supports_streaming: Option<bool>,
        /// Optional. Pass True if the video needs to be covered with a spoiler animation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_spoiler: Option<bool>,
    },
    /// Represents a voice message file to be sent.
    #[serde(rename = "voice_note")]
    VoiceNote {
        /// File to send. Pass a file_id to send a file that exists on the Telegram servers (recommended), pass
        /// an HTTP URL for Telegram to get a file from the Internet, or pass "attach://<file_attach_name>" to
        /// upload a new one using multipart/form-data under <file_attach_name> name. More information on
        /// Sending Files: https://core.telegram.org/bots/api#sending-files
        media: String,
        /// Optional. Caption of the voice message to be sent, 0-1024 characters after entities parsing
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        /// Optional. Mode for parsing entities in the voice message caption. See formatting options for more
        /// details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parse_mode: Option<String>,
        /// Optional. List of special entities that appear in the caption, which can be specified instead of
        /// parse_mode
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption_entities: Option<Vec<MessageEntity>>,
        /// Optional. Duration of the voice message in seconds
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<i64>,
    },
}

/// A message that may be inaccessible to the bot (deleted or too old).
#[derive(Debug, Clone, PartialEq)]
pub enum MaybeInaccessibleMessage {
    Message(Box<Message>),
    Inaccessible(InaccessibleMessage),
}

impl Serialize for MaybeInaccessibleMessage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            MaybeInaccessibleMessage::Message(message) => message.serialize(serializer),
            MaybeInaccessibleMessage::Inaccessible(message) => message.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for MaybeInaccessibleMessage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let inaccessible = value.get("date").and_then(serde_json::Value::as_i64) == Some(0);
        if inaccessible {
            serde_json::from_value(value)
                .map(MaybeInaccessibleMessage::Inaccessible)
                .map_err(serde::de::Error::custom)
        } else {
            serde_json::from_value(value)
                .map(|message| MaybeInaccessibleMessage::Message(Box::new(message)))
                .map_err(serde::de::Error::custom)
        }
    }
}

/// Rich text: a plain string, a list of rich text parts, or a styled object.
#[derive(Debug, Clone, PartialEq)]
pub enum RichText {
    Text(String),
    List(Vec<RichText>),
    Bold(Box<RichTextBold>),
    Italic(Box<RichTextItalic>),
    Underline(Box<RichTextUnderline>),
    Strikethrough(Box<RichTextStrikethrough>),
    Spoiler(Box<RichTextSpoiler>),
    DateTime(Box<RichTextDateTime>),
    TextMention(Box<RichTextTextMention>),
    Subscript(Box<RichTextSubscript>),
    Superscript(Box<RichTextSuperscript>),
    Marked(Box<RichTextMarked>),
    Code(Box<RichTextCode>),
    CustomEmoji(Box<RichTextCustomEmoji>),
    MathematicalExpression(Box<RichTextMathematicalExpression>),
    Url(Box<RichTextUrl>),
    EmailAddress(Box<RichTextEmailAddress>),
    PhoneNumber(Box<RichTextPhoneNumber>),
    BankCardNumber(Box<RichTextBankCardNumber>),
    TonAddress(Box<RichTextTonAddress>),
    Mention(Box<RichTextMention>),
    Hashtag(Box<RichTextHashtag>),
    Cashtag(Box<RichTextCashtag>),
    BotCommand(Box<RichTextBotCommand>),
    Button(Box<RichTextButton>),
    Anchor(Box<RichTextAnchor>),
    AnchorLink(Box<RichTextAnchorLink>),
    Reference(Box<RichTextReference>),
    ReferenceLink(Box<RichTextReferenceLink>),
}

impl Serialize for RichText {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            RichText::Text(text) => serializer.serialize_str(text),
            RichText::List(list) => list.serialize(serializer),
            RichText::Bold(v) => v.serialize(serializer),
            RichText::Italic(v) => v.serialize(serializer),
            RichText::Underline(v) => v.serialize(serializer),
            RichText::Strikethrough(v) => v.serialize(serializer),
            RichText::Spoiler(v) => v.serialize(serializer),
            RichText::DateTime(v) => v.serialize(serializer),
            RichText::TextMention(v) => v.serialize(serializer),
            RichText::Subscript(v) => v.serialize(serializer),
            RichText::Superscript(v) => v.serialize(serializer),
            RichText::Marked(v) => v.serialize(serializer),
            RichText::Code(v) => v.serialize(serializer),
            RichText::CustomEmoji(v) => v.serialize(serializer),
            RichText::MathematicalExpression(v) => v.serialize(serializer),
            RichText::Url(v) => v.serialize(serializer),
            RichText::EmailAddress(v) => v.serialize(serializer),
            RichText::PhoneNumber(v) => v.serialize(serializer),
            RichText::BankCardNumber(v) => v.serialize(serializer),
            RichText::TonAddress(v) => v.serialize(serializer),
            RichText::Mention(v) => v.serialize(serializer),
            RichText::Hashtag(v) => v.serialize(serializer),
            RichText::Cashtag(v) => v.serialize(serializer),
            RichText::BotCommand(v) => v.serialize(serializer),
            RichText::Button(v) => v.serialize(serializer),
            RichText::Anchor(v) => v.serialize(serializer),
            RichText::AnchorLink(v) => v.serialize(serializer),
            RichText::Reference(v) => v.serialize(serializer),
            RichText::ReferenceLink(v) => v.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for RichText {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        match &value {
            serde_json::Value::String(text) => Ok(RichText::Text(text.clone())),
            serde_json::Value::Array(_) => serde_json::from_value(value)
                .map(RichText::List)
                .map_err(serde::de::Error::custom),
            serde_json::Value::Object(map) => {
                let kind = map
                    .get("type")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default();
                macro_rules! variant {
                    ($name:ident, $ty:ty) => {
                        serde_json::from_value(value)
                            .map(|v| RichText::$name(Box::new(v)))
                            .map_err(serde::de::Error::custom)
                    };
                }
                match kind {
                    "bold" => variant!(Bold, RichTextBold),
                    "italic" => variant!(Italic, RichTextItalic),
                    "underline" => variant!(Underline, RichTextUnderline),
                    "strikethrough" => variant!(Strikethrough, RichTextStrikethrough),
                    "spoiler" => variant!(Spoiler, RichTextSpoiler),
                    "date_time" => variant!(DateTime, RichTextDateTime),
                    "text_mention" => variant!(TextMention, RichTextTextMention),
                    "subscript" => variant!(Subscript, RichTextSubscript),
                    "superscript" => variant!(Superscript, RichTextSuperscript),
                    "marked" => variant!(Marked, RichTextMarked),
                    "code" => variant!(Code, RichTextCode),
                    "custom_emoji" => variant!(CustomEmoji, RichTextCustomEmoji),
                    "mathematical_expression" => {
                        variant!(MathematicalExpression, RichTextMathematicalExpression)
                    }
                    "url" => variant!(Url, RichTextUrl),
                    "email_address" => variant!(EmailAddress, RichTextEmailAddress),
                    "phone_number" => variant!(PhoneNumber, RichTextPhoneNumber),
                    "bank_card_number" => variant!(BankCardNumber, RichTextBankCardNumber),
                    "ton_address" => variant!(TonAddress, RichTextTonAddress),
                    "mention" => variant!(Mention, RichTextMention),
                    "hashtag" => variant!(Hashtag, RichTextHashtag),
                    "cashtag" => variant!(Cashtag, RichTextCashtag),
                    "bot_command" => variant!(BotCommand, RichTextBotCommand),
                    "button" => variant!(Button, RichTextButton),
                    "anchor" => variant!(Anchor, RichTextAnchor),
                    "anchor_link" => variant!(AnchorLink, RichTextAnchorLink),
                    "reference" => variant!(Reference, RichTextReference),
                    "reference_link" => variant!(ReferenceLink, RichTextReferenceLink),
                    other => Err(serde::de::Error::custom(format!(
                        "unknown RichText type: {other}"
                    ))),
                }
            }
            _ => Err(serde::de::Error::custom(
                "RichText must be a string, array, or object",
            )),
        }
    }
}
