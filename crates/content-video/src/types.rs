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
    pub image_file: Option<String>,
    pub image_usage: Option<String>,
    pub delivery_cues: Option<String>,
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
            .filter(|idea| idea.image_file.is_some())
            .collect()
    }
}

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
    image_file: "/path/to/image.jpg"
    image_usage: "Test usage"
    delivery_cues: "smile warmly"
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
        assert!(ideas_file.ideas[0].image_file.is_some());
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
    image_file: "/path/to/image.jpg"
    delivery_cues: "look confident"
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
