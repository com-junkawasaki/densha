//! Densha - Next.js-like Web Application Framework
//!
//! Built on top of Kotoba, providing a familiar developer experience
//! with file-based routing, SSR, and API routes.

pub mod config;
pub mod router;
pub mod server;
pub mod ssr;
pub mod middleware;
pub mod static_files;
pub mod error;

pub use config::Config;
pub use router::Router;
pub use server::Server;
pub use ssr::SSREngine;
pub use middleware::{Middleware, MiddlewareChain};
pub use static_files::StaticFileHandler;

/// Result type alias for Densha operations
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// Initialize the Densha framework with default settings
pub async fn init() -> Result<Server> {
    let config = Config::default();
    Server::new(config).await
}

/// Initialize the Densha framework with custom configuration
pub async fn init_with_config(config: Config) -> Result<Server> {
    Server::new(config).await
}
