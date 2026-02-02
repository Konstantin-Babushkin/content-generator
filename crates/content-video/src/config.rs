use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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
        format!("{}/{}", self.output.base_dir, run_id)
    }

    pub fn video_dir_for_idea(&self, run_id: &str, idea_id: &str) -> String {
        format!("{}/{}/{}", self.output.base_dir, run_id, idea_id)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            voice_mapping: HashMap::new(),
            defaults: VideoDefaults {
                orientation: "portrait".to_string(),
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
