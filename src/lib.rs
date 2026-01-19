use std::time::SystemTime;
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use serde_json;
use reqwest;

#[derive(Serialize, Deserialize)]
enum LogLevel {
    Event,
    Debug,
    Warning,
    Error,
    FailureState,
}

enum LogResult {
    Failure,
    Push,
    Flush,
}


#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
struct LogEntry {
    user_id: Option<Uuid>,
    level: LogLevel,
    description: String,
    timestamp: SystemTime,
}

struct Logger {
    flush_rate: usize,
    entries: Vec<LogEntry>,
    api_route: &'static str,
}

impl Logger {
    fn new(flush_rate: usize, api_route: &'static str) -> Self {
        if flush_rate == 0 {
            panic!("Can't have a zero flush rate");
        }
        Logger {
            flush_rate: flush_rate,
            entries: Vec::new(),
            api_route: api_route,
        }
    }

    async fn push(&mut self, entry: LogEntry) -> LogResult {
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
                description: "Attempted to push an empty entry list".to_string(),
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
