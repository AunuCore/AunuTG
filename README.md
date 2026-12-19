# AunuTG

[![CI](https://github.com/AunuCore/AunuTG/actions/workflows/ci.yml/badge.svg)](https://github.com/AunuCore/AunuTG/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/aunutg.svg)](https://crates.io/crates/aunutg)
[![Docs.rs](https://docs.rs/aunutg/badge.svg)](https://docs.rs/aunutg)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**AunuTG is a Telegram Bot API client library for Rust** — the library itself, not a bot framework. It gives you complete, typed, ergonomic access to the Bot API and stays out of your architecture: no command framework, no dialogue state machine, no opinions about how your bot is structured. Bring your own router, state, and structure; AunuTG handles the wire.

Maintained by [AunuCore](https://aunucore.cv). Targets **Telegram Bot API 10.5**.

## Why AunuTG

- **Current** — Bot API 10.5 types from day one: `BotFullInfo` from `getMe`, `setMySettings`, and forward-compatible deserialization so future Bot API fields never break your build.
- **Typed builders** — every method is a builder with compile-time required fields: `bot.send_message(chat, text).parse_mode(ParseMode::Html).send().await`.
- **Flood control built in** — 429 responses honor Telegram's `retry_after` automatically (configurable), and errors carry `migrate_to_chat_id`.
- **Both transports** — long polling via `Poller` (offset tracking, drop-pending, internal backoff) and webhooks via `parse_update` + constant-time `verify_secret`.
- **Tested against a fake Bot API** — the test suite runs a local mock server: request shapes, multipart uploads, polling offsets, and 429 retries are all covered.
- **Small and honest** — four dependencies (`serde`, `serde_json`, `reqwest`, `tokio`), MIT license, no macros generating your API surface, and a raw `Bot::call` escape hatch for anything without a builder yet.

## Quick start

```toml
[dependencies]
aunutg = "0.1"
tokio = { version = "1", features = ["full"] }
```

```rust
use aunutg::{Bot, ParseMode, Poller};

#[tokio::main]
async fn main() -> aunutg::Result<()> {
    let bot = Bot::from_env()?; // TELEGRAM_BOT_TOKEN
    let me = bot.get_me().await?;
    println!("Logged in as @{}", me.username.as_deref().unwrap_or("?"));

    let mut poller = Poller::new(bot.clone());
    poller.drop_pending().await?;
    loop {
        let update = poller.next().await;
        if let Some(message) = update.message {
            if let Some(("ping", _)) = message.command() {
                bot.send_message(message.chat.id, "pong 🏓")
                    .reply_to(message.message_id)
                    .send()
                    .await?;
            }
        }
    }
}
```

Run the bundled examples:

```bash
TELEGRAM_BOT_TOKEN=<token> cargo run --example echo_bot
TELEGRAM_BOT_TOKEN=<token> cargo run --example keyboard_bot
```

## What's covered

| Area | Highlights |
|---|---|
| Messages | send/edit/delete/forward/copy, parse modes, entities, link previews, reply parameters |
| Media | photo, document, video, audio, voice, sticker — by `file_id`, URL, bytes, or local path (multipart upload) |
| Keyboards | inline keyboards, reply keyboards, callback queries, Web App buttons |
| Inline mode | inline queries, article/photo/document results |
| Chats | `getChat`, administrators, member info, ban/unban, pin, leave |
| Polls & dice | `sendPoll` (including quiz mode), `sendDice`, message reactions |
| Bot config | `setMyCommands` with scopes, `setMySettings` (10.5), webhook management |
| Files | `getFile`, download by path or `file_id` |
| Escape hatch | `bot.call("anyMethod", &params)` for full raw access |

## Webhooks

```rust
let update = aunutg::parse_update(&request_body)?;
if !aunutg::verify_secret(header_secret, &expected_secret) {
    // reject the request
}
bot.set_webhook("https://example.com/webhook")
    .secret_token("a-long-random-secret")
    .send()
    .await?;
```

## Flood control

By default, a 429 response waits `retry_after` seconds (capped at 60s) and retries up to 3 times:

```rust
let bot = Bot::new(token).with_retry(aunutg::RetryConfig { max_retries: 5, max_wait_secs: 120 });
```

## Local Bot API servers

```rust
let bot = Bot::new(token).with_api_root("http://localhost:8081");
```

## Roadmap

- Media groups (`sendMediaGroup`) and remaining long-tail methods as typed builders
- Payments (invoices, Telegram Stars) builders
- Business accounts, stories, and giveaways types
- Optional `axum` webhook integration feature

## Documentation

Full API reference: [docs.rs/aunutg](https://docs.rs/aunutg). Bahasa Indonesia: [README.id.md](README.id.md).

## License

MIT © AunuCore. See [LICENSE](LICENSE).

AunuTG is an independent open-source project and is not affiliated with Telegram.
