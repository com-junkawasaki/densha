//! Densha - Kotoba統合Web/デスクトップフレームワーク
//!
//! Kotobaのプロセスネットワークグラフモデルに基づいた実装。
//! densha.kotobasによってビルド順序と依存関係が管理される（Jsonnet不使用）。

// ==========================================
// Kotoba 統合依存 (プロセスネットワークノード) - Temporarily disabled for build
// ==========================================
// TODO: Re-enable after resolving build issues
// use kotoba_handler::*; // Unified handler for all Kotoba operations
// use kotoba_core::*;
// use kotoba2tsx::*;
// use kotoba_kotobas::*; // Configuration parser
// use kotoba_server::*;
// use kotoba_graph::*;
// use kotoba_storage::*;
// use kotoba_execution::*;
// use kotoba_rewrite::*;

use std::convert::Infallible;

pub mod config;
pub mod router;
pub mod process_network;
pub mod ssr;
pub mod middleware;
pub mod static_files;
pub mod error;
pub mod ui;
pub mod kotoba_renderer;
// pub mod transpiler; // Removed - now delegates to Kotoba CLI

// ==========================================
// 必要な型定義
// ==========================================
pub type DenshaConfig = Config;
pub type DenshaServer = Server;
pub type DagConfig = serde_json::Value; // 簡易的なdag設定

#[cfg(feature = "web-server")]
pub mod server;

pub use config::Config;
pub use router::Router;
#[cfg(feature = "web-server")]
pub use server::Server;
pub use ssr::SSREngine;
pub use middleware::{Middleware, MiddlewareChain};
pub use static_files::StaticFileHandler;
pub use ui::*;
pub use kotoba_renderer::KotobaRenderer;
// pub use transpiler::KotobaTranspiler; // Removed - now delegates to Kotoba CLI

// ==========================================
// プロセスネットワーク統合 (簡略化版)
// ==========================================
#[cfg(feature = "web-server")]
pub struct DenshaProcessNetwork {
    config: DenshaConfig,
    router: Router,
    renderer: KotobaRenderer,
    server: Server,
    process_network: Option<process_network::ProcessNetworkManager>,
}

#[cfg(feature = "web-server")]
impl DenshaProcessNetwork {
    /// dag.jsonnetに基づく初期化 (簡略化版)
    pub async fn initialize_from_dag() -> Result<Self> {
        println!("🔧 Initializing Densha with Kotoba Process Network...");

        // 1. 設定ファイルの読み込み
        let config = Self::initialize_config_simple().await?;

        // 2. プロセスネットワークの読み込み
        let process_network = Self::initialize_process_network().await?;

        // 3. コンポーネントの初期化
        let router = Self::initialize_router_simple(&config).await?;
        let renderer = Self::initialize_renderer_simple(&config).await?;
        let server = Self::initialize_server_simple(&config).await?;

        println!("✅ Process Network initialization complete");

        Ok(Self {
            config,
            router,
            renderer,
            server,
            process_network: Some(process_network),
        })
    }

    /// プロセスネットワークの初期化
    async fn initialize_process_network() -> Result<process_network::ProcessNetworkManager> {
        println!("📊 Initializing Process Network from densha.kotobas...");

        // densha.kotobasファイルからプロセスネットワークを読み込み
        let manager = process_network::load_from_kotobas_file("densha.kotobas").await
            .unwrap_or_else(|e| {
                println!("⚠️  Failed to load process network from densha.kotobas: {}", e);
                println!("📊 Using default process network");
                process_network::ProcessNetworkManager::default()
            });

        // 依存関係の検証
        if let Err(e) = manager.validate_dependencies().await {
            println!("❌ Process Network validation failed: {}", e);
            return Err(e);
        }

        println!("✅ Process Network initialized with {} nodes", manager.get_build_order().await.unwrap().len());
        Ok(manager)
    }

    /// 設定の初期化 (簡略化版)
    async fn initialize_config_simple() -> Result<DenshaConfig> {
        println!("⚙️  Initializing configuration...");
        let config = DenshaConfig::default();
        println!("✅ Configuration initialized");
        Ok(config)
    }

