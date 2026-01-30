# Video Generation Integration Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build standalone `content-video` tool that reads ideation output and generates videos using ralph-heygen crate.

**Architecture:** Rust CLI binary (`crates/content-video`) with YAML config for voice mapping, event-sourced state tracking (JSONL), and per-idea error handling. Orchestrates: read ideas.yaml → filter for images → map voices → generate videos → save with metadata.

**Tech Stack:** Rust, ralph-heygen, serde/serde_yaml, tokio, clap, tracing

---

## Prerequisites

Before starting implementation, validate that ralph-heygen works:

```bash
# Set up environment (if not already done)
export HEYGEN_API_KEY="your_key"
export HEYGEN_IMPORTED_ELEVENLABS_KEY_ID="your_elevenlabs_key_id"

# Test voice listing
cargo run --example list_voices -p ralph-heygen

# Test video generation (requires test image)
cargo run --example generate_video -p ralph-heygen ./test.jpg voice_id "Test" "Test Video" vertical contain
```

**Expected:** Both examples should run without compilation errors. Voice listing should return voices. Video generation should complete or fail with API errors (not Rust errors).

If examples fail to compile or have Rust errors, fix ralph-heygen first before proceeding.

---

## Task 1: Create content-video Crate Structure

**Files:**
- Create: `crates/content-video/Cargo.toml`
- Create: `crates/content-video/src/main.rs`
- Modify: `Cargo.toml` (workspace members)

**Step 1: Create crate directory**

```bash
mkdir -p crates/content-video/src
```

**Step 2: Write Cargo.toml**

Create `crates/content-video/Cargo.toml`:

```toml
[package]
name = "content-video"
version.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true
homepage.workspace = true
description = "Content video generation tool for Ralph Orchestrator ideation output"

[[bin]]
name = "content-video"
path = "src/main.rs"

[dependencies]
# Internal crates
ralph-heygen = { workspace = true }

# Async runtime
tokio = { workspace = true }

# CLI
clap = { workspace = true }

# Serialization
serde = { workspace = true }
serde_json = { workspace = true }
serde_yaml = { workspace = true }

# Error handling
anyhow = { workspace = true }
thiserror = { workspace = true }

# Logging
tracing = { workspace = true }
tracing-subscriber = { workspace = true }

# Time
chrono = { workspace = true }

[dev-dependencies]
tempfile = { workspace = true }
```

**Step 3: Write minimal main.rs**

Create `crates/content-video/src/main.rs`:

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "content-video")]
#[command(about = "Generate videos from ideation output", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Generate {
        #[arg(long)]
        archive: Option<String>,
    },
    List,
    Status,
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Generate { archive } => {
            println!("Generate command (archive: {:?})", archive);
            Ok(())
        }
        Commands::List => {
            println!("List command");
            Ok(())
        }
        Commands::Status => {
            println!("Status command");
            Ok(())
        }
    }
}
```

**Step 4: Add to workspace**

Edit root `Cargo.toml`, add to `[workspace.members]`:

```toml
members = [
    "crates/ralph-proto",
    "crates/ralph-core",
    "crates/ralph-adapters",
    "crates/ralph-tui",
    "crates/ralph-cli",
    "crates/ralph-bench",
    "crates/ralph-e2e",
    "crates/ralph-heygen",
    "crates/content-video",  # ADD THIS LINE
]
```

**Step 5: Test compilation**

```bash
cargo build -p content-video
cargo run -p content-video -- --help
```

**Expected:** Builds successfully, shows help with three commands: generate, list, status.

**Step 6: Commit**

```bash
git add crates/content-video Cargo.toml
git commit -m "feat: create content-video crate skeleton

Add new content-video binary crate with CLI structure.
Supports generate, list, and status commands.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 2: Implement YAML Types

**Files:**
- Create: `crates/content-video/src/types.rs`
- Modify: `crates/content-video/src/main.rs` (add mod types)

**Step 1: Create types.rs with Idea structs**

