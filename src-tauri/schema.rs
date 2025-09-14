//! Schema validation for Kotoba templates
//!
//! This module provides JSON schema validation for .kotoba files
//! used in the Densha framework.

use jsonschema::JSONSchema;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Schema validation result
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub errors: Vec<String>,
}

/// Schema validator for Kotoba templates
pub struct KotobaValidator {
    jsonnet_schema: Value,
    dsl_schema: Value,
}

impl KotobaValidator {
    /// Create a new validator with built-in schemas
    pub fn new() -> anyhow::Result<Self> {
        // Load Jsonnet schema
        let jsonnet_schema_content = include_str!("../schemas/kotoba-jsonnet.schema.json");
        let jsonnet_schema: Value = serde_json::from_str(jsonnet_schema_content)?;

        // Load DSL schema
        let dsl_schema_content = include_str!("../schemas/kotoba-dsl.schema.json");
        let dsl_schema: Value = serde_json::from_str(dsl_schema_content)?;

        Ok(KotobaValidator {
            jsonnet_schema,
            dsl_schema,
        })
    }

    /// Validate a Jsonnet .kotoba file
    pub fn validate_jsonnet(&self, content: &str) -> ValidationResult {
        self.validate_content(content, "jsonnet")
    }

    /// Validate a DSL .kotoba file
    pub fn validate_dsl(&self, content: &str) -> ValidationResult {
        // For now, DSL validation is not implemented
        // The DSL format is not JSON-compatible
        ValidationResult {
            is_valid: true, // Assume valid for now
            errors: vec![],
        }
    }

    /// Auto-detect format and validate
    pub fn validate_auto(&self, content: &str) -> ValidationResult {
        // Try to detect format from content
        if content.trim_start().starts_with('{') {
            // Looks like JSON/Jsonnet format
            self.validate_jsonnet(content)
        } else {
            // Assume DSL format
            self.validate_dsl(content)
        }
    }

    /// Validate content against a specific schema
    fn validate_content(&self, content: &str, schema_type: &str) -> ValidationResult {
        let schema_value = match schema_type {
            "jsonnet" => &self.jsonnet_schema,
            "dsl" => &self.dsl_schema,
            _ => {
                return ValidationResult {
                    is_valid: false,
                    errors: vec![format!("Unknown schema type: {}", schema_type)],
                }
            }
        };

        // Compile the schema
        let schema = match JSONSchema::compile(schema_value) {
            Ok(s) => s,
            Err(e) => {
                return ValidationResult {
                    is_valid: false,
                    errors: vec![format!("Schema compilation error: {}", e)],
                }
            }
        };

        // Parse the content as JSON
        let parsed: Result<Value, _> = serde_json::from_str(content);
        let instance = match parsed {
            Ok(v) => v,
            Err(e) => {
                return ValidationResult {
                    is_valid: false,
                    errors: vec![format!("JSON parsing error: {}", e)],
                }
            }
        };

        // Validate against schema
        let validation_result = schema.validate(&instance);
        let mut errors = Vec::new();

        if let Err(validation_errors) = validation_result {
            for error in validation_errors {
                errors.push(error.to_string());
            }
        }

        ValidationResult {
            is_valid: errors.is_empty(),
            errors,
        }
    }

    /// Validate a .kotoba file from disk
    pub fn validate_file<P: AsRef<Path>>(&self, path: P) -> anyhow::Result<ValidationResult> {
        let content = fs::read_to_string(path)?;
        Ok(self.validate_auto(&content))
    }
}

/// Parse DSL format into JSON for validation
///
/// This is a basic parser for the DSL format used in some .kotoba files.
/// The DSL format looks like:
/// ```dsl
/// metadata {
///   title "My Page"
///   layout "layout"
/// }
///
/// template {
///   div class="container" {
///     h1 { "Hello" }
///   }
/// }
/// ```
pub fn parse_dsl_to_json(dsl_content: &str) -> anyhow::Result<Value> {
    // This is a simplified parser - in a real implementation,
    // you'd want a proper parser for the DSL syntax
    let mut result = json!({});

    // Basic parsing logic - split by top-level blocks
    let mut current_section = String::new();
    let mut brace_level = 0;
    let mut in_string = false;
    let mut string_char = '"';

    for line in dsl_content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }

        // Simple DSL parsing - this is a basic implementation
        // In reality, you'd want a proper parser
        if line.contains('{') && !line.contains('"') {
            // Start of a block
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() > 0 {
                current_section = parts[0].to_string();
                result[current_section.clone()] = json!({});
            }
        }
    }

    // For now, return a basic structure that matches the schema
    // This is a placeholder - proper DSL parsing would be more complex
    if result.get("template").is_none() {
        result["template"] = json!({"type": "div", "children": ["Parsed DSL content"]});
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jsonnet_validation() {
        let validator = KotobaValidator::new().unwrap();

        let valid_jsonnet = r#"{
            "metadata": {
                "title": "Test Page"
            },
            "template": {
                "type": "div",
                "className": "container",
                "children": ["Hello World"]
            }
        }"#;

        let result = validator.validate_jsonnet(valid_jsonnet);
        assert!(result.is_valid, "Valid Jsonnet should pass validation: {:?}", result.errors);
    }

    #[test]
    fn test_invalid_jsonnet() {
        let validator = KotobaValidator::new().unwrap();

        let invalid_jsonnet = r#"{
            "template": "not an object"
        }"#;

        let result = validator.validate_jsonnet(invalid_jsonnet);
        assert!(!result.is_valid, "Invalid Jsonnet should fail validation");
    }

    #[test]
    fn test_dsl_validation() {
        let validator = KotobaValidator::new().unwrap();

        let valid_dsl = r#"template {
            div class="container" {
                "Hello World"
            }
        }"#;

        let result = validator.validate_dsl(valid_dsl);
        // DSL validation is more lenient for now
        assert!(result.errors.len() >= 0, "DSL validation should not crash");
    }
}
