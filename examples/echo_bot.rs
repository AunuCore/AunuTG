//! Echo bot: replies to /ping, /start and echoes other text.
//!
//! Run with: `TELEGRAM_BOT_TOKEN=<token> cargo run --example echo_bot`

use aunutg::{Bot, ParseMode, Poller};

#[tokio::main]
async fn main() -> aunutg::Result<()> {
    let bot = Bot::from_env()?;
    let me = bot.get_me().await?;
    println!(
        "AunuTG echo bot running as @{}",
        me.username.as_deref().unwrap_or("?")
    );

    let mut poller = Poller::new(bot.clone()).timeout(30);
    poller.drop_pending().await?;

    loop {
        let update = poller.next().await;
        let Some(message) = update.message else {
            continue;
        };
        let Some(text) = message.text.clone() else {
            continue;
        };

        match message.command() {
            Some(("ping", _)) => {
                bot.send_message(message.chat.id, "pong 🏓")
                    .reply_to(message.message_id)
                    .send()
                    .await?;
            }
            Some(("start", _)) => {
                bot.send_message(
                    message.chat.id,
                    "Hello! I am an <b>AunuTG</b> echo bot. Send me anything.",
                )
                .parse_mode(ParseMode::Html)
                .send()
                .await?;
            }
            _ => {
                bot.send_message(message.chat.id, text).send().await?;
            }
        }
    }
}
