//! Integration tests against a local fake Bot API server.

#![allow(clippy::wildcard_imports)]

use aunutg::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

struct MockServer {
    root: String,
    requests: Arc<Mutex<Vec<(String, String)>>>,
}

fn start_mock<F>(handler: F) -> MockServer
where
    F: Fn(&str, &str, usize) -> (u16, String) + Send + Sync + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests: Arc<Mutex<Vec<(String, String)>>> = Arc::new(Mutex::new(Vec::new()));
    let counter = Arc::new(AtomicUsize::new(0));
    let handler = Arc::new(handler);
    let requests_clone = requests.clone();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let handler = handler.clone();
            let requests = requests_clone.clone();
            let counter = counter.clone();
            thread::spawn(move || {
                let mut buffer = Vec::new();
                let mut chunk = [0u8; 4096];
                // Read headers first.
                let mut header_end = None;
                while header_end.is_none() {
                    match stream.read(&mut chunk) {
                        Ok(n) if n > 0 => {
                            buffer.extend_from_slice(&chunk[..n]);
                            header_end = buffer
                                .windows(4)
                                .position(|w| w == b"\r\n\r\n")
                                .map(|p| p + 4);
                        }
                        _ => break,
                    }
                }
                let Some(header_end) = header_end else { return };
                let headers = String::from_utf8_lossy(&buffer[..header_end]).into_owned();
                let content_length = headers
                    .lines()
                    .find_map(|line| {
                        line.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse::<usize>().ok())
                    })
                    .unwrap_or(0);
                while buffer.len() < header_end + content_length {
                    match stream.read(&mut chunk) {
                        Ok(n) if n > 0 => buffer.extend_from_slice(&chunk[..n]),
                        _ => break,
                    }
                }
                let path = headers
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/")
                    .to_owned();
                let body = String::from_utf8_lossy(&buffer[header_end..]).into_owned();
                requests.lock().unwrap().push((path.clone(), body.clone()));
                let index = counter.fetch_add(1, Ordering::SeqCst);
                let (status, payload) = handler(&path, &body, index);
                let response = format!(
					"HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
					payload.len(),
					payload
				);
                let _ = stream.write_all(response.as_bytes());
            });
        }
    });
    MockServer {
        root: format!("http://127.0.0.1:{port}"),
        requests,
    }
}

