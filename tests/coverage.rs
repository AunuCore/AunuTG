#![allow(clippy::wildcard_imports)]

//! Full-coverage checks: every Bot API type/method exists, and the feature
//! areas bots actually use (buttons, media, polls, payments, inline mode,
//! rich text) round-trip correctly.

use aunutg::*;

#[test]
fn spec_coverage_all_methods_and_types() {
    let spec: serde_json::Value =
        serde_json::from_str(include_str!("../tools/botapi-10.5.json")).unwrap();
    let methods_src = include_str!("../src/methods.rs");
    let types_src = include_str!("../src/types.rs");

    let methods = spec["methods"].as_object().unwrap();
    assert_eq!(methods.len(), 194, "Bot API 10.5 method count changed");
    for name in methods.keys() {
        assert!(
            methods_src.contains(&format!("\"{name}\"")),
            "method {name} missing from generated builders"
        );
    }

    let types = spec["types"].as_object().unwrap();
    assert_eq!(types.len(), 426, "Bot API 10.5 type count changed");
    for name in types.keys() {
        if name == "InputFile" {
            continue; // hand-written
        }
        assert!(
            types_src.contains(&format!("pub struct {name}"))
                || types_src.contains(&format!("pub enum {name}")),
            "type {name} missing from generated types"
        );
    }
}

#[test]
fn photo_message_with_buttons_parses() {
    let message: Message = serde_json::from_str(
        r#"{"message_id":10,"date":1700000000,"chat":{"id":-100,"type":"supergroup","title":"G"},
            "from":{"id":7,"is_bot":false,"first_name":"A"},
            "photo":[{"file_id":"small","file_unique_id":"u1","width":90,"height":90},
                     {"file_id":"big","file_unique_id":"u2","width":800,"height":800,"file_size":12345}],
            "caption":"look at this",
            "caption_entities":[{"type":"bold","offset":0,"length":4}],
            "reply_markup":{"inline_keyboard":[[{"text":"Open","web_app":{"url":"https://example.com"}},
                                                {"text":"Vote","callback_data":"v:1"}]]}}"#,
    )
    .unwrap();
    assert_eq!(message.photo.as_ref().unwrap().len(), 2);
    assert_eq!(message.text_or_caption(), Some("look at this"));
    let markup = message.reply_markup.unwrap();
    assert_eq!(
        markup.inline_keyboard[0][0].web_app.as_ref().unwrap().url,
        "https://example.com"
    );
    assert_eq!(
        markup.inline_keyboard[0][1].callback_data.as_deref(),
        Some("v:1")
    );
}

#[test]
fn reply_keyboard_with_request_buttons_serializes() {
    let mut share = KeyboardButton::new("Share contact");
    share.request_contact = Some(true);
    let markup = ReplyKeyboardMarkup::new(vec![vec![share, KeyboardButton::new("Menu")]]);
    let json = serde_json::to_value(ReplyMarkup::Reply(markup)).unwrap();
    assert_eq!(json["keyboard"][0][0]["request_contact"], true);
    assert_eq!(json["keyboard"][0][1]["text"], "Menu");
}

#[test]
fn poll_round_trip() {
    let poll: Poll = serde_json::from_str(
        r#"{"id":"p1","question":"Best language?","options":[{"persistent_id":"o1","text":"Rust","voter_count":3},{"persistent_id":"o2","text":"Go","voter_count":1}],
            "total_voter_count":4,"is_closed":false,"is_anonymous":true,"type":"regular","allows_multiple_answers":false,
            "allows_revoting":true,"members_only":false,"country_codes":[]}"#,
    )
    .unwrap();
    assert_eq!(poll.options.len(), 2);
    assert_eq!(poll.options[0].voter_count, 3);

    let option = InputPollOption::new("Rust");
    let json = serde_json::to_value(&option).unwrap();
    assert_eq!(json["text"], "Rust");
}

#[test]
fn invoice_types_serialize() {
    let prices = vec![
        LabeledPrice::new("Pro plan", 500),
        LabeledPrice::new("Tax", 25),
    ];
    let json = serde_json::to_value(&prices).unwrap();
    assert_eq!(json[0]["label"], "Pro plan");
    assert_eq!(json[0]["amount"], 500);

    let content = InputMessageContent::InputInvoiceMessageContent(Box::new(
        InputInvoiceMessageContent::new("Title", "Desc", "payload-1", "XTR", prices),
    ));
    let json = serde_json::to_value(&content).unwrap();
    assert_eq!(json["currency"], "XTR");
    assert_eq!(json["prices"][1]["amount"], 25);
}

