//! Development server with hot reload functionality

use crate::config::Config;
use crate::server::Server;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::sync::mpsc::channel;
use std::time::Duration;

/// Development server with file watching and hot reload
pub struct DevServer {
    config: Config,
    watcher: RecommendedWatcher,
}

impl DevServer {
    /// Create a new development server
    pub fn new(config: Config) -> Self {
        let (tx, rx) = channel();
        let mut watcher = RecommendedWatcher::new(tx, notify::Config::default())
            .expect("Failed to create file watcher");

        // Watch directories for changes
        for watch_dir in &config.dev.watch_dirs {
            if watch_dir.exists() {
                watcher.watch(watch_dir, RecursiveMode::Recursive)
                    .unwrap_or_else(|e| {
                        eprintln!("Warning: Failed to watch {}: {}", watch_dir.display(), e);
                    });
            }
        }

        Self { config, watcher }
    }

    /// Start the development server
    pub async fn start(mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("🔥 Development server starting...");
        println!("📁 Watching directories: {:?}", self.config.dev.watch_dirs);

        let server = Server::new(self.config.clone()).await?;
        let server_handle = tokio::spawn(async move {
            server.start().await
        });

        println!("✅ Server ready at http://{}:{}", self.config.server.host, self.config.server.port);

        // File watching loop
        loop {
            match self.watcher.recv() {
                Ok(event) => {
                    println!("📝 File changed: {:?}", event);
                    // In a real implementation, you'd trigger a rebuild/restart
                    // For now, just log the change
                }
                Err(e) => {
                    eprintln!("Watch error: {:?}", e);
                }
            }

            // Small delay to avoid rapid rebuilds
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        // This won't be reached in the current implementation
        // server_handle.await??;
        // Ok(())
    }
}

/// Auto-restart utilities for development
pub struct AutoRestarter {
    /// Command to restart
    restart_command: Vec<String>,
    /// Current process handle
    current_process: Option<tokio::process::Child>,
}

impl AutoRestarter {
    /// Create a new auto-restarter
    pub fn new(command: Vec<String>) -> Self {
        Self {
            restart_command: command,
            current_process: None,
        }
    }

    /// Start the initial process
    pub async fn start(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.restart().await
    }

    /// Restart the process
    pub async fn restart(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // Kill current process if running
        if let Some(mut process) = self.current_process.take() {
            process.kill().await?;
            process.wait().await?;
        }

        // Start new process
        let mut command = tokio::process::Command::new(&self.restart_command[0]);
        command.args(&self.restart_command[1..]);

        let child = command.spawn()?;
        self.current_process = Some(child);

        println!("🔄 Process restarted");
        Ok(())
    }

    /// Wait for the process to finish
    pub async fn wait(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(mut process) = self.current_process.take() {
            process.wait().await?;
        }
        Ok(())
    }
}

/// Development helpers
pub mod helpers {
    use std::path::Path;

    /// Check if a file change should trigger a rebuild
    pub fn should_trigger_rebuild(path: &Path) -> bool {
        let extensions = ["rs", "html", "css", "js", "ts", "json"];

        if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
            extensions.contains(&ext)
        } else {
            false
        }
    }

    /// Get file type for logging
    pub fn get_file_type(path: &Path) -> &'static str {
        match path.extension().and_then(|s| s.to_str()) {
            Some("rs") => "Rust source",
            Some("html") => "HTML template",
            Some("css") => "Stylesheet",
            Some("js") => "JavaScript",
            Some("ts") => "TypeScript",
            Some("json") => "JSON config",
            _ => "Unknown",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::helpers::*;

    #[test]
    fn test_should_trigger_rebuild() {
        assert!(should_trigger_rebuild(std::path::Path::new("main.rs")));
        assert!(should_trigger_rebuild(std::path::Path::new("style.css")));
        assert!(should_trigger_rebuild(std::path::Path::new("script.js")));
        assert!(!should_trigger_rebuild(std::path::Path::new("image.png")));
        assert!(!should_trigger_rebuild(std::path::Path::new("document.pdf")));
    }

    #[test]
    fn test_get_file_type() {
        assert_eq!(get_file_type(std::path::Path::new("main.rs")), "Rust source");
        assert_eq!(get_file_type(std::path::Path::new("style.css")), "Stylesheet");
        assert_eq!(get_file_type(std::path::Path::new("unknown.xyz")), "Unknown");
    }
}
