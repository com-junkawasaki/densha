# Densha Examples

This directory contains example applications demonstrating various features of the Densha web framework.

## Available Examples

### 🚀 [Hello World](./hello-world/)
A simple "Hello World" example demonstrating:
- File-based routing with Kotoba templates
- API routes with Rust handlers
- Layout system and nested pages
- Tailwind CSS styling
- Component directives

**Quick Start:**
```bash
cd hello-world
# Run from project root
cargo run --bin densha -- dev --dir examples/hello-world
```

### 🖥️ [Tauri Integration](./tauri-integration/)
A complete desktop application example demonstrating:
- Densha + Tauri v2 integration
- IPC communication between frontend and backend
- State management with shared data
- File system access via Tauri plugins
- Real-time updates and dynamic content
- Modern web UI with responsive design

**Quick Start:**
```bash
cd tauri-integration
# Run the standalone Tauri application
cargo tauri dev
```

**Features Demonstrated:**
- Desktop application architecture
- Frontend-backend communication patterns
- Plugin system integration
- State persistence and management
- Cross-platform desktop deployment

### 📚 More Examples Coming Soon...

We're planning to add more comprehensive examples including:
- **Blog Application**: Full-stack blog with database integration
- **E-commerce Store**: Shopping cart and payment integration
- **Real-time Chat**: WebSocket implementation
- **Admin Dashboard**: Data visualization and management
- **API Gateway**: Microservices architecture

## Running Examples

Each example can be run independently using the Densha CLI:

```bash
# General syntax
cargo run --bin densha -- dev --dir examples/example-name

# Specific examples
cargo run --bin densha -- dev --dir examples/hello-world
```

## Example Structure

All examples follow a consistent structure:

```
example-name/
├── app/                    # Kotoba templates and layouts
│   ├── layout.kotoba         # Root layout template
│   ├── page.kotoba           # Homepage template
│   └── feature/
│       └── page.kotoba       # Feature-specific pages
├── api/                    # API routes (Rust modules)
│   └── endpoint.rs        # API handlers
├── public/                # Static assets
│   ├── globals.css        # Global styles
│   └── assets/            # Images, fonts, etc.
├── README.md              # Example documentation
└── Cargo.toml             # Dependencies (if needed)
```

## Contributing Examples

We welcome contributions of new examples! Here's how to contribute:

1. **Create a new directory** under `examples/`
2. **Follow the standard structure** outlined above
3. **Include comprehensive documentation** in README.md
4. **Add tests** for API routes and components
5. **Ensure cross-platform compatibility**

### Example Contribution Checklist

- [ ] Clear, descriptive name
- [ ] Comprehensive README with setup instructions
- [ ] Well-documented code with comments
- [ ] Error handling and edge cases
- [ ] Responsive design
- [ ] Accessibility considerations
- [ ] Performance optimizations

## Learning Path

We recommend exploring examples in this order:

1. **hello-world** - Basic concepts and setup
2. **[Coming Soon]** Advanced examples for specific use cases

## Support

- 📖 [Documentation](../../docs/README.md)
- 🐛 [Issue Tracker](../../issues)
- 💬 [Discussions](../../discussions)
- 📧 [Email Support](mailto:support@example.com)

## License

All examples are licensed under the same license as the main Densha framework.

---

Built with ❤️ by the Densha community.
