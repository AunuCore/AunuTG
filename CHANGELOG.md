# Changelog

All notable changes to AunuTG are documented here. This project follows
[Semantic Versioning](https://semver.org).

## [0.2.0] - 2026-12-19

Complete Bot API coverage release.

### Added

- **Every Bot API 10.5 type and method** — 426 types and 194 methods,
  generated from the official Bot API specification (`tools/generate.py`).
  A coverage test asserts that no method or type is missing.
- Media groups and paid media with `attach://` uploads via the builder
  `.attach(name, file)` method.
- Payments (invoices, Stars), inline mode (all result types), polls and
  quizzes, chat administration, forum topics, stories, gifts, business
  accounts, rich messages and rich text, passport, games — all typed.
- Ergonomic `new()` constructors on every type, `From` conversions from
  union subtypes, and hand-written helpers (`Message::command`,
  `ChatMember::is_admin`, `Update::effective_message`, `reply_to` on send
  builders, keyboard button constructors).
- 41 tests: mock Bot API server tests plus round-trip coverage tests for
  buttons, media, polls, payments, inline results, rich text, and more.

### Changed

- `send*` builders take `chat_id` as the first constructor argument
  (Bot API 10.5 marks it conditionally required for ephemeral messages).
- `editMessageText` and friends follow the spec: all parameters are
  optional setters (`.text(..).chat_id(..).message_id(..)`).
- `CallbackQuery.message` is now `MaybeInaccessibleMessage`, as in the
  Bot API; `Update` message fields are boxed to keep the struct small.

### Removed

- The hand-written partial method set from 0.1.0 (superseded by the
  generated complete set). 0.1.0 is yanked on crates.io.

## [0.1.0] - 2026-12-19

### Added

- Initial release of AunuTG, a typed Telegram Bot API client library for Rust
  targeting **Bot API 10.5**.
- Core types: `User`, `BotFullInfo` (10.5), `Chat`, `ChatFullInfo`, `Message`,
  `Update` with kind detection, `CallbackQuery`, `InlineQuery`, `ChatMember`,
  keyboards, reactions, polls, and forward-compatible deserialization.
- Builder-style methods: `sendMessage`, `sendPhoto`, `sendDocument`,
  `sendVideo`, `sendAudio`, `sendVoice`, `sendSticker`, `sendChatAction`,
  `editMessageText`, `deleteMessage`, `answerCallbackQuery`, `forwardMessage`,
  `copyMessage`, `pinChatMessage`, `banChatMember`, `unbanChatMember`,
  `getUpdates`, `setWebhook`, `sendDice`, `setMessageReaction`,
  `answerInlineQuery`, `sendPoll`, plus direct `getMe`, `getFile`, `getChat`,
  `getChatAdministrators`, `getChatMember`, `leaveChat`, `setMyCommands`,
  `getMyCommands`, `setMySettings` (10.5), `getWebhookInfo`, `deleteWebhook`.
- Long-polling transport (`Poller`) with offset tracking, drop-pending, and
  internal error backoff.
- Webhook helpers: `parse_update` and constant-time `verify_secret`.
- Automatic flood-control retries honoring `retry_after` (configurable).
- File uploads (bytes/path via multipart) and downloads by path or `file_id`.
- Raw `Bot::call` escape hatch for methods without a typed builder yet.
- Examples: `echo_bot`, `keyboard_bot`. Mock-server integration tests.
