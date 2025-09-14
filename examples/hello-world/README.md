# Hello World Example - Densha Web Framework

This is a simple "Hello World" example demonstrating the basic usage of the Densha web framework with Kotoba templates.

## Features Demonstrated

- ✅ **File-based Routing**: Pages are created as `.kotoba` files in the `app/` directory
- ✅ **Kotoba Templates**: Modern templating system with component support
- ✅ **API Routes**: RESTful API endpoints created as Rust modules
- ✅ **Layout System**: Shared layouts with nested routing
- ✅ **Tailwind CSS**: Modern styling with utility-first CSS framework
- ✅ **Type Safety**: Full Rust type safety throughout the application

## Project Structure

```
examples/hello-world/
├── app/                    # Kotoba templates and layouts
│   ├── layout.kotoba         # Root layout template
│   ├── page.kotoba           # Homepage template
│   └── about/
│       └── page.kotoba       # About page template
├── api/                    # API routes (Rust modules)
│   └── hello.rs           # Hello API handler
├── public/                # Static assets
│   └── globals.css        # Global styles with Tailwind
└── README.md              # This file
```

## Getting Started

1. **Navigate to the example directory:**
   ```bash
   cd examples/hello-world
   ```

2. **Start the development server:**
   ```bash
   # From the project root
   cargo run --bin densha -- dev --dir examples/hello-world
   ```

3. **Open your browser:**
   Visit `http://127.0.0.1:3000` to see the application.

## Available Routes

### Pages
- `/` - Homepage with hero section and feature cards
- `/about` - About page demonstrating nested routing

### API Endpoints
- `GET /api/hello` - Basic hello message
- `GET /api/hello?name=YourName` - Personalized greeting
- `POST /api/hello` - Send JSON data
- `PUT /api/hello` - Update operation
- `DELETE /api/hello?id=123` - Delete operation

## Kotoba Template Features

This example showcases several Kotoba template features:

### 1. Layout System
```kotoba
// app/layout.kotoba
metadata {
    title "Hello World - Densha"
    styles ["/globals.css"]
}

template {
    html { ... {{{children}}} ... }
}
```

### 2. Component Directives
```kotoba
// Using built-in components
@button(label="Click me", variant="primary") {}
@card { content }
```

### 3. Dynamic Content
```kotoba
// Data binding
{{title}}
{{description}}

// Conditional rendering
@if(user.logged_in) {
    Welcome back!
}
```

### 4. Loops
```kotoba
@each(items as item) {
    <li>{{item.name}}</li>
}
```

## API Route Example

```rust
// api/hello.rs
use densha::ssr::{ApiHandler, PageComponent};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

pub struct HelloApiHandler;

#[async_trait]
impl ApiHandler for HelloApiHandler {
    async fn get(&self, params: &HashMap<String, String>) -> densha::Result<serde_json::Value> {
        let name = params.get("name").unwrap_or(&"World".to_string());
        Ok(serde_json::json!({
            "message": format!("Hello, {}!", name),
            "timestamp": chrono::Utc::now().to_rfc3339()
        }))
    }
}
```

## Testing the API

Try these curl commands:

```bash
# Basic GET request
curl http://127.0.0.1:3000/api/hello

# GET with query parameters
curl "http://127.0.0.1:3000/api/hello?name=Rust"

# POST request with JSON body
curl -X POST http://127.0.0.1:3000/api/hello \
  -H "Content-Type: application/json" \
  -d '{"name": "Rust", "message": "Hello from API"}'

# DELETE request
curl -X DELETE "http://127.0.0.1:3000/api/hello?id=123"
```

## Styling

This example uses Tailwind CSS for styling. The global styles are defined in `public/globals.css` and include:

- Utility-first CSS classes
- Custom components (`.btn`, `.card`, etc.)
- Responsive design utilities
- Custom animations
- Accessibility features

## Development Workflow

1. **Edit Templates**: Modify `.kotoba` files in the `app/` directory
2. **Update API**: Change Rust modules in the `api/` directory
3. **Style Changes**: Edit `public/globals.css` for styling
4. **Auto Reload**: The development server automatically reloads on changes

## Next Steps

After exploring this example, you can:

1. **Create More Pages**: Add new `.kotoba` files to the `app/` directory
2. **Build Complex APIs**: Extend the API handlers with more functionality
3. **Add Components**: Create reusable UI components
4. **Database Integration**: Add database connections and data fetching
5. **Authentication**: Implement user authentication and sessions
6. **Deployment**: Learn how to deploy Densha applications

## Learn More

- [Densha Documentation](../docs/README.md)
- [Kotoba Template Guide](../docs/kotoba-templates.md)
- [API Routes Guide](../docs/api-routes.md)
- [Styling Guide](../docs/styling.md)

---

Built with ❤️ using [Densha](https://github.com/jun784/densha) - A Next.js-like web framework for Rust.
