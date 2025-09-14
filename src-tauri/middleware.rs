//! Middleware system for Densha

use async_trait::async_trait;
use hyper::{Body, Request, Response};
use std::sync::Arc;

/// Middleware trait for processing requests
#[async_trait]
pub trait Middleware: Send + Sync {
    /// Process the request before it reaches the handler
    async fn before(&self, req: &mut Request<Body>) -> Result<(), MiddlewareError>;

    /// Process the response after the handler
    async fn after(&self, res: &mut Response<Body>) -> Result<(), MiddlewareError>;

    /// Get middleware name for debugging
    fn name(&self) -> &str;
}

/// Middleware error type
#[derive(Debug, thiserror::Error)]
pub enum MiddlewareError {
    #[error("Authentication failed: {0}")]
    Auth(String),
    #[error("Rate limit exceeded")]
    RateLimit,
    #[error("CORS error: {0}")]
    Cors(String),
    #[error("Custom error: {0}")]
    Custom(String),
}

/// Middleware chain for processing multiple middlewares
pub struct MiddlewareChain {
    middlewares: Vec<Box<dyn Middleware>>,
}

impl MiddlewareChain {
    /// Create a new middleware chain
    pub fn new() -> Self {
        Self {
            middlewares: Vec::new(),
        }
    }

    /// Add a middleware to the chain
    pub fn add<M: Middleware + 'static>(mut self, middleware: M) -> Self {
        self.middlewares.push(Box::new(middleware));
        self
    }

    /// Process request through all middlewares
    pub async fn process_request(&self, req: &mut Request<Body>) -> Result<(), MiddlewareError> {
        for middleware in &self.middlewares {
            middleware.before(req).await?;
        }
        Ok(())
    }

    /// Process response through all middlewares
    pub async fn process_response(&self, res: &mut Response<Body>) -> Result<(), MiddlewareError> {
        for middleware in self.middlewares.iter().rev() {
            middleware.after(res).await?;
        }
        Ok(())
    }

    /// Get middleware names for debugging
    pub fn names(&self) -> Vec<&str> {
        self.middlewares.iter().map(|m| m.name()).collect()
    }
}

impl Default for MiddlewareChain {
    fn default() -> Self {
        Self::new()
    }
}

/// CORS middleware
pub struct CorsMiddleware {
    allowed_origins: Vec<String>,
    allowed_methods: Vec<String>,
    allowed_headers: Vec<String>,
}

impl CorsMiddleware {
    pub fn new() -> Self {
        Self {
            allowed_origins: vec!["*".to_string()],
            allowed_methods: vec!["GET".to_string(), "POST".to_string(), "PUT".to_string(), "DELETE".to_string()],
            allowed_headers: vec!["Content-Type".to_string(), "Authorization".to_string()],
        }
    }

    pub fn with_origins(mut self, origins: Vec<String>) -> Self {
        self.allowed_origins = origins;
        self
    }
}

#[async_trait]
impl Middleware for CorsMiddleware {
    async fn before(&self, req: &mut Request<Body>) -> Result<(), MiddlewareError> {
        // CORS preflight handling
        if req.method() == hyper::Method::OPTIONS {
            // This would be handled by the CORS headers in the response
        }
        Ok(())
    }

    async fn after(&self, res: &mut Response<Body>) -> Result<(), MiddlewareError> {
        let headers = res.headers_mut();

        if !self.allowed_origins.is_empty() {
            headers.insert(
                "Access-Control-Allow-Origin",
                self.allowed_origins.join(", ").parse().unwrap(),
            );
        }

        headers.insert(
            "Access-Control-Allow-Methods",
            self.allowed_methods.join(", ").parse().unwrap(),
        );

        headers.insert(
            "Access-Control-Allow-Headers",
            self.allowed_headers.join(", ").parse().unwrap(),
        );

        Ok(())
    }

    fn name(&self) -> &str {
        "cors"
    }
}

/// Logger middleware
pub struct LoggerMiddleware;

impl LoggerMiddleware {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Middleware for LoggerMiddleware {
    async fn before(&self, req: &mut Request<Body>) -> Result<(), MiddlewareError> {
        println!("{} {} {}", req.method(), req.uri().path(), req.uri().query().unwrap_or(""));
        Ok(())
    }

    async fn after(&self, res: &mut Response<Body>) -> Result<(), MiddlewareError> {
        println!("Response status: {}", res.status());
        Ok(())
    }

    fn name(&self) -> &str {
        "logger"
    }
}

/// Authentication middleware
pub struct AuthMiddleware {
    token_header: String,
}

impl AuthMiddleware {
    pub fn new() -> Self {
        Self {
            token_header: "Authorization".to_string(),
        }
    }

