//! Inline keyboard bot: /vote sends buttons, taps are answered and counted.
//!
//! Run with: `TELEGRAM_BOT_TOKEN=<token> cargo run --example keyboard_bot`

use aunutg::{
    Bot, InlineKeyboardButton, InlineKeyboardMarkup, MaybeInaccessibleMessage, Poller, ReplyMarkup,
};
use std::collections::HashMap;

#[tokio::main]
async fn main() -> aunutg::Result<()> {
    let bot = Bot::from_env()?;
    bot.set_my_commands(vec![aunutg::BotCommand::new("vote", "Start a vote")])
        .send()
        .await?;
    println!("Keyboard bot running. Send /vote in a chat.");

    let mut votes: HashMap<String, u32> = HashMap::new();
    let mut poller = Poller::new(bot.clone());
    poller.drop_pending().await?;

    loop {
        let update = poller.next().await;

        if let Some(message) = &update.message {
            if let Some(("vote", _)) = message.command() {
                let markup = InlineKeyboardMarkup::row(vec![
                    InlineKeyboardButton::callback("Rust 🦀", "vote:rust"),
                    InlineKeyboardButton::callback("Go 🐹", "vote:go"),
                    InlineKeyboardButton::callback("TypeScript", "vote:ts"),
                ]);
                bot.send_message(message.chat.id, "Best language for bots?")
                    .reply_markup(ReplyMarkup::Inline(markup))
                    .send()
                    .await?;
            }
        }

        if let Some(query) = &update.callback_query {
            if let Some(choice) = query.data.as_deref().and_then(|d| d.strip_prefix("vote:")) {
                let count = votes.entry(choice.to_owned()).or_insert(0);
                *count += 1;
                bot.answer_callback_query(query.id.clone())
                    .text(format!("{choice}: {count} vote(s)"))
                    .send()
                    .await?;
                if let Some(MaybeInaccessibleMessage::Message(message)) = &query.message {
                    let summary = votes
                        .iter()
                        .map(|(k, v)| format!("{k}: {v}"))
                        .collect::<Vec<_>>()
                        .join("\n");
                    bot.edit_message_text()
                        .text(format!("Best language for bots?\n\n{summary}"))
                        .chat_id(message.chat.id)
                        .message_id(message.message_id)
                        .send()
                        .await?;
                }
            }
        }
    }
}
