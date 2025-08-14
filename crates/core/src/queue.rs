use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::mpsc;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: Uuid,
    pub payload: Vec<u8>,
    pub metadata: EventMetadata,
    pub timestamp: DateTime<Utc>,
    pub priority: Priority,
    pub retry_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventMetadata {
    pub source: String,
    pub correlation_id: Option<Uuid>,
    pub user_id: Option<String>,
    pub tags: HashMap<String, String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Priority {
    Low = 0,
    #[default]
    Normal = 1,
    High = 2,
    Critical = 3,
}

impl Default for EventMetadata {
    fn default() -> Self {
        Self {
            source: "unknown".to_string(),
            correlation_id: None,
            user_id: None,
            tags: HashMap::new(),
        }
    }
}

impl Event {
    pub fn new(payload: Vec<u8>, source: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            payload,
            metadata: EventMetadata {
                source,
                ..Default::default()
            },
            timestamp: Utc::now(),
            priority: Priority::Normal,
            retry_count: 0,
        }
    }

    pub fn with_priority(mut self, priority: Priority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_correlation_id(mut self, correlation_id: Uuid) -> Self {
        self.metadata.correlation_id = Some(correlation_id);
        self
    }

    pub fn with_user_id(mut self, user_id: String) -> Self {
        self.metadata.user_id = Some(user_id);
        self
    }

    pub fn with_tag(mut self, key: String, value: String) -> Self {
        self.metadata.tags.insert(key, value);
        self
    }

    pub fn increment_retry(&mut self) {
        self.retry_count += 1;
    }

    pub fn should_retry(&self, max_retries: u32) -> bool {
        self.retry_count < max_retries
    }

    pub fn is_dead_letter(&self, max_retries: u32) -> bool {
        self.retry_count >= max_retries
    }
}

pub type EventSender = mpsc::Sender<Event>;
pub type EventReceiver = mpsc::Receiver<Event>;

pub fn new_queue(cap: usize) -> (EventSender, EventReceiver) {
    mpsc::channel(cap)
}

// ------------------------- Priority Queue (real) ---------------------------

#[derive(Clone)]
pub struct PrioritySender {
    low: mpsc::Sender<Event>,
    normal: mpsc::Sender<Event>,
    high: mpsc::Sender<Event>,
    critical: mpsc::Sender<Event>,
}

pub struct PriorityReceiver {
    low: mpsc::Receiver<Event>,
    normal: mpsc::Receiver<Event>,
    high: mpsc::Receiver<Event>,
    critical: mpsc::Receiver<Event>,
}

pub fn new_priority_queue(capacity_per_level: usize) -> (PrioritySender, PriorityReceiver) {
    let (tx_low, rx_low) = mpsc::channel(capacity_per_level);
    let (tx_normal, rx_normal) = mpsc::channel(capacity_per_level);
    let (tx_high, rx_high) = mpsc::channel(capacity_per_level);
    let (tx_critical, rx_critical) = mpsc::channel(capacity_per_level);

    (
        PrioritySender {
            low: tx_low,
            normal: tx_normal,
            high: tx_high,
            critical: tx_critical,
        },
        PriorityReceiver {
            low: rx_low,
            normal: rx_normal,
            high: rx_high,
            critical: rx_critical,
        },
    )
}

impl PrioritySender {
    pub async fn send(&self, event: Event) -> Result<(), mpsc::error::SendError<Event>> {
        match event.priority {
            Priority::Low => self.low.send(event).await,
            Priority::Normal => self.normal.send(event).await,
            Priority::High => self.high.send(event).await,
            Priority::Critical => self.critical.send(event).await,
        }
    }

    pub fn try_send(&self, event: Event) -> Result<(), mpsc::error::TrySendError<Event>> {
        match event.priority {
            Priority::Low => self.low.try_send(event),
            Priority::Normal => self.normal.try_send(event),
            Priority::High => self.high.try_send(event),
            Priority::Critical => self.critical.try_send(event),
        }
    }
}

impl PriorityReceiver {
    pub async fn recv(&mut self) -> Option<Event> {
        tokio::select! {
            biased;
            Some(e) = self.critical.recv() => Some(e),
            Some(e) = self.high.recv() => Some(e),
            Some(e) = self.normal.recv() => Some(e),
            Some(e) = self.low.recv() => Some(e),
            else => None,
        }
    }

    pub fn try_recv(&mut self) -> Option<Event> {
        if let Ok(e) = self.critical.try_recv() { return Some(e); }
        if let Ok(e) = self.high.try_recv() { return Some(e); }
        if let Ok(e) = self.normal.try_recv() { return Some(e); }
        if let Ok(e) = self.low.try_recv() { return Some(e); }
        None
    }
}

// Backward compatibility for simple events
pub type SimpleEvent = Vec<u8>;

#[deprecated(since = "0.2.0", note = "Use new_queue instead")]
pub fn new_simple_queue(cap: usize) -> (mpsc::Sender<Vec<u8>>, mpsc::Receiver<Vec<u8>>) {
    mpsc::channel(cap)
}

// Dead Letter Queue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeadLetterEvent {
    pub original_event: Event,
    pub failure_reason: String,
    pub failed_at: DateTime<Utc>,
    pub total_retries: u32,
}

impl DeadLetterEvent {
    pub fn new(event: Event, reason: String) -> Self {
        let retry_count = event.retry_count;
        Self {
            original_event: event,
            failure_reason: reason,
            failed_at: Utc::now(),
            total_retries: retry_count,
        }
    }
}

pub type DeadLetterSender = mpsc::Sender<DeadLetterEvent>;
pub type DeadLetterReceiver = mpsc::Receiver<DeadLetterEvent>;

pub fn new_dead_letter_queue(cap: usize) -> (DeadLetterSender, DeadLetterReceiver) {
    mpsc::channel(cap)
}

// Retry Policy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_retries: u32,
    pub initial_delay_ms: u64,
    pub max_delay_ms: u64,
    pub backoff_multiplier: f64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            initial_delay_ms: 1000,
            max_delay_ms: 30000,
            backoff_multiplier: 2.0,
        }
    }
}

impl RetryPolicy {
    pub fn calculate_delay(&self, retry_count: u32) -> u64 {
        let delay = self.initial_delay_ms as f64 * self.backoff_multiplier.powi(retry_count as i32);
        delay.min(self.max_delay_ms as f64) as u64
    }
}