Create `crates/content-video/src/types.rs`:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IdeasFile {
    pub run_id: String,
    pub timestamp: String,
    pub avatar: String,
    pub theme: String,
    pub rounds: u32,
    pub ideas: Vec<Idea>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Idea {
    pub id: String,
    pub title: String,
    pub hook: String,
    pub angle: String,
    pub rationale: String,
    pub mood: String,
    pub format: String,
    pub duration_seconds: u32,
    pub creator: String,
    pub image_files: Option<Vec<String>>,
    pub image_usage: Option<String>,
    pub reviews: Vec<Review>,
    pub avg_score: f64,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Review {
    pub reviewer: String,
    pub score: f64,
    pub feedback: String,
}

impl IdeasFile {
    pub fn from_yaml(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let ideas_file: IdeasFile = serde_yaml::from_str(&content)?;
        Ok(ideas_file)
    }

    pub fn ideas_with_images(&self) -> Vec<&Idea> {
        self.ideas
            .iter()
            .filter(|idea| idea.image_files.is_some())
            .collect()
    }
}
```

**Step 2: Add module to main.rs**

Edit `crates/content-video/src/main.rs`, add after imports:

```rust
mod types;
```

**Step 3: Write test for YAML parsing**

Add to `crates/content-video/src/types.rs` at the end:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_parse_ideas_yaml() {
        let yaml_content = r#"
run_id: "1738256400"
timestamp: "2026-01-30T12:00:00Z"
avatar: "Myla"
theme: "Test Theme"
rounds: 1
ideas:
  - id: "test-001"
    title: "Test Idea"
    hook: "Test hook"
    angle: "Test angle"
    rationale: "Test rationale"
    mood: "calm"
    format: "monologue"
    duration_seconds: 75
    creator: "test"
    image_files:
      - "/path/to/image.jpg"
    image_usage: "Test usage"
    reviews: []
    avg_score: 8.0
    status: "passing"
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(yaml_content.as_bytes()).unwrap();
        let path = temp_file.path().to_str().unwrap();

        let ideas_file = IdeasFile::from_yaml(path).unwrap();

        assert_eq!(ideas_file.run_id, "1738256400");
        assert_eq!(ideas_file.ideas.len(), 1);
        assert_eq!(ideas_file.ideas[0].title, "Test Idea");
        assert!(ideas_file.ideas[0].image_files.is_some());
    }

    #[test]
    fn test_filter_ideas_with_images() {
        let yaml_content = r#"
run_id: "1738256400"
timestamp: "2026-01-30T12:00:00Z"
avatar: "Myla"
theme: "Test Theme"
rounds: 1
ideas:
  - id: "with-images"
    title: "Has Images"
    hook: "Test"
    angle: "Test"
    rationale: "Test"
    mood: "calm"
    format: "monologue"
    duration_seconds: 75
    creator: "test"
    image_files:
      - "/path/to/image.jpg"
    reviews: []
    avg_score: 8.0
    status: "passing"
  - id: "no-images"
    title: "No Images"
    hook: "Test"
    angle: "Test"
    rationale: "Test"
    mood: "calm"
    format: "monologue"
    duration_seconds: 75
    creator: "test"
    reviews: []
    avg_score: 8.0
    status: "passing"
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(yaml_content.as_bytes()).unwrap();
        let path = temp_file.path().to_str().unwrap();

        let ideas_file = IdeasFile::from_yaml(path).unwrap();
        let with_images = ideas_file.ideas_with_images();

        assert_eq!(with_images.len(), 1);
        assert_eq!(with_images[0].id, "with-images");
    }
}
```

**Step 4: Run tests**

```bash
cargo test -p content-video
```

**Expected:** Both tests pass.

**Step 5: Commit**

```bash
git add crates/content-video/src/types.rs crates/content-video/src/main.rs
git commit -m "feat: add YAML types for ideas parsing

Implement IdeasFile, Idea, Review types with serde deserialization.
Add filtering for ideas with images.
Tests verify YAML parsing and filtering logic.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 3: Implement Config Types

**Files:**
- Create: `crates/content-video/src/config.rs`
- Modify: `crates/content-video/src/main.rs`

**Step 1: Create config.rs**

Create `crates/content-video/src/config.rs`:

```rust
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub voice_mapping: HashMap<String, String>,
    pub defaults: VideoDefaults,
    pub output: OutputConfig,
    pub state_file: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VideoDefaults {
    pub orientation: String,
    pub fit: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OutputConfig {
    pub base_dir: String,
    pub naming: String,
}

impl Config {
    pub fn from_yaml(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_yaml::from_str(&content)?;
        Ok(config)
    }

    pub fn get_heygen_voice(&self, avatar_voice_id: &str) -> Option<&String> {
        self.voice_mapping.get(avatar_voice_id)
    }

    pub fn output_dir_for_run(&self, run_id: &str) -> String {
        format!("{}/{}", self.base_dir, run_id)
    }

    pub fn video_dir_for_idea(&self, run_id: &str, idea_id: &str) -> String {
        format!("{}/{}/{}", self.base_dir, run_id, idea_id)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            voice_mapping: HashMap::new(),
            defaults: VideoDefaults {
                orientation: "vertical".to_string(),
                fit: "contain".to_string(),
            },
            output: OutputConfig {
                base_dir: ".video-gen/output".to_string(),
                naming: "{run_id}/{idea_id}".to_string(),
            },
            state_file: ".video-gen/state.jsonl".to_string(),
        }
    }
}
```

**Step 2: Add module to main.rs**

Edit `crates/content-video/src/main.rs`, add:

```rust
mod config;
```

**Step 3: Write tests**

Add to `crates/content-video/src/config.rs` at the end:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_parse_config_yaml() {
        let yaml_content = r#"
voice_mapping:
  myla_voice_id: "heygen_voice_123"
  another_voice: "heygen_voice_456"
defaults:
  orientation: "vertical"
  fit: "contain"
output:
  base_dir: ".video-gen/output"
  naming: "{run_id}/{idea_id}"
state_file: ".video-gen/state.jsonl"
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(yaml_content.as_bytes()).unwrap();
        let path = temp_file.path().to_str().unwrap();

        let config = Config::from_yaml(path).unwrap();

        assert_eq!(config.voice_mapping.len(), 2);
        assert_eq!(
            config.get_heygen_voice("myla_voice_id"),
            Some(&"heygen_voice_123".to_string())
        );
        assert_eq!(config.defaults.orientation, "vertical");
    }

    #[test]
    fn test_output_paths() {
        let config = Config::default();

        let run_dir = config.output_dir_for_run("20260130-102000");
        assert_eq!(run_dir, ".video-gen/output/20260130-102000");

        let video_dir = config.video_dir_for_idea("20260130-102000", "trend-001");
        assert_eq!(video_dir, ".video-gen/output/20260130-102000/trend-001");
    }

    #[test]
    fn test_voice_mapping_missing() {
        let config = Config::default();
        assert_eq!(config.get_heygen_voice("unknown_voice"), None);
    }
}
```

**Step 4: Run tests**

```bash
cargo test -p content-video
```

**Expected:** All 5 tests pass (3 new + 2 from types.rs).

**Step 5: Commit**

```bash
git add crates/content-video/src/config.rs crates/content-video/src/main.rs
git commit -m "feat: add config types for voice mapping

Implement Config with voice_mapping, defaults, output paths.
Tests verify YAML parsing, voice lookup, and path generation.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 4: Implement State Tracking

**Files:**
- Create: `crates/content-video/src/state.rs`
- Modify: `crates/content-video/src/main.rs`

**Step 1: Create state.rs with event types**

Create `crates/content-video/src/state.rs`:

```rust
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
```

**Step 2: Add module to main.rs**

Edit `crates/content-video/src/main.rs`, add:

```rust
mod state;
```

**Step 3: Write tests**

Add to `crates/content-video/src/state.rs` at the end:

```rust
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
```

**Step 4: Run tests**

```bash
cargo test -p content-video
```

**Expected:** All 8 tests pass (3 new + 5 previous).

**Step 5: Commit**

```bash
git add crates/content-video/src/state.rs crates/content-video/src/main.rs
git commit -m "feat: add event-sourced state tracking

Implement StateStore with JSONL event log.
Tracks completed and failed generations for resumability.
Tests verify event recording and state persistence.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 5: Implement Video Generator

**Files:**
- Create: `crates/content-video/src/generator.rs`
- Modify: `crates/content-video/src/main.rs`

**Step 1: Create generator.rs**

Create `crates/content-video/src/generator.rs`:

```rust
use crate::config::Config;
use crate::state::{StateEvent, StateStore};
use crate::types::{Idea, IdeasFile};
use chrono::Utc;
use ralph_heygen::{VideoGenerationParams, VideoGenerator};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use tracing::{error, info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoMetadata {
    pub idea_id: String,
    pub title: String,
    pub video_url: String,
    pub thumbnail_url: String,
    pub generated_at: String,
    pub script: String,
    pub image_used: String,
}

pub struct ContentVideoGenerator {
    config: Config,
    heygen_generator: VideoGenerator,
}

impl ContentVideoGenerator {
    pub fn new(config: Config) -> anyhow::Result<Self> {
        let heygen_generator = VideoGenerator::from_env()?;
        Ok(Self {
            config,
            heygen_generator,
        })
    }

    pub async fn generate_from_ideas_file(
        &self,
        ideas_file_path: &str,
        avatar_voice_id: &str,
    ) -> anyhow::Result<GenerationSummary> {
        let ideas_file = IdeasFile::from_yaml(ideas_file_path)?;
        let ideas_with_images = ideas_file.ideas_with_images();

        info!("Found {} ideas with images", ideas_with_images.len());

        let mut state = StateStore::new(self.config.state_file.clone())?;
        let mut summary = GenerationSummary::default();

        let heygen_voice_id = self
            .config
            .get_heygen_voice(avatar_voice_id)
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "Voice mapping not found for '{}'. Add to .video-gen/config.yml",
                    avatar_voice_id
                )
            })?;

        for idea in ideas_with_images {
            summary.total += 1;

            if state.is_completed(&idea.id) {
                info!("Skipping {}: already generated", idea.id);
                summary.skipped += 1;
                continue;
            }

            let image_files = idea.image_files.as_ref().unwrap();
            if image_files.is_empty() {
                warn!("Idea {} has image_files but empty list", idea.id);
                summary.skipped += 1;
                continue;
            }

            let image_path = &image_files[0];

            if !Path::new(image_path).exists() {
                let error_msg = format!("Image not found: {}", image_path);
                error!("Idea {}: {}", idea.id, error_msg);
                state
                    .record_event(StateEvent::GenerationFailed {
                        idea_id: idea.id.clone(),
                        error: error_msg,
                        timestamp: Utc::now(),
                    })
                    .ok();
                summary.failed += 1;
                continue;
            }

            match self
                .generate_video_for_idea(
                    idea,
                    heygen_voice_id,
                    image_path,
                    &ideas_file.run_id,
                    &mut state,
                )
                .await
            {
                Ok(_) => {
                    summary.generated += 1;
                }
                Err(e) => {
                    error!("Failed to generate video for {}: {}", idea.id, e);
                    state
                        .record_event(StateEvent::GenerationFailed {
                            idea_id: idea.id.clone(),
                            error: e.to_string(),
                            timestamp: Utc::now(),
                        })
                        .ok();
                    summary.failed += 1;
                }
            }
        }

        Ok(summary)
    }

    async fn generate_video_for_idea(
        &self,
        idea: &Idea,
        heygen_voice_id: &str,
        image_path: &str,
        run_id: &str,
        state: &mut StateStore,
    ) -> anyhow::Result<()> {
        info!("Generating video for: {}", idea.title);

        state.record_event(StateEvent::GenerationStarted {
            idea_id: idea.id.clone(),
            timestamp: Utc::now(),
        })?;

        let params = VideoGenerationParams {
            script: idea.hook.clone(),
            voice_id: heygen_voice_id.to_string(),
            image_path: image_path.to_string(),
            video_title: idea.title.clone(),
            video_orientation: Some(self.config.defaults.orientation.clone()),
            fit: Some(self.config.defaults.fit.clone()),
        };

        let result = self.heygen_generator.generate_video(params, true).await?;

        state.record_event(StateEvent::VideoCreated {
            idea_id: idea.id.clone(),
            video_id: result.video_id.clone(),
            timestamp: Utc::now(),
        })?;

        let video_dir = self.config.video_dir_for_idea(run_id, &idea.id);
        fs::create_dir_all(&video_dir)?;

        let video_path = format!("{}/video.mp4", video_dir);
        let thumbnail_path = format!("{}/thumbnail.jpg", video_dir);
        let metadata_path = format!("{}/metadata.json", video_dir);

        self.heygen_generator
            .save_video(&result, Path::new(&video_path), Path::new(&thumbnail_path))
            .await?;

        let metadata = VideoMetadata {
            idea_id: idea.id.clone(),
            title: idea.title.clone(),
            video_url: result.video_url,
            thumbnail_url: result.thumbnail_url,
            generated_at: Utc::now().to_rfc3339(),
            script: idea.hook.clone(),
            image_used: image_path.to_string(),
        };

        let metadata_json = serde_json::to_string_pretty(&metadata)?;
        fs::write(&metadata_path, metadata_json)?;

        state.record_event(StateEvent::GenerationCompleted {
            idea_id: idea.id.clone(),
            video_path,
            thumbnail_path,
            timestamp: Utc::now(),
        })?;

        info!("Video generated successfully: {}", idea.title);

        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct GenerationSummary {
    pub total: usize,
    pub generated: usize,
    pub skipped: usize,
    pub failed: usize,
}

impl GenerationSummary {
    pub fn print(&self, run_id: &str, output_dir: &str) {
        println!("\n=== Video Generation Complete ===");
        println!("Run: {}", run_id);
        println!("Total ideas: {}", self.total);
        println!("Generated: {} videos", self.generated);
        println!("Skipped: {} (already generated)", self.skipped);
        println!("Failed: {}", self.failed);
        println!("\nOutput: {}", output_dir);
    }
}
```

**Step 2: Add module to main.rs**

Edit `crates/content-video/src/main.rs`, add:

```rust
mod generator;
```

**Step 3: Run compilation check**

```bash
cargo build -p content-video
```

**Expected:** Compiles successfully (no tests yet, we'll integration test in next task).

**Step 4: Commit**

```bash
git add crates/content-video/src/generator.rs crates/content-video/src/main.rs
git commit -m "feat: add video generation orchestration

Implement ContentVideoGenerator that orchestrates:
- Read ideas with images
- Map voice IDs
- Generate videos via ralph-heygen
- Save videos + metadata
- Track state for resumability

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 6: Implement CLI Commands

**Files:**
- Modify: `crates/content-video/src/main.rs`

**Step 1: Implement generate command**

Replace the contents of `crates/content-video/src/main.rs` with:

```rust
mod config;
mod generator;
mod state;
mod types;

use clap::{Parser, Subcommand};
use config::Config;
use generator::ContentVideoGenerator;
use state::StateStore;
use types::IdeasFile;

#[derive(Parser)]
#[command(name = "content-video")]
#[command(about = "Generate videos from ideation output", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Generate {
        #[arg(long, help = "Archive directory name (e.g., 20260130-102000-myla-theme)")]
        archive: Option<String>,
        #[arg(long, default_value = ".video-gen/config.yml")]
        config: String,
    },
    List {
        #[arg(long)]
        archive: Option<String>,
    },
    Status {
        #[arg(long, default_value = ".video-gen/config.yml")]
        config: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Generate { archive, config } => {
            cmd_generate(archive, &config).await?;
        }
        Commands::List { archive } => {
            cmd_list(archive)?;
        }
        Commands::Status { config } => {
            cmd_status(&config)?;
        }
    }

    Ok(())
}

async fn cmd_generate(archive: Option<String>, config_path: &str) -> anyhow::Result<()> {
    let config = Config::from_yaml(config_path)?;

    let ideas_file_path = match archive {
        Some(archive_name) => {
            format!(".ideation/archive/{}/all-ideas.yaml", archive_name)
        }
        None => ".ideation/output/ideas.yaml".to_string(),
    };

    if !std::path::Path::new(&ideas_file_path).exists() {
        anyhow::bail!("Ideas file not found: {}", ideas_file_path);
    }

    let ideas_file = IdeasFile::from_yaml(&ideas_file_path)?;

    let avatar_yaml_path = ".ideation/input/avatar.yaml";
    if !std::path::Path::new(avatar_yaml_path).exists() {
        anyhow::bail!("Avatar file not found: {}", avatar_yaml_path);
    }

    let avatar_content = std::fs::read_to_string(avatar_yaml_path)?;
    let avatar_yaml: serde_yaml::Value = serde_yaml::from_str(&avatar_content)?;
    let avatar_voice_id = avatar_yaml["voice"]["voice_id"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("voice.voice_id not found in avatar.yaml"))?;

    let generator = ContentVideoGenerator::new(config.clone())?;
    let summary = generator
        .generate_from_ideas_file(&ideas_file_path, avatar_voice_id)
        .await?;

    let output_dir = config.output_dir_for_run(&ideas_file.run_id);
    summary.print(&ideas_file.run_id, &output_dir);

    Ok(())
}

fn cmd_list(archive: Option<String>) -> anyhow::Result<()> {
    let ideas_file_path = match archive {
        Some(archive_name) => {
            format!(".ideation/archive/{}/all-ideas.yaml", archive_name)
        }
        None => ".ideation/output/ideas.yaml".to_string(),
    };

    if !std::path::Path::new(&ideas_file_path).exists() {
        anyhow::bail!("Ideas file not found: {}", ideas_file_path);
    }

    let ideas_file = IdeasFile::from_yaml(&ideas_file_path)?;
    let ideas_with_images = ideas_file.ideas_with_images();

    println!("=== Videos to Generate ===");
    println!("Run ID: {}", ideas_file.run_id);
    println!("Ideas with images: {}", ideas_with_images.len());
    println!();

    for idea in ideas_with_images {
        let image_files = idea.image_files.as_ref().unwrap();
        println!("ID: {}", idea.id);
        println!("  Title: {}", idea.title);
        println!("  Image: {}", image_files[0]);
        println!("  Status: {}", idea.status);
        println!();
    }

    Ok(())
}

fn cmd_status(config_path: &str) -> anyhow::Result<()> {
    let config = Config::from_yaml(config_path)?;
    let state = StateStore::new(config.state_file.clone())?;

    println!("=== Generation Status ===");
    println!("State file: {}", config.state_file);
    println!();

    if !std::path::Path::new(&config.state_file).exists() {
        println!("No state file found. No videos generated yet.");
        return Ok(());
    }

    let state_content = std::fs::read_to_string(&config.state_file)?;
    let lines: Vec<_> = state_content.lines().collect();

    println!("Total events: {}", lines.len());

    let completed_count = lines
        .iter()
        .filter(|line| line.contains("generation_completed"))
        .count();
    let failed_count = lines
        .iter()
        .filter(|line| line.contains("generation_failed"))
        .count();

    println!("Completed: {}", completed_count);
    println!("Failed: {}", failed_count);

    Ok(())
}
```

**Step 2: Test CLI help**

```bash
cargo run -p content-video -- --help
cargo run -p content-video -- generate --help
cargo run -p content-video -- list --help
cargo run -p content-video -- status --help
```

**Expected:** Help text shows for all commands with proper descriptions.

**Step 3: Commit**

```bash
git add crates/content-video/src/main.rs
git commit -m "feat: implement CLI commands

Add generate, list, and status commands.
- generate: orchestrates video generation from ideas
- list: shows what would be generated (dry run)
- status: shows generation history from state file

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 7: Create Wrapper Script and Config Template

**Files:**
- Create: `.video-gen/content-video`
- Create: `.video-gen/config.example.yml`
- Create: `.video-gen/.gitignore`

**Step 1: Create video-gen directory**

```bash
mkdir -p .video-gen
```

**Step 2: Create wrapper script**

Create `.video-gen/content-video`:

```bash
#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$REPO_ROOT"

# Detect binary
if [[ -x "$REPO_ROOT/target/release/content-video" ]]; then
  BIN="$REPO_ROOT/target/release/content-video"
elif [[ -x "$REPO_ROOT/target/debug/content-video" ]]; then
  BIN="$REPO_ROOT/target/debug/content-video"
else
  echo "Error: content-video binary not found"
  echo "Build it with: cargo build --release -p content-video"
  exit 1
fi

exec "$BIN" "$@"
```

**Step 3: Make executable**

```bash
chmod +x .video-gen/content-video
```

**Step 4: Create config example**

Create `.video-gen/config.example.yml`:

```yaml
# Voice mapping: avatar voice ID → HeyGen voice ID
# Get HeyGen voice IDs with: cargo run --example list_voices -p ralph-heygen
voice_mapping:
  myla_voice_id: "heygen_elevenlabs_voice_123"
  another_avatar_voice: "heygen_elevenlabs_voice_456"

# Default video settings
defaults:
  orientation: "vertical"  # Options: vertical, horizontal, square
  fit: "contain"           # Options: contain, cover, crop

# Output organization
output:
  base_dir: ".video-gen/output"
  naming: "{run_id}/{idea_id}"

# Generation tracking
state_file: ".video-gen/state.jsonl"
```

**Step 5: Create gitignore**

Create `.video-gen/.gitignore`:

```
# Generated videos and state
output/
state.jsonl

# User config (contains voice mappings)
config.yml
```

**Step 6: Test wrapper**

```bash
./.video-gen/content-video --help
```

**Expected:** Shows help text.

**Step 7: Commit**

```bash
git add .video-gen/
git commit -m "feat: add wrapper script and config template

Add .video-gen/content-video wrapper script.
Add config.example.yml with voice mapping template.
Add .gitignore to exclude generated files.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 8: Create Documentation

**Files:**
- Create: `.video-gen/README.md`

**Step 1: Write README**

Create `.video-gen/README.md`:

```markdown
# Video Generation Tool

Generate videos from content ideation output using HeyGen API.

## Prerequisites

1. **HeyGen API Access**
   ```bash
   export HEYGEN_API_KEY="your_key"
   export HEYGEN_IMPORTED_ELEVENLABS_KEY_ID="your_elevenlabs_key_id"
   ```

2. **Build the binary**
   ```bash
   cargo build --release -p content-video
   ```

3. **Create config file**
   ```bash
   cp .video-gen/config.example.yml .video-gen/config.yml
   ```

4. **Get HeyGen voice IDs**
   ```bash
   cargo run --example list_voices -p ralph-heygen
   ```

   Find your voice IDs and add to `.video-gen/config.yml`:
   ```yaml
   voice_mapping:
     myla_voice_id: "heygen_voice_abc123"
   ```

## Usage

### Generate Videos

Generate videos from latest ideation output:

```bash
./.video-gen/content-video generate
```

Generate from archived run:

```bash
./.video-gen/content-video generate --archive 20260130-102000-myla-theme
```

### Preview (Dry Run)

See what would be generated without making API calls:

```bash
./.video-gen/content-video list
./.video-gen/content-video list --archive 20260130-102000-myla-theme
```

### Check Status

View generation history:

```bash
./.video-gen/content-video status
```

## How It Works

1. **Reads ideas.yaml** from `.ideation/output/` or archive
2. **Filters for image-based ideas** (skips text-only)
3. **Maps voice IDs** from avatar.yaml via config.yml
4. **Generates videos** using ralph-heygen + HeyGen API
5. **Saves output** to `.video-gen/output/{run_id}/{idea_id}/`
6. **Tracks state** in `.video-gen/state.jsonl` for resumability

## Output Structure

```
.video-gen/output/
└── 20260130-102000/              # run_id
    ├── trend-001-1738234800/
    │   ├── video.mp4
    │   ├── thumbnail.jpg
    │   └── metadata.json
    └── trend-002-1738234801/
        ├── video.mp4
        ├── thumbnail.jpg
        └── metadata.json
```

## Resumability

If generation is interrupted:

```bash
# Just re-run generate
./.video-gen/content-video generate
```

The tool automatically skips already-completed videos using the state file.

## Error Handling

- **Per-idea failures:** Logged to state.jsonl, doesn't stop batch
- **Missing voice mapping:** Clear error with config file path
- **Missing images:** Skipped with warning
- **API errors:** Logged, continues to next idea

## Configuration

Edit `.video-gen/config.yml`:

```yaml
voice_mapping:
  avatar_voice_id: "heygen_voice_id"

defaults:
  orientation: "vertical"  # vertical, horizontal, square
  fit: "contain"           # contain, cover, crop

output:
  base_dir: ".video-gen/output"

state_file: ".video-gen/state.jsonl"
```

## Troubleshooting

**"Voice mapping not found"**
- Check avatar.yaml has `voice.voice_id` field
- Add mapping to `.video-gen/config.yml`

**"Ideas file not found"**
- Run ideation first: `.ideation/ideate run-with-images`
- Or specify archive: `--archive <name>`

**"Image not found"**
- Verify image paths in ideas.yaml are absolute or relative to repo root
- Check images weren't deleted after ideation

**API errors**
- Verify HEYGEN_API_KEY is set
- Check HEYGEN_IMPORTED_ELEVENLABS_KEY_ID is correct
- Run list_voices example to test connection

## Development

Run tests:
```bash
cargo test -p content-video
```

Run with debug logging:
```bash
RUST_LOG=debug ./.video-gen/content-video generate
```
```

**Step 2: Commit**

```bash
git add .video-gen/README.md
git commit -m "docs: add video generation tool README

Complete usage documentation including:
- Setup instructions
- Command examples
- Error handling
- Troubleshooting guide

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 9: Integration Testing

**Goal:** Test end-to-end flow with minimal test data (no real API calls).

**Files:**
- Create: `crates/content-video/tests/integration_test.rs`

**Step 1: Create integration test**

Create `crates/content-video/tests/integration_test.rs`:

```rust
use std::fs;
use tempfile::TempDir;

#[test]
fn test_parse_real_ideas_file() {
    let ideas_path = ".ideation/output/ideas.yaml";

    if !std::path::Path::new(ideas_path).exists() {
        eprintln!("Skipping test: {} not found", ideas_path);
        return;
    }

    let result = content_video::types::IdeasFile::from_yaml(ideas_path);
    assert!(result.is_ok(), "Failed to parse ideas.yaml: {:?}", result);

    let ideas_file = result.unwrap();
    assert!(!ideas_file.ideas.is_empty(), "No ideas found");

    let with_images = ideas_file.ideas_with_images();
    println!("Found {} ideas with images", with_images.len());

    if !with_images.is_empty() {
        println!("First idea with images: {}", with_images[0].title);
    }
}

#[test]
fn test_config_example_is_valid() {
    let config_path = ".video-gen/config.example.yml";

    let result = content_video::config::Config::from_yaml(config_path);
    assert!(result.is_ok(), "config.example.yml is invalid: {:?}", result);

    let config = result.unwrap();
    assert_eq!(config.defaults.orientation, "vertical");
    assert_eq!(config.defaults.fit, "contain");
}

#[test]
fn test_state_store_creates_directories() {
    let temp_dir = TempDir::new().unwrap();
    let state_path = temp_dir.path().join("nested/dir/state.jsonl");
    let state_path_str = state_path.to_str().unwrap().to_string();

    let mut store = content_video::state::StateStore::new(state_path_str.clone()).unwrap();

    store.record_event(content_video::state::StateEvent::GenerationStarted {
        idea_id: "test-001".to_string(),
        timestamp: chrono::Utc::now(),
    }).unwrap();

    assert!(state_path.exists(), "State file should be created with parent directories");
}
```

**Step 2: Expose types for testing**

Edit `crates/content-video/src/main.rs`, change:

```rust
mod config;
mod generator;
mod state;
mod types;
```

To:

```rust
pub mod config;
pub mod generator;
pub mod state;
pub mod types;
```

**Step 3: Run integration tests**

```bash
cargo test -p content-video --test integration_test
```

**Expected:** Tests pass (or skip if ideas.yaml doesn't exist).

**Step 4: Commit**

```bash
git add crates/content-video/tests/ crates/content-video/src/main.rs
git commit -m "test: add integration tests

Add integration tests that validate:
- Parsing real ideas.yaml file
- Config example is valid YAML
- State store creates directories correctly

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 10: Manual Testing with Real Data

**Goal:** Validate the tool works with actual ideation output (requires HeyGen API setup).

**Prerequisites:**
- HeyGen API keys set up
- Real ideas.yaml with image_files
- Voice mapping configured

**Step 1: Verify prerequisites**

```bash
# Check ideas exist
ls -la .ideation/output/ideas.yaml

# Check images exist
head -100 .ideation/output/ideas.yaml | grep -A 2 image_files

# Check avatar voice ID
grep "voice_id:" .ideation/input/avatar.yaml
```

**Step 2: Get HeyGen voice IDs**

```bash
cargo run --example list_voices -p ralph-heygen
```

Note the voice IDs that match your desired voice.

**Step 3: Create config**

```bash
cp .video-gen/config.example.yml .video-gen/config.yml
```

Edit `.video-gen/config.yml` and add your voice mapping:

```yaml
voice_mapping:
  myla_voice_id: "YOUR_HEYGEN_VOICE_ID"  # Replace with actual ID
```

**Step 4: Test list command (dry run)**

```bash
./.video-gen/content-video list
```

**Expected:** Shows ideas with images that would be generated.

**Step 5: Test status command (before generation)**

```bash
./.video-gen/content-video status
```

**Expected:** Shows no state file or 0 events.

**Step 6: Test generate command (CAUTION: Makes real API calls)**

**IMPORTANT:** This step makes real HeyGen API calls and may incur costs.

Option A: Test with single idea by creating minimal test file:

```bash
# Extract first idea with images to test file
head -50 .ideation/output/ideas.yaml > /tmp/test-ideas.yaml
# Manually edit to keep only 1 idea with image_files
```

Option B: Run on full file (may generate many videos):

```bash
./.video-gen/content-video generate
```

**Expected:**
- Progress logs showing video generation
- Creates `.video-gen/output/{run_id}/` directories
- Each idea gets `video.mp4`, `thumbnail.jpg`, `metadata.json`
- State file `.video-gen/state.jsonl` records events

**Step 7: Verify output**

```bash
ls -R .video-gen/output/
cat .video-gen/state.jsonl
./.video-gen/content-video status
```

**Step 8: Test resumability**

Kill generate mid-run (Ctrl+C), then re-run:

```bash
./.video-gen/content-video generate
```

**Expected:** Skips already-completed videos, continues from where it stopped.

**Step 9: Document test results**

Record any issues found during manual testing. Common issues:
- Voice mapping errors
- Image path resolution
- API errors
- State tracking bugs

**Manual testing complete.** If issues found, create GitHub issues or fix before final commit.

---

## Task 11: Update Main README

**Files:**
- Modify: `README.md`

**Step 1: Add video generation section**

Edit `README.md`, add section after ideation section:

```markdown
## Video Generation

Generate videos from content ideas using HeyGen API.

**Quick start:**

```bash
# 1. Set up HeyGen API keys
export HEYGEN_API_KEY="your_key"
export HEYGEN_IMPORTED_ELEVENLABS_KEY_ID="your_elevenlabs_key_id"

# 2. Configure voice mapping
cp .video-gen/config.example.yml .video-gen/config.yml
# Edit config.yml with your HeyGen voice IDs

# 3. Generate videos from latest ideas
./.video-gen/content-video generate
```

**See:** [.video-gen/README.md](.video-gen/README.md) for complete documentation.
```

**Step 2: Commit**

```bash
git add README.md
git commit -m "docs: add video generation to main README

Add quick start guide for video generation tool.
Links to detailed documentation in .video-gen/README.md.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 12: Final Verification

**Goal:** Run all tests and verify the complete implementation.

**Step 1: Run all tests**

```bash
cargo test -p content-video
```

**Expected:** All unit and integration tests pass.

**Step 2: Run clippy**

```bash
cargo clippy -p content-video
```

**Expected:** No warnings or errors.

**Step 3: Verify documentation**

```bash
# Check all README files exist
ls -la .video-gen/README.md
ls -la docs/plans/2026-01-30-video-generation-integration-design.md
ls -la docs/plans/2026-01-30-video-generation-integration.md

# Verify wrapper works
./.video-gen/content-video --help
```

**Expected:** All files exist, wrapper shows help.

**Step 4: Verify file structure**

```bash
tree crates/content-video/
```

**Expected:**
```
crates/content-video/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── config.rs
│   ├── generator.rs
│   ├── state.rs
│   └── types.rs
└── tests/
    └── integration_test.rs
```

**Step 5: Final commit**

```bash
git add -A
git commit -m "chore: final verification of video generation integration

All tests passing, documentation complete.
Ready for use with real HeyGen API.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Summary

**What was built:**

1. ✅ `content-video` Rust crate with CLI
2. ✅ YAML parsing (ideas.yaml, config.yml, avatar.yaml)
3. ✅ Voice mapping configuration
4. ✅ Event-sourced state tracking (JSONL)
5. ✅ Video generation orchestration via ralph-heygen
6. ✅ Per-idea error handling with resumability
7. ✅ CLI commands: generate, list, status
8. ✅ Wrapper script for easy execution
9. ✅ Complete documentation

**Testing coverage:**

- ✅ Unit tests for types, config, state
- ✅ Integration tests for real file parsing
- ✅ Manual testing guide for end-to-end validation

**Next steps:**

1. Run manual testing (Task 10) with real HeyGen API
2. Fix any issues discovered during testing
3. Consider adding progress indicators for long batches
4. Optionally: Add retry logic for transient API failures

**Total tasks:** 12 (design validation → implementation → testing → documentation)