    /// ルーターの初期化 (簡略化版)
    async fn initialize_router_simple(_config: &DenshaConfig) -> Result<Router> {
        println!("🛣️  Initializing router...");
        let router = Router::new();
        println!("✅ Router initialized");
        Ok(router)
    }

    /// UIレンダラーの初期化 (簡略化版)
    async fn initialize_renderer_simple(_config: &DenshaConfig) -> Result<KotobaRenderer> {
        println!("🎨 Initializing UI renderer...");
        let renderer = KotobaRenderer::new();
        println!("✅ TSX renderer initialized");
        Ok(renderer)
    }

    /// サーバーの初期化 (簡略化版)
    async fn initialize_server_simple(config: &DenshaConfig) -> Result<DenshaServer> {
        println!("🌐 Initializing server...");
        let server = DenshaServer::new(config.clone()).await?;
        println!("✅ Server initialized");
        Ok(server)
    }

    /// メインアプリケーションの実行
    pub async fn run(self) -> Result<()> {
        println!("🚀 Starting Densha Process Network...");

        // プロセスネットワークのビルド順序を表示
        self.display_build_order().await;

        // 既存のDenshaServer実装を使用してサーバーを起動
        use crate::server::DenshaServer;
        use crate::config::Config;

        // DenshaConfigからConfigに変換
        let config = Config {
            server: crate::config::ServerConfig {
                host: "127.0.0.1".to_string(),
                port: 8100,
                ..Default::default()
            },
            ..Default::default()
        };

        let server = DenshaServer::new(config).await?;
        server.start().await?;

        Ok(())
    }

    /// ビルド順序を表示
    async fn display_build_order(&self) {
        println!("📊 Build Order from Process Network:");
        if let Some(ref pn) = self.process_network {
            match pn.get_build_order().await {
                Ok(order) => {
                    for (i, node_id) in order.iter().enumerate() {
                        if let Ok(node) = pn.get_node(node_id).await {
                            println!("  {}. {} - {}", i + 1, node.name, node.description);
                        }
                    }
                }
                Err(e) => println!("⚠️  Failed to get build order: {}", e),
            }
        } else {
            println!("  📊 Process Network not initialized");
        }
    }

    /// プロセスネットワークマネージャーを取得
    pub fn process_network(&self) -> Option<&process_network::ProcessNetworkManager> {
        self.process_network.as_ref()
    }

    /// Ensure project structure follows Kotoba conventions
    async fn ensure_project_structure() -> Result<()> {
        let dirs = ["app", "api", "public"];

        for dir in &dirs {
            if !std::path::Path::new(dir).exists() {
                println!("📁 Creating directory: {}", dir);
                std::fs::create_dir_all(dir)?;
            }
        }

        // Create basic app/page.kotoba if it doesn't exist
        let page_path = "app/page.kotoba";
        if !std::path::Path::new(page_path).exists() {
            println!("📄 Creating default page component: {}", page_path);
            let default_content = r#"// Default page component - Kotoba DSL
metadata {
    title "Welcome to Densha"
    layout "layout"
}

template {
    div class="container mx-auto py-8" {
        h1 class="text-4xl font-bold mb-4" { "Welcome to Densha!" }
        p class="text-gray-600" {
            "This is a Kotoba-compatible web application built with Densha."
        }
    }
}"#;
            tokio::fs::write(page_path, default_content).await?;
        }

        // Create basic layout.kotoba if it doesn't exist
        let layout_path = "app/layout.kotoba";
        if !std::path::Path::new(layout_path).exists() {
            println!("📄 Creating default layout component: {}", layout_path);
            let layout_content = r#"// Default layout component - Kotoba DSL
metadata {
    title "Densha App"
}

template {
    html lang="en" {
        head {
            meta charset="UTF-8"
            meta name="viewport" content="width=device-width, initial-scale=1.0"
            title "{{title}}"
            link rel="stylesheet" href="/public/globals.css"
        }
        body class="bg-gray-50" {
            {{{children}}}
        }
    }
}"#;
            std::fs::write(layout_path, layout_content)?;
        }

        Ok(())
    }




