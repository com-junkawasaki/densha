# Densha Tauri Integration Example

This example demonstrates how to integrate Densha with Tauri v2 to create a desktop application with a web-based user interface.

## Features Demonstrated

- **IPC Communication**: Frontend communicates with Rust backend using Tauri's IPC system
- **State Management**: Shared application state between frontend and backend
- **File System Access**: Using Tauri's plugin system for file operations
- **Modern UI**: Responsive web interface built with HTML, CSS, and JavaScript
- **API Endpoints**: REST-like API endpoints implemented in Rust
- **Real-time Updates**: Dynamic content updates through IPC calls

## Project Structure

```
tauri-integration/
├── src-tauri/              # Rust backend (Tauri application)
│   ├── src/
│   │   └── main.rs        # Main Tauri application with IPC handlers
│   ├── build.rs           # Build script for Tauri
│   └── tauri.conf.json    # Tauri configuration
├── src/                   # Frontend (Web UI)
│   ├── index.html         # Main HTML page
│   ├── styles.css         # CSS styles
│   └── app.js             # Frontend JavaScript with IPC calls
├── app/                   # Densha pages (for compatibility)
├── api/                   # Densha API routes (for compatibility)
└── public/                # Static assets
```

## Running the Example

### Prerequisites

- Rust (latest stable)
- Node.js and npm (for Tauri CLI)

### Installation

1. Install Tauri CLI:
```bash
npm install -g @tauri-apps/cli
```

2. Install dependencies:
```bash
cd examples/tauri-integration
cargo build
```

### Development

1. Start development mode:
```bash
cd examples/tauri-integration
cargo tauri dev
```

This will start the Tauri development server with hot reload.

### Building for Production

```bash
cd examples/tauri-integration
cargo tauri build
```

This will create a production build in `target/release/bundle/` with installers for your platform.

## API Endpoints

The example includes several API endpoints:

### User Management
- `get_users()` - Get all users
- `create_user(name, email)` - Create a new user

### Posts Management
- `get_posts()` - Get all posts
- `create_post(title, content, author)` - Create a new post

### File Operations
- `read_file(path)` - Read a file from the filesystem
- `write_file(path, content)` - Write content to a file

## Key Concepts

### IPC Communication

The frontend communicates with the backend using Tauri's IPC (Inter-Process Communication):

```javascript
// Frontend (JavaScript)
const { invoke } = window.__TAURI__.tauri;
const result = await invoke('get_users');
```

```rust
// Backend (Rust)
#[tauri::command]
async fn get_users(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    // Implementation
}
```

### State Management

Application state is managed using Tauri's state management:

```rust
#[derive(Default)]
struct AppState {
    users: Mutex<HashMap<String, serde_json::Value>>,
    posts: Mutex<Vec<serde_json::Value>>,
}
```

### Plugin System

Tauri plugins provide additional functionality:

```rust
tauri::Builder::default()
    .plugin(tauri_plugin_shell::init())
    .plugin(tauri_plugin_fs::init())
    .plugin(tauri_plugin_dialog::init())
```

## Integration with Densha

This example shows how Densha's web framework concepts can be adapted to work within a Tauri desktop application:

1. **Page Routing**: Instead of server-side routing, pages are loaded dynamically via IPC
2. **API Routes**: API endpoints become IPC commands
3. **Static Assets**: Served through Tauri's asset handling
4. **Templates**: Rendered on the backend and sent to frontend

## Next Steps

This example can be extended with:

- Authentication and authorization
- Database integration (SQLite, PostgreSQL)
- Advanced UI components
- File upload/download functionality
- System tray integration
- Custom Tauri plugins

## Learn More

- [Densha Documentation](https://github.com/jun784/densha)
- [Tauri Documentation](https://tauri.app/)
- [Tauri IPC Guide](https://tauri.app/v1/guides/features/command)
