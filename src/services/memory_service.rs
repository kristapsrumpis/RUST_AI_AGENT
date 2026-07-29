use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, value};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryItem {
    timestamp: DateTime<Utc>,
    data: serde_json::Value,
    visited_uri: String,
    last_result: serde_json::Value,
}

impl MemoryItem {
    pub fn new(data: Value, visited_uri: &str, last_result: Value) -> Self {
        MemoryItem {
            timestamp: Utc::now(),
            data: data,
            visited_uri: String::from(visited_uri),
            last_result: last_result,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Memory {
    timestamp: DateTime<Utc>,
    memory_data: Vec<MemoryItem>,
}

impl Memory {
    pub fn new() -> Self {
        Self {
            timestamp: Utc::now(),
            memory_data: Vec::new(),
        }
    }

    pub fn add(&mut self, item: MemoryItem) {
        self.timestamp = Utc::now();
        self.memory_data.push(item);
    }
}
