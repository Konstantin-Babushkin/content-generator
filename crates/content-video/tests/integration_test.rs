use tempfile::TempDir;

fn workspace_root() -> std::path::PathBuf {
    let mut path = std::env::current_dir().unwrap();
    while !path.join("Cargo.toml").exists() || !path.join(".ideation").exists() {
        if !path.pop() {
            panic!("Could not find workspace root");
        }
    }
    path
}

#[test]
fn test_parse_real_ideas_file() {
    let workspace = workspace_root();
    std::env::set_current_dir(&workspace).unwrap();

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
    let workspace = workspace_root();
    std::env::set_current_dir(&workspace).unwrap();

    let config_path = ".video-gen/config.example.yml";

    let result = content_video::config::Config::from_yaml(config_path);
    assert!(result.is_ok(), "config.example.yml is invalid: {:?}", result);

    let config = result.unwrap();
    assert_eq!(config.defaults.orientation, "portrait");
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
