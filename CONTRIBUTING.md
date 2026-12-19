# Contributing to AunuTG

Thanks for your interest in AunuTG. Contributions of all sizes are welcome.

## Development setup

```bash
git clone https://github.com/AunuCore/AunuTG
cd AunuTG
cargo test
```

## Before opening a pull request

- `cargo fmt` — formatting is enforced by CI.
- `cargo clippy --all-targets -- -D warnings` — AunuTG lints with Clippy pedantic.
- `cargo test` — all tests must pass. New behavior needs a test; the mock Bot
  API server in `tests/mock_api.rs` makes request-shape tests easy.
- New Bot API methods should follow the existing builder pattern in
  `src/methods.rs` and get a `Bot` entry point in `src/client.rs`.
- Public API changes need a `CHANGELOG.md` entry under an "Unreleased" heading.

## Bot API updates

When Telegram ships a new Bot API version, open an issue or PR referencing the
official changelog entry. Type additions should keep deserialization
forward-compatible (unknown fields ignored, new fields optional).

## Reporting bugs

Include the AunuTG version, the Bot API method involved, and — when possible —
the raw JSON response from Telegram (with your bot token redacted).