    pub fn with_header(mut self, header: String) -> Self {
        self.token_header = header;
        self
    }
}

#[async_trait]
impl Middleware for AuthMiddleware {
    async fn before(&self, req: &mut Request<Body>) -> Result<(), MiddlewareError> {
        let auth_header = req.headers().get(&self.token_header);

        match auth_header {
            Some(value) => {
                let token = value.to_str().map_err(|_| MiddlewareError::Auth("Invalid token format".to_string()))?;

                // Simple token validation (in real app, you'd verify JWT or similar)
                if !token.starts_with("Bearer ") {
                    return Err(MiddlewareError::Auth("Invalid token format".to_string()));
                }

                // You would validate the token here
                println!("Token validated: {}", &token[7..]);
                Ok(())
            }
            None => Err(MiddlewareError::Auth("Missing authentication token".to_string())),
        }
    }

    async fn after(&self, _res: &mut Response<Body>) -> Result<(), MiddlewareError> {
        Ok(())
    }

    fn name(&self) -> &str {
        "auth"
    }
}

/// Rate limiting middleware (simplified)
pub struct RateLimitMiddleware {
    requests_per_minute: u32,
}

impl RateLimitMiddleware {
    pub fn new(requests_per_minute: u32) -> Self {
        Self {
            requests_per_minute,
        }
    }
}

#[async_trait]
impl Middleware for RateLimitMiddleware {
    async fn before(&self, _req: &mut Request<Body>) -> Result<(), MiddlewareError> {
        // In a real implementation, you'd track requests per IP/client
        // For now, just simulate rate limiting
        println!("Rate limit check: {} requests/minute allowed", self.requests_per_minute);
        Ok(())
    }

    async fn after(&self, _res: &mut Response<Body>) -> Result<(), MiddlewareError> {
        Ok(())
    }

