# AunuTG

**AunuTG adalah library klien Telegram Bot API untuk Rust** — library-nya langsung, bukan framework bot. AunuTG memberi akses Bot API yang lengkap, bertipe, dan ergonomis, tanpa mengatur arsitektur botmu: tidak ada framework command, tidak ada state machine dialog, tidak ada opini soal struktur bot. Router, state, dan struktur sepenuhnya milikmu; AunuTG mengurus komunikasinya.

Dikembangkan oleh [AunuCore](https://aunucore.cv). Menargetkan **Telegram Bot API 10.5**.

## Kenapa AunuTG

- **Selalu mutakhir** — tipe Bot API 10.5 sejak awal: `BotFullInfo` dari `getMe`, `setMySettings`, dan deserialisasi yang toleran terhadap field baru sehingga rilis Bot API berikutnya tidak merusak build-mu.
- **Builder bertipe** — setiap method adalah builder dengan field wajib yang dicek saat kompilasi: `bot.send_message(chat, text).parse_mode(ParseMode::Html).send().await`.
- **Flood control bawaan** — respons 429 otomatis menunggu `retry_after` dari Telegram (dapat diatur), dan error membawa `migrate_to_chat_id`.
- **Dua transport** — long polling lewat `Poller` (pelacakan offset, drop-pending, backoff internal) dan webhook lewat `parse_update` + `verify_secret` constant-time.
- **Diuji melawan Bot API palsu** — test suite menjalankan mock server lokal: bentuk request, upload multipart, offset polling, dan retry 429 semuanya tercakup.
- **Kecil dan jujur** — empat dependensi (`serde`, `serde_json`, `reqwest`, `tokio`), lisensi MIT, tanpa makro yang menggenerasi API-mu, plus jalur mentah `Bot::call` untuk method yang belum punya builder.

## Mulai cepat

```toml
[dependencies]
aunutg = "0.1"
tokio = { version = "1", features = ["full"] }
```

```rust
use aunutg::{Bot, Poller};

#[tokio::main]
async fn main() -> aunutg::Result<()> {
    let bot = Bot::from_env()?; // TELEGRAM_BOT_TOKEN
    let me = bot.get_me().await?;
    println!("Masuk sebagai @{}", me.username.as_deref().unwrap_or("?"));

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

Jalankan contoh bawaannya:

```bash
TELEGRAM_BOT_TOKEN=<token> cargo run --example echo_bot
TELEGRAM_BOT_TOKEN=<token> cargo run --example keyboard_bot
```

## Cakupan fitur

- Pesan: kirim/edit/hapus/forward/copy, parse mode, entities, link preview, reply parameters
- Media: foto, dokumen, video, audio, voice, sticker — lewat `file_id`, URL, bytes, atau path lokal (upload multipart)
- Keyboard: inline keyboard, reply keyboard, callback query, tombol Web App
- Inline mode: inline query, hasil article/photo/document
- Chat: `getChat`, administrator, info member, ban/unban, pin, leave
- Poll & dice: `sendPoll` (termasuk mode quiz), `sendDice`, reaksi pesan
- Konfigurasi bot: `setMyCommands` dengan scope, `setMySettings` (10.5), manajemen webhook
- File: `getFile`, unduh lewat path atau `file_id`
- Jalur mentah: `bot.call("methodApaPun", &params)` untuk akses penuh

## Lisensi

MIT © AunuCore. Lihat [LICENSE](LICENSE).

AunuTG adalah proyek open source independen dan tidak berafiliasi dengan Telegram. Dokumentasi lengkap (Bahasa Inggris): [README.md](README.md) dan [docs.rs/aunutg](https://docs.rs/aunutg).
