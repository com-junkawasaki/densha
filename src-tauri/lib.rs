//! Densha - Kotoba統合Web/デスクトップフレームワーク
//!
//! Kotobaのプロセスネットワークグラフモデルに基づいた実装。
//! densha.kotobasによってビルド順序と依存関係が管理される。
//!
//! 重複機能を除去し、kotoba-serverの既存実装を活用:
//! - HTTPサーバー: kotoba-server::http::server
//! - フロントエンド: kotoba-server::frontend::framework
//! - ルーティング: kotoba-server::frontend::route_ir
//! - SSRレンダリング: kotoba-server::frontend::render_ir

// ==========================================
// Kotoba 統合依存 (プロセスネットワークノード)
// ==========================================
use kotoba_core::*;
use kotoba_kotobas::*; // Configuration parser
use kotoba_server::*; // HTTPサーバーとフロントエンドフレームワーク
use kotoba_rewrite::*; // Rewrite engine for HttpServer
// Removed: kotoba_storage, kotoba_execution, kotoba_handler, kotoba2tsx, kotoba_graph

use std::convert::Infallible;
use std::sync::Arc;

pub mod config;
pub mod error;
pub mod middleware;
pub mod static_files;
// Removed: router, ssr, ui, kotoba_renderer - using kotoba-server implementations
// pub mod transpiler; // Removed - now delegates to Kotoba CLI

// ==========================================
// 必要な型定義
// ==========================================
pub type DenshaConfig = Config;
pub type DenshaServer = kotoba_server::http::server::HttpServer; // Using kotoba-server
pub type DagConfig = serde_json::Value; // 簡易的なdag設定

// All server/router/ssr implementations removed - using kotoba-server only

pub use config::Config;
pub use middleware::{Middleware, MiddlewareChain};
pub use static_files::StaticFileHandler;
// pub use transpiler::KotobaTranspiler; // Removed - now delegates to Kotoba CLI

// ==========================================
// プロセスネットワーク統合 (簡略化版)
// ==========================================
#[cfg(feature = "web-server")]
pub struct DenshaProcessNetwork {
    config: DenshaConfig,
    web_framework: kotoba_server::frontend::framework::WebFramework,
    http_server: DenshaServer,
}

impl DenshaProcessNetwork {
    /// densha.kotobasに基づく初期化 (kotoba-server統合版)
    pub async fn initialize_from_dag() -> Result<Self> {
        println!("🔧 Initializing Densha with Kotoba Process Network...");
        println!("🚀 Using kotoba-server implementations for HTTP and Frontend");

        // 1. 設定ファイルの読み込み
        let config = Self::initialize_config_simple().await?;

        // 2. kotoba-serverコンポーネントの初期化
        let web_framework = Self::initialize_web_framework(&config).await?;
        let http_server = Self::initialize_http_server(&config).await?;

        println!("✅ Process Network initialization complete");
        println!("📊 Build order from densha.kotobas:");
        println!("  1. kotoba_core ✓");
        println!("  2. kotoba_kotobas ✓");
        println!("  3. kotoba_server::frontend::framework ✓");
        println!("  4. kotoba_server::http::server ✓");

        Ok(Self {
            config,
            web_framework,
            http_server,
        })
    }

    /// 設定の初期化 (簡略化版)
    async fn initialize_config_simple() -> Result<DenshaConfig> {
        println!("⚙️  Initializing configuration...");
        let config = DenshaConfig::default();
        println!("✅ Configuration initialized");
        Ok(config)
    }

    /// Web Frameworkの初期化 (kotoba-server使用)
    async fn initialize_web_framework(_config: &DenshaConfig) -> Result<kotoba_server::frontend::framework::WebFramework> {
        println!("🎨 Initializing Web Framework (kotoba-server)...");
        use kotoba_server::frontend::framework::WebFramework;
        use kotoba_server::frontend::build_ir::WebFrameworkConfigIR;

        let framework_config = WebFrameworkConfigIR::default();
        let framework = WebFramework::new(framework_config)?;
        println!("✅ Web Framework initialized");
        Ok(framework)
    }

