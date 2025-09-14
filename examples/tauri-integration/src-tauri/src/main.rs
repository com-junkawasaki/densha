//! Densha Tauri Example Application
//!
//! This example demonstrates how to integrate Densha with Tauri v2
//! to create a desktop application with web-based UI.

#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::collections::HashMap;
use std::sync::Mutex;
use tauri::State;

// Application state for managing data
#[derive(Default)]
struct AppState {
    users: Mutex<HashMap<String, serde_json::Value>>,
    posts: Mutex<Vec<serde_json::Value>>,
}

// IPC Commands for the Tauri application

#[tauri::command]
async fn get_users(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let users = state.users.lock().unwrap();
    Ok(serde_json::json!({
        "users": *users,
        "count": users.len()
    }))
}

#[tauri::command]
async fn create_user(
    state: State<'_, AppState>,
    name: String,
    email: String
) -> Result<serde_json::Value, String> {
    let mut users = state.users.lock().unwrap();
    let user_id = format!("user_{}", users.len() + 1);

    let user = serde_json::json!({
        "id": user_id.clone(),
        "name": name,
        "email": email,
        "created_at": chrono::Utc::now().to_rfc3339()
    });

    users.insert(user_id.clone(), user.clone());

    Ok(serde_json::json!({
        "success": true,
        "user": user,
        "message": "User created successfully"
    }))
}

#[tauri::command]
async fn get_posts(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let posts = state.posts.lock().unwrap();
    Ok(serde_json::json!({
        "posts": *posts,
        "count": posts.len()
    }))
}

#[tauri::command]
async fn create_post(
    state: State<'_, AppState>,
    title: String,
    content: String,
    author: String
) -> Result<serde_json::Value, String> {
    let mut posts = state.posts.lock().unwrap();
    let post_id = format!("post_{}", posts.len() + 1);

    let post = serde_json::json!({
        "id": post_id,
        "title": title,
        "content": content,
        "author": author,
        "created_at": chrono::Utc::now().to_rfc3339(),
        "likes": 0
    });

    posts.push(post.clone());

    Ok(serde_json::json!({
        "success": true,
        "post": post,
        "message": "Post created successfully"
    }))
}

