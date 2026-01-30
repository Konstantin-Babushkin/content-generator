use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum StateEvent {
    GenerationStarted {
        idea_id: String,
        timestamp: DateTime<Utc>,
    },
    VideoCreated {
        idea_id: String,
        video_id: String,
        timestamp: DateTime<Utc>,
    },
    GenerationCompleted {
        idea_id: String,
        video_path: String,
        thumbnail_path: String,
        timestamp: DateTime<Utc>,
    },
    GenerationFailed {
        idea_id: String,
        error: String,
        timestamp: DateTime<Utc>,
    },
}

pub struct StateStore {
    file_path: String,
    completed: HashSet<String>,
    failed: HashSet<String>,
}

impl StateStore {
    pub fn new(file_path: String) -> anyhow::Result<Self> {
        let mut completed = HashSet::new();
        let mut failed = HashSet::new();

        if Path::new(&file_path).exists() {
            let file = File::open(&file_path)?;
            let reader = BufReader::new(file);

            for line in reader.lines() {
                let line = line?;
                if let Ok(event) = serde_json::from_str::<StateEvent>(&line) {
                    match event {
                        StateEvent::GenerationCompleted { idea_id, .. } => {
                            completed.insert(idea_id);
                        }
                        StateEvent::GenerationFailed { idea_id, .. } => {
                            failed.insert(idea_id);
                        }
                        _ => {}
                    }
                }
            }
        }

        Ok(Self {
            file_path,
            completed,
            failed,
        })
    }

    pub fn is_completed(&self, idea_id: &str) -> bool {
        self.completed.contains(idea_id)
    }

    pub fn is_failed(&self, idea_id: &str) -> bool {
        self.failed.contains(idea_id)
    }

    pub fn record_event(&mut self, event: StateEvent) -> anyhow::Result<()> {
        if let Some(parent) = Path::new(&self.file_path).parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file_path)?;

        let json = serde_json::to_string(&event)?;
        writeln!(file, "{}", json)?;

        match event {
            StateEvent::GenerationCompleted { idea_id, .. } => {
                self.completed.insert(idea_id);
            }
            StateEvent::GenerationFailed { idea_id, .. } => {
                self.failed.insert(idea_id);
            }
            _ => {}
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_empty_state_store() {
        let temp_file = NamedTempFile::new().unwrap();
        let path = temp_file.path().to_str().unwrap().to_string();

        let store = StateStore::new(path).unwrap();

        assert!(!store.is_completed("test-001"));
        assert!(!store.is_failed("test-001"));
    }

    #[test]
    fn test_record_and_read_events() {
        let temp_file = NamedTempFile::new().unwrap();
        let path = temp_file.path().to_str().unwrap().to_string();

        let mut store = StateStore::new(path.clone()).unwrap();

        store.record_event(StateEvent::GenerationStarted {
            idea_id: "test-001".to_string(),
            timestamp: Utc::now(),
        }).unwrap();

        store.record_event(StateEvent::GenerationCompleted {
            idea_id: "test-001".to_string(),
            video_path: "/path/to/video.mp4".to_string(),
            thumbnail_path: "/path/to/thumb.jpg".to_string(),
            timestamp: Utc::now(),
        }).unwrap();

        assert!(store.is_completed("test-001"));

        let store2 = StateStore::new(path).unwrap();
        assert!(store2.is_completed("test-001"));
    }

    #[test]
    fn test_failed_state() {
        let temp_file = NamedTempFile::new().unwrap();
        let path = temp_file.path().to_str().unwrap().to_string();

        let mut store = StateStore::new(path).unwrap();

        store.record_event(StateEvent::GenerationFailed {
            idea_id: "test-002".to_string(),
            error: "Voice not found".to_string(),
            timestamp: Utc::now(),
        }).unwrap();

        assert!(store.is_failed("test-002"));
        assert!(!store.is_completed("test-002"));
    }
}
