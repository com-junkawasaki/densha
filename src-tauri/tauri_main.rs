//! Densha Tauri Application
//!
//! This is the main entry point for the Tauri version of Densha.
//! It provides a desktop application with integrated web interface.

#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use densha::config::Config;
use tauri::{App, Context};

// Import schema validation
#[path = "schema.rs"]
mod schema;
use schema::{KotobaValidator, ValidationResult};

#[cfg(feature = "dsl-parser")]
use kotoba_jsonnet::JsonnetVm;

// Commands for IPC communication
#[tauri::command]
async fn get_page_content(page_path: String) -> Result<String, String> {
    println!("📄 Requesting page content for: {}", page_path);

    // Try to find and process the page using Kotoba CLI
    let content_path = if page_path == "/" {
        "app/page.kotoba".to_string()
    } else {
        format!("app{}/page.kotoba", page_path)
    };

    // First, validate the .kotoba file against schema
    let validator = match KotobaValidator::new() {
        Ok(v) => v,
        Err(e) => {
            println!("❌ Failed to initialize schema validator: {}", e);
            return Err("Schema validation initialization failed".to_string());
        }
    };

    let validation_result = match validator.validate_file(&content_path) {
        Ok(result) => result,
        Err(e) => {
            println!("❌ Schema validation failed to read file {}: {}", content_path, e);
            return Err("Failed to read template file for validation".to_string());
        }
    };

    if !validation_result.is_valid {
        let error_details = validation_result.errors.join("; ");
        println!("❌ Schema validation failed for {}: {}", content_path, error_details);
        return Err(format!("Template validation failed: {}", error_details));
    }

    println!("✅ Schema validation passed for {}", content_path);

    match tokio::fs::read_to_string(&content_path).await {
        Ok(_) => {
            // Delegate to Kotoba CLI for template processing
            use std::process::Command;

            let result = Command::new("kotoba")
                .args(&["run", &content_path])
                .output();

            match result {
                Ok(output) if output.status.success() => {
                    let html_content = String::from_utf8_lossy(&output.stdout);
                    Ok(html_content.to_string())
                }
                _ => {
                    println!("❌ Failed to process template with Kotoba CLI");
                    Err("Failed to process template".to_string())
                }
            }
        }
        Err(_) => {
            // Return 404 page
            Ok(r#"<!DOCTYPE html>
<html>
<head>
    <title>Not Found - Densha</title>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
</head>
<body>
    <div style="display: flex; justify-content: center; align-items: center; height: 100vh; font-family: Arial, sans-serif;">
        <div style="text-align: center;">
            <h1 style="color: #666;">404 - Page Not Found</h1>
            <p>The requested page could not be found.</p>
            <a href="/" style="color: #007bff; text-decoration: none;">Go Home</a>
        </div>
    </div>
</body>
</html>"#.to_string())
        }
    }
}

#[tauri::command]
async fn get_api_response(endpoint: String, method: String) -> Result<String, String> {
    println!("🔌 API request: {} {}", method, endpoint);

    // Try to find corresponding API route file
    let api_path = if endpoint.is_empty() {
        "api/route.kotoba".to_string()
    } else {
        format!("api/{}/route.kotoba", endpoint)
    };

    // First, validate the API route file against schema
    let validator = match KotobaValidator::new() {
        Ok(v) => v,
        Err(e) => {
            println!("❌ Failed to initialize schema validator: {}", e);
            return Err("Schema validation initialization failed".to_string());
        }
    };

    let validation_result = match validator.validate_file(&api_path) {
        Ok(result) => result,
        Err(e) => {
            println!("❌ Schema validation failed to read API file {}: {}", api_path, e);
            return Err("Failed to read API route file for validation".to_string());
        }
    };

    if !validation_result.is_valid {
        let error_details = validation_result.errors.join("; ");
        println!("❌ Schema validation failed for API {}: {}", api_path, error_details);
        return Err(format!("API route validation failed: {}", error_details));
    }

    println!("✅ Schema validation passed for API {}", api_path);

    match tokio::fs::read_to_string(&api_path).await {
        Ok(content) => {
            // Simple API response simulation
            // In a real implementation, you'd parse the Kotoba API syntax
            Ok(format!(r#"{{"message": "API endpoint: {}", "method": "{}", "status": "success"}}"#, endpoint, method))
        }
        Err(_) => {
            Err("API endpoint not found".to_string())
        }
    }
}

#[tauri::command]
async fn list_files(directory: String) -> Result<Vec<String>, String> {
    println!("📂 Listing files in: {}", directory);

    match tokio::fs::read_dir(&directory).await {
        Ok(mut entries) => {
            let mut files = Vec::new();
            while let Ok(Some(entry)) = entries.next_entry().await {
                if let Ok(file_name) = entry.file_name().into_string() {
                    files.push(file_name);
                }
            }
            Ok(files)
        }
        Err(e) => {
            println!("❌ Failed to read directory: {}", e);
            Err(format!("Failed to read directory: {}", e))
        }
    }
}

fn main() {
    println!("🚀 Starting Densha Tauri Application...");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            get_page_content,
            get_api_response,
            list_files
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
