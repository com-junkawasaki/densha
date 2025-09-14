# Densha 🚀

A Next.js-like web application framework built with Rust, designed for developers who want to build modern web applications using familiar patterns but with the performance and reliability of Rust.

## Features

✨ **File-based Routing** - Create pages and API routes with simple file structure
🎨 **Component-based Architecture** - Write components in Kotoba syntax
⚡ **Fast Development** - Hot reload and instant feedback
🔧 **Full-stack Ready** - Handle both frontend and backend in one place
📦 **Zero Configuration** - Get started immediately with sensible defaults
🖥️ **Tauri Integration** - Build desktop applications with the same codebase

## Quick Start

### Web Application

```bash
# Install Densha CLI
cargo install densha

# Create a new project
densha init my-app

# Start development server
cd my-app
densha dev
```

### Desktop Application (Tauri)

```bash
# Install Tauri CLI
npm install -g @tauri-apps/cli

# Create a new Tauri project
cargo install densha
densha init my-desktop-app --template tauri

# Start development
cd my-desktop-app
cargo tauri dev

# Build for production
cargo tauri build
```

## Project Structure

```
my-app/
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
export default function Home() {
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
}
```

## Creating API Routes

Define serverless functions in the `api/` directory:

```javascript
// api/hello/route.kotoba
export async function GET(request) {
    return {
        status: 200,
        json: {
            message: "Hello from Densha API!",
            timestamp: new Date().toISOString()
        }
    };
}

export async function POST(request) {
    const body = await request.json();

    return {
        status: 201,
        json: {
            message: "Data received!",
            data: body
        }
    };
}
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

## Templates

Densha comes with several project templates:

- **`default`** - Basic setup to get you started
- **`blog`** - Blog functionality with dynamic routing
- **`api`** - API-focused project with documentation
- **`fullstack`** - Complete application with pages and API routes
- **`tauri`** - Desktop application template with Tauri integration

```bash
# Create a blog project
densha init --template blog my-blog

# Create an API project
densha init --template api my-api

# Create a desktop application
densha init --template tauri my-desktop-app
```

## Tauri Integration

Densha can be integrated with [Tauri v2](https://tauri.app/) to build desktop applications. This allows you to:

- **Reuse your Densha code** for both web and desktop applications
- **Access native system APIs** through Tauri's plugins
- **Build performant desktop apps** with Rust backend
- **Maintain a single codebase** for multiple platforms

### Tauri Project Structure

```
my-tauri-app/
├── src-tauri/              # Rust backend (Tauri application)
│   ├── src/
│   │   └── main.rs        # Tauri main application
│   └── tauri.conf.json    # Tauri configuration
├── src/                   # Frontend (HTML/CSS/JS)
│   ├── index.html
│   ├── styles.css
│   └── app.js
├── app/                   # Densha pages
├── api/                   # Densha API routes
└── public/                # Static assets
```

### IPC Communication

Tauri uses IPC (Inter-Process Communication) to connect your web frontend with the Rust backend:

```javascript
// Frontend (JavaScript)
const { invoke } = window.__TAURI__.tauri;
const users = await invoke('get_users');
```

```rust
// Backend (Rust)
#[tauri::command]
async fn get_users() -> Result<Vec<User>, String> {
    // Your implementation
    Ok(users)
}
```

### Example Usage

See the complete Tauri integration example in [`examples/tauri-integration/`](examples/tauri-integration/) for a working implementation including:

- User management system
- Posts/blog functionality
- File system operations
- IPC communication patterns
- State management

### Running Tauri Apps

```bash
# Development mode with hot reload
cargo tauri dev

# Build for production
cargo tauri build

# Build for specific platforms
cargo tauri build --target x86_64-apple-darwin  # macOS
cargo tauri build --target x86_64-pc-windows-msvc  # Windows
cargo tauri build --target x86_64-unknown-linux-gnu  # Linux
```

## Architecture

Densha is built on top of:

- **Hyper** - Fast HTTP server (web mode)
- **Tokio** - Async runtime
- **Handlebars** - Template rendering
- **Serde** - Serialization
- **Tower** - Middleware framework (web mode)
- **Tauri v2** - Desktop application framework (desktop mode)

### Web Mode Architecture

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Browser       │◄──►│   Hyper Server  │◄──►│   Densha Core   │
│                 │    │   (HTTP/1.1)   │    │   (Kotoba)      │
└─────────────────┘    └─────────────────┘    └─────────────────┘
```

### Desktop Mode Architecture

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   WebView       │◄──►│   Tauri Runtime │◄──►│   Densha Core   │
│   (HTML/CSS/JS) │    │   (IPC/Rust)   │    │   (Kotoba)      │
└─────────────────┘    └─────────────────┘    └─────────────────┘
```

## Contributing

We welcome contributions! Please see our [Contributing Guide](CONTRIBUTING.md) for details.

## License

Licensed under the MIT License ([LICENSE](LICENSE)).

## Support

- 📖 [Documentation](https://densha.dev/docs)
- 💬 [Discord Community](https://discord.gg/densha)
- 🐛 [Issue Tracker](https://github.com/jun784/densha/issues)

---

Built with ❤️ using [Rust](https://www.rust-lang.org/)
