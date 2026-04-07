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
