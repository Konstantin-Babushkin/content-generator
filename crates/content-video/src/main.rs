pub mod config;
pub mod generator;
pub mod state;
pub mod types;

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
