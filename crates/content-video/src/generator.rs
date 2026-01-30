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
