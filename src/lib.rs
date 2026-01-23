use std::time::SystemTime;
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use serde_json;
use reqwest;

#[derive(Serialize, Deserialize)]
pub enum LogLevel {
    Event,
    Debug,
    Warning,
    Error,
    FailureState,
}

pub enum LogResult {
    Failure,
    Push,
    Flush,
}


#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct LogEntry {
    user_id: Option<Uuid>,
    level: LogLevel,
    name: &'static str,
    details: Option<String>,
    timestamp: SystemTime,
}

pub struct Logger {
    flush_rate: usize,
    entries: Vec<LogEntry>,
    api_route: &'static str,
    service: &'static str,
}

impl Logger {
    pub async fn new(flush_rate: usize, api_route: &'static str, service: &'static str) -> Self {
        let mut l = Self {
            flush_rate: flush_rate,
            entries: Vec::new(),
            api_route: api_route,
            service: service,
        };

        if flush_rate == 0 {
            l.push(LogEntry {
                user_id: None,
                level: LogLevel::Warning,
                name: "flush_rate was 0, increasing to 1",
                details: None,
                timestamp: SystemTime::now(),
            }).await;
        }

        return l;
    }

    pub async fn push(&mut self, entry: LogEntry) -> LogResult {
        self.entries.push(entry);
        if self.entries.len() == self.flush_rate {
            return self.flush().await;
        } else {
            return LogResult::Push;
        }
    }

    async fn flush(&mut self) -> LogResult {
        if self.entries.len() == 0 {
            self.entries.push(LogEntry {
                user_id: None,
                level: LogLevel::Warning,
                name: "Attempted to push an empty entry list",
                details: None,
                timestamp: SystemTime::now(),
            });
        }

        let ser = match serde_json::to_string(&self.entries) {
            Ok(s) => s,
            Err(_) => { return LogResult::Failure; },
        };

        let client = reqwest::Client::new();
        let res = client.post(self.api_route)
            .body(ser)
            .send()
            .await;

        return match res {
            Ok(_) => LogResult::Flush,
            Err(_) => LogResult::Failure,
        };
    }
}
