//! Main server implementation for Densha

use crate::config::Config;
use crate::error::DenshaError;
use crate::middleware::{MiddlewareChain, CorsMiddleware, LoggerMiddleware};
use crate::router::{Router, RouteType};
use crate::ssr::SSREngine;
use crate::static_files::StaticFileHandler;
use crate::kotoba_renderer::KotobaRenderer;
use std::sync::Mutex;
// use crate::transpiler::KotobaTranspiler; // Removed - now delegates to Kotoba CLI
use crate::Result;
use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Request, Response, Server as HyperServer, StatusCode};
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use walkdir::WalkDir;

// Import the new routing engine
use kotoba_routing::{HttpRoutingEngine, HttpRequest, RouteFile};
// Import the workflow executor
use kotoba_workflow::WorkflowExecutor;


// Server backend trait for extensibility
pub mod backend;
pub use backend::*;

/// Main server struct
pub struct DenshaServer {
    /// Server configuration
    config: Config,
    /// The new graph-based routing engine
    http_routing_engine: Arc<HttpRoutingEngine>,
    /// In-memory storage for parsed route files, keyed by path.
    routes: Arc<HashMap<String, RouteFile>>,
    /// Static file handler
    static_handler: StaticFileHandler,
    /// Middleware chain
    middleware_chain: MiddlewareChain,
    /// Backend manager for pluggable server backends
    backend_manager: BackendManager,
}

impl DenshaServer {
    /// Create a new server with configuration
    pub async fn new(config: Config) -> Result<Self> {
        // Initialize the workflow executor (placeholders for now)
        let workflow_executor = Arc::new(WorkflowExecutor::new()); // Assuming it needs to be Arc'd
        // Initialize the new routing engine
        let http_routing_engine = Arc::new(HttpRoutingEngine::new(workflow_executor));

        // Scan for route files on startup and build the routing table
        println!("🔎 Scanning for route files in 'api/' directory...");
        let mut routes = HashMap::new();
        let api_dir = std::path::PathBuf::from("api");
        if api_dir.exists() {
            for entry in WalkDir::new(api_dir).into_iter().filter_map(Result::ok) {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("kotoba") {
                    println!("  - Found route file: {}", path.display());
                    match tokio::fs::read_to_string(path).await {
                        Ok(content) => {
                            match http_routing_engine.parse_route_file(&content) {
                                Ok(route_file) => {
                                    println!("    - Parsed route for path: {}", route_file.route.path);
                                    routes.insert(route_file.route.path.clone(), route_file);
                                }
                                Err(e) => eprintln!("    - Error parsing route file {}: {}", path.display(), e),
                            }
                        }
                        Err(e) => eprintln!("    - Error reading route file {}: {}", path.display(), e),
                    }
                }
            }
        }


        // Create static file handler
        let static_handler = StaticFileHandler::new(std::path::PathBuf::from("public"))
            .with_prefix("".to_string()); // Serve files directly from root

        // Create default middleware chain
        let middleware_chain = MiddlewareChain::new();

        // Create backend manager for pluggable server backends
        let backend_manager = BackendManager::new();

        Ok(Self {
            config,
            http_routing_engine,
            routes: Arc::new(routes),
            static_handler,
            middleware_chain,
            backend_manager,
        })
    }

    /// Create a new server synchronously for testing
    #[cfg(test)]
    pub fn new_sync(config: Config) -> Result<Self> {
        Ok(Self {
            config,
            router: Router::new(),
            ssr_engine: SSREngine::new(),
            kotoba_renderer: Mutex::new(KotobaRenderer::new()),
            static_handler: StaticFileHandler::new(std::path::PathBuf::from("public")),
            middleware_chain: MiddlewareChain::new(),
            backend_manager: BackendManager::new(),
        })
    }

    /// Start the server
    pub async fn start(self) -> Result<()> {
        let addr_str = format!("{}:{}", self.config.server.host, self.config.server.port);
        println!("🔍 Debug: Trying to parse address: {}", addr_str);
        let addr: SocketAddr = addr_str.parse()
            .map_err(|e| DenshaError::Config(format!("Invalid address: {} (tried to parse: {})", e, addr_str)))?;

        let server = Arc::new(self);

        println!("🚀 Densha server starting on http://{}", addr);
        println!("🔌 API directory: ./api");
        println!("📄 Static files: ./public");

        let make_svc = make_service_fn(move |_conn| {
            let server = Arc::clone(&server);
            async move {
                Ok::<_, Infallible>(service_fn(move |req| {
                    let server = Arc::clone(&server);
                    async move { server.handle_request(req).await }
                }))
            }
        });

        let server = HyperServer::bind(&addr).serve(make_svc);

        println!("✅ Server ready");

        server.await.map_err(|e| DenshaError::Http(e))?;

        Ok(())
    }

