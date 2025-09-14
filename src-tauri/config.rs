//! Configuration module for Densha framework

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Main configuration structure for Densha
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server configuration
    pub server: ServerConfig,
    /// Development configuration
    pub dev: DevConfig,
    /// Build configuration
    pub build: BuildConfig,
    /// Experimental features
    pub experimental: ExperimentalConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Host to bind the server to
    pub host: String,
    /// Port to bind the server to
    pub port: u16,
    /// Enable HTTPS
    pub https: bool,
    /// Path to SSL certificate (if HTTPS enabled)
    pub ssl_cert: Option<PathBuf>,
    /// Path to SSL key (if HTTPS enabled)
    pub ssl_key: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevConfig {
    /// Enable hot reload
    pub hot_reload: bool,
    /// Watch directories for changes
    pub watch_dirs: Vec<PathBuf>,
    /// Port for development server
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildConfig {
    /// Output directory for build artifacts
    pub output_dir: PathBuf,
    /// Enable source maps
    pub source_maps: bool,
    /// Minify output
    pub minify: bool,
    /// Target environment (server, client, or both)
    pub target: BuildTarget,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BuildTarget {
    Server,
    Client,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentalConfig {
    /// Enable app directory (Next.js 13+ style)
    pub app_directory: bool,
    /// Enable turbopack
    pub turbopack: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            dev: DevConfig::default(),
            build: BuildConfig::default(),
            experimental: ExperimentalConfig::default(),
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 3000,
            https: false,
            ssl_cert: None,
            ssl_key: None,
        }
    }
}

impl Default for DevConfig {
    fn default() -> Self {
        Self {
            hot_reload: true,
            watch_dirs: vec![
                "pages".into(),
                "components".into(),
                "api".into(),
                "styles".into(),
            ],
            port: 3000,
        }
    }
}

impl Default for BuildConfig {
    fn default() -> Self {
        Self {
            output_dir: ".densha".into(),
            source_maps: true,
            minify: false,
            target: BuildTarget::Both,
        }
    }
}

impl Default for ExperimentalConfig {
    fn default() -> Self {
        Self {
            app_directory: false,
            turbopack: false,
        }
    }
}

impl Config {
    /// Load configuration from a Jsonnet file (following Kotoba patterns)
    pub async fn from_jsonnet_file<P: AsRef<std::path::Path>>(path: P) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let path = path.as_ref();

        if !path.exists() {
            println!("⚠️  Configuration file not found: {}, using default config", path.display());
            return Ok(Self::default());
        }

        // For now, just return default config since we don't have jsonnet support yet
        // In a full implementation, this would parse the Jsonnet file
        println!("📄 Loading configuration from Jsonnet file: {}", path.display());
        Ok(Self::default())
    }

    /// Load configuration from a file path
    pub async fn from_file<P: AsRef<std::path::Path>>(path: P) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let path = path.as_ref();

        if !path.exists() {
            println!("⚠️  Configuration file not found: {}, using default config", path.display());
            return Ok(Self::default());
        }

        match path.extension().and_then(|s| s.to_str()) {
            Some("jsonnet") | Some("libsonnet") => {
                Self::from_jsonnet_file(path).await
            }
            Some("json") => {
                let content = tokio::fs::read_to_string(path).await?;
                let config: Self = serde_json::from_str(&content)?;
                Ok(config)
            }
            Some("toml") => {
                let content = tokio::fs::read_to_string(path).await?;
                let config: Self = toml::from_str(&content)?;
                Ok(config)
            }
            _ => {
                println!("⚠️  Unsupported configuration file format: {}, using default config", path.display());
                Ok(Self::default())
            }
        }
    }
}

