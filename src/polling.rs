use crate::client::Bot;
use crate::error::Result;
use crate::types::Update;
use std::collections::VecDeque;
use std::time::Duration;

/// Long-polling update receiver.
///
/// ```no_run
/// # async fn run() -> aunutg::Result<()> {
/// let bot = aunutg::Bot::from_env()?;
/// let mut poller = aunutg::Poller::new(bot).timeout(30);
/// loop {
///     let update = poller.next().await;
///     if let Some(message) = update.message {
///         println!("{:?}", message.text);
///     }
/// }
/// # }
/// ```
#[must_use]
pub struct Poller {
    bot: Bot,
    offset: i64,
    timeout: i64,
    limit: i64,
    allowed_updates: Option<Vec<String>>,
    buffer: VecDeque<Update>,
    error_backoff: Duration,
}

impl Poller {
    pub fn new(bot: Bot) -> Self {
        Self {
            bot,
            offset: 0,
            timeout: 30,
            limit: 100,
            allowed_updates: None,
            buffer: VecDeque::new(),
            error_backoff: Duration::from_secs(3),
        }
    }

    /// Long-poll timeout in seconds (0 = short polling). Default 30.
    pub fn timeout(mut self, seconds: i64) -> Self {
        self.timeout = seconds;
        self
    }

    /// Maximum updates per request (1–100). Default 100.
    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = limit.clamp(1, 100);
        self
    }

    /// Restricts the update types Telegram sends.
    pub fn allowed_updates(mut self, updates: Vec<String>) -> Self {
        self.allowed_updates = Some(updates);
        self
    }

    /// Delay between retries after a failed poll. Default 3s.
    pub fn error_backoff(mut self, backoff: Duration) -> Self {
        self.error_backoff = backoff;
        self
    }

    /// Skips updates that arrived while the bot was offline.
    pub async fn drop_pending(&mut self) -> Result<()> {
        let updates = self
            .bot
            .get_updates()
            .offset(-1)
            .limit(1)
            .timeout(0)
            .send()
            .await?;
        if let Some(last) = updates.last() {
            self.offset = last.update_id + 1;
        }
        Ok(())
    }

    /// Performs one `getUpdates` request and returns what arrived.
    /// The internal offset advances past every returned update.
    pub async fn poll_once(&mut self) -> Result<Vec<Update>> {
        let mut request = self
            .bot
            .get_updates()
            .offset(self.offset)
            .limit(self.limit)
            .timeout(self.timeout);
        if let Some(allowed) = &self.allowed_updates {
            request = request.allowed_updates(allowed.clone());
        }
        let updates = request.send().await?;
        if let Some(last) = updates.last() {
            self.offset = last.update_id + 1;
        }
        Ok(updates)
    }

    /// Returns the next update, polling until one arrives.
    ///
    /// Transient failures are retried internally after `error_backoff`;
    /// use [`Poller::poll_once`] when you need to observe errors yourself.
    pub async fn next(&mut self) -> Update {
        loop {
            if let Some(update) = self.buffer.pop_front() {
                return update;
            }
            match self.poll_once().await {
                Ok(updates) => self.buffer.extend(updates),
                Err(_) => tokio::time::sleep(self.error_backoff).await,
            }
        }
    }

    /// The offset that will be used for the next request.
    pub fn offset(&self) -> i64 {
        self.offset
    }
}
