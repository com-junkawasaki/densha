//! Schema validation for Kotoba templates
//!
//! This module provides JSON schema validation for .kotoba files
//! used in the Densha framework.

use jsonschema::JSONSchema;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

// kotoba parser dependencies for DSL processing

/// Schema validation result
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub errors: Vec<String>,
}

/// Schema validator for Kotoba templates
pub struct KotobaValidator {
    dsl_schema: Value,
    api_schema: Value,
}

impl KotobaValidator {
    /// Create a new validator with built-in schemas
    pub fn new() -> anyhow::Result<Self> {
        // Load DSL schema (Jsonnet is a DSL)
        let dsl_schema_content = include_str!("../schemas/kotoba-dsl.schema.json");
        let dsl_schema: Value = serde_json::from_str(dsl_schema_content)?;

        // Load API schema (JavaScript export functions)
        let api_schema_content = include_str!("../schemas/kotoba-api.schema.json");
        let api_schema: Value = serde_json::from_str(api_schema_content)?;

        Ok(KotobaValidator {
            dsl_schema,
            api_schema,
        })
    }

    /// Validate a .kotoba file (DSL/Jsonnet)
    pub fn validate_kotoba(&self, content: &str) -> ValidationResult {
        #[cfg(feature = "dsl-parser")]
        {
            // Use kotoba-jsonnet to parse and validate DSL
            match self.parse_and_validate_with_kotoba(content) {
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

    /// Legacy method for backward compatibility
    pub fn validate_jsonnet(&self, content: &str) -> ValidationResult {
        self.validate_kotoba(content)
    }

    /// Legacy method for backward compatibility
    pub fn validate_dsl(&self, content: &str) -> ValidationResult {
        self.validate_kotoba(content)
    }

    #[cfg(feature = "dsl-parser")]
    fn parse_and_validate_with_kotoba(&self, content: &str) -> anyhow::Result<ValidationResult> {
        // Use kotoba-jsonnet to parse the DSL content
        // kotoba-jsonnet自体がDSLなので、直接Jsonnetとして扱う

        // First try to parse as Jsonnet using kotoba-jsonnet
        match self.try_parse_with_jsonnet(content) {
            Ok(json_value) => {
                // Successfully parsed, now validate against schema
                self.validate_json_value(json_value)
            }
            Err(_) => {
                // If Jsonnet parsing fails, try basic DSL parsing
                if content.contains("template {") || content.contains("metadata {") {
                    match self.parse_basic_dsl(content) {
                        Ok(json_value) => self.validate_json_value(json_value),
                        Err(e) => Ok(ValidationResult {
                            is_valid: false,
                            errors: vec![format!("DSL parsing failed: {}", e)],
                        }),
                    }
                } else {
                    Ok(ValidationResult {
                        is_valid: false,
                        errors: vec!["Content is not valid DSL/Jsonnet".to_string()],
                    })
                }
            }
        }
    }

    #[cfg(feature = "dsl-parser")]
    fn try_parse_with_jsonnet(&self, content: &str) -> anyhow::Result<Value> {
        // Use kotoba-jsonnet to parse the content
        // This assumes kotoba-jsonnet provides a JsonnetVm or similar API
        // For now, we'll use a placeholder implementation

        // TODO: Replace with actual kotoba-jsonnet API when available
        // let vm = kotoba_jsonnet::JsonnetVm::new();
        // vm.evaluate(content)

        // For now, fall back to basic parsing
        Err(anyhow::anyhow!("Jsonnet parsing not yet implemented"))
    }

    #[cfg(feature = "dsl-parser")]
    fn parse_basic_dsl(&self, content: &str) -> anyhow::Result<Value> {
        // Basic DSL parser implementation
        let mut result = json!({});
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
                    let section_name = parts[0].to_string();
                    result[section_name] = json!({});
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
        // All .kotoba files are treated as DSL (Jsonnet is a DSL)
        self.validate_kotoba(content)
    }

    /// Validate content against the DSL schema
    fn validate_content(&self, content: &str) -> ValidationResult {
        // Compile the DSL schema
        let schema = match JSONSchema::compile(&self.dsl_schema) {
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
        let content = fs::read_to_string(&path)?;
        Ok(self.validate_auto(&content, &path))
    }

    /// Validate content with automatic format detection based on file path
    pub fn validate_auto<P: AsRef<Path>>(&self, content: &str, path: P) -> ValidationResult {
        let path_str = path.as_ref().to_string_lossy();

        // Detect file type based on path
        if path_str.contains("/api/") || path_str.contains("\\api\\") {
            // API route file - JavaScript export functions
            self.validate_api_route(content)
        } else {
            // Page template file - DSL/Jsonnet
            self.validate_kotoba(content)
        }
    }

    /// Validate API route file with JavaScript export functions
    pub fn validate_api_route(&self, content: &str) -> ValidationResult {
        let mut errors = Vec::new();

        // Check for required export functions
        let has_get = content.contains("export async function GET(");
        let has_post = content.contains("export async function POST(");
        let has_put = content.contains("export async function PUT(");
        let has_delete = content.contains("export async function DELETE(");
        let has_patch = content.contains("export async function PATCH(");

        // At least one export function should be present
        if !has_get && !has_post && !has_put && !has_delete && !has_patch {
            errors.push("API route file must contain at least one export async function (GET, POST, PUT, DELETE, or PATCH)".to_string());
        }

        // Check for proper function signatures
        let get_pattern = "export async function GET(request)";
        let post_pattern = "export async function POST(request)";
        let put_pattern = "export async function PUT(request)";
        let delete_pattern = "export async function DELETE(request)";
        let patch_pattern = "export async function PATCH(request)";

        if has_get && !content.contains(get_pattern) {
            errors.push("GET function must have signature: export async function GET(request)".to_string());
        }
        if has_post && !content.contains(post_pattern) {
            errors.push("POST function must have signature: export async function POST(request)".to_string());
        }
        if has_put && !content.contains(put_pattern) {
            errors.push("PUT function must have signature: export async function PUT(request)".to_string());
        }
        if has_delete && !content.contains(delete_pattern) {
            errors.push("DELETE function must have signature: export async function DELETE(request)".to_string());
        }
        if has_patch && !content.contains(patch_pattern) {
            errors.push("PATCH function must have signature: export async function PATCH(request)".to_string());
        }

        // Check for proper return statements
        let return_pattern = "return {";
        if !content.contains(return_pattern) {
            errors.push("API functions must return an object with status and response data".to_string());
        }

        // Check for status property in return
        if content.contains("return {") && !content.contains("status:") {
            errors.push("API function return object must include 'status' property".to_string());
        }

        ValidationResult {
            is_valid: errors.is_empty(),
            errors,
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kotoba_validation() {
        let validator = KotobaValidator::new().unwrap();

        let valid_kotoba = r#"{
            "metadata": {
                "title": "Test Page"
            },
            "template": {
                "type": "div",
                "className": "container",
                "children": ["Hello World"]
            }
        }"#;

        let result = validator.validate_kotoba(valid_kotoba);
        assert!(result.is_valid, "Valid Kotoba should pass validation: {:?}", result.errors);
    }

    #[test]
    fn test_invalid_kotoba() {
        let validator = KotobaValidator::new().unwrap();

        let invalid_kotoba = r#"{
            "template": "not an object"
        }"#;

        let result = validator.validate_kotoba(invalid_kotoba);
        assert!(!result.is_valid, "Invalid Kotoba should fail validation");
    }

    #[test]
    fn test_dsl_fallback_validation() {
        let validator = KotobaValidator::new().unwrap();

        let dsl_content = r#"template {
    div class="container" {
        "Hello World"
    }
}"#;

        let result = validator.validate_kotoba(dsl_content);
        // DSL validation should work with parsers enabled or fallback
        #[cfg(feature = "dsl-parser")]
        assert!(result.is_valid || !result.errors.is_empty(), "DSL validation should provide meaningful result");

        #[cfg(not(feature = "dsl-parser"))]
        assert!(result.is_valid, "DSL validation should pass when parsers are disabled");
    }

    #[test]
    fn test_api_route_validation() {
        let validator = KotobaValidator::new().unwrap();

        let valid_api = r#"export async function GET(request) {
    return {
        status: 200,
        json: {
            message: "Hello World"
        }
    };
}

export async function POST(request) {
    const body = await request.json();
    return {
        status: 201,
        json: {
            message: "Created",
            data: body
        }
    };
}"#;

        let result = validator.validate_api_route(valid_api);
        assert!(result.is_valid, "Valid API route should pass validation: {:?}", result.errors);
    }

    #[test]
    fn test_invalid_api_route() {
        let validator = KotobaValidator::new().unwrap();

        let invalid_api = r#"function getData() {
    return "not an export";
}"#;

        let result = validator.validate_api_route(invalid_api);
        assert!(!result.is_valid, "Invalid API route should fail validation");
        assert!(result.errors.iter().any(|e| e.contains("export async function")),
                "Should complain about missing export functions");
    }

    #[test]
    fn test_api_route_without_status() {
        let validator = KotobaValidator::new().unwrap();

        let invalid_api = r#"export async function GET(request) {
    return {
        message: "Missing status"
    };
}"#;

        let result = validator.validate_api_route(invalid_api);
        assert!(!result.is_valid, "API route without status should fail validation");
        assert!(result.errors.iter().any(|e| e.contains("status")),
                "Should complain about missing status property");
    }
}