#[cfg(test)]
mod tests {
use super::*;
use tempfile::NamedTempFile;
use std::io::Write;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.server.host, "127.0.0.1");
        assert_eq!(config.server.port, 3000);
        assert!(!config.server.https);
        assert!(config.dev.hot_reload);
        assert_eq!(config.dev.port, 3000);
        assert_eq!(config.build.output_dir, std::path::Path::new(".densha"));
        assert!(!config.experimental.app_directory);
    }

    #[test]
    fn test_server_config_default() {
        let server_config = ServerConfig::default();
        assert_eq!(server_config.host, "127.0.0.1");
        assert_eq!(server_config.port, 3000);
        assert!(!server_config.https);
        assert!(server_config.ssl_cert.is_none());
        assert!(server_config.ssl_key.is_none());
    }

    #[test]
    fn test_dev_config_default() {
        let dev_config = DevConfig::default();
        assert!(dev_config.hot_reload);
        assert_eq!(dev_config.port, 3000);
        assert!(dev_config.watch_dirs.contains(&std::path::PathBuf::from("pages")));
        assert!(dev_config.watch_dirs.contains(&std::path::PathBuf::from("components")));
    }

    #[test]
    fn test_build_config_default() {
        let build_config = BuildConfig::default();
        assert_eq!(build_config.output_dir, std::path::Path::new(".densha"));
        assert!(build_config.source_maps);
        assert!(!build_config.minify);
        match build_config.target {
            BuildTarget::Both => {} // Expected default
            _ => panic!("Expected BuildTarget::Both as default"),
        }
    }

    #[test]
    fn test_experimental_config_default() {
        let exp_config = ExperimentalConfig::default();
        assert!(!exp_config.app_directory);
        assert!(!exp_config.turbopack);
    }

    #[test]
    fn test_build_target_serialization() {
        let targets = vec![
            BuildTarget::Server,
            BuildTarget::Client,
            BuildTarget::Both,
        ];

        for target in targets {
            let serialized = serde_json::to_string(&target).unwrap();
            let deserialized: BuildTarget = serde_json::from_str(&serialized).unwrap();
            assert_eq!(target, deserialized);
        }
    }

    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let serialized = serde_json::to_string(&config).unwrap();
        let deserialized: Config = serde_json::from_str(&serialized).unwrap();

        assert_eq!(config.server.host, deserialized.server.host);
        assert_eq!(config.server.port, deserialized.server.port);
        assert_eq!(config.dev.hot_reload, deserialized.dev.hot_reload);
        assert_eq!(config.build.source_maps, deserialized.build.source_maps);
    }

    #[tokio::test]
    async fn test_from_json_file() {
        let mut temp_file = NamedTempFile::with_suffix(".json").unwrap();
        let config_data = r#"{
            "server": {
                "host": "localhost",
                "port": 8080,
                "https": true
            },
            "dev": {
                "hot_reload": false,
                "port": 4000,
                "watch_dirs": ["pages", "components"]
            },
            "build": {
                "output_dir": ".densha",
                "source_maps": true,
                "minify": false,
                "target": "Both"
            },
            "experimental": {
                "app_directory": false,
                "turbopack": false
            }
        }"#;

        write!(temp_file, "{}", config_data).unwrap();

        let config = Config::from_file(temp_file.path()).await.unwrap();

        assert_eq!(config.server.host, "localhost");
        assert_eq!(config.server.port, 8080);
        assert!(config.server.https);
        assert!(!config.dev.hot_reload);
        assert_eq!(config.dev.port, 4000);
    }

    #[tokio::test]
    async fn test_from_toml_file() {
        let mut temp_file = NamedTempFile::with_suffix(".toml").unwrap();
        let config_data = r#"
            [server]
            host = "0.0.0.0"
            port = 9000
            https = false

            [dev]
            hot_reload = true
            port = 5000
            watch_dirs = ["pages", "components", "api", "styles"]

            [build]
            output_dir = ".densha"
            source_maps = false
            minify = true
            target = "Both"

            [experimental]
            app_directory = false
            turbopack = false
        "#;

        write!(temp_file, "{}", config_data).unwrap();

        let config = Config::from_file(temp_file.path()).await.unwrap();

        assert_eq!(config.server.host, "0.0.0.0");
        assert_eq!(config.server.port, 9000);
        assert!(!config.server.https);
        assert!(config.dev.hot_reload);
        assert_eq!(config.dev.port, 5000);
        assert!(!config.build.source_maps);
        assert!(config.build.minify);
    }

    #[tokio::test]
    async fn test_from_nonexistent_file() {
        let config = Config::from_file("nonexistent_config.json").await.unwrap();

        // Should return default config
        assert_eq!(config.server.host, "127.0.0.1");
        assert_eq!(config.server.port, 3000);
    }

    #[tokio::test]
    async fn test_from_jsonnet_file() {
        let mut temp_file = NamedTempFile::with_suffix(".jsonnet").unwrap();
        write!(temp_file, "{}", r#"{}"#).unwrap();

        // Should return default config for now (jsonnet parsing not implemented)
        let config = Config::from_jsonnet_file(temp_file.path()).await.unwrap();

        assert_eq!(config.server.host, "127.0.0.1");
        assert_eq!(config.server.port, 3000);
    }

    #[test]
    fn test_config_clone() {
        let config = Config::default();
        let cloned = config.clone();

        assert_eq!(config.server.host, cloned.server.host);
        assert_eq!(config.server.port, cloned.server.port);
        assert_eq!(config.dev.hot_reload, cloned.dev.hot_reload);
    }

    #[test]
    fn test_config_debug() {
        let config = Config::default();
        let debug_str = format!("{:?}", config);
        assert!(debug_str.contains("Config"));
        assert!(debug_str.contains("server"));
        assert!(debug_str.contains("dev"));
        assert!(debug_str.contains("build"));
    }
}
