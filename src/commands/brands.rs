use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::client::Client;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Brand {
    pub name: String,
    #[serde(default)]
    pub support_email: Option<String>,
    #[serde(default)]
    pub application_title: Option<String>,
    #[serde(default)]
    pub org_internal_only: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ListBrandsResponse {
    #[serde(default)]
    pub brands: Vec<Brand>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBrandRequest {
    pub support_email: String,
    pub application_title: String,
}

#[cfg_attr(coverage_nightly, coverage(off))]
pub async fn list(client: &Client) -> Result<()> {
    let path = format!("/projects/{}/brands", client.project_id());
    let response: ListBrandsResponse = client.get(&path).await?;

    if response.brands.is_empty() {
        println!("No OAuth brands found for project {}", client.project_id());
        println!("\nCreate one with:");
        println!(
            "  google-cloud oauth brands create --name \"App Name\" --support-email \"email@example.com\""
        );
        return Ok(());
    }

    for brand in response.brands {
        println!("Brand: {}", brand.name);
        if let Some(title) = &brand.application_title {
            println!("  Application Title: {}", title);
        }
        if let Some(email) = &brand.support_email {
            println!("  Support Email:     {}", email);
        }
        if let Some(internal) = brand.org_internal_only {
            println!("  Internal Only:     {}", internal);
        }
        println!();
    }

    Ok(())
}

#[cfg_attr(coverage_nightly, coverage(off))]
pub async fn create(client: &Client, name: &str, support_email: &str) -> Result<()> {
    let path = format!("/projects/{}/brands", client.project_id());

    let request = CreateBrandRequest {
        application_title: name.to_string(),
        support_email: support_email.to_string(),
    };

    let brand: Brand = client.post(&path, &request).await?;

    println!("Created OAuth brand");
    println!();
    println!("  Name:              {}", brand.name);
    if let Some(title) = &brand.application_title {
        println!("  Application Title: {}", title);
    }
    if let Some(email) = &brand.support_email {
        println!("  Support Email:     {}", email);
    }
    if let Some(internal) = brand.org_internal_only {
        println!("  Internal Only:     {}", internal);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brand_response_defaults_missing_brands() {
        let response: ListBrandsResponse = serde_json::from_str("{}").expect("response");

        assert!(response.brands.is_empty());
    }

    #[test]
    fn brand_deserializes_camel_case_fields() {
        let brand: Brand = serde_json::from_str(
            r#"{
                "name": "projects/demo/brands/123",
                "supportEmail": "support@example.com",
                "applicationTitle": "Demo App",
                "orgInternalOnly": true
            }"#,
        )
        .expect("brand");

        assert_eq!(brand.name, "projects/demo/brands/123");
        assert_eq!(brand.support_email.as_deref(), Some("support@example.com"));
        assert_eq!(brand.application_title.as_deref(), Some("Demo App"));
        assert_eq!(brand.org_internal_only, Some(true));
    }

    #[test]
    fn create_brand_request_serializes_camel_case_fields() {
        let request = CreateBrandRequest {
            support_email: "support@example.com".to_string(),
            application_title: "Demo App".to_string(),
        };

        let value = serde_json::to_value(request).expect("request");

        assert_eq!(value["supportEmail"], "support@example.com");
        assert_eq!(value["applicationTitle"], "Demo App");
    }
}