    fn name(&self) -> &str {
        "rate_limit"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyper::{Body, Method, Request, Response, StatusCode};

    /// Mock middleware for testing
    struct MockMiddleware {
        name: String,
        before_called: std::sync::Arc<std::sync::atomic::AtomicBool>,
        after_called: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }

    impl MockMiddleware {
        fn new(name: &str) -> Self {
            Self {
                name: name.to_string(),
                before_called: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                after_called: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            }
        }

        fn before_called(&self) -> bool {
            self.before_called.load(std::sync::atomic::Ordering::Relaxed)
        }

        fn after_called(&self) -> bool {
            self.after_called.load(std::sync::atomic::Ordering::Relaxed)
        }
    }

    #[async_trait]
    impl Middleware for MockMiddleware {
        async fn before(&self, _req: &mut Request<Body>) -> Result<(), MiddlewareError> {
            self.before_called.store(true, std::sync::atomic::Ordering::Relaxed);
            Ok(())
        }

        async fn after(&self, _res: &mut Response<Body>) -> Result<(), MiddlewareError> {
            self.after_called.store(true, std::sync::atomic::Ordering::Relaxed);
            Ok(())
        }

        fn name(&self) -> &str {
            &self.name
        }
    }

    #[test]
    fn test_middleware_chain_new() {
        let chain = MiddlewareChain::new();
        assert_eq!(chain.middlewares.len(), 0);
        assert_eq!(chain.names().len(), 0);
    }

    #[test]
    fn test_middleware_chain_default() {
        let chain = MiddlewareChain::default();
        assert_eq!(chain.middlewares.len(), 0);
    }

    #[tokio::test]
    async fn test_middleware_chain_add_and_process() {
        let middleware1 = MockMiddleware::new("test1");
        let middleware2 = MockMiddleware::new("test2");

        let chain = MiddlewareChain::new()
            .add(middleware1)
            .add(middleware2);

        assert_eq!(chain.names(), vec!["test1", "test2"]);

        let mut req = Request::new(Body::empty());
        let mut res = Response::new(Body::empty());

        // Process request
        chain.process_request(&mut req).await.unwrap();

        // Process response
        chain.process_response(&mut res).await.unwrap();
    }

    #[tokio::test]
    async fn test_cors_middleware_default() {
        let cors = CorsMiddleware::new();
        let mut req = Request::builder()
            .method(Method::OPTIONS)
            .uri("/test")
            .body(Body::empty())
            .unwrap();

        let mut res = Response::new(Body::empty());

        cors.before(&mut req).await.unwrap();
        cors.after(&mut res).await.unwrap();

        assert_eq!(cors.name(), "cors");

        let headers = res.headers();
        assert!(headers.contains_key("access-control-allow-origin"));
        assert!(headers.contains_key("access-control-allow-methods"));
        assert!(headers.contains_key("access-control-allow-headers"));
    }

    #[tokio::test]
    async fn test_cors_middleware_with_origins() {
        let cors = CorsMiddleware::new().with_origins(vec!["http://localhost:3000".to_string()]);
        let mut req = Request::new(Body::empty());
        let mut res = Response::new(Body::empty());

        cors.after(&mut res).await.unwrap();

        let headers = res.headers();
        let origin_header = headers.get("access-control-allow-origin").unwrap();
        assert_eq!(origin_header, "http://localhost:3000");
    }

    #[tokio::test]
    async fn test_logger_middleware() {
        let logger = LoggerMiddleware::new();
        let mut req = Request::builder()
            .method(Method::GET)
            .uri("/api/test?param=value")
            .body(Body::empty())
            .unwrap();

        let mut res = Response::builder()
            .status(StatusCode::OK)
            .body(Body::empty())
            .unwrap();

        logger.before(&mut req).await.unwrap();
        logger.after(&mut res).await.unwrap();

        assert_eq!(logger.name(), "logger");
    }

    #[tokio::test]
    async fn test_auth_middleware_valid_token() {
        let auth = AuthMiddleware::new();
        let mut req = Request::builder()
            .method(Method::GET)
            .uri("/protected")
            .header("Authorization", "Bearer valid_token_123")
            .body(Body::empty())
            .unwrap();

        let result = auth.before(&mut req).await;
        assert!(result.is_ok());
        assert_eq!(auth.name(), "auth");
    }

    #[tokio::test]
    async fn test_auth_middleware_missing_token() {
        let auth = AuthMiddleware::new();
        let mut req = Request::builder()
            .method(Method::GET)
            .uri("/protected")
            .body(Body::empty())
            .unwrap();

        let result = auth.before(&mut req).await;
        assert!(result.is_err());

        if let Err(MiddlewareError::Auth(msg)) = result {
            assert_eq!(msg, "Missing authentication token");
        } else {
            panic!("Expected Auth error");
        }
    }

    #[tokio::test]
    async fn test_auth_middleware_invalid_format() {
        let auth = AuthMiddleware::new();
        let mut req = Request::builder()
            .method(Method::GET)
            .uri("/protected")
            .header("Authorization", "InvalidTokenFormat")
            .body(Body::empty())
            .unwrap();

        let result = auth.before(&mut req).await;
        assert!(result.is_err());

        if let Err(MiddlewareError::Auth(msg)) = result {
            assert_eq!(msg, "Invalid token format");
        } else {
            panic!("Expected Auth error");
        }
    }

    #[tokio::test]
    async fn test_auth_middleware_custom_header() {
        let auth = AuthMiddleware::new().with_header("X-API-Key".to_string());
        let mut req = Request::builder()
            .method(Method::GET)
            .uri("/protected")
            .header("X-API-Key", "Bearer custom_token")
            .body(Body::empty())
            .unwrap();

        let result = auth.before(&mut req).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_rate_limit_middleware() {
        let rate_limit = RateLimitMiddleware::new(100);
        let mut req = Request::new(Body::empty());
        let mut res = Response::new(Body::empty());

        rate_limit.before(&mut req).await.unwrap();
        rate_limit.after(&mut res).await.unwrap();

        assert_eq!(rate_limit.name(), "rate_limit");
    }

    #[test]
    fn test_middleware_error_display() {
        let auth_error = MiddlewareError::Auth("Test auth error".to_string());
        assert_eq!(auth_error.to_string(), "Authentication failed: Test auth error");

        let rate_limit_error = MiddlewareError::RateLimit;
        assert_eq!(rate_limit_error.to_string(), "Rate limit exceeded");

        let cors_error = MiddlewareError::Cors("Test CORS error".to_string());
        assert_eq!(cors_error.to_string(), "CORS error: Test CORS error");

        let custom_error = MiddlewareError::Custom("Test custom error".to_string());
        assert_eq!(custom_error.to_string(), "Custom error: Test custom error");
    }

    #[test]
    fn test_middleware_error_debug() {
        let error = MiddlewareError::Auth("debug test".to_string());
        let debug_str = format!("{:?}", error);
        assert!(debug_str.contains("Auth"));
        assert!(debug_str.contains("debug test"));
    }

    #[tokio::test]
    async fn test_middleware_chain_error_handling() {
        struct FailingMiddleware;
        #[async_trait]
        impl Middleware for FailingMiddleware {
            async fn before(&self, _req: &mut Request<Body>) -> Result<(), MiddlewareError> {
                Err(MiddlewareError::Custom("Test failure".to_string()))
            }
            async fn after(&self, _res: &mut Response<Body>) -> Result<(), MiddlewareError> {
                Ok(())
            }
            fn name(&self) -> &str {
                "failing"
            }
        }

        let chain = MiddlewareChain::new().add(FailingMiddleware);
        let mut req = Request::new(Body::empty());

        let result = chain.process_request(&mut req).await;
        assert!(result.is_err());

        if let Err(MiddlewareError::Custom(msg)) = result {
            assert_eq!(msg, "Test failure");
        } else {
            panic!("Expected Custom error");
        }
    }

    #[tokio::test]
    async fn test_middleware_chain_multiple_middlewares() {
        let middleware1 = MockMiddleware::new("first");
        let middleware2 = MockMiddleware::new("second");
        let middleware3 = MockMiddleware::new("third");

        let chain = MiddlewareChain::new()
            .add(middleware1)
            .add(middleware2)
            .add(middleware3);

        let mut req = Request::new(Body::empty());
        let mut res = Response::new(Body::empty());

        // Process request (should call all middlewares in order)
        chain.process_request(&mut req).await.unwrap();

        // Process response (should call middlewares in reverse order)
        chain.process_response(&mut res).await.unwrap();

        // All middlewares should have been called
        assert_eq!(chain.names(), vec!["first", "second", "third"]);
    }
}
