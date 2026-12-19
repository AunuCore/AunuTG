#![allow(clippy::wildcard_imports)]

use aunutg::*;

#[test]
fn chat_id_parsing() {
    assert_eq!(ChatId::from(123_i64), ChatId::Id(123));
    assert_eq!(
        ChatId::from("-1001234567890"),
        ChatId::Id(-1_001_234_567_890)
    );
    assert_eq!(
        ChatId::from("@aunucore"),
        ChatId::Username("@aunucore".to_owned())
    );
    assert_eq!(serde_json::to_string(&ChatId::Id(42)).unwrap(), "42");
    assert_eq!(
        serde_json::to_string(&ChatId::Username("@x".to_owned())).unwrap(),
        "\"@x\""
    );
}

#[test]
fn message_command_parsing() {
    let message: Message = serde_json::from_str(
		r#"{"message_id":1,"date":1700000000,"chat":{"id":5,"type":"group"},"text":"/ping@AunuBot hello world"}"#,
	)
	.unwrap();
    assert_eq!(message.command(), Some(("ping", "hello world")));
    assert!(message.is_command());

    let plain: Message = serde_json::from_str(
        r#"{"message_id":2,"date":1700000000,"chat":{"id":5,"type":"private"},"text":"just text"}"#,
    )
    .unwrap();
    assert_eq!(plain.command(), None);

    let caption: Message = serde_json::from_str(
        r#"{"message_id":3,"date":1700000000,"chat":{"id":5,"type":"private"},"caption":"/start"}"#,
    )
    .unwrap();
    assert_eq!(caption.command(), Some(("start", "")));
}

#[test]
fn update_kinds() {
    let update: Update = serde_json::from_str(
		r#"{"update_id":10,"message":{"message_id":1,"date":1,"chat":{"id":5,"type":"private"},"text":"hi"}}"#,
	)
	.unwrap();
    assert_eq!(update.kind(), UpdateKind::Message);
    assert_eq!(
        update.effective_message().unwrap().text.as_deref(),
        Some("hi")
    );

    let callback: Update = serde_json::from_str(
		r#"{"update_id":11,"callback_query":{"id":"q1","from":{"id":7,"is_bot":false,"first_name":"A"},"chat_instance":"ci","data":"vote:1","message":{"message_id":2,"date":1,"chat":{"id":5,"type":"private"}}}}"#,
	)
	.unwrap();
    assert_eq!(callback.kind(), UpdateKind::CallbackQuery);
    assert_eq!(callback.effective_message().unwrap().message_id, 2);
}

#[test]
fn chat_member_tagged_enum() {
    let admin: ChatMember = serde_json::from_str(
		r#"{"status":"administrator","user":{"id":7,"is_bot":false,"first_name":"A"},"can_be_edited":true,"is_anonymous":false,"can_manage_chat":true,"can_delete_messages":true,"can_manage_video_chats":true,"can_restrict_members":true,"can_promote_members":false,"can_change_info":true,"can_invite_users":true,"can_post_stories":false,"can_edit_stories":false,"can_delete_stories":false,"can_post_messages":true,"can_edit_messages":true,"can_pin_messages":true,"can_manage_topics":true,"can_manage_direct_messages":true,"can_manage_tags":true,"can_send_welcome_messages":true}"#,
	)
	.unwrap();
    assert!(admin.is_admin());
    assert_eq!(admin.user().id, 7);

    let member: ChatMember = serde_json::from_str(
        r#"{"status":"member","user":{"id":8,"is_bot":true,"first_name":"B"}}"#,
    )
    .unwrap();
    assert!(!member.is_admin());
}

#[test]
fn bot_full_info_10_5() {
    let me: BotFullInfo = serde_json::from_str(
		r#"{"id":999,"is_bot":true,"first_name":"AunuTG","username":"AunuTGBot","can_join_groups":true,"can_read_all_group_messages":false,"supports_guest_queries":false,"supports_inline_queries":true,"needs_inline_query_location":false,"can_connect_to_business":false,"has_main_web_app":false,"has_topics_enabled":false,"allows_users_to_create_topics":false,"has_topic_sidebar":true,"can_manage_bots":false,"supports_join_request_queries":false,"active_usernames":["AunuTGBot"]}"#,
	)
	.unwrap();
    assert_eq!(me.username.as_deref(), Some("AunuTGBot"));
    assert!(me.has_topic_sidebar);
}

#[test]
fn inline_keyboard_serialization() {
    let markup = InlineKeyboardMarkup::row(vec![
        InlineKeyboardButton::callback("Vote", "vote:1"),
        InlineKeyboardButton::url("Site", "https://aunucore.cv"),
    ]);
    let json = serde_json::to_value(&markup).unwrap();
    assert_eq!(json["inline_keyboard"][0][0]["callback_data"], "vote:1");
    assert_eq!(json["inline_keyboard"][0][1]["url"], "https://aunucore.cv");
    assert!(json["inline_keyboard"][0][0].get("url").is_none());
}

#[test]
fn reply_markup_untagged() {
    let markup: ReplyMarkup = serde_json::from_value(serde_json::json!({
        "inline_keyboard": [[{"text": "A", "callback_data": "a"}]]
    }))
    .unwrap();
    assert!(matches!(markup, ReplyMarkup::Inline(_)));
}

#[test]
fn parse_mode_names() {
    assert_eq!(serde_json::to_string(&ParseMode::Html).unwrap(), "\"HTML\"");
    assert_eq!(
        serde_json::to_string(&ParseMode::MarkdownV2).unwrap(),
        "\"MarkdownV2\""
    );
}

#[test]
fn webhook_secret_check() {
    assert!(verify_secret(Some("s3cret"), "s3cret"));
    assert!(!verify_secret(Some("wrong!"), "s3cret"));
    assert!(!verify_secret(None, "s3cret"));
    assert!(!verify_secret(Some("s3cret"), ""));
    assert!(!verify_secret(Some("short"), "longer-secret"));
}

#[test]
fn webhook_parse_update() {
    let update = parse_update(br#"{"update_id":42,"message":{"message_id":1,"date":1,"chat":{"id":5,"type":"private"},"text":"x"}}"#).unwrap();
    assert_eq!(update.update_id, 42);
}

#[test]
fn reaction_serialization() {
    let json = serde_json::to_value(ReactionType::emoji("🔥")).unwrap();
    assert_eq!(json["type"], "emoji");
    assert_eq!(json["emoji"], "🔥");
    let paid = serde_json::to_value(ReactionType::Paid).unwrap();
    assert_eq!(paid["type"], "paid");
}

#[test]
fn bot_command_scope_serialization() {
    let json = serde_json::to_value(BotCommandScope::Chat {
        chat_id: ChatId::Id(-100),
    })
    .unwrap();
    assert_eq!(json["type"], "chat");
    assert_eq!(json["chat_id"], -100);
}

#[test]
fn unknown_future_fields_are_ignored() {
    // Bot API 10.6 might add fields; parsing must not break.
    let user: User = serde_json::from_str(
        r#"{"id":1,"is_bot":false,"first_name":"A","some_future_field":{"nested":true}}"#,
    )
    .unwrap();
    assert_eq!(user.first_name, "A");
}