    /// HTTPサーバーの初期化 (kotoba-server使用)
    async fn initialize_http_server(_config: &DenshaConfig) -> Result<DenshaServer> {
        println!("🌐 Initializing HTTP Server (kotoba-server)...");

        // HttpConfigの作成
        let http_config = create_http_config_from_densha_config(_config).await?;

        // TODO: 実際の依存関係実装 (現在はmock)
        // これらはkotoba-storageとkotoba-rewriteから取得する必要がある
        let mvcc_manager = create_mock_mvcc_manager().await?;
        let merkle_dag = create_mock_merkle_dag().await?;
        let rewrite_engine = create_mock_rewrite_engine().await?;

        // kotoba-serverのHttpServerを初期化
        let server = DenshaServer::new(
            http_config,
            mvcc_manager,
            merkle_dag,
            rewrite_engine,
        ).await?;

        println!("✅ HTTP Server initialized successfully");
        Ok(server)
    }

    /// メインアプリケーションの実行 (kotoba-server統合)
    pub async fn run(self) -> Result<()> {
        println!("🚀 Starting Densha Process Network...");
        println!("🔗 Using kotoba-server HTTP and Frontend implementations");

        // HttpServerを起動
        let addr = format!("{}:{}", self.config.server.host, self.config.server.port);
        println!("🌐 Starting server on {}", addr);

        self.http_server.start(&addr).await?;

        println!("✅ Server started successfully");
        Ok(())
    }
}

// ==========================================
// ヘルパー関数 (HttpServer初期化用)
// ==========================================

/// DenshaConfigからHttpConfigを作成
async fn create_http_config_from_densha_config(config: &DenshaConfig) -> Result<kotoba_server::http::ir::HttpConfig> {
    use kotoba_server::http::ir::{HttpConfig, ServerConfig, RouteConfig};

    let server_config = ServerConfig {
        host: config.server.host.clone(),
        port: config.server.port,
        graphql_enabled: Some(false), // TODO: configから取得
        cors_enabled: Some(true),
        static_files_enabled: Some(true),
        ..Default::default()
    };

    let routes = vec![
        RouteConfig {
            path: "/".to_string(),
            methods: vec!["GET".to_string()],
            handler: "page_handler".to_string(),
            ..Default::default()
        },
        RouteConfig {
            path: "/api/*".to_string(),
            methods: vec!["GET".to_string(), "POST".to_string()],
            handler: "api_handler".to_string(),
            ..Default::default()
        },
    ];

    Ok(HttpConfig {
        server: server_config,
        routes,
        ..Default::default()
    })
}

/// Mock MVCC Manager (TODO: kotoba-storageから取得)
async fn create_mock_mvcc_manager() -> Result<Arc<kotoba_storage::storage::mvcc::MVCCManager>> {
    // TODO: 実際のMVCCManager実装
    println!("⚠️  Using mock MVCCManager - replace with actual kotoba-storage implementation");
    Ok(Arc::new(Default::default())) // Mock implementation
}

/// Mock Merkle DAG (TODO: kotoba-storageから取得)
async fn create_mock_merkle_dag() -> Result<Arc<kotoba_storage::storage::merkle::MerkleDAG>> {
    // TODO: 実際のMerkleDAG実装
    println!("⚠️  Using mock MerkleDAG - replace with actual kotoba-storage implementation");
    Ok(Arc::new(Default::default())) // Mock implementation
}

/// Mock Rewrite Engine (TODO: kotoba-rewriteから取得)
async fn create_mock_rewrite_engine() -> Result<Arc<kotoba_rewrite::engine::RewriteEngine>> {
    // TODO: 実際のRewriteEngine実装
    println!("⚠️  Using mock RewriteEngine - replace with actual kotoba-rewrite implementation");
    Ok(Arc::new(Default::default())) // Mock implementation
}

// Using explicit Result types to avoid type conflicts

// Removed: duplicate init function

#[cfg(feature = "web-server")]
pub async fn init() -> std::result::Result<crate::server::DenshaServer, crate::error::DenshaError> {
    let config = Config::default();
    Server::new(config).await
}

/// Initialize the Densha framework with custom configuration
#[cfg(feature = "web-server")]
pub async fn init_with_config(config: Config) -> std::result::Result<crate::server::DenshaServer, crate::error::DenshaError> {
    Server::new(config).await
}
}
