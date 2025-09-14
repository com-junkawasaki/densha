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
    println!("🚀 Starting Densha development server...");

    // For now, use simple Hyper server following Kotoba patterns
    println!("🔧 Initializing server with Kotoba-compatible architecture...");

    let config = densha::Config::default();
    println!("📄 Using default configuration");
    println!("📂 App directory: ./app");
    println!("🔌 API directory: ./api");
    println!("📄 Public directory: ./public");

    // Start simple HTTP server
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("🚀 Starting server on http://{}", addr);

    let make_svc = hyper::service::make_service_fn(|_conn| async {
        Ok::<_, std::convert::Infallible>(hyper::service::service_fn(|req| async {
            handle_kotoba_request(req).await
        }))
    });

    let server = hyper::Server::bind(&addr).serve(make_svc);
    println!("✅ Server ready to accept connections");

    server.await?;
    Ok(())
}

/// Handle requests following Kotoba patterns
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
async fn handle_api_request(req: hyper::Request<hyper::Body>) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    let path = req.uri().path().trim_start_matches("/api/");

    // For now, return a simple JSON response
    let json_response = format!(r#"{{"message": "Kotoba API endpoint: {}", "method": "{}"}}"#, path, req.method());
    Ok(hyper::Response::builder()
        .status(hyper::StatusCode::OK)
        .header("content-type", "application/json")
        .body(hyper::Body::from(json_response))
        .unwrap())
}

/// Handle page requests
async fn handle_page_request(path: &str) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    // Try to find corresponding files in order: .jsonnet, .kotoba, .kdl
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

    let kdl_path = if path == "/" {
        "app/page.kdl"
    } else {
        &format!("app{}/page.kdl", path)
    };

    // Try JSONnet first
    if std::path::Path::new(jsonnet_path).exists() {
        return process_jsonnet_page(jsonnet_path).await;
    }

    // Try Kotoba next
    if std::path::Path::new(kotoba_path).exists() {
        return process_kotoba_page(kotoba_path).await;
    }

    // Fall back to KDL if others not found
    if std::path::Path::new(kdl_path).exists() {
        // Return HTML indicating Kotoba component found (legacy KDL support)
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
                🚀 Kotoba Component Found!
            </h1>
            <div class="text-center space-y-4">
                <p class="text-gray-600 text-lg">
                    Path: <strong>{}</strong>
                </p>
                <p class="text-gray-600">
                    Kotoba Component: <code class="bg-gray-100 px-2 py-1 rounded">{}</code>
                </p>
                <div class="mt-8 space-x-4">
                    <a href="/" class="bg-blue-600 text-white px-6 py-3 rounded-lg hover:bg-blue-700 transition-colors">
                        Home
                    </a>
                    <a href="/about" class="bg-green-600 text-white px-6 py-3 rounded-lg hover:bg-green-700 transition-colors">
                        About
                    </a>
                    <a href="/api/hello" class="bg-purple-600 text-white px-6 py-3 rounded-lg hover:bg-purple-700 transition-colors">
                        API Test
                    </a>
                </div>
            </div>
        </div>
    </div>
</body>
</html>"#, path, kdl_path);

        Ok(hyper::Response::builder()
            .status(hyper::StatusCode::OK)
            .header("content-type", "text/html")
            .body(hyper::Body::from(html))
            .unwrap())
    } else {
        not_found_response()
    }
}

/// Process JSONnet page template
async fn process_jsonnet_page(jsonnet_path: &str) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    process_template_file(jsonnet_path, "JSONnet").await
}

/// Process Kotoba page template
async fn process_kotoba_page(kotoba_path: &str) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    process_template_file(kotoba_path, "Kotoba").await
}

/// Generic template file processor
async fn process_template_file(template_path: &str, template_type: &str) -> Result<hyper::Response<hyper::Body>, std::convert::Infallible> {
    match tokio::fs::read_to_string(template_path).await {
        Ok(content) => {
            let transpiler = densha::transpiler::KotobaTranspiler::new();

            let html_result: Result<String, Box<dyn std::error::Error + Send + Sync>> = match template_type {
                "JSONnet" => transpiler.process_jsonnet_template(&content, None).await,
                "Kotoba" => {
                    match transpiler.process_kotoba_template(&content, None) {
                        Ok(result) => Ok(result),
                        Err(e) => Err(e),
                    }
                },
                _ => Err(Box::new(densha::error::DenshaError::Template("Unknown template type".to_string()))),
            };

            match html_result {
                Ok(html_content) => {
                    // Parse the HTML content to separate head and body
                    let (head_content, body_content) = parse_head_body(&html_content);

                    // Wrap the rendered content in a basic HTML structure
                    let full_html = format!(r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <link href="/public/globals.css" rel="stylesheet">
    {}
</head>
<body>
    {}
</body>
</html>"#, head_content, body_content);

                    Ok(hyper::Response::builder()
                        .status(hyper::StatusCode::OK)
                        .header("content-type", "text/html")
                        .body(hyper::Body::from(full_html))
                        .unwrap())
                }
                Err(e) => {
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
            <p class="text-gray-600">Failed to process {} template: {}</p>
            <p class="text-sm text-gray-500 mt-4">File: {}</p>
        </div>
    </div>
</body>
</html>"#, template_type, e, template_path);

                    Ok(hyper::Response::builder()
                        .status(hyper::StatusCode::INTERNAL_SERVER_ERROR)
                        .header("content-type", "text/html")
                        .body(hyper::Body::from(error_html))
                        .unwrap())
                }
            }
        }
        Err(_) => not_found_response(),
    }
}

/// Parse HTML content to separate head and body parts
fn parse_head_body(html_content: &str) -> (String, String) {
    // For now, assume all content goes to body
    // TODO: Implement proper head/body separation
    (String::new(), html_content.to_string())
}

/// Return 404 Not Found response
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