fn ok(result: &str) -> String {
    format!(r#"{{"ok":true,"result":{result}}}"#)
}

fn bot(server: &MockServer) -> Bot {
    Bot::new("123456:TESTTOKEN").with_api_root(server.root.clone())
}

#[tokio::test]
async fn get_me_and_send_message() {
    let server = start_mock(|path, _body, _| {
        if path.ends_with("/getMe") {
            (
                200,
                ok(
                    r#"{"id":999,"is_bot":true,"first_name":"AunuTG","username":"AunuTGBot","can_join_groups":true,"can_read_all_group_messages":false,"supports_guest_queries":false,"supports_inline_queries":true,"needs_inline_query_location":false,"can_connect_to_business":false,"has_main_web_app":false,"has_topics_enabled":false,"allows_users_to_create_topics":false,"has_topic_sidebar":true,"can_manage_bots":false,"supports_join_request_queries":false}"#,
                ),
            )
        } else if path.ends_with("/sendMessage") {
            (
                200,
                ok(
                    r#"{"message_id":77,"date":1700000000,"chat":{"id":5,"type":"private"},"text":"pong"}"#,
                ),
            )
        } else {
            (
                404,
                r#"{"ok":false,"error_code":404,"description":"not found"}"#.to_owned(),
            )
        }
    });
    let bot = bot(&server);
    let me = bot.get_me().await.unwrap();
    assert_eq!(me.username.as_deref(), Some("AunuTGBot"));
    let sent = bot
        .send_message(5, "pong")
        .parse_mode(ParseMode::Html)
        .reply_to(3)
        .send()
        .await
        .unwrap();
    assert_eq!(sent.message_id, 77);

    let requests = server.requests.lock().unwrap();
    let send_body: serde_json::Value = serde_json::from_str(&requests[1].1).unwrap();
    assert_eq!(send_body["chat_id"], 5);
    assert_eq!(send_body["parse_mode"], "HTML");
    assert_eq!(send_body["reply_parameters"]["message_id"], 3);
    assert!(send_body.get("protect_content").is_none());
}

#[tokio::test]
async fn api_error_mapping() {
    let server = start_mock(|_, _, _| {
        (
            401,
            r#"{"ok":false,"error_code":401,"description":"Unauthorized"}"#.to_owned(),
        )
    });
    let bot = bot(&server);
    match bot.get_me().await {
        Err(Error::Api(api)) => {
            assert_eq!(api.error_code, 401);
            assert_eq!(api.description, "Unauthorized");
        }
        other => panic!("expected Api error, got {other:?}"),
    }
}

#[tokio::test]
async fn flood_control_retry() {
    let server = start_mock(|_, _, index| {
        if index == 0 {
            (429, r#"{"ok":false,"error_code":429,"description":"Too Many Requests","parameters":{"retry_after":0}}"#.to_owned())
        } else {
            (
                200,
                ok(
                    r#"{"id":1,"is_bot":true,"first_name":"B","can_join_groups":false,"can_read_all_group_messages":false,"supports_guest_queries":false,"supports_inline_queries":false,"needs_inline_query_location":false,"can_connect_to_business":false,"has_main_web_app":false,"has_topics_enabled":false,"allows_users_to_create_topics":false,"has_topic_sidebar":false,"can_manage_bots":false,"supports_join_request_queries":false}"#,
                ),
            )
        }
    });
    let bot = bot(&server).with_retry(RetryConfig {
        max_retries: 2,
        max_wait_secs: 5,
    });
    let me = bot.get_me().await.unwrap();
    assert_eq!(me.id, 1);
    assert_eq!(server.requests.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn polling_advances_offset() {
    let server = start_mock(|path, body, _| {
        if !path.ends_with("/getUpdates") {
            return (
                404,
                r#"{"ok":false,"error_code":404,"description":"x"}"#.to_owned(),
            );
        }
        let params: serde_json::Value = serde_json::from_str(body).unwrap();
        let offset = params["offset"].as_i64().unwrap_or(0);
        if offset < 102 {
            (
                200,
                ok(
                    r#"[{"update_id":100,"message":{"message_id":1,"date":1,"chat":{"id":5,"type":"private"},"text":"a"}},{"update_id":101,"message":{"message_id":2,"date":1,"chat":{"id":5,"type":"private"},"text":"b"}}]"#,
                ),
            )
        } else {
            (
                200,
                ok(
                    r#"[{"update_id":102,"message":{"message_id":3,"date":1,"chat":{"id":5,"type":"private"},"text":"c"}}]"#,
                ),
            )
        }
    });
    let mut poller = Poller::new(bot(&server)).timeout(0);
    assert_eq!(poller.next().await.update_id, 100);
    assert_eq!(poller.next().await.update_id, 101);
    assert_eq!(poller.next().await.update_id, 102);
    assert_eq!(poller.offset(), 103);
}

#[tokio::test]
async fn send_photo_multipart_upload() {
    let server = start_mock(|path, _, _| {
        assert!(path.ends_with("/sendPhoto"));
        (
            200,
            ok(r#"{"message_id":9,"date":1,"chat":{"id":5,"type":"private"}}"#),
        )
    });
    let bot = bot(&server);
    let sent = bot
        .send_photo(5, InputFile::bytes(vec![0xFF, 0xD8, 0xFF], "cat.jpg"))
        .caption("a cat")
        .send()
        .await
        .unwrap();
    assert_eq!(sent.message_id, 9);
    let requests = server.requests.lock().unwrap();
    assert!(
        requests[0].1.contains("attach://photo"),
        "body: {}",
        requests[0].1
    );
    assert!(requests[0].1.contains("cat.jpg"));
    assert!(requests[0].1.contains("a cat"));
}

#[tokio::test]
async fn send_photo_by_file_id_uses_json() {
    let server = start_mock(|_, _, _| {
        (
            200,
            ok(r#"{"message_id":9,"date":1,"chat":{"id":5,"type":"private"}}"#),
        )
    });
    let bot = bot(&server);
    bot.send_photo(5, InputFile::file_id("AgACAgIAAxk"))
        .send()
        .await
        .unwrap();
    let requests = server.requests.lock().unwrap();
    let body: serde_json::Value = serde_json::from_str(&requests[0].1).unwrap();
    assert_eq!(body["photo"], "AgACAgIAAxk");
}

#[tokio::test]
async fn set_my_settings_10_5() {
    let server = start_mock(|_, _, _| (200, ok("true")));
    let bot = bot(&server);
    assert!(bot
        .set_my_settings()
        .can_join_groups(true)
        .supports_inline_queries(true)
        .send()
        .await
        .unwrap());
    let requests = server.requests.lock().unwrap();
    let body: serde_json::Value = serde_json::from_str(&requests[0].1).unwrap();
    assert_eq!(body["can_join_groups"], true);
    assert!(body.get("can_read_all_group_messages").is_none());
}

#[tokio::test]
async fn answer_inline_query_article() {
    let server = start_mock(|_, _, _| (200, ok("true")));
    let bot = bot(&server);
    let mut article = InlineQueryResultArticle::new(
        "1",
        "Hello",
        InputMessageContent::InputTextMessageContent(Box::new(InputTextMessageContent::new(
            "Hello world",
        ))),
    );
    article.description = Some("greeting".to_owned());
    let results = vec![InlineQueryResult::InlineQueryResultArticle(Box::new(
        article,
    ))];
    assert!(bot
        .answer_inline_query("q1", results)
        .cache_time(60)
        .send()
        .await
        .unwrap());
    let requests = server.requests.lock().unwrap();
    let body: serde_json::Value = serde_json::from_str(&requests[0].1).unwrap();
    assert_eq!(body["results"][0]["type"], "article");
    assert_eq!(
        body["results"][0]["input_message_content"]["message_text"],
        "Hello world"
    );
}

#[tokio::test]
async fn raw_call_escape_hatch() {
    let server = start_mock(|path, _, _| {
        assert!(path.ends_with("/someFutureMethod"));
        (200, ok(r#"{"answer":42}"#))
    });
    let bot = bot(&server);
    let value: serde_json::Value = bot
        .call("someFutureMethod", &serde_json::json!({ "x": 1 }))
        .await
        .unwrap();
    assert_eq!(value["answer"], 42);
}

#[tokio::test]
async fn send_media_group_with_attach() {
    let server = start_mock(|path, body, _| {
        assert!(path.ends_with("/sendMediaGroup"));
        assert!(
            body.contains("attach://p1"),
            "media json should reference attach://p1: {body}"
        );
        assert!(
            body.contains("photo-one.png"),
            "upload part should carry the file name: {body}"
        );
        (200, ok("[]"))
    });
    let bot = bot(&server);
    let media = vec![
        InputMedia::from(InputMediaPhoto::new("attach://p1")),
        InputMedia::from(InputMediaPhoto::new("EXISTING_FILE_ID")),
    ];
    let sent = bot
        .send_media_group(42, media)
        .attach("p1", InputFile::bytes(b"PNGDATA".to_vec(), "photo-one.png"))
        .send()
        .await
        .unwrap();
    assert_eq!(sent.len(), 0);
}

#[tokio::test]
async fn send_invoice_request_shape() {
    let server = start_mock(|path, _, _| {
        assert!(path.ends_with("/sendInvoice"));
        (
            200,
            ok(r#"{"message_id":7,"date":1,"chat":{"id":42,"type":"private"}}"#),
        )
    });
    let bot = bot(&server);
    let message = bot
        .send_invoice(
            42,
            "Pro plan",
            "One month of Pro",
            "order-1",
            "XTR",
            vec![LabeledPrice::new("Pro", 500)],
        )
        .send()
        .await
        .unwrap();
    assert_eq!(message.message_id, 7);
    let requests = server.requests.lock().unwrap();
    let body: serde_json::Value = serde_json::from_str(&requests[0].1).unwrap();
    assert_eq!(body["currency"], "XTR");
    assert_eq!(body["prices"][0]["amount"], 500);
    assert_eq!(body["payload"], "order-1");
}

#[tokio::test]
async fn send_message_with_keyboard_and_entities() {
    let server = start_mock(|_, _, _| {
        (
            200,
            ok(r#"{"message_id":3,"date":1,"chat":{"id":42,"type":"private"}}"#),
        )
    });
    let bot = bot(&server);
    let markup = InlineKeyboardMarkup::row(vec![InlineKeyboardButton::callback("Yes", "y")]);
    bot.send_message(42, "Pick one")
        .reply_markup(ReplyMarkup::Inline(markup))
        .entities(vec![MessageEntity::new("bold", 0, 4)])
        .send()
        .await
        .unwrap();
    let requests = server.requests.lock().unwrap();
    let body: serde_json::Value = serde_json::from_str(&requests[0].1).unwrap();
    assert_eq!(
        body["reply_markup"]["inline_keyboard"][0][0]["callback_data"],
        "y"
    );
    assert_eq!(body["entities"][0]["type"], "bold");
}
