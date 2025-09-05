//! Lens SPI client implementation

use crate::types::*;
use anyhow::Result;
use reqwest::Client;
use std::time::Duration;
use thiserror::Error;
use tracing::{debug, instrument};

/// Errors that can occur when interacting with Lens SPI
#[derive(Error, Debug)]
pub enum LensError {
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),

    #[error("JSON serialization failed: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Timeout after {timeout_ms}ms")]
    Timeout { timeout_ms: u64 },

    #[error("SPI server returned error: {status} - {message}")]
    ServerError { status: u16, message: String },

    #[error("Invalid reference format: {r#ref}")]
    InvalidRef { r#ref: String },

    #[error("Budget exceeded: {resource}")]
    BudgetExceeded { resource: String },
}

/// Client for interacting with Lens SPI
#[derive(Clone)]
pub struct LensClient {
    client: Client,
    base_url: String,
    timeout: Duration,
}

impl LensClient {
    /// Create a new Lens API client
    pub fn new(base_url: String, timeout_ms: u64) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_millis(timeout_ms))
            .user_agent("grimoire-lens-cli/1.0.0")
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url,
            timeout: Duration::from_millis(timeout_ms),
        }
    }

    /// Perform a search request using Lens API
    #[instrument(skip(self))]
    pub async fn search(&self, request: &SearchRequest) -> Result<SearchResponse, LensError> {
        debug!("Performing search: query={}", request.q);

        let url = format!("{}/search", self.base_url);
        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let text = response.text().await.unwrap_or_default();
            return Err(LensError::ServerError {
                status,
                message: text,
            });
        }

        let search_response: SearchResponse = response.json().await?;
        Ok(search_response)
    }

    /// Perform enhanced SPI search with stable refs and budget control
    #[instrument(skip(self))]
    pub async fn spi_search(
        &self,
        request: &SpiSearchRequest,
    ) -> Result<SpiSearchResponse, LensError> {
        debug!("Performing SPI search: query={}", request.q);

        let url = format!("{}/search", self.base_url);
        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let text = response.text().await.unwrap_or_default();
            return Err(LensError::ServerError {
                status,
                message: text,
            });
        }

        let spi_response: SpiSearchResponse = response.json().await?;
        Ok(spi_response)
    }

    /// Resolve a stable reference to exact code slice
    #[instrument(skip(self))]
    pub async fn resolve(&self, request: &ResolveRequest) -> Result<ResolveResponse, LensError> {
        debug!("Resolving reference: {}", request.reference);

        let url = format!("{}/resolve", self.base_url);
        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let text = response.text().await.unwrap_or_default();
            return Err(LensError::ServerError {
                status,
                message: text,
            });
        }

        let resolve_response: ResolveResponse = response.json().await?;
        Ok(resolve_response)
    }

    /// Build context pack from stable references
    #[instrument(skip(self))]
    pub async fn context(&self, request: &ContextRequest) -> Result<ContextResponse, LensError> {
        debug!("Building context pack with {} refs", request.refs.len());

        let url = format!("{}/context", self.base_url);
        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let text = response.text().await.unwrap_or_default();
            return Err(LensError::ServerError {
                status,
                message: text,
            });
        }

        let context_response: ContextResponse = response.json().await?;
        Ok(context_response)
    }

    /// Perform cross-reference analysis
    #[instrument(skip(self))]
    pub async fn xref(&self, request: &XrefRequest) -> Result<XrefResponse, LensError> {
        debug!("Performing cross-reference analysis");

        let url = format!("{}/xref", self.base_url);
        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let text = response.text().await.unwrap_or_default();
            return Err(LensError::ServerError {
                status,
                message: text,
            });
        }

        let xref_response: XrefResponse = response.json().await?;
        Ok(xref_response)
    }

    /// Check Lens server health status
    #[instrument(skip(self))]
    pub async fn health(&self) -> Result<HealthResponse, LensError> {
        debug!("Checking Lens server health");

        let url = format!("{}/health", self.base_url);
        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let text = response.text().await.unwrap_or_default();
            return Err(LensError::ServerError {
                status,
                message: text,
            });
        }

        let health: HealthResponse = response.json().await?;
        Ok(health)
    }

    /// Perform structural search using Lens API
    #[instrument(skip(self))]
    pub async fn struct_search(
        &self,
        request: &StructRequest,
    ) -> Result<SearchResponse, LensError> {
        debug!("Performing structural search: pattern={}", request.pattern);

        let url = format!("{}/struct", self.base_url);
        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let text = response.text().await.unwrap_or_default();
            return Err(LensError::ServerError {
                status,
                message: text,
            });
        }

        let search_response: SearchResponse = response.json().await?;
        Ok(search_response)
    }

    /// Find symbols near a location using Lens API
    #[instrument(skip(self))]
    pub async fn symbols_near(
        &self,
        request: &SymbolsNearRequest,
    ) -> Result<SearchResponse, LensError> {
        debug!(
            "Finding symbols near: file={}, line={}",
            request.file, request.line
        );

        let url = format!("{}/symbols/near", self.base_url);
        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let text = response.text().await.unwrap_or_default();
            return Err(LensError::ServerError {
                status,
                message: text,
            });
        }

        let search_response: SearchResponse = response.json().await?;
        Ok(search_response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_client_creation() {
        let client = LensClient::new("http://localhost:3000".to_string(), 5000);
        assert_eq!(client.base_url, "http://localhost:3000");
    }

    #[tokio::test]
    async fn test_search_request_serialization() {
        let request = SearchRequest {
            repo_sha: "main".to_string(),
            q: "test function".to_string(),
            mode: SearchMode::Hybrid,
            fuzzy: 1,
            k: 10,
            timeout_ms: None,
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("test function"));
        assert!(json.contains("hybrid"));
        assert!(json.contains("main"));
    }
}
