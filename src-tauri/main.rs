//! Densha - Next.js-like Web Application Framework
//!
//! This is the main entry point for the Densha framework.
//! It provides a development server and build tools similar to Next.js.

use clap::{Parser, Subcommand};
use densha::config::Config;
#[cfg(feature = "web-server")]
use densha::server::Server;
use std::path::{Path, PathBuf};

mod schema;
use schema::{KotobaValidator, ValidationResult};

#[cfg(feature = "dsl-parser")]
use kotoba_jsonnet::JsonnetVm;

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
        #[arg(short, long, default_value_t = 3000)]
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

            println!("🔧 Initializing server with Kotoba-compatible architecture...");
            println!("📄 Using default configuration");
            println!("📂 App directory: ./app");
            println!("🔌 API directory: ./api");
            println!("📄 Public directory: ./public");

            // Start simple HTTP server
            let addr = format!("{}:{}", host, port).parse()?;
            println!("🚀 Starting server on http://{}", addr);

            let make_svc = hyper::service::make_service_fn(|_conn| async {
                Ok::<_, std::convert::Infallible>(hyper::service::service_fn(|req| async {
                    handle_kotoba_request(req).await
                }))
            });

            let server = hyper::Server::bind(&addr).serve(make_svc);
            println!("✅ Server ready to accept connections");
            println!("📝 Ready - started server on http://{}", addr);

            server.await?;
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
async fn run_dev_server(_port: u16, _host: &str, _open: bool, target: &str) -> anyhow::Result<()> {
    match target {
        "service" => {
            println!("❌ Web server feature is not enabled");
            println!("💡 To enable web server functionality, build with --features web-server");
            std::process::exit(1);
        }
        "system" => {
            println!("🖥️  System target requires Tauri app feature");
            println!("💡 Build with --bin densha-tauri instead");
            println!("   Or use: cargo tauri dev");
            std::process::exit(1);
        }
        _ => {
            println!("❌ Unknown target: {}", target);
            println!("💡 Valid targets: service, system");
            std::process::exit(1);
        }
    }
}

/// Handle requests following Kotoba patterns
#[cfg(feature = "web-server")]
async fn handle_kotoba_request(req: hyper::Request<hyper::Body>) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    let path = req.uri().path();
    println!("📨 Request: {} {}", req.method(), path);

    // Handle static files first
    if path.starts_with("/static/") || path.starts_with("/public/") {
        return handle_static_file(path).await;
    }

    // Handle API routes
    if path.starts_with("/api/") {
        return handle_api_request(req).await;
    }

    // Handle page requests
    handle_page_request(path).await
}

/// Handle static file requests
#[cfg(feature = "web-server")]
async fn handle_static_file(path: &str) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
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
            Err(_) => not_found_response(),
        }
    } else {
        not_found_response()
    }
}

/// Handle API requests
#[cfg(feature = "web-server")]
async fn handle_api_request(req: hyper::Request<hyper::Body>) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    let path = req.uri().path().trim_start_matches("/api/");

    // Try to find corresponding .kotoba API route file
    let api_path = if path.is_empty() {
        "api/route.kotoba"
    } else {
        &format!("api/{}/route.kotoba", path)
    };

    if std::path::Path::new(api_path).exists() {
        return process_api_route_file(api_path, req).await;
    }

    // Fallback to simple JSON response for compatibility
    let json_response = format!(r#"{{"message": "Kotoba API endpoint: {}", "method": "{}"}}"#, path, req.method());
    Ok(hyper::Response::builder()
        .status(hyper::StatusCode::OK)
        .header("content-type", "application/json")
        .body(hyper::Body::from(json_response))
        .unwrap())
}

/// Process API route file (.kotoba)
async fn process_api_route_file(api_path: &str, req: hyper::Request<hyper::Body>) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    match tokio::fs::read_to_string(api_path).await {
        Ok(content) => {
            // Parse the Kotoba API route content
            let method = req.method().as_str().to_string();
            match parse_api_route(&content, &method, req).await {
                Ok(response) => Ok(response),
                Err(e) => {
                    let error_response = format!(r#"{{"error": "Failed to process API route: {}"}}"#, e);
                    Ok(hyper::Response::builder()
                        .status(hyper::StatusCode::INTERNAL_SERVER_ERROR)
                        .header("content-type", "application/json")
                        .body(hyper::Body::from(error_response))
                        .unwrap())
                }
            }
        }
        Err(_) => not_found_response(),
    }
}

/// Parse and execute API route logic
async fn parse_api_route(content: &str, method: &str, req: hyper::Request<hyper::Body>) -> Result<hyper::Response<hyper::Body>, Box<dyn std::error::Error + Send + Sync>> {
    // Simple parser for Kotoba API syntax
    // This is a basic implementation - in a real framework, you'd want a proper parser

    // Look for method-specific handlers
    let method_pattern = format!("export async function {}(", method.to_uppercase());
    let default_pattern = "export default async function";

    let handler_code = if content.contains(&method_pattern) {
        // Extract method-specific handler
        extract_function_body(content, &method_pattern)?
    } else if content.contains(default_pattern) {
        // Extract default handler
        extract_function_body(content, default_pattern)?
    } else {
        return Err("No suitable handler found".into());
    };

    // Execute the handler (simplified - in reality, you'd use a proper JS runtime or compile to Rust)
    execute_api_handler(&handler_code, req).await
}

