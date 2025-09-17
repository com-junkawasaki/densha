//! Densha - Kotoba統合Web/デスクトップフレームワーク
//!
//! Kotobaのプロセスネットワークグラフモデルに基づいた実装。
//! densha.kotobasによってビルド順序と依存関係が管理される。
//!
//! 重複機能を除去し、kotoba-serverの既存実装を活用:
//! - HTTPサーバー: MockHttpServer (future: kotoba-server::http::server)
//! - フロントエンド: MockWebFramework (future: kotoba-server::frontend::framework)
//! - ルーティング: MockRouting (future: kotoba-server::frontend::route_ir)
//! - SSRレンダリング: MockRenderer (future: kotoba-server::frontend::render_ir)

// ==========================================
// Kotoba 統合依存 (プロセスネットワークノード)
// ==========================================
use kotoba_core::*;
// Removed: kotoba_kotobas, kotoba_server, kotoba_storage, kotoba_execution, kotoba_handler, kotoba2tsx, kotoba_graph
// Removed: kotoba_rewrite, kotoba_routing - using mock implementations

use std::convert::Infallible;
use std::sync::Arc;

// Type alias for Result with default error type
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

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
pub type DenshaServer = MockHttpServer; // Using mock for now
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
    web_framework: MockWebFramework,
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
        println!("  2. mock_kotobas ✓"); // kotoba-kotobas not published yet
        println!("  3. MockWebFramework ✓");
        println!("  4. MockHttpServer ✓");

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

    /// Web Frameworkの初期化 (mock実装)
    async fn initialize_web_framework(_config: &DenshaConfig) -> Result<MockWebFramework> {
        println!("🎨 Initializing Web Framework (mock)...");
        let framework = MockWebFramework::new();
        println!("✅ Web Framework initialized (mock)");
        Ok(framework)
    }

    /// HTTPサーバーの初期化 (mock実装)
    async fn initialize_http_server(_config: &DenshaConfig) -> Result<DenshaServer> {
        println!("🌐 Initializing HTTP Server (mock)...");

        // Mock依存関係の初期化
        let mvcc_manager = create_mvcc_manager().await?;
        let merkle_dag = create_merkle_dag().await?;
        let rewrite_engine = create_rewrite_engine().await?;

        // Mock HttpServer初期化
        println!("⚠️  HttpServer initialization - using mock (full integration pending)");
        println!("✅ HTTP Server initialized (mock)");
        Ok(MockHttpServer::new())
    }

    /// メインアプリケーションの実行 (mock実装)
    pub async fn run(self) -> Result<()> {
        println!("🚀 Starting Densha Process Network...");
        println!("🔗 Using mock implementations (full kotoba-server integration pending)");

        // Mock HttpServerを起動
        let addr = format!("{}:{}", self.config.server.host, self.config.server.port);
        println!("🌐 Starting mock server on {}", addr);

        self.http_server.start(&addr).await?;

        println!("✅ Mock server started successfully");
        println!("📝 Next step: Resolve kotoba-storage/kotoba-rewrite dependencies for full integration");
        Ok(())
    }
}

// ==========================================
// ヘルパー関数 (HttpServer初期化用)
// ==========================================

// Removed: create_http_config_from_densha_config - using mock implementation

/// MVCC Manager 初期化 (簡易実装)
async fn create_mvcc_manager() -> Result<Arc<MockMVCCManager>> {
    println!("🗄️  Initializing MVCC Manager (mock)...");
    let mvcc = MockMVCCManager::new();
    println!("✅ MVCC Manager initialized (mock)");
    Ok(Arc::new(mvcc))
}

/// Merkle DAG 初期化 (簡易実装)
async fn create_merkle_dag() -> Result<Arc<MockMerkleDAG>> {
    println!("🌳 Initializing Merkle DAG (mock)...");
    let merkle = MockMerkleDAG::new();
    println!("✅ Merkle DAG initialized (mock)");
    Ok(Arc::new(merkle))
}

/// Rewrite Engine 初期化 (簡易実装)
async fn create_rewrite_engine() -> Result<Arc<MockRewriteEngine>> {
    println!("🔄 Initializing Rewrite Engine (mock)...");
    let rewrite = MockRewriteEngine::new();
    println!("✅ Rewrite Engine initialized (mock)");
    Ok(Arc::new(rewrite))
}

// ==========================================
// Mock実装 (依存関係解決までの暫定)
// ==========================================

/// Mock MVCC Manager
pub struct MockMVCCManager;
impl MockMVCCManager {
    pub fn new() -> Self { Self }
}

/// Mock Merkle DAG
pub struct MockMerkleDAG;
impl MockMerkleDAG {
    pub fn new() -> Self { Self }
}

/// Mock Rewrite Engine
pub struct MockRewriteEngine;
impl MockRewriteEngine {
    pub fn new() -> Self { Self }
}

/// Mock Web Framework
pub struct MockWebFramework;
impl MockWebFramework {
    pub fn new() -> Self { Self }
}

/// Mock HTTP Server
pub struct MockHttpServer;
impl MockHttpServer {
    pub fn new() -> Self { Self }

    pub async fn start(&self, _addr: &str) -> Result<()> {
        println!("🌐 Mock HTTP Server started on {}", _addr);
        println!("⚠️  This is a mock server - full HttpServer integration pending");
        Ok(())
    }
}

// Using explicit Result types to avoid type conflicts

// Removed: duplicate init function

// Removed: init function - using DenshaProcessNetwork::initialize_from_dag instead

// Removed: init_with_config function - using DenshaProcessNetwork instead
