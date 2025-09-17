//! Error types for Densha framework

use std::fmt;

/// Main error type for Densha operations
#[derive(Debug)]
pub enum DenshaError {
    /// IO-related errors
    Io(std::io::Error),
    /// HTTP-related errors
    Http(hyper::Error),
    /// Template rendering errors
    Template(String),
    /// Routing errors
    Routing(String),
    /// Configuration errors
    Config(String),
    /// Build errors
    Build(String),
    /// Runtime errors
    Runtime(String),
}

impl fmt::Display for DenshaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DenshaError::Io(err) => write!(f, "IO error: {}", err),
            DenshaError::Http(err) => write!(f, "HTTP error: {}", err),
            DenshaError::Template(msg) => write!(f, "Template error: {}", msg),
            DenshaError::Routing(msg) => write!(f, "Routing error: {}", msg),
            DenshaError::Config(msg) => write!(f, "Configuration error: {}", msg),
            DenshaError::Build(msg) => write!(f, "Build error: {}", msg),
            DenshaError::Runtime(msg) => write!(f, "Runtime error: {}", msg),
        }
    }
}

impl std::error::Error for DenshaError {}

impl From<std::io::Error> for DenshaError {
    fn from(err: std::io::Error) -> Self {
        DenshaError::Io(err)
    }
}

impl From<hyper::Error> for DenshaError {
    fn from(err: hyper::Error) -> Self {
        DenshaError::Http(err)
    }
}

impl From<serde_json::Error> for DenshaError {
    fn from(err: serde_json::Error) -> Self {
        DenshaError::Runtime(format!("JSON error: {}", err))
    }
}

impl From<handlebars::TemplateError> for DenshaError {
    fn from(err: handlebars::TemplateError) -> Self {
        DenshaError::Template(format!("Handlebars template error: {}", err))
    }
}

impl From<handlebars::RenderError> for DenshaError {
    fn from(err: handlebars::RenderError) -> Self {
        DenshaError::Template(format!("Handlebars render error: {}", err))
    }
}

impl From<&str> for DenshaError {
    fn from(err: &str) -> Self {
        DenshaError::Runtime(err.to_string())
    }
}

impl From<String> for DenshaError {
    fn from(err: String) -> Self {
        DenshaError::Runtime(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[test]
    fn test_display_io_error() {
        let io_error = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let densha_error = DenshaError::Io(io_error);
        let display = format!("{}", densha_error);
        assert!(display.contains("IO error"));
        assert!(display.contains("file not found"));
    }

    #[test]
    fn test_display_template_error() {
        let densha_error = DenshaError::Template("template syntax error".to_string());
        let display = format!("{}", densha_error);
        assert_eq!(display, "Template error: template syntax error");
    }

    #[test]
    fn test_display_routing_error() {
        let densha_error = DenshaError::Routing("route not found".to_string());
        let display = format!("{}", densha_error);
        assert_eq!(display, "Routing error: route not found");
    }

    #[test]
    fn test_display_config_error() {
        let densha_error = DenshaError::Config("invalid config".to_string());
        let display = format!("{}", densha_error);
        assert_eq!(display, "Configuration error: invalid config");
    }

    #[test]
    fn test_display_build_error() {
        let densha_error = DenshaError::Build("compilation failed".to_string());
        let display = format!("{}", densha_error);
        assert_eq!(display, "Build error: compilation failed");
    }

    #[test]
    fn test_display_runtime_error() {
        let densha_error = DenshaError::Runtime("null pointer".to_string());
        let display = format!("{}", densha_error);
        assert_eq!(display, "Runtime error: null pointer");
    }

    #[test]
    fn test_debug_format() {
        let densha_error = DenshaError::Template("test".to_string());
        let debug = format!("{:?}", densha_error);
        assert!(debug.contains("Template"));
        assert!(debug.contains("test"));
    }

    #[test]
    fn test_from_io_error() {
        let io_error = io::Error::new(io::ErrorKind::PermissionDenied, "permission denied");
        let densha_error: DenshaError = io_error.into();
        match densha_error {
            DenshaError::Io(_) => {} // Expected
            _ => panic!("Expected Io variant"),
        }
    }


    #[test]
    fn test_error_trait() {
        use std::error::Error;
        let densha_error = DenshaError::Template("test error".to_string());

        // Test that it implements std::error::Error
        let _source: Option<&(dyn Error + 'static)> = densha_error.source();

        // Test cause method (deprecated but still available)
        let _cause: Option<&dyn Error> = densha_error.cause();
    }

    #[test]
    fn test_error_variants_coverage() {
        // Test all error variants to ensure complete coverage
        let _io_error = DenshaError::Io(io::Error::new(io::ErrorKind::Other, "io test"));
        // Note: HTTP error testing skipped due to hyper::Error creation complexity
        let _template_error = DenshaError::Template("template test".to_string());
        let _routing_error = DenshaError::Routing("routing test".to_string());
        let _config_error = DenshaError::Config("config test".to_string());
        let _build_error = DenshaError::Build("build test".to_string());
        let _runtime_error = DenshaError::Runtime("runtime test".to_string());
    }

    #[test]
    fn test_display_formatting() {
        // Test that Display formatting works correctly for all variants
        let errors = vec![
            DenshaError::Template("template".to_string()),
            DenshaError::Routing("routing".to_string()),
            DenshaError::Config("config".to_string()),
            DenshaError::Build("build".to_string()),
            DenshaError::Runtime("runtime".to_string()),
        ];

        for error in errors {
            let display_str = format!("{}", error);
            assert!(!display_str.is_empty());
            assert!(display_str.contains("error"));
        }
    }
}
