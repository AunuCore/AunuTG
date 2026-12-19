# Changelog

All notable changes to AunuTG are documented here. This project follows
[Semantic Versioning](https://semver.org).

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
