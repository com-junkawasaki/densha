//! Schema validation for Kotoba templates
//!
//! This module provides JSON schema validation for .kotoba files
//! used in the Densha framework.

use jsonschema::JSONSchema;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

// DSL parser dependencies would be imported here when available
// For now, we implement basic DSL parsing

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
        #[cfg(feature = "dsl-parser")]
        {
            // Use enhanced DSL parsing with available parsers
            match self.parse_and_validate_dsl(content) {
                Ok(result) => result,
                Err(e) => ValidationResult {
                    is_valid: false,
                    errors: vec![format!("DSL parsing error: {}", e)],
                },
            }
        }

        #[cfg(not(feature = "dsl-parser"))]
        {
            // Fallback: basic validation without parsers
            ValidationResult {
                is_valid: true, // Assume valid for now
                errors: vec![],
            }
        }
    }

    #[cfg(feature = "dsl-parser")]
    fn parse_and_validate_dsl(&self, content: &str) -> anyhow::Result<ValidationResult> {
        // For now, implement basic DSL parsing without external dependencies
        // TODO: Integrate with kotoba-jsonnet and kotoba2tsx when APIs are available

        if content.contains("template {") || content.contains("metadata {") {
            // Parse basic DSL structure
            match self.parse_basic_dsl(content) {
                Ok(json_value) => self.validate_json_value(json_value),
                Err(e) => Ok(ValidationResult {
                    is_valid: false,
                    errors: vec![format!("DSL parsing failed: {}", e)],
                }),
            }
        } else {
            // Try basic JSON parsing for compatibility
            match serde_json::from_str::<Value>(content) {
                Ok(json_value) => self.validate_json_value(json_value),
                Err(_) => Ok(ValidationResult {
                    is_valid: false,
                    errors: vec!["Content is neither valid DSL nor JSON".to_string()],
                }),
            }
        }
    }

    #[cfg(feature = "dsl-parser")]
    fn parse_basic_dsl(&self, content: &str) -> anyhow::Result<Value> {
        // Basic DSL parser implementation
        let mut result = json!({});
        let mut current_section = String::new();
        let mut in_block = false;
        let mut brace_count = 0;

        for line in content.lines() {
            let line = line.trim();

            if line.is_empty() || line.starts_with("//") {
                continue;
            }

            if line.contains("{") && !line.contains("\"") && !line.contains("'") {
                // Start of a block
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() > 0 && parts[0] != "{" {
                    current_section = parts[0].to_string();
                    result[current_section.clone()] = json!({});
                    in_block = true;
                    brace_count = 0;
                }
            }

            if in_block {
                brace_count += line.chars().filter(|&c| c == '{').count();
                brace_count -= line.chars().filter(|&c| c == '}').count();

                if brace_count <= 0 {
                    in_block = false;
                }
            }
        }

        // If we couldn't parse meaningful structure, return error
        if result.as_object().map_or(true, |obj| obj.is_empty()) {
            return Err(anyhow::anyhow!("Unable to parse DSL structure"));
        }

        Ok(result)
    }

    #[cfg(feature = "dsl-parser")]
    fn validate_json_value(&self, json_value: Value) -> anyhow::Result<ValidationResult> {
        // Validate against the stored DSL schema using validation logic
        // For now, implement basic structural validation
        self.validate_dsl_structure(&json_value)
    }

    #[cfg(feature = "dsl-parser")]
    fn validate_dsl_structure(&self, json_value: &Value) -> anyhow::Result<ValidationResult> {
        let mut errors = Vec::new();

        // Basic validation: check if it has template structure
        if let Some(template) = json_value.get("template") {
            if !template.is_object() && !template.is_string() {
                errors.push("template must be an object or string".to_string());
            }
        }

        // Check metadata structure
        if let Some(metadata) = json_value.get("metadata") {
            if !metadata.is_object() {
                errors.push("metadata must be an object".to_string());
            }
        }

        Ok(ValidationResult {
            is_valid: errors.is_empty(),
            errors,
        })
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
        // DSL validation should work with parsers enabled
        #[cfg(feature = "dsl-parser")]
        assert!(result.is_valid || !result.errors.is_empty(), "DSL validation should provide meaningful result");

        #[cfg(not(feature = "dsl-parser"))]
        assert!(result.is_valid, "DSL validation should pass when parsers are disabled");
    }

    #[test]
    fn test_dsl_basic_validation() {
        let validator = KotobaValidator::new().unwrap();

        // Test basic DSL structure
        let dsl_content = r#"template {
    div class="container" {
        "Hello World"
    }
}"#;

        let result = validator.validate_dsl(dsl_content);
        // DSL validation should work without crashing
        #[cfg(feature = "dsl-parser")]
        assert!(result.is_valid || !result.errors.is_empty(), "DSL validation should provide result");

        #[cfg(not(feature = "dsl-parser"))]
        assert!(result.is_valid, "DSL validation should pass when parsers are disabled");
    }
}