#[tauri::command]
async fn get_page_content(page: String) -> Result<String, String> {
    println!("📄 Loading page: {}", page);

    // Simulate loading different pages
    match page.as_str() {
        "/" => Ok(r#"<!DOCTYPE html>
<html>
<head>
    <title>Densha Tauri Example - Home</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 40px; }
        .hero { text-align: center; padding: 50px 0; }
        .features { display: grid; grid-template-columns: repeat(auto-fit, minmax(250px, 1fr)); gap: 20px; margin: 40px 0; }
        .feature { padding: 20px; border: 1px solid #ddd; border-radius: 8px; }
    </style>
</head>
<body>
    <div class="hero">
        <h1>🚀 Welcome to Densha Tauri Example</h1>
        <p>This is a desktop application built with Densha and Tauri v2</p>
    </div>

    <div class="features">
        <div class="feature">
            <h3>⚡ Fast Development</h3>
            <p>Hot reload and instant feedback during development</p>
        </div>
        <div class="feature">
            <h3>🔧 Full-Stack Ready</h3>
            <p>Rust backend with web frontend in one application</p>
        </div>
        <div class="feature">
            <h3>📦 Zero Configuration</h3>
            <p>Get started immediately with sensible defaults</p>
        </div>
    </div>
</body>
</html>"#.to_string()),

        "/about" => Ok(r#"<!DOCTYPE html>
<html>
<head>
    <title>Densha Tauri Example - About</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 40px; }
        .about { max-width: 800px; margin: 0 auto; }
    </style>
</head>
<body>
    <div class="about">
        <h1>About This Example</h1>
        <p>This example demonstrates the integration of Densha with Tauri v2 to create a desktop application.</p>

        <h2>Features Demonstrated:</h2>
        <ul>
            <li><strong>IPC Communication:</strong> Frontend communicates with Rust backend</li>
            <li><strong>State Management:</strong> Shared state between frontend and backend</li>
            <li><strong>File System Access:</strong> Using Tauri's plugin system</li>
            <li><strong>Modern UI:</strong> Responsive design with CSS Grid and Flexbox</li>
        </ul>

        <h2>Architecture:</h2>
        <ul>
            <li><strong>Frontend:</strong> HTML, CSS, JavaScript with Tauri IPC</li>
            <li><strong>Backend:</strong> Rust with Tauri runtime</li>
            <li><strong>State:</strong> Shared mutable state using Mutex</li>
            <li><strong>Plugins:</strong> File system, shell, and dialog plugins</li>
        </ul>
    </div>
</body>
</html>"#.to_string()),

        "/api-demo" => Ok(r#"<!DOCTYPE html>
<html>
<head>
    <title>Densha Tauri Example - API Demo</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 40px; }
        .api-demo { max-width: 1000px; margin: 0 auto; }
        .api-section { margin: 30px 0; padding: 20px; border: 1px solid #ddd; border-radius: 8px; }
        button { margin: 5px; padding: 10px 20px; background: #007bff; color: white; border: none; border-radius: 4px; cursor: pointer; }
        button:hover { background: #0056b3; }
        .response { margin-top: 20px; padding: 15px; background: #f8f9fa; border-radius: 4px; font-family: monospace; white-space: pre-wrap; }
    </style>
</head>
<body>
    <div class="api-demo">
        <h1>🔌 API Demo</h1>
        <p>Test the backend API endpoints directly from the desktop application.</p>

        <div class="api-section">
            <h2>User Management</h2>
            <button onclick="testGetUsers()">Get Users</button>
            <button onclick="testCreateUser()">Create User</button>
            <div id="users-response" class="response">Click a button to test the API...</div>
        </div>

        <div class="api-section">
            <h2>Posts Management</h2>
            <button onclick="testGetPosts()">Get Posts</button>
            <button onclick="testCreatePost()">Create Post</button>
            <div id="posts-response" class="response">Click a button to test the API...</div>
        </div>
    </div>

    <script>
        const { invoke } = window.__TAURI__.tauri;

        async function testGetUsers() {
            const response = document.getElementById('users-response');
            response.textContent = 'Loading...';

            try {
                const result = await invoke('get_users');
                response.textContent = JSON.stringify(result, null, 2);
            } catch (error) {
                response.textContent = 'Error: ' + error;
            }
        }

        async function testCreateUser() {
            const response = document.getElementById('users-response');
            response.textContent = 'Creating user...';

            try {
                const result = await invoke('create_user', {
                    name: 'John Doe',
                    email: 'john@example.com'
                });
                response.textContent = JSON.stringify(result, null, 2);
            } catch (error) {
                response.textContent = 'Error: ' + error;
            }
        }

        async function testGetPosts() {
            const response = document.getElementById('posts-response');
            response.textContent = 'Loading...';

            try {
                const result = await invoke('get_posts');
                response.textContent = JSON.stringify(result, null, 2);
            } catch (error) {
                response.textContent = 'Error: ' + error;
            }
        }

        async function testCreatePost() {
            const response = document.getElementById('posts-response');
            response.textContent = 'Creating post...';

            try {
                const result = await invoke('create_post', {
                    title: 'Hello from Tauri!',
                    content: 'This is a test post created from the desktop app.',
                    author: 'Tauri User'
                });
                response.textContent = JSON.stringify(result, null, 2);
            } catch (error) {
                response.textContent = 'Error: ' + error;
            }
        }
    </script>
</body>
</html>"#.to_string()),

        _ => Ok(r#"<!DOCTYPE html>
<html>
<head>
    <title>Densha Tauri Example - 404</title>
    <style>
        body { font-family: Arial, sans-serif; text-align: center; margin: 100px; }
        .error { color: #dc3545; }
    </style>
</head>
<body>
    <div class="error">
        <h1>404 - Page Not Found</h1>
        <p>The requested page could not be found.</p>
        <a href="/">Go back to home</a>
    </div>
</body>
</html>"#.to_string())
    }
}

#[tauri::command]
async fn read_file(file_path: String) -> Result<String, String> {
    match std::fs::read_to_string(&file_path) {
        Ok(content) => Ok(content),
        Err(e) => Err(format!("Failed to read file: {}", e))
    }
}

#[tauri::command]
async fn write_file(file_path: String, content: String) -> Result<(), String> {
    match std::fs::write(&file_path, &content) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to write file: {}", e))
    }
}

fn main() {
    println!("🚀 Starting Densha Tauri Example Application...");

    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            get_users,
            create_user,
            get_posts,
            create_post,
            get_page_content,
            read_file,
            write_file
        ])
        .setup(|app| {
            let window = tauri::WindowBuilder::new(app, "main", tauri::WindowUrl::App("index.html".into()))
                .title("Densha Tauri Example")
                .inner_size(1200.0, 800.0)
                .min_inner_size(800.0, 600.0)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");

    // Alternative approach if generate_context fails
    /*
    .run(|app, event| match event {
        tauri::RunEvent::ExitRequested { api, .. } => {
            api.prevent_exit();
        }
        _ => {}
    })
    .expect("error while running tauri application");
    */
}