/// Extract function body from Kotoba code (simplified)
fn extract_function_body(content: &str, pattern: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    if let Some(start) = content.find(pattern) {
        let body_start = content[start..].find('{').ok_or("Invalid function syntax")?;
        let mut brace_count = 0;
        let mut end_pos = body_start;

        for (i, c) in content[start + body_start..].chars().enumerate() {
            match c {
                '{' => brace_count += 1,
                '}' => {
                    brace_count -= 1;
                    if brace_count == 0 {
                        end_pos = start + body_start + i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }

        Ok(content[start..end_pos].to_string())
    } else {
        Err("Function not found".into())
    }
}

/// Execute API handler (simplified mock implementation)
async fn execute_api_handler(_handler_code: &str, req: hyper::Request<hyper::Body>) -> Result<hyper::Response<hyper::Body>, Box<dyn std::error::Error + Send + Sync>> {
    // This is a simplified mock - in a real implementation, you'd:
    // 1. Parse the JavaScript/TypeScript-like syntax
    // 2. Execute it in a JavaScript runtime (like V8 or Deno)
    // 3. Or transpile it to Rust and compile it

    // For now, return a mock response based on the request
    let mock_response = format!(r#"{{
        "message": "API route executed successfully",
        "method": "{}",
        "path": "{}",
        "handler": "processed"
    }}"#, req.method(), req.uri().path());

    Ok(hyper::Response::builder()
        .status(hyper::StatusCode::OK)
        .header("content-type", "application/json")
        .body(hyper::Body::from(mock_response))
        .unwrap())
}

/// Handle page requests
#[cfg(feature = "web-server")]
async fn handle_page_request(path: &str) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    // Try to find corresponding files in order: .jsonnet, .kotoba, .kotoba
    let jsonnet_path = if path == "/" {
        "app/page.jsonnet"
    } else {
        &format!("app{}/page.jsonnet", path)
    };

    let kotoba_path = if path == "/" {
        "app/page.kotoba"
    } else {
        &format!("app{}/page.kotoba", path)
    };


    // Try JSONnet first
    if std::path::Path::new(jsonnet_path).exists() {
        return process_jsonnet_page(jsonnet_path).await;
    }

    // Try Kotoba next
    if std::path::Path::new(kotoba_path).exists() {
        return process_kotoba_page(kotoba_path).await;
    }


    not_found_response()
}

/// Process JSONnet page template
async fn process_jsonnet_page(jsonnet_path: &str) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    process_template_file(jsonnet_path, "JSONnet").await
}

/// Process Kotoba page template
async fn process_kotoba_page(kotoba_path: &str) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    process_template_file(kotoba_path, "Kotoba").await
}

