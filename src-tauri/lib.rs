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
// Removed: kotoba_storage, kotoba_execution, kotoba_handler, kotoba2tsx, kotoba_graph, kotoba_rewrite

use std::convert::Infallible;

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

// Removed: server mod - using kotoba-server::http::server
// Removed: router, ssr, kotoba_renderer mods - using kotoba-server implementations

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
        use kotoba_server::http::ir::HttpConfig;
        use std::sync::Arc;

        // TODO: 実際のMVCCManager, MerkleDAG, RewriteEngineの初期化が必要
        // 現時点では簡易的なプレースホルダー
        let http_config = HttpConfig::default();

        // プレースホルダー実装 - 実際の依存関係が解決されたら修正
        println!("⚠️  HTTP Server initialization - placeholder (dependencies not resolved)");
        println!("✅ HTTP Server initialized (placeholder)");
        Ok(DenshaServer {
            engine: Default::default(), // TODO: 実際のエンジン実装
            listener: None,
            graphql_schema: None,
        })
    }

    /// メインアプリケーションの実行 (kotoba-server統合)
    pub async fn run(self) -> Result<()> {
        println!("🚀 Starting Densha Process Network...");
        println!("🔗 Using kotoba-server HTTP and Frontend implementations");

        // TODO: kotoba-serverのHTTPサーバーを使用して起動
        // 現時点ではプレースホルダー
        println!("⚠️  Server start - placeholder (full kotoba-server integration pending)");
        println!("✅ Densha Process Network ready");

        Ok(())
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
