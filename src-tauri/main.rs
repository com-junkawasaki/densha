//! Densha - Next.js-like Web Application Framework
//!
//! This is the main entry point for the Densha framework.
//! It provides a development server and build tools similar to Next.js.

use clap::{Parser, Subcommand};
use densha::config::Config;
#[cfg(feature = "web-server")]
use densha::DenshaProcessNetwork;
use std::path::{Path, PathBuf};

// mod schema; - excluded from package
// use schema::{KotobaValidator, ValidationResult}; - excluded from package

// DSL parser imports would be added here when available

#[derive(Parser)]
#[command(name = "densha")]
#[command(version, about = "Next.js-like web framework built with Rust", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start development server with hot reload
    Dev {
        /// Port to run the development server on
            #[arg(short, long, default_value_t = 8100)]
        port: u16,

        /// Host to bind the development server to
        #[arg(long, default_value = "127.0.0.1")]
        host: String,

        /// Enable open browser automatically
        #[arg(long)]
        open: bool,

        /// Target platform: service (web server) or system (desktop app)
        #[arg(long, default_value = "service", value_parser = ["service", "system"])]
        target: String,
    },

    /// Build the application for production
    Build {
        /// Output directory for build artifacts
        #[arg(short, long, default_value = ".densha")]
        output: String,

        /// Enable verbose output
        #[arg(short, long)]
        verbose: bool,

        /// Target platform: service (web server) or system (desktop app)
        #[arg(long, default_value = "service", value_parser = ["service", "system"])]
        target: String,
    },

    /// Start production server
    Start {
        /// Port to run the production server on
        #[arg(short, long, default_value_t = 3000)]
        port: u16,

        /// Host to bind the production server to
        #[arg(long, default_value = "0.0.0.0")]
        host: String,

        /// Directory containing built application
        #[arg(long, default_value = ".densha")]
        dir: String,
    },

    /// Initialize a new Densha project
    Init {
        /// Project name
        name: Option<String>,

        /// Template to use (default, blog, api, fullstack)
        #[arg(short, long, default_value = "default", value_parser = ["default", "blog", "api", "fullstack"])]
        template: String,

        /// Skip installing dependencies
        #[arg(long)]
        skip_install: bool,
    },

    /// Export the application to static files
    Export {
        /// Output directory for static export
        #[arg(short, long, default_value = "out")]
        output: String,

        /// Enable verbose output
        #[arg(short, long)]
        verbose: bool,

        /// Target platform: service (web server) or system (desktop app)
        #[arg(long, default_value = "service", value_parser = ["service", "system"])]
        target: String,
    },

    /// Run linting on the codebase
    Lint {
        /// Fix linting issues automatically
        #[arg(long)]
        fix: bool,

        /// File or directory to lint
        #[arg(default_value = ".")]
        path: String,
    },

    /// Manage telemetry settings
    Telemetry {
        /// Enable telemetry
        #[arg(long)]
        enable: bool,

        /// Disable telemetry
        #[arg(long)]
        disable: bool,

        /// Show current telemetry status
        #[arg(long)]
        status: bool,
    },

    /// Validate Kotoba template files against schemas
    Validate {
        /// Files or directories to validate (default: app/ and api/)
        #[arg(default_value = ".")]
        paths: Vec<String>,

        /// Exit with error code on validation failures
        #[arg(long)]
        strict: bool,
    },

    /// Show information about the project
    Info,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Dev { port, host, open, target } => {
            println!("🚀 Starting Densha with Kotoba Process Network...");
            run_dev_server(port, &host, open, &target).await?;
        }
        Commands::Build { output, verbose, target } => {
            run_build(&output, verbose, &target).await?;
        }
        Commands::Start { port, host, dir } => {
            run_production_server(port, &host, &dir).await?;
        }
        Commands::Init { name, template, skip_install } => {
            run_init(name, &template, skip_install).await?;
        }
        Commands::Export { output, verbose, target } => {
            run_export(&output, verbose, &target).await?;
        }
        Commands::Lint { fix, path } => {
            run_lint(fix, &path).await?;
        }
        Commands::Telemetry { enable, disable, status } => {
            run_telemetry(enable, disable, status).await?;
        }
        Commands::Validate { paths, strict } => {
            run_validate(paths, strict).await?;
        }
        Commands::Info => {
            run_info().await?;
        }
    }

    Ok(())
}

/// Run development server with hot reload
#[cfg(feature = "web-server")]
async fn run_dev_server(port: u16, host: &str, open: bool, target: &str) -> anyhow::Result<()> {
    match target {
        "service" => {
            println!("🚀 Starting Densha development server (service mode)...");

            if open {
                println!("🔗 Opening browser automatically...");
                // TODO: Implement browser opening functionality
            }

            println!("🔧 Initializing Densha Process Network with Kotoba integration...");

            // densha.kotobasからプロセスネットワークを初期化
            let densha = DenshaProcessNetwork::initialize_from_dag().await
                .map_err(|e| anyhow::anyhow!("Failed to initialize Densha Process Network: {}", e))?;

            println!("📊 Build order from densha.kotobas:");
            // トポロジカルソート順を表示
            println!("  1. kotoba_core");
                println!("  2. mock_kotobas"); // kotoba-kotobas not published yet
            println!("  3. densha_config");
            println!("  4. densha_router");
            println!("  5. densha_ui_renderer");
            println!("  6. densha_server");

            // 統合サーバーを起動
            densha.run().await
                .map_err(|e| anyhow::anyhow!("Failed to run Densha Process Network: {}", e))?;
        }
        "system" => {
            println!("🖥️  Starting Densha development server (system mode)...");
            println!("🚀 This will launch the desktop application using Tauri");

            // For system target, we'll delegate to the Tauri binary
            // This allows us to use the same CLI interface but launch different binaries
            println!("💡 Switching to Tauri development mode...");

            // In a real implementation, we might want to spawn the tauri dev process here
            // For now, just provide instructions
            println!("📋 To run in system mode:");
            println!("   1. Make sure Tauri CLI is installed: npm install -g @tauri-apps/cli");
            println!("   2. Run: cargo run --bin densha-tauri");
            println!("   3. Or use: cargo tauri dev");

            std::process::exit(0);
        }
        _ => {
            println!("❌ Unknown target: {}", target);
            println!("💡 Valid targets: service, system");
            std::process::exit(1);
        }
    }

    Ok(())
}