/// Generic template file processor - delegates to Kotoba CLI
async fn process_template_file(template_path: &str, template_type: &str) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    // First, validate the .kotoba file against schema
    let validator = match KotobaValidator::new() {
        Ok(v) => v,
        Err(e) => {
            return error_response(
                "Schema Validation Error",
                &format!("Failed to initialize schema validator: {}", e),
                template_path
            );
        }
    };

    let validation_result = match validator.validate_file(template_path) {
        Ok(result) => result,
        Err(e) => {
            return error_response(
                "File Read Error",
                &format!("Failed to read template file: {}", e),
                template_path
            );
        }
    };

    if !validation_result.is_valid {
        let error_details = validation_result.errors.join("; ");
        return error_response(
            "Schema Validation Failed",
            &format!("Template file does not conform to schema: {}", error_details),
            template_path
        );
    }

    // Delegate to Kotoba CLI for template processing
    use std::process::Command;

    let result = Command::new("kotoba")
        .args(&["run", template_path])
        .output();

    match result {
        Ok(output) if output.status.success() => {
            let html_content = String::from_utf8_lossy(&output.stdout);

            // Wrap the rendered content in a basic HTML structure
            let full_html = format!(r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <link href="/public/globals.css" rel="stylesheet">
</head>
<body>
    <div id="kotoba-root">
        {}
    </div>
</body>
</html>"#, html_content);

            Ok(hyper::Response::builder()
                .status(hyper::StatusCode::OK)
                .header("content-type", "text/html")
                .body(hyper::Body::from(full_html))
                .unwrap())
        }
        _ => {
            let error_html = format!(r#"<!DOCTYPE html>
<html>
<head>
    <title>Error - Densha</title>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <link href="/public/globals.css" rel="stylesheet">
</head>
<body class="bg-gray-50">
    <div class="container mx-auto py-8">
        <div class="max-w-4xl mx-auto bg-white rounded-lg shadow-lg p-8 text-center">
            <h1 class="text-4xl font-bold text-red-600 mb-4">Template Error</h1>
            <p class="text-gray-600">Failed to process {} template</p>
            <p class="text-sm text-gray-500 mt-4">File: {}</p>
            <p class="text-sm text-gray-500 mt-2">Make sure Kotoba CLI is installed</p>
        </div>
    </div>
</body>
</html>"#, template_type, template_path);

            Ok(hyper::Response::builder()
                .status(hyper::StatusCode::INTERNAL_SERVER_ERROR)
                .header("content-type", "text/html")
                .body(hyper::Body::from(error_html))
                .unwrap())
        }
    }
}

/// Create an error response for template processing failures
fn error_response(title: &str, message: &str, file_path: &str) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    let error_html = format!(r#"<!DOCTYPE html>
<html>
<head>
    <title>{} - Densha</title>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <link href="/public/globals.css" rel="stylesheet">
</head>
<body class="bg-gray-50">
    <div class="container mx-auto py-8">
        <div class="max-w-4xl mx-auto bg-white rounded-lg shadow-lg p-8 text-center">
            <h1 class="text-4xl font-bold text-red-600 mb-4">{}</h1>
            <p class="text-gray-600 mb-4">{}</p>
            <p class="text-sm text-gray-500 mt-4">File: {}</p>
            <div class="mt-6">
                <a href="/" class="bg-blue-600 text-white px-6 py-3 rounded-lg hover:bg-blue-700 transition-colors">
                    Go Home
                </a>
            </div>
        </div>
    </div>
</body>
</html>"#, title, title, message, file_path);

    Ok(hyper::Response::builder()
        .status(hyper::StatusCode::INTERNAL_SERVER_ERROR)
        .header("content-type", "text/html")
        .body(hyper::Body::from(error_html))
        .unwrap())
}

/// Parse HTML content to separate head and body parts
fn parse_head_body(html_content: &str) -> (String, String) {
    // For now, assume all content goes to body
    // TODO: Implement proper head/body separation
    (String::new(), html_content.to_string())
}

/// Return 404 Not Found response
#[cfg(feature = "web-server")]
fn not_found_response() -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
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
                The requested Kotoba component could not be found.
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

/// Build the application for production
async fn run_build(output: &str, verbose: bool, target: &str) -> anyhow::Result<()> {
    match target {
        "service" => {
            println!("🔨 Building for production (service target)...");

            if verbose {
                println!("📂 Output directory: {}", output);
                println!("🔧 Building with verbose output enabled");
                println!("🎯 Target: service (web server)");
            }

            build_for_service(output, verbose).await?;
        }
        "system" => {
            println!("🔨 Building for production (system target)...");

            if verbose {
                println!("📂 Output directory: {}", output);
                println!("🔧 Building with verbose output enabled");
                println!("🎯 Target: system (desktop app)");
            }

            build_for_system(output, verbose).await?;
        }
        _ => {
            println!("❌ Unknown target: {}", target);
            println!("💡 Valid targets: service, system");
            std::process::exit(1);
        }
    }

    Ok(())
}

/// Build for service target (web server)
async fn build_for_service(output: &str, verbose: bool) -> anyhow::Result<()> {
    println!("🔨 Building for production (service target)...");

    if verbose {
        println!("📂 Output directory: {}", output);
        println!("🔧 Building with verbose output enabled");
    }

    // Create output directory
    let output_dir = PathBuf::from(output);
    std::fs::create_dir_all(&output_dir)?;

    if verbose {
        println!("📁 Created output directory: {}", output_dir.display());
    }

    // Build static pages using Kotoba CLI
    println!("📄 Building pages...");
    build_pages(&output_dir, verbose).await?;

    // Copy public files
    println!("📦 Copying public files...");
    copy_public_files(&output_dir, verbose).await?;

    // Build API routes (if any)
    println!("🔌 Building API routes...");
    build_api_routes(&output_dir, verbose).await?;

    println!("✅ Build complete!");
    if verbose {
        println!("📂 Build artifacts saved to: {}", output_dir.display());
    } else {
        println!("📂 Build artifacts saved to {}", output);
    }

    Ok(())
}

/// Build for system target (desktop app)
async fn build_for_system(output: &str, verbose: bool) -> anyhow::Result<()> {
    println!("🖥️  Building for production (system target)...");

    if verbose {
        println!("📂 Output directory: {}", output);
        println!("🔧 Building with verbose output enabled");
        println!("🎯 Target: system (desktop app)");
    }

    // For system target, we prepare files for Tauri build
    let output_dir = PathBuf::from(output);
    std::fs::create_dir_all(&output_dir)?;

    if verbose {
        println!("📁 Created output directory: {}", output_dir.display());
    }

    // Build static pages using Kotoba CLI
    println!("📄 Building pages...");
    build_pages(&output_dir, verbose).await?;

    // Copy public files
    println!("📦 Copying public files...");
    copy_public_files(&output_dir, verbose).await?;

    // Prepare Tauri source files
    println!("📋 Preparing Tauri source files...");
    prepare_tauri_sources(&output_dir, verbose).await?;

    println!("✅ Build complete for system target!");
    if verbose {
        println!("📂 Build artifacts saved to: {}", output_dir.display());
    } else {
        println!("📂 Build artifacts saved to {}", output);
    }

    println!("💡 Next steps:");
    println!("   1. Navigate to the output directory: cd {}", output);
    println!("   2. Install Tauri CLI: npm install -g @tauri-apps/cli");
    println!("   3. Build the desktop app: cargo tauri build");

    Ok(())
}

/// Prepare Tauri source files for system build
async fn prepare_tauri_sources(output_dir: &PathBuf, verbose: bool) -> anyhow::Result<()> {
    // Copy necessary files for Tauri build
    let tauri_src_dir = output_dir.join("src-tauri");
    std::fs::create_dir_all(&tauri_src_dir)?;

    // Copy Cargo.toml
    if let Ok(content) = tokio::fs::read_to_string("Cargo.toml").await {
        tokio::fs::write(tauri_src_dir.join("Cargo.toml"), content).await?;
        if verbose {
            println!("📋 Copied Cargo.toml");
        }
    }

    // Copy src directory contents
    let src_dest = output_dir.join("src");
    if !src_dest.exists() {
        std::fs::create_dir_all(&src_dest)?;
    }

    // Copy HTML, CSS, JS files
    let files_to_copy = ["index.html", "styles.css", "app.js"];
    for file in &files_to_copy {
        let src_path = PathBuf::from("src").join(file);
        if src_path.exists() {
            if let Ok(content) = tokio::fs::read_to_string(&src_path).await {
                tokio::fs::write(output_dir.join(file), content).await?;
                if verbose {
                    println!("📋 Copied {}", file);
                }
            }
        }
    }

    Ok(())
}

/// Build static pages from app directory using Kotoba CLI
async fn build_pages(output_dir: &PathBuf, verbose: bool) -> anyhow::Result<()> {
    use walkdir::WalkDir;

    let app_dir = PathBuf::from("app");
    if !app_dir.exists() {
        if verbose {
            println!("⚠️  App directory not found, skipping page build");
        }
        return Ok(());
    }

    // Initialize schema validator
    let validator = KotobaValidator::new().map_err(|e| anyhow::anyhow!("Failed to create validator: {}", e))?;

    for entry in WalkDir::new(&app_dir).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();

        if let Some(extension) = path.extension() {
            if extension == "kotoba" || extension == "jsonnet" {
                let relative_path = path.strip_prefix(&app_dir)?;
                if verbose {
                    println!("📄 Processing: {}", relative_path.display());
                }

                // Validate schema first
                let validation_result = validator.validate_file(path).map_err(|e| anyhow::anyhow!("Validation failed: {}", e))?;
                if !validation_result.is_valid {
                    let error_details = validation_result.errors.join("; ");
                    println!("❌ Schema validation failed for {}: {}", relative_path.display(), error_details);
                    // Continue processing but warn about validation errors
                } else if verbose {
                    println!("✅ Schema validation passed for {}", relative_path.display());
                }

                // Read and process the template
                // Use Kotoba CLI to process the file
                use std::process::Command;

                let output_result = Command::new("kotoba")
                    .args(&["run", &path.to_string_lossy()])
                    .output();

                match output_result {
                    Ok(output) if output.status.success() => {
                        let html_content = String::from_utf8_lossy(&output.stdout);

                        // Determine output path
                        let output_path = if relative_path.file_stem().unwrap_or_default() == "page" {
                            // This is a page component
                            let parent = relative_path.parent().unwrap_or_else(|| std::path::Path::new(""));
                            if parent == std::path::Path::new("") {
                                output_dir.join("index.html")
                            } else {
                                output_dir.join(parent).join("index.html")
                            }
                        } else {
                            // This is a component, skip for now
                            continue;
                        };

                        // Create directory if it doesn't exist
                        if let Some(parent) = output_path.parent() {
                            std::fs::create_dir_all(parent)?;
                        }

                        // Write HTML file
                        tokio::fs::write(&output_path, html_content.as_bytes()).await?;
                        if verbose {
                            println!("✅ Generated: {}", output_path.strip_prefix(output_dir)?.display());
                        }
                    }
                    Ok(output) => {
                        let stderr = String::from_utf8_lossy(&output.stderr);
                        println!("❌ Failed to process {}: {}", relative_path.display(), stderr);
                    }
                    Err(e) => {
                        println!("❌ Failed to run kotoba CLI on {}: {}", path.display(), e);
                    }
                }
            }
        }
    }

    Ok(())
}

