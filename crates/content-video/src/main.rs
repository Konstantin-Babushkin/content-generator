use clap::{Parser, Subcommand};

mod types;
mod config;
mod state;
mod generator;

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
