use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    pub project_id: Option<String>,
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = Self::path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config: {}", path.display()))?;
        toml::from_str(&content).context("Failed to parse config")
    }

    pub fn path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir().context("Could not find config directory")?;
        Ok(config_dir.join("google-cloud-cli").join("config.toml"))
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        std::fs::write(&path, content)?;
        Ok(())
    }

    pub fn get_project_id(&self) -> Result<String> {
        if let Some(ref id) = self.project_id {
            return Ok(id.clone());
        }
        get_gcloud_project()
    }
}

fn get_gcloud_project() -> Result<String> {
    let output = Command::new("gcloud")
        .args(["config", "get-value", "project"])
        .output()
        .context("Failed to run 'gcloud config get-value project'")?;

    if !output.status.success() {
        anyhow::bail!(
            "gcloud command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let project = String::from_utf8_lossy(&output.stdout).trim().to_string();

    if project.is_empty() {
        anyhow::bail!(
            "No project configured. Set one with:\n  \
             gcloud config set project PROJECT_ID\n  \
             or: google-cloud config set --project PROJECT_ID"
        );
    }

    Ok(project)
}

pub fn get_access_token() -> Result<String> {
    let output = Command::new("gcloud")
        .args(["auth", "print-access-token"])
        .output()
        .context("Failed to run 'gcloud auth print-access-token'")?;

    if !output.status.success() {
        anyhow::bail!(
            "gcloud auth failed: {}\nRun 'gcloud auth login' first.",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let token = String::from_utf8_lossy(&output.stdout).trim().to_string();

    if token.is_empty() {
        anyhow::bail!("No access token returned. Run 'gcloud auth login' first.");
    }

    Ok(token)
}