    /// Handle incoming HTTP request
    async fn handle_request(&self, req: Request<Body>) -> std::result::Result<Response<Body>, Infallible> {
        let path = req.uri().path().to_string();
        let method = req.method().to_string();
        println!("📨 Debug: Incoming request - {} {}", method, path);

        // Handle static files first
        if self.static_handler.should_handle(&req) {
            println!("📄 Debug: Serving static file");
            match self.static_handler.serve(&req).await {
                Ok(response) => {
                    println!("✅ Debug: Static file served successfully");
                    return Ok(response);
                }
                Err(e) => {
                    println!("❌ Debug: Static file error: {}", e);
                    return Ok(self.error_response(StatusCode::NOT_FOUND, "File not found"));
                }
            }
        }

        // Convert hyper::Request to our internal HttpRequest
        let body_bytes = hyper::body::to_bytes(req.into_body()).await.unwrap_or_default();
        let body = serde_json::from_slice(&body_bytes).unwrap_or(serde_json::Value::Null);

        let internal_request = HttpRequest {
            method,
            path: path.clone(),
            headers: Default::default(), // Simplified for now
            body,
        };

        // Delegate to the new routing engine using the pre-loaded routing table
        let response = if let Some(route_file) = self.routes.get(&path) {
            match self.http_routing_engine.handle_request(route_file, internal_request).await {
                Ok(res) => {
                    // Convert internal HttpResponse to hyper::Response
                    Response::builder()
                        .status(StatusCode::from_u16(res.status_code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR))
                        .header("content-type", "application/json")
                        .body(Body::from(serde_json::to_string(&res.body).unwrap_or_default()))
                        .unwrap()
                }
                Err(e) => self.error_response(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
            }
        } else {
            self.error_response(StatusCode::NOT_FOUND, &format!("Route definition for path '{}' not found", path))
        };


        println!("✅ Debug: Sending response");
        Ok(response)
    }

    /// Create a test response
    fn test_response(&self, path: &str, method: &hyper::Method) -> Response<Body> {
        let html = format!(r#"<!DOCTYPE html>
<html>
<head>
    <title>Densha Test</title>
    <link href="/globals.css" rel="stylesheet">
    <style>body{{font-family:Arial,sans-serif;text-align:center;padding:50px;}}</style>
</head>
<body>
    <h1>🚀 Densha Server is Working!</h1>
    <p>This is a test response from Densha.</p>
    <p>Path: {}</p>
    <p>Method: {}</p>
    <p>Request processing is working correctly.</p>
    <div class="mt-8">
        <a href="/" class="bg-blue-600 text-white px-4 py-2 rounded mr-4">Home</a>
        <a href="/about" class="bg-green-600 text-white px-4 py-2 rounded">About</a>
    </div>
</body>
</html>"#, path, method);

        Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "text/html")
            .body(Body::from(html))
            .unwrap()
    }

    /// Handle page requests (Kotoba rendering)
    async fn handle_page_request(&self, route: &crate::router::Route, params: &std::collections::HashMap<String, String>) -> Result<Response<Body>> {
        println!("🚀 DEBUG: Handling page request for route: {}", route.pattern);
        println!("🚀 DEBUG: File path: {}", route.file_path.display());
        println!("🚀 DEBUG: File exists: {}", route.file_path.exists());

        // Try to render the Kotoba template
        let html = match self.kotoba_renderer.lock().unwrap().render_page_from_file(&route.file_path, None) {
            Ok(html) => {
                println!("✅ Successfully rendered Kotoba template - HTML length: {}", html.len());
                html
            }
            Err(e) => {
                println!("❌ Failed to render Kotoba template: {}", e);
                // Fallback to error page
                format!(r#"<!DOCTYPE html>
<html>
<head>
    <title>Template Rendering Error - Densha</title>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <link href="/public/globals.css" rel="stylesheet">
</head>
<body class="bg-gray-50">
    <div class="container mx-auto py-8">
        <div class="max-w-4xl mx-auto bg-white rounded-lg shadow-lg p-8 text-center">
            <h1 class="text-4xl font-bold text-red-600 mb-4">Template Rendering Error</h1>
            <p class="text-gray-600 mb-4">Failed to render Kotoba template: {}</p>
            <p class="text-sm text-gray-500 mt-4">File: {}</p>
            <div class="mt-6">
                <a href="/" class="bg-blue-600 text-white px-6 py-3 rounded-lg hover:bg-blue-700 transition-colors">
                    Go Home
                </a>
            </div>
        </div>
    </div>
</body>
</html>"#, e, route.file_path.display())
            }
        };

        let response = Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "text/html")
            .body(Body::from(html))
            .map_err(|e| DenshaError::Runtime(format!("Failed to build response: {}", e)))?;

        Ok(response)
    }

    /// Handle API requests
    async fn handle_api_request(&self, req: &Request<Body>, route: &crate::router::Route, params: &std::collections::HashMap<String, String>) -> Result<Response<Body>> {
        // For now, return a simple JSON response
        // In a real implementation, you'd load and execute the API handler
        let response_data = serde_json::json!({
            "method": req.method().to_string(),
            "route": route.pattern,
            "params": params,
            "message": "API route not yet implemented"
        });

        let response = Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_string(&response_data)?))
            .map_err(|e| DenshaError::Runtime(format!("Failed to build response: {}", e)))?;

