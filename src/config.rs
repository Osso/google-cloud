use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    pub project_id: Option<String>,
}

impl Config {
    #[cfg_attr(coverage_nightly, coverage(off))]
    pub fn load() -> Result<Self> {
        let path = Self::path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config: {}", path.display()))?;
        toml::from_str(&content).context("Failed to parse config")
    }

    #[cfg_attr(coverage_nightly, coverage(off))]
    pub fn path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir().context("Could not find config directory")?;
        Ok(config_dir.join("google-cloud-cli").join("config.toml"))
    }

    #[cfg_attr(coverage_nightly, coverage(off))]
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
        self.project_id_or_else(get_gcloud_project)
    }

    fn project_id_or_else(
        &self,
        default_project: impl FnOnce() -> Result<String>,
    ) -> Result<String> {
        if let Some(ref id) = self.project_id {
            return Ok(id.clone());
        }
        default_project()
    }
}

#[cfg_attr(coverage_nightly, coverage(off))]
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

#[cfg_attr(coverage_nightly, coverage(off))]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_serializes_project_id_as_toml() {
        let config = Config {
            project_id: Some("demo-project".to_string()),
        };

        let toml = toml::to_string(&config).expect("serialize config");

        assert!(toml.contains("project_id = \"demo-project\""));
    }

    #[test]
    fn project_id_prefers_configured_value() {
        let config = Config {
            project_id: Some("configured".to_string()),
        };

        let project = config
            .project_id_or_else(|| anyhow::bail!("should not call fallback"))
            .expect("configured project");

        assert_eq!(project, "configured");
    }

    #[test]
    fn project_id_uses_fallback_when_unset() {
        let config = Config::default();

        let project = config
            .project_id_or_else(|| Ok("fallback".to_string()))
            .expect("fallback project");

        assert_eq!(project, "fallback");
    }
}