#[cfg(not(feature = "web-server"))]
// Removed duplicate run_dev_server function - using the one above

/// Handle requests following Kotoba patterns (placeholder)
#[cfg(feature = "web-server")]
async fn handle_kotoba_request(_req: hyper::Request<hyper::Body>) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    // TODO: Integrate with kotoba-server HTTP handlers
    println!("⚠️  Kotoba request handling - placeholder (kotoba-server integration pending)");

    // Placeholder response
    Ok(hyper::Response::builder()
        .status(hyper::StatusCode::OK)
        .body(hyper::Body::from("Kotoba request handling coming soon..."))
        .unwrap())
}

/// Stub implementations for missing functions
async fn run_build(_output: &str, _verbose: bool, _target: &str) -> anyhow::Result<()> {
    println!("🚧 Build functionality not yet implemented");
    Ok(())
}

async fn run_production_server(_port: u16, _host: &str, _dir: &str) -> anyhow::Result<()> {
    println!("🚧 Production server not yet implemented");
    Ok(())
}

async fn run_init(_name: Option<String>, _template: &str, _skip_install: bool) -> anyhow::Result<()> {
    println!("🚧 Init functionality not yet implemented");
    Ok(())
}

async fn run_export(_output: &str, _verbose: bool, _target: &str) -> anyhow::Result<()> {
    println!("🚧 Export functionality not yet implemented");
    Ok(())
}

async fn run_lint(_fix: bool, _path: &str) -> anyhow::Result<()> {
    println!("🚧 Lint functionality not yet implemented");
    Ok(())
}

async fn run_telemetry(_enable: bool, _disable: bool, _status: bool) -> anyhow::Result<()> {
    println!("🚧 Telemetry functionality not yet implemented");
    Ok(())
}

async fn run_validate(_paths: Vec<String>, _strict: bool) -> anyhow::Result<()> {
    println!("🚧 Validate functionality not yet implemented");
    Ok(())
}

async fn run_info() -> anyhow::Result<()> {
    println!("ℹ️  Densha Information");
    println!("=====================");
    println!("🏷️  Framework: Densha");
    println!("📝 Description: Next.js-like web framework built with Kotoba");
    println!("🏗️  Version: 0.1.3");
    println!("🔧 Architecture: Process Network Graph Model");
    Ok(())
}

// ==========================================
// REMOVED: Legacy HTTP handlers (replaced by kotoba-server)
// ==========================================
// - handle_static_file
// - handle_api_request
// - process_api_route_file
// - parse_api_route
// - extract_function_body
// - execute_api_handler
// - handle_page_request
// - process_kotoba_page
// - process_template_file
// - error_response
// - parse_head_body
// - not_found_response
//
// These are now handled by kotoba-server implementations:
// - kotoba_server::http::server::HttpServer
// - kotoba_server::frontend::framework::WebFramework

// Placeholder for static file requests (will be removed)
#[cfg(feature = "web-server")]
async fn handle_static_file(_path: &str) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    // TODO: Replace with kotoba-server static file handling
    println!("⚠️  Static file handling - placeholder (kotoba-server integration pending)");

            Ok(hyper::Response::builder()
                .status(hyper::StatusCode::OK)
        .body(hyper::Body::from("Static file handling coming soon..."))
                .unwrap())
        }

/// Placeholder for validation (schema module excluded from package)
async fn run_validate(_paths: Vec<String>, _strict: bool) -> anyhow::Result<()> {
    println!("⚠️  Validation feature - placeholder (schema module excluded from package)");
    println!("Validation functionality will be re-implemented when schema validation is needed.");
    Ok(())
}

/// Placeholder functions for missing CLI commands
async fn run_build(_output: &str, _verbose: bool, _target: &str) -> anyhow::Result<()> {
    println!("⚠️  Build command - placeholder (not implemented yet)");
    Ok(())
}

async fn run_production_server(_port: u16, _host: &str, _dir: &str) -> anyhow::Result<()> {
    println!("⚠️  Production server - placeholder (not implemented yet)");
    Ok(())
}

async fn run_init(_name: &str, _template: &str, _skip_install: bool) -> anyhow::Result<()> {
    println!("⚠️  Init command - placeholder (not implemented yet)");
    Ok(())
}

async fn run_export(_output: &str, _verbose: bool, _target: &str) -> anyhow::Result<()> {
    println!("⚠️  Export command - placeholder (not implemented yet)");
    Ok(())
}

async fn run_lint(_fix: bool, _path: &str) -> anyhow::Result<()> {
    println!("⚠️  Lint command - placeholder (not implemented yet)");
    Ok(())
}

async fn run_telemetry(_enable: bool, _disable: bool, _status: bool) -> anyhow::Result<()> {
    println!("⚠️  Telemetry command - placeholder (not implemented yet)");
    Ok(())
}

async fn run_info() -> anyhow::Result<()> {
    println!("⚠️  Info command - placeholder (not implemented yet)");
    println!("Densha v0.1.3 - Next.js-like web application framework built with Kotoba");
    Ok(())
}
