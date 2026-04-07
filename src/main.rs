mod client;
mod commands;
mod config;

use anyhow::Result;
use clap::{Parser, Subcommand};

use client::Client;
use config::{Config, get_access_token};

#[derive(Parser)]
#[command(name = "google-cloud")]
#[command(about = "Google Cloud CLI for OAuth management")]
struct Cli {
    /// Override project ID
    #[arg(short, long, global = true)]
    project: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Manage OAuth 2.0 credentials
    Oauth {
        #[command(subcommand)]
        action: OAuthCommands,
    },
    /// Configure CLI settings
    Config {
        #[command(subcommand)]
        action: ConfigCommands,
    },
}

#[derive(Subcommand)]
enum OAuthCommands {
    /// Manage OAuth consent screen brands
    Brands {
        #[command(subcommand)]
        action: BrandCommands,
    },
    /// Manage OAuth 2.0 client IDs
    Clients {
        #[command(subcommand)]
        action: ClientCommands,
    },
}

#[derive(Subcommand)]
enum BrandCommands {
    /// List OAuth brands (consent screens)
    List,
    /// Create OAuth brand (consent screen)
    Create {
        /// Application name displayed on consent screen
        #[arg(long)]
        name: String,
        /// Support email displayed on consent screen
        #[arg(long)]
        support_email: String,
    },
}

#[derive(Subcommand)]
enum ClientCommands {
    /// List OAuth 2.0 clients
    List,
    /// Create OAuth 2.0 client ID for web application
    Create {
        /// Client display name
        #[arg(long)]
        name: String,
        /// Comma-separated redirect URIs (informational only - IAP API doesn't support setting these)
        #[arg(long)]
        redirect_uris: Option<String>,
    },
    /// Delete OAuth 2.0 client
    Delete {
        /// Client ID to delete
        client_id: String,
    },
}

#[derive(Subcommand)]
enum ConfigCommands {
    /// Set configuration options
    Set {
        /// Google Cloud project ID
        #[arg(long)]
        project: Option<String>,
    },
    /// Show current configuration
    Show,
    /// Show config file path
    Path,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Config { action } => handle_config(action)?,
        Commands::Oauth { action } => {
            let config = Config::load()?;
            let project_id = cli
                .project
                .or(config.project_id.clone())
                .map(Ok)
                .unwrap_or_else(|| config.get_project_id())?;

            let token = get_access_token()?;
            let client = Client::new(project_id, &token)?;

            handle_oauth(&client, action).await?;
        }
    }

    Ok(())
}

fn handle_config(action: ConfigCommands) -> Result<()> {
    match action {
        ConfigCommands::Set { project } => {
            let mut config = Config::load().unwrap_or_default();
            if let Some(p) = project {
                config.project_id = Some(p.clone());
                config.save()?;
                println!("Project set to: {}", p);
            } else {
                println!("No options specified. Available options:");
                println!("  --project PROJECT_ID");
            }
        }
        ConfigCommands::Show => {
            let config = Config::load().unwrap_or_default();
            let path = Config::path()?;
            println!("Config file: {}", path.display());
            println!();
            if let Some(ref p) = config.project_id {
                println!("project_id = {}", p);
            } else {
                println!("project_id = (not set, using gcloud default)");
                match config.get_project_id() {
                    Ok(p) => println!("  -> gcloud default: {}", p),
                    Err(e) => println!("  -> error: {}", e),
                }
            }
        }
        ConfigCommands::Path => {
            println!("{}", Config::path()?.display());
        }
    }
    Ok(())
}

async fn handle_oauth(client: &Client, action: OAuthCommands) -> Result<()> {
    match action {
        OAuthCommands::Brands { action } => match action {
            BrandCommands::List => commands::brands::list(client).await?,
            BrandCommands::Create {
                name,
                support_email,
            } => commands::brands::create(client, &name, &support_email).await?,
        },
        OAuthCommands::Clients { action } => match action {
            ClientCommands::List => commands::clients::list(client).await?,
            ClientCommands::Create {
                name,
                redirect_uris,
            } => commands::clients::create(client, &name, redirect_uris.as_deref()).await?,
            ClientCommands::Delete { client_id } => {
                commands::clients::delete(client, &client_id).await?
            }
        },
    }
    Ok(())
}