#[test]
fn inline_cached_result_discrimination() {
    let cached: InlineQueryResult = serde_json::from_str(
        r#"{"type":"photo","id":"1","photo_file_id":"FILEID","title":"Cached"}"#,
    )
    .unwrap();
    assert!(matches!(
        cached,
        InlineQueryResult::InlineQueryResultCachedPhoto(_)
    ));

    let fresh: InlineQueryResult = serde_json::from_str(
        r#"{"type":"photo","id":"2","photo_url":"https://example.com/p.jpg","thumbnail_url":"https://example.com/t.jpg"}"#,
    )
    .unwrap();
    assert!(matches!(
        fresh,
        InlineQueryResult::InlineQueryResultPhoto(_)
    ));
}

#[test]
fn rich_text_nested_round_trip() {
    let rich: RichText = serde_json::from_str(
        r#"{"type":"bold","text":[{"type":"italic","text":"nested"}," and plain"]}"#,
    )
    .unwrap();
    match &rich {
        RichText::Bold(bold) => match &*bold.text {
            RichText::List(parts) => {
                assert!(matches!(parts[0], RichText::Italic(_)));
                assert!(matches!(parts[1], RichText::Text(_)));
            }
            other => panic!("expected list, got {other:?}"),
        },
        other => panic!("expected bold, got {other:?}"),
    }
    let json = serde_json::to_value(&rich).unwrap();
    assert_eq!(json["type"], "bold");
    assert_eq!(json["text"][0]["type"], "italic");
}

#[test]
fn inaccessible_message_detection() {
    let query: CallbackQuery = serde_json::from_str(
        r#"{"id":"q1","from":{"id":7,"is_bot":false,"first_name":"A"},"chat_instance":"ci",
            "message":{"message_id":5,"date":0,"chat":{"id":5,"type":"private"}}}"#,
    )
    .unwrap();
    assert!(matches!(
        query.message,
        Some(MaybeInaccessibleMessage::Inaccessible(_))
    ));
}

#[test]
fn input_media_standalone_to_union() {
    let photo = InputMediaPhoto::new("attach://p1");
    let media: InputMedia = photo.into();
    let json = serde_json::to_value(&media).unwrap();
    assert_eq!(json["type"], "photo");
    assert_eq!(json["media"], "attach://p1");

    let parsed: InputMedia = serde_json::from_str(
        r#"{"type":"video","media":"VID","caption":"clip","supports_streaming":true}"#,
    )
    .unwrap();
    match parsed {
        InputMedia::Video {
            media,
            supports_streaming,
            ..
        } => {
            assert_eq!(media, "VID");
            assert_eq!(supports_streaming, Some(true));
        }
        other => panic!("expected video, got {other:?}"),
    }
}

#[test]
fn chat_administrators_mixed_statuses() {
    let members: Vec<ChatMember> = serde_json::from_str(
        r#"[{"status":"creator","user":{"id":1,"is_bot":false,"first_name":"Owner"},"is_anonymous":false},
            {"status":"member","user":{"id":2,"is_bot":true,"first_name":"Bot"}},
            {"status":"kicked","user":{"id":3,"is_bot":false,"first_name":"Bad"},"until_date":0}]"#,
    )
    .unwrap();
    assert!(members[0].is_admin());
    assert!(!members[1].is_admin());
    assert_eq!(members[2].user().id, 3);
}

#[test]
fn message_origin_and_boost_source() {
    let origin: MessageOrigin = serde_json::from_str(
        r#"{"type":"channel","date":1700000000,"chat":{"id":-100,"type":"channel","title":"News"},"message_id":42}"#,
    )
    .unwrap();
    assert!(matches!(
        origin,
        MessageOrigin::Channel { message_id: 42, .. }
    ));

    let source: ChatBoostSource = serde_json::from_str(
        r#"{"source":"premium","user":{"id":7,"is_bot":false,"first_name":"A"}}"#,
    )
    .unwrap();
    assert!(matches!(source, ChatBoostSource::Premium { .. }));
}

#[test]
fn webhook_info_and_file_parse() {
    let info: WebhookInfo = serde_json::from_str(
        r#"{"url":"https://example.com/hook","has_custom_certificate":false,"pending_update_count":3,
            "allowed_updates":["message","callback_query"]}"#,
    )
    .unwrap();
    assert_eq!(info.pending_update_count, 3);

    let file: File = serde_json::from_str(
        r#"{"file_id":"F1","file_unique_id":"U1","file_size":999,"file_path":"photos/f1.jpg"}"#,
    )
    .unwrap();
    assert_eq!(file.file_path.as_deref(), Some("photos/f1.jpg"));
}

#[test]
fn entities_and_link_preview_serialize() {
    let mut entity = MessageEntity::new("bold", 0, 5);
    entity.language = None;
    let json = serde_json::to_value(&entity).unwrap();
    assert_eq!(json["type"], "bold");

    let options = LinkPreviewOptions::disabled();
    let json = serde_json::to_value(&options).unwrap();
    assert_eq!(json["is_disabled"], true);
}
