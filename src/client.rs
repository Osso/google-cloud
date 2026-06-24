use anyhow::{Context, Result};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue};
use serde::de::DeserializeOwned;

const IAP_BASE_URL: &str = "https://iap.googleapis.com/v1";

pub struct Client {
    http: reqwest::Client,
    project_id: String,
}

impl Client {
    pub fn new(project_id: String, access_token: &str) -> Result<Self> {
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", access_token))
                .context("Invalid access token")?,
        );
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .build()?;

        Ok(Self { http, project_id })
    }

    pub fn project_id(&self) -> &str {
        &self.project_id
    }

    #[cfg_attr(coverage_nightly, coverage(off))]
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let url = format!("{}{}", IAP_BASE_URL, path);
        let response = self.http.get(&url).send().await?;
        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            anyhow::bail!("API error ({}): {}", status, body);
        }

        serde_json::from_str(&body).with_context(|| format!("Failed to parse response: {}", body))
    }

    #[cfg_attr(coverage_nightly, coverage(off))]
    pub async fn post<T: DeserializeOwned, B: serde::Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let url = format!("{}{}", IAP_BASE_URL, path);
        let response = self.http.post(&url).json(body).send().await?;
        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            anyhow::bail!("API error ({}): {}", status, body);
        }

        serde_json::from_str(&body).with_context(|| format!("Failed to parse response: {}", body))
    }

    #[cfg_attr(coverage_nightly, coverage(off))]
    pub async fn delete(&self, path: &str) -> Result<()> {
        let url = format!("{}{}", IAP_BASE_URL, path);
        let response = self.http.delete(&url).send().await?;
        let status = response.status();

        if !status.is_success() {
            let body = response.text().await?;
            anyhow::bail!("API error ({}): {}", status, body);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_new_stores_project_id() {
        let client = Client::new("demo-project".to_string(), "token").expect("client");

        assert_eq!(client.project_id(), "demo-project");
    }

    #[test]
    fn client_new_rejects_invalid_access_token_header() {
        let err = match Client::new("demo-project".to_string(), "bad\nheader") {
            Ok(_) => panic!("invalid token should fail"),
            Err(err) => err.to_string(),
        };

        assert!(err.contains("Invalid access token"));
    }
}