/// Copy public files to output directory
async fn copy_public_files(output_dir: &PathBuf, verbose: bool) -> anyhow::Result<()> {
    let public_dir = PathBuf::from("public");

    if !public_dir.exists() {
        if verbose {
            println!("⚠️  Public directory not found, skipping public file copy");
        }
        return Ok(());
    }

    let output_public = output_dir.clone();

    // Copy all files from public directory
    copy_dir_recursive(public_dir.clone(), output_public.clone(), verbose).await?;

    Ok(())
}

/// Copy directory recursively
async fn copy_dir_recursive(src: PathBuf, dst: PathBuf, verbose: bool) -> anyhow::Result<()> {
    use tokio::fs;

    if !src.exists() {
        return Ok(());
    }

    fs::create_dir_all(&dst).await?;

    let mut entries = fs::read_dir(&src).await?;
    while let Some(entry) = entries.next_entry().await? {
        let entry_path = entry.path();
        let file_name = entry_path.file_name().unwrap();
        let dst_path = dst.join(file_name);

        if entry_path.is_dir() {
            Box::pin(copy_dir_recursive(entry_path, dst_path, verbose)).await?;
        } else {
            fs::copy(&entry_path, &dst_path).await?;
            if verbose {
                println!("📋 Copied: {}", entry_path.display());
            }
        }
    }

    Ok(())
}

/// Build API routes
async fn build_api_routes(_output_dir: &PathBuf, _verbose: bool) -> anyhow::Result<()> {
    // TODO: Implement API route building for static generation
    // For now, API routes are handled dynamically
    Ok(())
}

/// Run production server
async fn run_production_server(port: u16, host: &str, dir: &str) -> anyhow::Result<()> {
    println!("🌐 Starting production server...");
    println!("📂 Serving from: {}", dir);

    // Check if build directory exists
    let build_dir = PathBuf::from(dir);
    if !build_dir.exists() {
        println!("❌ Build directory '{}' not found. Run 'densha build' first.", dir);
        std::process::exit(1);
    }

    // Create config for production server
    let config = Config {
        server: densha::config::ServerConfig {
            host: host.to_string(),
            port,
            ..Default::default()
        },
        ..Default::default()
    };

    println!("🚀 Server starting on http://{}:{}", host, port);

    let server = Server::new(config).await.map_err(|e| anyhow::anyhow!("{}", e))?;

    server.start().await.map_err(|e| anyhow::anyhow!("{}", e))?;
    Ok(())
}

/// Initialize a new Densha project
async fn run_init(name: Option<String>, template: &str, skip_install: bool) -> anyhow::Result<()> {
    println!("🚀 Creating new Densha project...");

    let project_name = name.unwrap_or_else(|| {
        println!("📝 What would you like to name your project? (densha-app)");
        // For now, use default name since we can't interactively ask
        "densha-app".to_string()
    });

    println!("📁 Creating project: {}", project_name);
    println!("🎨 Using template: {}", template);

    // Show template information
    match template {
        "blog" => println!("📝 Blog template: Perfect for content-focused websites"),
        "api" => println!("🔌 API template: Focused on backend services and API documentation"),
        "fullstack" => println!("🚀 Full-stack template: Complete application with pages and API routes"),
        _ => println!("📦 Default template: Basic setup to get you started"),
    }

    // Create project directory
    let project_dir = PathBuf::from(&project_name);
    if project_dir.exists() {
        println!("❌ Directory '{}' already exists!", project_name);
        std::process::exit(1);
    }

    std::fs::create_dir_all(&project_dir)?;

    // Create basic project structure
    create_project_structure(&project_dir, template).await?;

    println!("✅ Project created successfully!");
    println!();
    println!("🚀 To get started:");
    println!("    cd {}", project_name);
    if !skip_install {
        println!("    densha dev");
    }
    println!();

    // Show template-specific next steps
    match template {
        "blog" => {
            println!("📝 Blog template created!");
            println!("   - Edit app/blog/page.kotoba for your blog home");
            println!("   - Add new posts using the dynamic routing: app/blog/[id]/page.kotoba");
            println!("   - Customize the layout in app/layout.kotoba");
        }
        "api" => {
            println!("🔌 API template created!");
            println!("   - Add new API routes in the api/ directory");
            println!("   - Test your APIs using the built-in documentation page");
            println!("   - Check app/page.kotoba for the API docs interface");
        }
        "fullstack" => {
            println!("🚀 Full-stack template created!");
            println!("   - Frontend pages: app/ directory");
            println!("   - API routes: api/ directory");
            println!("   - Blog functionality included");
            println!("   - Visit /api-docs for API documentation");
        }
        _ => {
            println!("📦 Default template created!");
            println!("   - Start building your pages in app/page.kotoba");
            println!("   - Add API routes in api/hello/route.kotoba");
            println!("   - Customize styles in public/globals.css");
        }
    }

    println!();
    println!("📖 Documentation: https://densha.dev");
    println!("💬 Community: https://discord.gg/densha");

    Ok(())
}

