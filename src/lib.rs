use sqlx::Type;
use std::time::SystemTime;
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use serde_json;
use reqwest;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[sqlx(type_name = "loglevel", rename_all = "PascalCase")]
pub enum LogLevel {
    Event,
    Debug,
    Warning,
    Error,
    FailureState,
}

#[derive(Debug)]
pub enum LogError {
    FailedToSerialize(serde_json::Error),
    RequestFailed(reqwest::Error),
}

#[derive(Debug)]
pub enum LogSuccess {
    Push,
    Flush,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct LogEntry {
    pub user_id: Option<Uuid>,
    pub level: LogLevel,
    pub name: String,
    pub details: Option<String>,
    pub timestamp: SystemTime,
    pub service: String,
}

pub struct Logger {
    flush_rate: usize,
    entries: Vec<LogEntry>,
    api_route: String,
    service: String,
}

impl Logger {
    pub async fn new(flush_rate: usize, api_route: &'static str, service: &'static str) -> Self {
        let mut l = Self {
            flush_rate: flush_rate,
            entries: Vec::new(),
            api_route: api_route.to_string(),
            service: service.to_string(),
        };

        if flush_rate == 0 {
            let _ = l.push(LogEntry {
                user_id: None,
                level: LogLevel::Warning,
                name: "flush_rate was 0, increasing to 1".to_string(),
                details: None,
                timestamp: SystemTime::now(),
                service: service.to_string(),
            }).await;
        }

        return l;
    }

    pub async fn push(
        &mut self, entry: LogEntry,
    ) -> Result<LogSuccess, LogError> {
        self.entries.push(entry);
        if self.entries.len() == self.flush_rate {
            return self.flush().await;
        } else {
            return Ok(LogSuccess::Push);
        }
    }

    async fn flush(&mut self) -> Result<LogSuccess, LogError> {
        if self.entries.len() == 0 {
            self.entries.push(LogEntry {
                user_id: None,
                level: LogLevel::Warning,
                name: "Attempted to push an empty entry list".to_string(),
                details: None,
                timestamp: SystemTime::now(),
                service: self.service.clone(),
            });
        }

        let ser = match serde_json::to_string(&self.entries) {
            Ok(s) => s,
            Err(e) => { return Err(LogError::FailedToSerialize(e)); },
        };

        let client = reqwest::Client::new();
        let res = client.post(self.api_route.clone())
            .header("Content-Type", "application/json")
            .body(ser)
            .send()
            .await;

        return match res {
            Ok(_) => {
                self.entries.clear();
                Ok(LogSuccess::Flush)
            }
            Err(e) => Err(LogError::RequestFailed(e)),
        };
    }
}
