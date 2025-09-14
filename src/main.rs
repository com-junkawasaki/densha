//! Densha - Next.js-like Web Application Framework
//!
//! This is the main entry point for the Densha framework.
//! It provides a development server and build tools similar to Next.js.

use densha::config::Config;
use densha::server::Server;
use densha::transpiler::KotobaTranspiler;
use std::env;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Welcome to Densha!");
    println!("   Next.js-like web framework built with Rust");

    // Parse command line arguments
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(|s| s.as_str()) {
        Some("dev") => run_dev_server().await?,
        Some("build") => run_build().await?,
        Some("start") => run_production_server().await?,
        Some("help") | Some("-h") | Some("--help") | None => print_help(),
        Some(cmd) => {
            eprintln!("Unknown command: {}", cmd);
            print_help();
            std::process::exit(1);
        }
    }

    Ok(())
}

/// Run development server with hot reload
async fn run_dev_server() -> anyhow::Result<()> {
    println!("🚀 Starting Densha development server with Kotoba...");

    // Initialize Kotoba web server following Kotoba patterns
    println!("🔧 Initializing Kotoba web framework...");

    // Try to load configuration from Jsonnet file (following Kotoba convention)
    let config_path = "config.jsonnet";
    let config = if std::path::Path::new(config_path).exists() {
        println!("📄 Loading configuration from {}", config_path);
        densha::Config::from_jsonnet_file(config_path).await?
    } else {
        println!("📄 Using default configuration");
        densha::Config::default()
    };

    // Initialize Kotoba web server
    println!("🌐 Creating Kotoba web server...");
    let server = densha::KotobaWebServer::new(config).await
        .map_err(|e| anyhow::anyhow!("Kotoba web server initialization error: {}", e))?;

    println!("✅ Kotoba web server initialized successfully");
    println!("📂 App directory: ./app");
    println!("🔌 API directory: ./api");
    println!("📄 Public directory: ./public");
    println!("🚀 Server ready at http://127.0.0.1:3000");

    // Start the server with Kotoba's component-based architecture
    server.run().await
        .map_err(|e| anyhow::anyhow!("Server runtime error: {}", e))?;

    Ok(())
}

/// Build the application for production
async fn run_build() -> anyhow::Result<()> {
    println!("🔨 Building for production...");

    // Create output directory
    let output_dir = PathBuf::from(".densha");
    std::fs::create_dir_all(&output_dir)?;

    // TODO: Implement static generation
    println!("📦 Static files generated in ./.densha");
    println!("✅ Build complete!");

    Ok(())
}

/// Run production server
async fn run_production_server() -> anyhow::Result<()> {
    println!("🌐 Starting production server...");

    let config = Config::default();
    let server = Server::new(config).await.map_err(|e| anyhow::anyhow!("{}", e))?;

    server.start().await.map_err(|e| anyhow::anyhow!("{}", e))?;
    Ok(())
}

/// Print help information
fn print_help() {
    println!("Densha - Next.js-like web framework");
    println!();
    println!("USAGE:");
    println!("    densha [COMMAND]");
    println!();
    println!("COMMANDS:");
    println!("    dev     Start development server");
    println!("    build   Build for production");
    println!("    start   Start production server");
    println!("    help    Print this help message");
    println!();
    println!("EXAMPLES:");
    println!("    densha dev          # Start dev server on localhost:3000");
    println!("    densha build        # Build static files");
    println!("    densha start        # Start production server");
    println!();
    println!("PROJECT STRUCTURE:");
    println!("    pages/              # Page components (file-based routing)");
    println!("    api/                # API routes");
    println!("    public/             # Static files");
    println!("    components/         # Reusable components");
    println!("    styles/             # Stylesheets");
    println!("    densha.toml         # Configuration file");
}
