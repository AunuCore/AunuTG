//! # `AunuTG`
//!
//! A clean, typed **Telegram Bot API client library** for Rust — the library
//! itself, not a bot framework. `AunuTG` gives you complete, ergonomic access
//! to the Bot API and stays out of your architecture: no command framework,
//! no dialogue state machine, no opinions about how your bot is structured.
//!
//! - **Bot API 10.5 types** — `BotFullInfo`, `setMySettings`, and the rest of
//!   the current API, with forward-compatible deserialization
//! - **Builder-style methods** — `bot.send_message(chat, text).parse_mode(..).send().await`
//! - **Polling and webhook transports** — [`Poller`] for long polling,
//!   [`parse_update`] + [`verify_secret`] for webhook servers
//! - **Flood control built in** — 429 responses honor `retry_after` automatically
//! - **File uploads and downloads** — `file_id`, URL, bytes, or local path
//! - **Raw escape hatch** — [`Bot::call`] for any method without a builder yet
//!
//! ## Quick start
//!
//! ```no_run
//! use aunutg::{Bot, Poller};
//!
//! #[tokio::main]
//! async fn main() -> aunutg::Result<()> {
//!     let bot = Bot::from_env()?;
//!     let me = bot.get_me().await?;
//!     println!("Logged in as @{}", me.username.as_deref().unwrap_or("?"));
//!
//!     let mut poller = Poller::new(bot.clone());
//!     poller.drop_pending().await?;
//!     loop {
//!         let update = poller.next().await;
//!         if let Some(message) = update.message {
//!             if let Some((command, _args)) = message.command() {
//!                 if command == "ping" {
//!                     bot.send_message(message.chat.id, "pong 🏓")
//!                         .reply_to(message.message_id)
//!                         .send()
//!                         .await?;
//!                 }
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! ## Feature highlights
//!
//! - Inline keyboards, reply keyboards, reactions, polls, dice, inline mode
//! - Chat administration: administrators, ban/unban, pin, leave
//! - `setMyCommands` with scopes, `setMySettings` (Bot API 10.5)
//! - Mock-tested: the test suite runs against a local fake Bot API server

pub mod client;
pub mod error;
pub mod methods;
pub mod polling;
pub mod types;
pub mod webhook;

pub use client::{Bot, RetryConfig};
pub use error::{ApiError, Error, Result};
pub use polling::Poller;
#[allow(clippy::wildcard_imports)]
pub use types::*;
pub use webhook::{parse_update, parse_update_str, verify_secret};

/// The Telegram Bot API version this crate targets.
pub const BOT_API_VERSION: &str = "10.5";