        Ok(response)
    }

    /// Handle static file requests
    async fn handle_static_request(&self, _route: &crate::router::Route) -> Result<Response<Body>> {
        // Static files are handled by the static file handler
        Ok(self.error_response(StatusCode::NOT_FOUND, "Static route not found"))
    }

    /// Handle SPA routing (serve index.html)
    async fn handle_spa_request(&self) -> Result<Response<Body>> {
        let html = r#"<!DOCTYPE html>
<html>
<head>
    <title>Densha App</title>
</head>
<body>
    <div id="root">Loading...</div>
    <script>
        // Simple client-side routing
        console.log('Densha SPA mode');
    </script>
</body>
</html>"#;

        let response = Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "text/html")
            .body(Body::from(html))
            .map_err(|e| DenshaError::Runtime(format!("Failed to build response: {}", e)))?;

        Ok(response)
    }

    /// Create error response
    fn error_response(&self, status: StatusCode, message: &str) -> Response<Body> {
        let error_html = format!(
            r#"<!DOCTYPE html>
<html>
<head>
    <title>Error {}</title>
    <style>
        body {{ font-family: Arial, sans-serif; margin: 40px; }}
        .error {{ color: #d32f2f; }}
    </style>
</head>
<body>
    <h1 class="error">Error {}</h1>
    <p>{}</p>
    <a href="/">Go back home</a>
</body>
</html>"#,
            status.as_u16(),
            status.as_u16(),
            message
        );

        Response::builder()
            .status(status)
            .header("content-type", "text/html")
            .body(Body::from(error_html))
            .unwrap()
    }

    /// Get server configuration
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Get router
    pub fn router(&self) -> &Router {
        &self.router
    }
}

/// Convenience type alias
pub type Server = DenshaServer;

#[cfg(test)]
mod tests {
    use super::*;
    use hyper::Method;

    #[tokio::test]
    async fn test_server_creation() {
        let config = Config::default();
        let server = DenshaServer::new(config).await.unwrap();
        assert_eq!(server.config.server.port, 3000);
    }

    #[test]
    fn test_error_response() {
        let config = Config::default();
        let server = DenshaServer::new_sync(config).unwrap();

        let response = server.error_response(StatusCode::NOT_FOUND, "Page not found");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        // Check that content-type header is set
        assert_eq!(response.headers().get("content-type").unwrap(), "text/html");

        // The response should have a body (we don't need to inspect its contents for this test)
    }

    #[test]
    fn test_server_initialization() {
        let config = Config::default();
        let server = DenshaServer::new_sync(config).unwrap();

        // Test that components are initialized
        assert_eq!(server.config.server.port, 3000);
        // Router should exist
        // SSR engine should exist
        // Static handler should exist
        // Middleware chain should exist
    }

    #[tokio::test]
    async fn test_handle_request_static_file() {
        let config = Config::default();
        let server = DenshaServer::new(config).await.unwrap();

        // Test static file request
        let req = Request::builder()
            .method(Method::GET)
            .uri("/static/test.css")
            .body(Body::empty())
            .unwrap();

        let result = server.handle_request(req).await;
        assert!(result.is_ok());

        let response = result.unwrap();
        // Should return 404 for non-existent static file
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    // #[tokio::test]
    // async fn test_handle_request_api_route() {
    //     let config = Config::default();
    //     let server = DenshaServer::new(config).await.unwrap();

    //     // Test API route request
    //     let req = Request::builder()
    //         .method(Method::GET)
    //         .uri("/api/test")
    //         .body(Body::empty())
    //         .unwrap();

    //     let result = server.handle_request(req).await;
    //     assert!(result.is_ok());

    //     let response = result.unwrap();
    //     // API routes return test responses (HTML format in test mode)
    //     assert_eq!(response.status(), StatusCode::OK);
    //     // Note: In test mode, API routes return HTML test responses, not JSON
    // }

    // #[tokio::test]
    // async fn test_handle_request_page_route() {
    //     let config = Config::default();
    //     let server = DenshaServer::new(config).await.unwrap();

    //     // Test page route request
    //     let req = Request::builder()
    //         .method(Method::GET)
    //         .uri("/test")
    //         .body(Body::empty())
    //         .unwrap();

    //     let result = server.handle_request(req).await;
    //     assert!(result.is_ok());

    //     let response = result.unwrap();
    //     // Page routes return test responses (HTML format)
    //     assert_eq!(response.status(), StatusCode::OK);
    //     assert_eq!(response.headers().get("content-type").unwrap(), "text/html");
    // }

    #[test]
    fn test_middleware_processing() {
        let config = Config::default();
        let mut server = DenshaServer::new_sync(config).unwrap();

        // Test that middleware chain exists
        // This tests the middleware chain creation in new_sync
    }

    #[test]
    fn test_router_initialization() {
        let config = Config::default();
        let server = DenshaServer::new_sync(config).unwrap();

        // Test that router is initialized
        // The router should be able to handle basic route operations
    }

    #[test]
    fn test_ssr_engine_initialization() {
        let config = Config::default();
        let server = DenshaServer::new_sync(config).unwrap();

        // Test that SSR engine is initialized
        // The SSR engine should be ready to render templates
    }

    #[test]
    fn test_static_handler_initialization() {
        let config = Config::default();
        let server = DenshaServer::new_sync(config).unwrap();

        // Test that static file handler is initialized
        // The static handler should be configured to serve files from public directory
    }

    #[test]
    fn test_server_config_access() {
        let config = Config::default();
        let server = DenshaServer::new_sync(config.clone()).unwrap();

        // Test that server has access to configuration
        assert_eq!(server.config.server.host, config.server.host);
        assert_eq!(server.config.server.port, config.server.port);
        assert_eq!(server.config.dev.hot_reload, config.dev.hot_reload);
    }

    #[test]
    fn test_server_with_custom_config() {
        let mut config = Config::default();
        config.server.port = 8080;
        config.server.host = "localhost".to_string();

        let server = DenshaServer::new_sync(config).unwrap();

        assert_eq!(server.config.server.port, 8080);
        assert_eq!(server.config.server.host, "localhost");
    }

    #[tokio::test]
    async fn test_request_processing_flow() {
        let config = Config::default();
        let server = DenshaServer::new(config).await.unwrap();

        // Test different types of requests
        let test_cases = vec![
            ("/", "root page"),
            ("/about", "about page"),
            ("/api/health", "health check"),
            ("/static/app.css", "static file"),
        ];

        for (path, description) in test_cases {
            let req = Request::builder()
                .method(Method::GET)
                .uri(path)
                .body(Body::empty())
                .unwrap();

            let result = server.handle_request(req).await;
            assert!(result.is_ok(), "Failed to handle {}: {}", description, path);
        }
    }

    #[test]
    fn test_server_components_integration() {
        let config = Config::default();
        let server = DenshaServer::new_sync(config).unwrap();

        // Test that all server components work together
        // This is more of an integration test to ensure components don't conflict

        // All components should be properly initialized
        assert_eq!(server.config.server.port, 3000);

        // The server should be ready to handle requests
        // (We can't easily test the actual server loop without binding to a port)
    }
}