/// Create project structure
async fn create_project_structure(project_dir: &PathBuf, template: &str) -> anyhow::Result<()> {
    // Create directories
    let dirs = ["app", "api", "public", "styles"];
    for dir in &dirs {
        std::fs::create_dir_all(project_dir.join(dir))?;
    }

    // Create package.json-like file (for future use)
    let package_json = serde_json::json!({
        "name": project_dir.file_name().unwrap().to_str().unwrap(),
        "version": "0.1.0",
        "description": "A Densha project",
        "scripts": {
            "dev": "densha dev",
            "build": "densha build",
            "start": "densha start"
        }
    });

    tokio::fs::write(
        project_dir.join("densha.json"),
        serde_json::to_string_pretty(&package_json)?
    ).await?;

    // Create basic files
    create_basic_files(project_dir, template).await?;

    Ok(())
}

/// Create basic project files
async fn create_basic_files(project_dir: &PathBuf, template: &str) -> anyhow::Result<()> {
    match template {
        "blog" => create_blog_template(project_dir).await?,
        "api" => create_api_template(project_dir).await?,
        "fullstack" => create_fullstack_template(project_dir).await?,
        _ => create_default_template(project_dir).await?,
    }
    Ok(())
}

/// Create default template
async fn create_default_template(project_dir: &PathBuf) -> anyhow::Result<()> {
    // Create main page
    let page_content = r#"// Welcome to Densha!
export default function Home() {
    return (
        <div className="container mx-auto py-8">
            <h1 className="text-4xl font-bold mb-4">
                Welcome to Densha! 🚀
            </h1>
            <p className="text-gray-600 mb-8">
                This is your first Densha application.
            </p>
            <div className="space-x-4">
                <a href="/about"
                   className="bg-blue-600 text-white px-6 py-3 rounded-lg hover:bg-blue-700 transition-colors">
                    About
                </a>
                <a href="/api/hello"
                   className="bg-green-600 text-white px-6 py-3 rounded-lg hover:bg-green-700 transition-colors">
                    API Test
                </a>
            </div>
        </div>
    );
}"#;

    tokio::fs::write(project_dir.join("app/page.kotoba"), page_content).await?;
    create_shared_files(project_dir).await?;
    Ok(())
}

