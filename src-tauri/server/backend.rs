//! Server backend trait and implementations
//!
//! This module provides a pluggable architecture for server backends,
//! allowing different server implementations to be used with Densha.

use async_trait::async_trait;
use crate::config::Config;
use crate::error::DenshaError;
use hyper::{Body, Request, Response};

/// Result type alias for backend operations
pub type Result<T> = std::result::Result<T, DenshaError>;

/// Server backend trait for handling HTTP requests
#[async_trait]
pub trait ServerBackend: Send + Sync {
    /// Handle an incoming HTTP request
    async fn handle_request(&self, req: Request<Body>) -> Result<Response<Body>>;

    /// Get backend-specific status information
    async fn get_status(&self) -> serde_json::Value;

    /// Check if this backend can handle the given request
    fn can_handle(&self, req: &Request<Body>) -> bool;
}

/// Standard Densha backend (current implementation)
pub struct StandardBackend {
    // This would contain the current Densha server logic
}

#[async_trait]
impl ServerBackend for StandardBackend {
    async fn handle_request(&self, _req: Request<Body>) -> Result<Response<Body>> {
        // Placeholder - would delegate to current Densha logic
        Ok(Response::builder()
            .status(200)
            .body(Body::from("Standard backend response"))
            .unwrap())
    }

    async fn get_status(&self) -> serde_json::Value {
        serde_json::json!({
            "backend": "standard",
            "status": "operational"
        })
    }

    fn can_handle(&self, _req: &Request<Body>) -> bool {
        true // Standard backend handles all requests by default
    }
}

/// Kotoba server backend (when kotoba-server API becomes available)
#[cfg(feature = "kotoba-integration")]
pub struct KotobaBackend {
    // Placeholder for future kotoba-server integration
    // This will contain:
    // - kotoba_server::HttpServer when API is exposed
    // - MVCCManager, MerkleDAG, RewriteEngine instances
    placeholder: bool,
}

#[cfg(feature = "kotoba-integration")]
impl KotobaBackend {
    pub async fn new(_config: &Config) -> Result<Self> {
        // TODO: Initialize kotoba-server components when API is available
        Ok(Self {
            placeholder: true,
        })
    }
}

#[cfg(feature = "kotoba-integration")]
#[async_trait]
impl ServerBackend for KotobaBackend {
    async fn handle_request(&self, _req: Request<Body>) -> Result<Response<Body>> {
        // TODO: Delegate to kotoba-server when API is available
        Ok(Response::builder()
            .status(200)
            .body(Body::from("Kotoba backend (placeholder)"))
            .unwrap())
    }

    async fn get_status(&self) -> serde_json::Value {
        serde_json::json!({
            "backend": "kotoba",
            "status": "placeholder",
            "note": "kotoba-server API not yet publicly exposed"
        })
    }

    fn can_handle(&self, req: &Request<Body>) -> bool {
        // TODO: Implement logic to determine when to use Kotoba backend
        // For now, let standard backend handle everything
        req.uri().path().starts_with("/kotoba/")
    }
}

/// Backend manager that can route requests to appropriate backends
pub struct BackendManager {
    backends: Vec<Box<dyn ServerBackend>>,
}

impl BackendManager {
    pub fn new() -> Self {
        let mut backends = Vec::new();

        // Add standard backend (always available)
        backends.push(Box::new(StandardBackend {}) as Box<dyn ServerBackend>);

        // TODO: Add Kotoba backend when available
        // #[cfg(feature = "kotoba-integration")]
        // if let Ok(kotoba_backend) = KotobaBackend::new(config).await {
        //     backends.push(Box::new(kotoba_backend));
        // }

        Self { backends }
    }

    pub async fn handle_request(&self, req: Request<Body>) -> Result<Response<Body>> {
        // Find the first backend that can handle this request
        for backend in &self.backends {
            if backend.can_handle(&req) {
                return backend.handle_request(req).await;
            }
        }

        // Fallback to standard backend
        if let Some(backend) = self.backends.first() {
            backend.handle_request(req).await
        } else {
            // This should never happen as we always have at least the standard backend
            Err(crate::error::DenshaError::Runtime("No backends available".to_string()))
        }
    }

    pub async fn get_status(&self) -> serde_json::Value {
        let mut status = serde_json::json!({
            "backend_count": self.backends.len(),
            "backends": []
        });

        let backends_array = status["backends"].as_array_mut().unwrap();
        for backend in &self.backends {
            backends_array.push(backend.get_status().await);
        }

        status
    }
}

impl Default for BackendManager {
    fn default() -> Self {
        Self::new()
    }
}