    /// Load API components from api directory
    async fn load_api_components(&self) -> Result<()> {
        use walkdir::WalkDir;

        for entry in WalkDir::new("api").into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                println!("  🔌 Found API component: {}", path.display());
            }
        }

        Ok(())
    }

    /// Start HTTP server
    async fn start_server(self) -> Result<()> {
        use hyper::service::{make_service_fn, service_fn};
        use std::convert::Infallible;

        let addr = std::net::SocketAddr::from((
            self.config.server.host.parse::<std::net::IpAddr>()?,
            self.config.server.port
        ));

        println!("🌐 Server listening on http://{}", addr);

        let make_svc = make_service_fn(|_conn| async {
            Ok::<_, Infallible>(service_fn(|req| async {
                Self::handle_request(req).await
            }))
        });

        let server = hyper::Server::bind(&addr).serve(make_svc);
        println!("✅ Server ready to accept connections");

        server.await?;
        Ok(())
    }

                /// Handle HTTP requests following Kotoba patterns
                async fn handle_request(req: hyper::Request<hyper::Body>) -> std::result::Result<hyper::Response<hyper::Body>, Infallible> {
        let path = req.uri().path();
        println!("📨 Request: {} {}", req.method(), path);

        // Handle static files first
        if path.starts_with("/static/") || path.starts_with("/public/") {
            return Self::handle_static_file(path).await;
        }

        // Handle API routes
        if path.starts_with("/api/") {
            return Self::handle_api_request(req).await;
        }

        // Handle page requests
        Self::handle_page_request(path).await
    }

                /// Handle static file requests
                async fn handle_static_file(path: &str) -> std::result::Result<hyper::Response<hyper::Body>, Infallible> {
        let file_path = path.trim_start_matches("/static/").trim_start_matches("/public/");
        let full_path = std::path::Path::new("public").join(file_path);

        if full_path.exists() {
            match tokio::fs::read(&full_path).await {
                Ok(content) => {
                    let mime_type = mime_guess::from_path(&full_path).first_or_octet_stream();
                    Ok(hyper::Response::builder()
                        .status(hyper::StatusCode::OK)
                        .header("content-type", mime_type.as_ref())
                        .body(hyper::Body::from(content))
                        .unwrap())
                }
                Err(_) => Self::not_found_response(),
            }
        } else {
            Self::not_found_response()
        }
    }

                /// Handle API requests
                async fn handle_api_request(req: hyper::Request<hyper::Body>) -> std::result::Result<hyper::Response<hyper::Body>, Infallible> {
        let path = req.uri().path().trim_start_matches("/api/");

        // For now, return a simple JSON response
        let json_response = format!(r#"{{"message": "API endpoint: {}", "method": "{}"}}"#, path, req.method());
        Ok(hyper::Response::builder()
            .status(hyper::StatusCode::OK)
            .header("content-type", "application/json")
            .body(hyper::Body::from(json_response))
            .unwrap())
    }

                /// Handle page requests
                async fn handle_page_request(path: &str) -> std::result::Result<hyper::Response<hyper::Body>, Infallible> {
        // Try to find corresponding .kotoba file
        let kotoba_path = if path == "/" {
            "app/page.kotoba"
        } else {
            &format!("app{}/page.kotoba", path)
        };

        if std::path::Path::new(kotoba_path).exists() {
            // For now, return a simple HTML response indicating Kotoba component
            let html = format!(r#"<!DOCTYPE html>
<html>
<head>
    <title>Densha - Kotoba Component</title>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <link href="/public/globals.css" rel="stylesheet">
</head>
<body class="bg-gray-50">
    <div class="container mx-auto py-8">
        <div class="max-w-4xl mx-auto bg-white rounded-lg shadow-lg p-8">
            <h1 class="text-4xl font-bold text-center mb-8 text-blue-600">
                🚀 Kotoba Component: {}
            </h1>
            <div class="text-center space-y-4">
                <p class="text-gray-600 text-lg">
                    This page is rendered from Kotoba component:
                </p>
                <code class="bg-gray-100 px-4 py-2 rounded text-sm">
                    {}
                </code>
                <div class="mt-8 space-x-4">
                    <a href="/" class="bg-blue-600 text-white px-6 py-3 rounded-lg hover:bg-blue-700 transition-colors">
                        Home
                    </a>
                    <a href="/about" class="bg-green-600 text-white px-6 py-3 rounded-lg hover:bg-green-700 transition-colors">
                        About
                    </a>
                </div>
            </div>
        </div>
    </div>
</body>
</html>"#, path, kotoba_path);

            Ok(hyper::Response::builder()
                .status(hyper::StatusCode::OK)
                .header("content-type", "text/html")
                .body(hyper::Body::from(html))
                .unwrap())
        } else {
            Self::not_found_response()
        }
    }

                /// Return 404 Not Found response
                fn not_found_response() -> std::result::Result<hyper::Response<hyper::Body>, Infallible> {
        Ok(hyper::Response::builder()
            .status(hyper::StatusCode::NOT_FOUND)
            .header("content-type", "text/html")
            .body(hyper::Body::from(r#"<!DOCTYPE html>
<html>
<head>
    <title>Not Found - Densha</title>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <link href="/public/globals.css" rel="stylesheet">
</head>
<body class="bg-gray-50">
    <div class="container mx-auto py-8">
        <div class="max-w-4xl mx-auto bg-white rounded-lg shadow-lg p-8 text-center">
            <h1 class="text-6xl font-bold text-gray-400 mb-4">404</h1>
            <h2 class="text-2xl font-bold text-gray-900 mb-4">Page Not Found</h2>
            <p class="text-gray-600 mb-8">
                The requested page could not be found.
            </p>
            <a href="/" class="bg-blue-600 text-white px-6 py-3 rounded-lg hover:bg-blue-700 transition-colors">
                Go Home
            </a>
        </div>
    </div>
</body>
</html>"#))
            .unwrap())
    }
}

/// Result type alias for Densha operations
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// Initialize the Densha framework with default settings
#[cfg(feature = "web-server")]
pub async fn init() -> Result<Server> {
    let config = Config::default();
    Server::new(config).await
}

/// Initialize the Densha framework with custom configuration
#[cfg(feature = "web-server")]
pub async fn init_with_config(config: Config) -> Result<Server> {
    Server::new(config).await
}

// Note: Transpiler functionality is now delegated to Kotoba CLI
// Use kotoba run <file> for template processing

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_kotoba_web_server_new() {
        let config = Config::default();
        let result = KotobaWebServer::new(config).await;
        assert!(result.is_ok());
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_ensure_project_structure() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(&temp_dir).unwrap();

        let result = KotobaWebServer::ensure_project_structure().await;
        assert!(result.is_ok());

        // Check that directories were created
        assert!(std::path::Path::new("app").exists());
        assert!(std::path::Path::new("api").exists());
        assert!(std::path::Path::new("public").exists());

        // Check that default files were created
        assert!(std::path::Path::new("app/page.kotoba").exists());
        assert!(std::path::Path::new("app/layout.kotoba").exists());

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_load_components() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(&temp_dir).unwrap();

        // Create test directories and files
        fs::create_dir_all("app").unwrap();
        fs::create_dir_all("api").unwrap();
        fs::create_dir_all("public").unwrap();
        fs::write("app/test.kotoba", "// Test component").unwrap();
        fs::write("api/test.rs", "// Test API").unwrap();

        let config = Config::default();
        let server = KotobaWebServer { config };

        let result = server.load_components().await;
        assert!(result.is_ok());

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_load_page_components() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(&temp_dir).unwrap();

        // Create test app directory and files
        fs::create_dir_all("app").unwrap();
        fs::write("app/page.kotoba", "// Main page").unwrap();
        fs::write("app/about.kotoba", "// About page").unwrap();
        fs::write("app/test.txt", "Not a kotoba file").unwrap();

        let config = Config::default();
        let server = KotobaWebServer { config };

        let result = server.load_page_components().await;
        assert!(result.is_ok());

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_load_api_components() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(&temp_dir).unwrap();

        // Create test api directory and files
        fs::create_dir_all("api").unwrap();
        fs::write("api/users.rs", "// Users API").unwrap();
        fs::write("api/posts.rs", "// Posts API").unwrap();
        fs::write("api/config.json", "Not a Rust file").unwrap();

        let config = Config::default();
        let server = KotobaWebServer { config };

        let result = server.load_api_components().await;
        assert!(result.is_ok());

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_handle_static_file_exists() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(&temp_dir).unwrap();

        // Create test public directory and file
        fs::create_dir_all("public").unwrap();
        fs::write("public/test.css", "body { color: red; }").unwrap();

        let result = KotobaWebServer::handle_static_file("/public/test.css").await;
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.status(), hyper::StatusCode::OK);
        assert_eq!(response.headers().get("content-type").unwrap(), "text/css");

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_handle_static_file_not_found() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(&temp_dir).unwrap();

        fs::create_dir_all("public").unwrap();

        let result = KotobaWebServer::handle_static_file("/public/nonexistent.css").await;
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.status(), hyper::StatusCode::NOT_FOUND);

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_handle_api_request() {
        let req = hyper::Request::builder()
            .method(hyper::Method::GET)
            .uri("/api/users")
            .body(hyper::Body::empty())
            .unwrap();

        let result = KotobaWebServer::handle_api_request(req).await;
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.status(), hyper::StatusCode::OK);
        assert_eq!(response.headers().get("content-type").unwrap(), "application/json");
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_handle_page_request_exists() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(&temp_dir).unwrap();

        // Create test app directory and page
        fs::create_dir_all("app").unwrap();
        fs::write("app/page.kotoba", "// Home page").unwrap();

        // Change to the temp directory for the static check
        let result = KotobaWebServer::handle_page_request("/").await;
        assert!(result.is_ok());

        let response = result.unwrap();
        // The page exists, so it should return OK
        assert_eq!(response.status(), hyper::StatusCode::OK);
        assert_eq!(response.headers().get("content-type").unwrap(), "text/html");

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_handle_page_request_not_found() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(&temp_dir).unwrap();

        fs::create_dir_all("app").unwrap();

        let result = KotobaWebServer::handle_page_request("/nonexistent").await;
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.status(), hyper::StatusCode::NOT_FOUND);

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[cfg(feature = "web-server")]
    #[test]
    fn test_not_found_response() {
        let result = KotobaWebServer::not_found_response();
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.status(), hyper::StatusCode::NOT_FOUND);
        assert_eq!(response.headers().get("content-type").unwrap(), "text/html");
    }

    #[cfg(feature = "web-server")]
    #[test]
    fn test_kotoba_web_server_config_access() {
        let config = Config::default();
        let server = KotobaWebServer { config: config.clone() };

        assert_eq!(server.config.server.host, config.server.host);
        assert_eq!(server.config.server.port, config.server.port);
    }

    #[cfg(feature = "web-server")]
    #[test]
    fn test_result_type_alias() {
        // Test that Result type alias works
        let result: Result<i32> = Ok(42);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 42);
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_init_function() {
        let result = init().await;
        assert!(result.is_ok());
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_init_with_config_function() {
        let config = Config::default();
        let result = init_with_config(config).await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_module_re_exports() {
        // Test that all expected modules are available
        let _config: Config = Config::default();
        let _router: Router = Router::new();
        let _ssr: SSREngine = SSREngine::new();
        let _middleware: MiddlewareChain = MiddlewareChain::new();
        let _static_handler: StaticFileHandler = StaticFileHandler::new(std::path::PathBuf::from("public"));
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_project_structure_creation_idempotent() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(&temp_dir).unwrap();

        // First call should create directories
        let result1 = KotobaWebServer::ensure_project_structure().await;
        assert!(result1.is_ok());

        // Second call should be idempotent
        let result2 = KotobaWebServer::ensure_project_structure().await;
        assert!(result2.is_ok());

        // Files should still exist
        assert!(std::path::Path::new("app/page.kotoba").exists());
        assert!(std::path::Path::new("app/layout.kotoba").exists());

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[cfg(feature = "web-server")]
    #[tokio::test]
    async fn test_handle_request_routing() {
        // Test request routing logic
        let test_cases = vec![
            ("/static/app.css", "static file"),
            ("/public/globals.css", "public file"),
            ("/api/users", "api request"),
            ("/", "home page"),
            ("/about", "about page"),
        ];

        for (path, description) in test_cases {
            let req = hyper::Request::builder()
                .method(hyper::Method::GET)
                .uri(path)
                .body(hyper::Body::empty())
                .unwrap();

            let result = KotobaWebServer::handle_request(req).await;
            assert!(result.is_ok(), "Failed to handle {}: {}", description, path);
        }
    }
}