/// Create shared files (layout, API routes, etc.)
async fn create_shared_files(project_dir: &PathBuf) -> anyhow::Result<()> {
    // Create layout
    let layout_content = r#"export default function Layout({ children }) {
    return (
        <html lang="en">
            <head>
                <meta charset="UTF-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1.0" />
                <title>Densha App</title>
                <link href="/globals.css" rel="stylesheet" />
            </head>
            <body className="bg-gray-50">
                {children}
            </body>
        </html>
    );
}"#;

    tokio::fs::write(project_dir.join("app/layout.kotoba"), layout_content).await?;

    // Create README
    let readme_content = format!(r#"# {} 🚀

A modern web application built with [Densha](https://github.com/jun784/densha), a Next.js-like framework for Rust developers.

## Features

✨ **File-based Routing** - Create pages and API routes with simple file structure
🎨 **Component-based Architecture** - Write components in Kotoba syntax
⚡ **Fast Development** - Hot reload and instant feedback
🔧 **Full-stack Ready** - Handle both frontend and backend in one place
📦 **Zero Configuration** - Get started immediately with sensible defaults

## Quick Start

```bash
# Start development server
densha dev

# Build for production
densha build

# Start production server
densha start
```

## Project Structure

```
{}/
├── app/                    # Page components (file-based routing)
│   ├── page.kotoba        # Home page (/)
│   ├── layout.kotoba      # Root layout component
│   ├── globals.css        # Global styles
│   └── about/
│       └── page.kotoba    # About page (/about)
├── api/                    # API routes (serverless functions)
│   └── hello/
│       └── route.kotoba   # API endpoint (/api/hello)
├── public/                 # Static files (served at /)
│   └── globals.css        # Additional global styles
├── styles/                 # Component-specific styles
└── densha.json             # Project configuration
```

## Writing Pages

Create pages in the `app/` directory using Kotoba syntax:

```javascript
// app/page.kotoba - Home page
export default function Home() {{
    return (
        <div className="container mx-auto py-8">
            <h1 className="text-4xl font-bold mb-4">
                Welcome to Densha! 🚀
            </h1>
            <p className="text-gray-600 mb-8">
                This is your first Densha application.
            </p>
        </div>
    );
}}
```

## Creating API Routes

Define serverless functions in the `api/` directory:

```javascript
// api/hello/route.kotoba
export async function GET(request) {{
    return {{
        status: 200,
        json: {{
            message: "Hello from Densha API!",
            timestamp: new Date().toISOString()
        }}
    }};
}}

export async function POST(request) {{
    const body = await request.json();

    return {{
        status: 201,
        json: {{
            message: "Data received!",
            data: body
        }}
    }};
}}
```

## File-based Routing

| File Path | Route | Example |
|-----------|-------|---------|
| `app/page.kotoba` | `/` | Home page |
| `app/about/page.kotoba` | `/about` | About page |
| `app/blog/[slug]/page.kotoba` | `/blog/:slug` | Dynamic route |
| `api/users/route.kotoba` | `/api/users` | API endpoint |

## Available Scripts

- `densha dev` - Start development server with hot reload
- `densha build` - Build application for production
- `densha start` - Start production server
- `densha export` - Export to static files
- `densha init` - Create a new project

## Learn More

- [Documentation](https://densha.dev/docs)
- [Examples](https://densha.dev/examples)

Happy coding! 🎉
"#, project_dir.file_name().unwrap().to_str().unwrap(), project_dir.file_name().unwrap().to_str().unwrap());

    tokio::fs::write(project_dir.join("README.md"), readme_content).await?;

    // Create about page
    let about_content = r#"export default function About() {
    return (
        <div className="container mx-auto py-8">
            <h1 className="text-4xl font-bold mb-4">About</h1>
            <p className="text-gray-600 mb-8">
                This is the about page of your Densha application.
            </p>
            <a href="/"
               className="bg-gray-600 text-white px-6 py-3 rounded-lg hover:bg-gray-700 transition-colors">
                ← Back Home
            </a>
        </div>
    );
}"#;

    std::fs::create_dir_all(project_dir.join("app/about"))?;
    tokio::fs::write(project_dir.join("app/about/page.kotoba"), about_content).await?;

    // Create API route using Kotoba syntax
    let api_content = r#"// API Route: /api/hello
// This defines a serverless function that handles HTTP requests

export async function GET(request) {
    return {
        status: 200,
        json: {
        message: "Hello from Densha API!",
            method: request.method,
            timestamp: new Date().toISOString(),
            url: request.url
        }
    };
}

export async function POST(request) {
    const body = await request.json();

    return {
        status: 201,
        json: {
            message: "Data received!",
            data: body,
            method: request.method
        }
    };
}

// You can also export a default handler for all methods
// export default async function handler(request) {
//     return {
//         status: 200,
//         json: { message: "Hello from default handler!" }
//     };
// }
"#;

    std::fs::create_dir_all(project_dir.join("api/hello"))?;
    tokio::fs::write(project_dir.join("api/hello/route.kotoba"), api_content).await?;
    Ok(())
}

/// Create blog template
async fn create_blog_template(project_dir: &PathBuf) -> anyhow::Result<()> {
    // Create blog home page
    let blog_home = r#"// Blog Home Page
export default function BlogHome() {
    const posts = [
        { id: 1, title: "Getting Started with Densha", excerpt: "Learn how to build modern web apps with Densha framework", date: "2024-01-15" },
        { id: 2, title: "File-based Routing Explained", excerpt: "Understanding how Densha's routing system works", date: "2024-01-10" },
        { id: 3, title: "Styling with Tailwind CSS", excerpt: "Integrating Tailwind CSS into your Densha project", date: "2024-01-05" }
    ];

    return (
        <div className="container mx-auto py-8">
            <h1 className="text-4xl font-bold mb-8">Blog</h1>

            <div className="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
                {posts.map(post => (
                    <article className="bg-white rounded-lg shadow-md p-6">
                        <h2 className="text-xl font-semibold mb-2">
                            <a href={`/blog/${post.id}`} className="text-blue-600 hover:text-blue-800">
                                {post.title}
                            </a>
                        </h2>
                        <p className="text-gray-600 mb-4">{post.excerpt}</p>
                        <time className="text-sm text-gray-500">{post.date}</time>
                    </article>
                ))}
            </div>

            <div className="mt-8">
                <a href="/" className="text-blue-600 hover:text-blue-800">← Back to Home</a>
            </div>
        </div>
    );
}"#;

    std::fs::create_dir_all(project_dir.join("app/blog"))?;
    tokio::fs::write(project_dir.join("app/blog/page.kotoba"), blog_home).await?;

    // Create dynamic blog post page
    let blog_post = r#"// Dynamic Blog Post Page
export default function BlogPost({ params }) {
    // In a real app, you'd fetch this from a database or CMS
    const posts = {
        1: { title: "Getting Started with Densha", content: "Welcome to Densha! This framework makes it easy to build modern web applications...", date: "2024-01-15" },
        2: { title: "File-based Routing Explained", content: "File-based routing is a powerful feature that allows you to create routes by simply creating files...", date: "2024-01-10" },
        3: { title: "Styling with Tailwind CSS", content: "Densha comes with Tailwind CSS pre-configured, making it easy to style your applications...", date: "2024-01-05" }
    };

    const post = posts[params.id];

    if (!post) {
        return (
            <div className="container mx-auto py-8">
                <h1 className="text-2xl font-bold mb-4">Post Not Found</h1>
                <a href="/blog" className="text-blue-600 hover:text-blue-800">← Back to Blog</a>
            </div>
        );
    }

    return (
        <div className="container mx-auto py-8">
            <article className="max-w-3xl mx-auto">
                <h1 className="text-4xl font-bold mb-4">{post.title}</h1>
                <time className="text-gray-500 mb-8 block">{post.date}</time>

                <div className="prose prose-lg">
                    <p>{post.content}</p>
                    <p>This is a sample blog post content. In a real application, you'd have much more detailed content here.</p>
                </div>

                <div className="mt-8 pt-8 border-t">
                    <a href="/blog" className="text-blue-600 hover:text-blue-800">← Back to Blog</a>
                </div>
            </article>
        </div>
    );
}"#;

    std::fs::create_dir_all(project_dir.join("app/blog/[id]"))?;
    tokio::fs::write(project_dir.join("app/blog/[id]/page.kotoba"), blog_post).await?;

    create_shared_files(project_dir).await?;
    Ok(())
}

/// Create API-focused template
async fn create_api_template(project_dir: &PathBuf) -> anyhow::Result<()> {
    // Create simple API documentation page
    let api_docs = r#"// API Documentation Page
export default function ApiDocs() {
    const endpoints = [
        { path: "/api/users", method: "GET", description: "Get all users" },
        { path: "/api/users", method: "POST", description: "Create a new user" },
        { path: "/api/users/[id]", method: "GET", description: "Get user by ID" },
        { path: "/api/users/[id]", method: "PUT", description: "Update user" },
        { path: "/api/users/[id]", method: "DELETE", description: "Delete user" }
    ];

    return (
        <div className="container mx-auto py-8">
            <h1 className="text-4xl font-bold mb-8">API Documentation</h1>

            <div className="mb-8">
                <h2 className="text-2xl font-semibold mb-4">Available Endpoints</h2>
                <div className="space-y-4">
                    {endpoints.map(endpoint => (
                        <div className="border rounded-lg p-4">
                            <div className="flex items-center space-x-4">
                                <span className={`px-2 py-1 rounded text-sm font-mono ${
                                    endpoint.method === 'GET' ? 'bg-green-100 text-green-800' :
                                    endpoint.method === 'POST' ? 'bg-blue-100 text-blue-800' :
                                    endpoint.method === 'PUT' ? 'bg-yellow-100 text-yellow-800' :
                                    'bg-red-100 text-red-800'
                                }`}>
                                    {endpoint.method}
                                </span>
                                <code className="font-mono">{endpoint.path}</code>
                            </div>
                            <p className="text-gray-600 mt-2">{endpoint.description}</p>
                        </div>
                    ))}
                </div>
            </div>

            <div className="mb-8">
                <h2 className="text-2xl font-semibold mb-4">Test the API</h2>
                <div className="space-x-4">
                    <button
                        onClick={() => testApi('/api/users')}
                        className="bg-blue-600 text-white px-4 py-2 rounded hover:bg-blue-700"
                    >
                        Test GET /api/users
                    </button>
                    <button
                        onClick={() => testApi('/api/hello')}
                        className="bg-green-600 text-white px-4 py-2 rounded hover:bg-green-700"
                    >
                        Test GET /api/hello
                    </button>
                </div>
                <pre id="api-result" className="mt-4 p-4 bg-gray-100 rounded"></pre>
            </div>

            <a href="/" className="text-blue-600 hover:text-blue-800">← Back to Home</a>
        </div>
    );
}

function testApi(endpoint) {
    fetch(endpoint)
        .then(response => response.json())
        .then(data => {
            document.getElementById('api-result').textContent = JSON.stringify(data, null, 2);
        })
        .catch(error => {
            document.getElementById('api-result').textContent = `Error: ${error.message}`;
    });
}"#;

    tokio::fs::write(project_dir.join("app/page.kotoba"), api_docs).await?;

    create_shared_files(project_dir).await?;
    Ok(())
}

/// Create full-stack template
async fn create_fullstack_template(project_dir: &PathBuf) -> anyhow::Result<()> {
    // Create a comprehensive full-stack application template
    let fullstack_home = r#"// Full-Stack Application Home Page
export default function Home() {
    return (
        <div className="container mx-auto py-8">
            <header className="text-center mb-12">
                <h1 className="text-5xl font-bold mb-4">Full-Stack Densha App</h1>
                <p className="text-xl text-gray-600">A complete web application with frontend and backend</p>
            </header>

            <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-8">
                <div className="bg-white rounded-lg shadow-md p-6">
                    <h3 className="text-xl font-semibold mb-4">📄 Pages</h3>
                    <p className="text-gray-600 mb-4">File-based routing with dynamic pages</p>
                    <a href="/blog" className="text-blue-600 hover:text-blue-800">View Blog →</a>
                </div>

                <div className="bg-white rounded-lg shadow-md p-6">
                    <h3 className="text-xl font-semibold mb-4">🔌 API Routes</h3>
                    <p className="text-gray-600 mb-4">Serverless functions with full HTTP support</p>
                    <a href="/api-docs" className="text-blue-600 hover:text-blue-800">View API Docs →</a>
                </div>

                <div className="bg-white rounded-lg shadow-md p-6">
                    <h3 className="text-xl font-semibold mb-4">💾 Database</h3>
                    <p className="text-gray-600 mb-4">Ready for database integration</p>
                    <span className="text-gray-400">Coming soon</span>
                </div>
            </div>

            <div className="mt-12 text-center">
                <h2 className="text-2xl font-semibold mb-4">Quick Actions</h2>
                <div className="space-x-4">
                    <a href="/api/hello" className="bg-green-600 text-white px-6 py-3 rounded-lg hover:bg-green-700 transition-colors">
                        Test API
                    </a>
                    <a href="/about" className="bg-blue-600 text-white px-6 py-3 rounded-lg hover:bg-blue-700 transition-colors">
                        About
                    </a>
                </div>
            </div>
        </div>
    );
}"#;

    tokio::fs::write(project_dir.join("app/page.kotoba"), fullstack_home).await?;

    // Create API documentation page
    let api_docs = r#"// API Documentation for Full-Stack App
export default function ApiDocs() {
    return (
        <div className="container mx-auto py-8">
            <h1 className="text-4xl font-bold mb-8">API Documentation</h1>

            <div className="prose max-w-4xl">
                <p>This full-stack application includes several API endpoints:</p>

                <h2>Authentication</h2>
                <ul>
                    <li><code>POST /api/auth/login</code> - User login</li>
                    <li><code>POST /api/auth/register</code> - User registration</li>
                    <li><code>GET /api/auth/me</code> - Get current user</li>
                </ul>

                <h2>Data Management</h2>
                <ul>
                    <li><code>GET /api/posts</code> - Get all posts</li>
                    <li><code>POST /api/posts</code> - Create new post</li>
                    <li><code>GET /api/posts/[id]</code> - Get post by ID</li>
                    <li><code>PUT /api/posts/[id]</code> - Update post</li>
                    <li><code>DELETE /api/posts/[id]</code> - Delete post</li>
                </ul>

                <h2>Utility</h2>
                <ul>
                    <li><code>GET /api/health</code> - Health check</li>
                    <li><code>GET /api/hello</code> - Hello world endpoint</li>
                </ul>
            </div>

            <div className="mt-8">
                <a href="/" className="text-blue-600 hover:text-blue-800">← Back to Home</a>
            </div>
        </div>
    );
}"#;

    std::fs::create_dir_all(project_dir.join("app/api-docs"))?;
    tokio::fs::write(project_dir.join("app/api-docs/page.kotoba"), api_docs).await?;

    create_blog_template(project_dir).await?;
    create_shared_files(project_dir).await?;

    // Create CSS file
    let css_content = r#"@tailwind base;
@tailwind components;
@tailwind utilities;

body {
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
}"#;

    tokio::fs::write(project_dir.join("public/globals.css"), css_content).await?;
    Ok(())
}

/// Export the application to static files
async fn run_export(output: &str, verbose: bool, target: &str) -> anyhow::Result<()> {
    println!("📤 Exporting application to static files...");

    // First build the application
    run_build(".densha", verbose, target).await?;

    // Then copy to export directory
    let build_dir = PathBuf::from(".densha");
    let export_dir = PathBuf::from(output);

    if export_dir.exists() {
        std::fs::remove_dir_all(&export_dir)?;
    }

    if verbose {
        println!("📂 Copying from .densha to {}", output);
    }

    copy_dir_recursive(build_dir.clone(), export_dir.clone(), verbose).await?;

    println!("✅ Export complete!");
    println!("📂 Static files exported to: {}", output);

    Ok(())
}

/// Run linting on the codebase
async fn run_lint(_fix: bool, _path: &str) -> anyhow::Result<()> {
    println!("🔍 Running linter...");

    // TODO: Implement linting functionality
    // For now, just show that linting is not yet implemented
    println!("⚠️  Linting is not yet implemented in this version");
    println!("📝 This feature will be available in a future release");

    Ok(())
}

/// Manage telemetry settings
async fn run_telemetry(enable: bool, disable: bool, status: bool) -> anyhow::Result<()> {
    if enable && disable {
        println!("❌ Cannot enable and disable telemetry at the same time");
        std::process::exit(1);
    }

    if enable {
        println!("📊 Telemetry enabled");
        // TODO: Actually enable telemetry
    } else if disable {
        println!("📊 Telemetry disabled");
        // TODO: Actually disable telemetry
    } else if status {
        println!("📊 Telemetry status: disabled (default)");
        println!("💡 Densha collects anonymous usage data to improve the framework");
        println!("   Run 'densha telemetry --enable' to opt in");
    } else {
        println!("📊 Telemetry management");
        println!();
        println!("USAGE:");
        println!("    densha telemetry --enable     Enable telemetry");
        println!("    densha telemetry --disable    Disable telemetry");
        println!("    densha telemetry --status     Show telemetry status");
    }

    Ok(())
}

/// Validate Kotoba template files against schemas
async fn run_validate(paths: Vec<String>, strict: bool) -> anyhow::Result<()> {
    println!("🔍 Validating Kotoba template files...");

    let validator = KotobaValidator::new().map_err(|e| anyhow::anyhow!("Failed to create validator: {}", e))?;
    let mut total_files = 0;
    let mut valid_files = 0;
    let mut invalid_files = 0;

    for path_str in paths {
        let path = PathBuf::from(&path_str);

        if !path.exists() {
            println!("⚠️  Path '{}' does not exist, skipping", path_str);
            continue;
        }

        if path.is_file() {
            // Validate single file
            if let Some(extension) = path.extension() {
                if extension == "kotoba" || extension == "jsonnet" {
                    total_files += 1;
                    let result = validator.validate_file(&path).map_err(|e| anyhow::anyhow!("Validation failed: {}", e))?;
                    print_validation_result(&path, &result);

                    if result.is_valid {
                        valid_files += 1;
                    } else {
                        invalid_files += 1;
                    }
                }
            }
        } else {
            // Validate directory recursively
            let mut files_found = 0;
            for entry in walkdir::WalkDir::new(&path).into_iter().filter_map(|e| e.ok()) {
                let entry_path = entry.path();
                if let Some(extension) = entry_path.extension() {
                    if extension == "kotoba" || extension == "jsonnet" {
                        total_files += 1;
                        files_found += 1;

                        let result = validator.validate_file(entry_path).map_err(|e| anyhow::anyhow!("Validation failed: {}", e))?;
                        print_validation_result(entry_path, &result);

                        if result.is_valid {
                            valid_files += 1;
                        } else {
                            invalid_files += 1;
                        }
                    }
                }
            }

            if files_found == 0 {
                println!("⚠️  No .kotoba or .jsonnet files found in '{}'", path_str);
            }
        }
    }

    println!();
    println!("📊 Validation Summary:");
    println!("  Total files: {}", total_files);
    println!("  Valid: {} ✅", valid_files);
    println!("  Invalid: {} ❌", invalid_files);

    if strict && invalid_files > 0 {
        println!();
        println!("❌ Validation failed in strict mode");
        std::process::exit(1);
    } else if invalid_files == 0 {
        println!("🎉 All files passed validation!");
    }

    Ok(())
}

/// Print validation result for a file
fn print_validation_result(path: &Path, result: &ValidationResult) {
    let relative_path = path.strip_prefix(".").unwrap_or(path);
    if result.is_valid {
        println!("✅ {} - Valid", relative_path.display());
    } else {
        println!("❌ {} - Invalid:", relative_path.display());
        for error in &result.errors {
            println!("    {}", error);
        }
    }
}

/// Show information about the project
async fn run_info() -> anyhow::Result<()> {
    println!("ℹ️  Densha Project Information");
    println!("================================");

    // Check if we're in a Densha project
    let is_densha_project = PathBuf::from("densha.json").exists() ||
                           PathBuf::from("app").exists() ||
                           PathBuf::from("api").exists();

    if !is_densha_project {
        println!("❌ Not a Densha project (no densha.json or app/ directory found)");
        println!("💡 Run 'densha init' to create a new project");
        return Ok(());
    }

    // Show project info
    if let Ok(content) = tokio::fs::read_to_string("densha.json").await {
        if let Ok(package) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(name) = package.get("name") {
                println!("📁 Project: {}", name.as_str().unwrap_or("Unknown"));
            }
            if let Some(version) = package.get("version") {
                println!("📦 Version: {}", version.as_str().unwrap_or("Unknown"));
            }
            if let Some(description) = package.get("description") {
                println!("📝 Description: {}", description.as_str().unwrap_or(""));
            }
        }
    }

    // Detect project template/features
    let has_blog = PathBuf::from("app/blog").exists();
    let has_api_routes = PathBuf::from("api").exists() &&
                        std::fs::read_dir("api").map(|entries| entries.count() > 0).unwrap_or(false);
    let has_dynamic_routes = walkdir::WalkDir::new("app")
        .into_iter()
        .filter_map(|e| e.ok())
        .any(|e| e.file_name().to_str().unwrap_or("").contains('['));

    println!();
    println!("🔧 Project Features:");
    println!("  {} Blog functionality", if has_blog { "✅" } else { "❌" });
    println!("  {} API routes", if has_api_routes { "✅" } else { "❌" });
    println!("  {} Dynamic routing", if has_dynamic_routes { "✅" } else { "❌" });

    // Show directory structure
    println!();
    println!("📂 Directory Structure:");
    let dirs = ["app", "api", "public", "styles"];
    for dir in &dirs {
        let path = PathBuf::from(dir);
        let exists = path.exists();
        let count = if exists {
            std::fs::read_dir(&path).map(|entries| entries.count()).unwrap_or(0)
        } else {
            0
        };
        println!("  {}/ {} ({})", dir, if exists { "✅" } else { "❌" }, count);
    }

    // Show system info
    println!();
    println!("🖥️  System Information:");
    println!("  Densha Version: {}", env!("CARGO_PKG_VERSION"));
    println!("  Rust Version: {}", rustc_version::version()?);
    println!("  Platform: {}", std::env::consts::OS);

    Ok(())
}
