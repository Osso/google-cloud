use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::client::Client;
use crate::commands::brands::{Brand, ListBrandsResponse};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthClient {
    pub name: String,
    #[serde(default)]
    pub secret: Option<String>,
    #[serde(default)]
    pub display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListClientsResponse {
    #[serde(default)]
    pub identity_aware_proxy_clients: Vec<OAuthClient>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateClientRequest {
    pub display_name: String,
}

#[cfg_attr(coverage_nightly, coverage(off))]
async fn get_brand(client: &Client) -> Result<Brand> {
    let path = format!("/projects/{}/brands", client.project_id());
    let response: ListBrandsResponse = client.get(&path).await?;

    response
        .brands
        .into_iter()
        .next()
        .context("No OAuth brand found. Create one first with:\n  google-cloud oauth brands create --name \"App Name\" --support-email \"email@example.com\"")
}

fn extract_brand_name(brand: &Brand) -> &str {
    // Brand name format: projects/{project}/brands/{brand_id}
    &brand.name
}

fn extract_client_id(client_name: &str) -> &str {
    // Client name format: projects/{project}/brands/{brand}/identityAwareProxyClients/{client_id}
    client_name.rsplit('/').next().unwrap_or(client_name)
}

#[cfg_attr(coverage_nightly, coverage(off))]
pub async fn list(client: &Client) -> Result<()> {
    let brand = get_brand(client).await?;
    let brand_name = extract_brand_name(&brand);

    let path = format!("/{}/identityAwareProxyClients", brand_name);
    let response: ListClientsResponse = client.get(&path).await?;

    if response.identity_aware_proxy_clients.is_empty() {
        println!("No OAuth clients found");
        println!("\nCreate one with:");
        println!("  google-cloud oauth clients create --name \"Client Name\"");
        return Ok(());
    }

    for oauth_client in response.identity_aware_proxy_clients {
        let client_id = extract_client_id(&oauth_client.name);
        println!(
            "{}",
            oauth_client.display_name.as_deref().unwrap_or("(unnamed)")
        );
        println!("  Client ID: {}", client_id);
        println!("  Full Name: {}", oauth_client.name);
        println!();
    }

    Ok(())
}

#[cfg_attr(coverage_nightly, coverage(off))]
pub async fn create(client: &Client, name: &str, redirect_uris: Option<&str>) -> Result<()> {
    let brand = get_brand(client).await?;
    let brand_name = extract_brand_name(&brand);

    let path = format!("/{}/identityAwareProxyClients", brand_name);

    let request = CreateClientRequest {
        display_name: name.to_string(),
    };

    let oauth_client: OAuthClient = client.post(&path, &request).await?;
    let client_id = extract_client_id(&oauth_client.name);

    println!("Created OAuth client: {}", name);
    println!();
    println!("  Client ID: {}", client_id);
    if let Some(secret) = &oauth_client.secret {
        println!();
        println!("  ============================================");
        println!("  CLIENT SECRET (save this - shown only once!):");
        println!("  {}", secret);
        println!("  ============================================");
    }

    if let Some(uris) = redirect_uris {
        println!();
        println!("  NOTE: Redirect URIs cannot be set via the IAP API.");
        println!("  The following URIs were requested but must be configured manually:");
        for uri in uris.split(',') {
            println!("    - {}", uri.trim());
        }
        println!();
        println!("  To configure redirect URIs, use the Google Cloud Console:");
        println!("  https://console.cloud.google.com/apis/credentials");
        println!();
        println!("  IMPORTANT: OAuth clients created via the IAP API are locked");
        println!("  for IAP usage only. For web application OAuth clients with");
        println!("  custom redirect URIs, create them manually in the Console.");
    }

    Ok(())
}

#[cfg_attr(coverage_nightly, coverage(off))]
pub async fn delete(client: &Client, client_id: &str) -> Result<()> {
    let brand = get_brand(client).await?;
    let brand_name = extract_brand_name(&brand);

    let path = format!("/{}/identityAwareProxyClients/{}", brand_name, client_id);
    client.delete(&path).await?;

    println!("Deleted OAuth client: {}", client_id);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_client_id_returns_last_path_segment_or_input() {
        assert_eq!(
            extract_client_id("projects/demo/brands/123/identityAwareProxyClients/client-1"),
            "client-1"
        );
        assert_eq!(extract_client_id("client-2"), "client-2");
    }

    #[test]
    fn extract_brand_name_returns_full_resource_name() {
        let brand = Brand {
            name: "projects/demo/brands/123".to_string(),
            support_email: None,
            application_title: None,
            org_internal_only: None,
        };

        assert_eq!(extract_brand_name(&brand), "projects/demo/brands/123");
    }

    #[test]
    fn list_clients_response_defaults_missing_clients() {
        let response: ListClientsResponse = serde_json::from_str("{}").expect("response");

        assert!(response.identity_aware_proxy_clients.is_empty());
    }

    #[test]
    fn oauth_client_deserializes_optional_fields() {
        let client: OAuthClient = serde_json::from_str(
            r#"{
                "name": "projects/demo/brands/123/identityAwareProxyClients/client-1",
                "displayName": "Demo Client"
            }"#,
        )
        .expect("client");

        assert_eq!(client.secret, None);
        assert_eq!(client.display_name.as_deref(), Some("Demo Client"));
    }

    #[test]
    fn create_client_request_serializes_display_name() {
        let request = CreateClientRequest {
            display_name: "Demo Client".to_string(),
        };

        let value = serde_json::to_value(request).expect("request");

        assert_eq!(value["displayName"], "Demo Client");
    }
}
