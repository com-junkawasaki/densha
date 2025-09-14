//! Kotoba Template Renderer
//!
//! This module handles rendering of Kotoba JSON templates to HTML.

use crate::error::DenshaError;
use crate::Result;
use serde_json::{Value, Map};
use std::collections::HashMap;

/// Kotoba template renderer
pub struct KotobaRenderer {
    layout_cache: HashMap<String, Value>,
}

impl KotobaRenderer {
    /// Create a new Kotoba renderer
    pub fn new() -> Self {
        Self {
            layout_cache: HashMap::new(),
        }
    }

    /// Render a Kotoba template to HTML
    pub fn render_template(&mut self, template_json: &Value, layout_json: Option<&Value>) -> Result<String> {
        // Extract metadata
        let empty_metadata = Map::new();
        let metadata = template_json.get("metadata")
            .and_then(|m| m.as_object())
            .unwrap_or(&empty_metadata);

        let title = metadata.get("title")
            .and_then(|t| t.as_str())
            .unwrap_or("Densha App");

        let description = metadata.get("description")
            .and_then(|d| d.as_str())
            .unwrap_or("");

        // Render the main template
        let template_html = self.render_template_object(template_json)?;

        // Handle layout
        let final_html = if let Some(layout) = layout_json {
            self.render_with_layout(&template_html, layout, title, description)?
        } else {
            self.render_without_layout(&template_html, title, description)
        };

        Ok(final_html)
    }

    /// Render template object to HTML
    fn render_template_object(&self, template: &Value) -> Result<String> {
        let template_obj = template.get("template")
            .and_then(|t| t.as_object())
            .ok_or_else(|| DenshaError::Template("Template must have a 'template' object".into()))?;

        self.render_element(template_obj)
    }

    /// Render a single element from the template structure
    fn render_element(&self, element: &Map<String, Value>) -> Result<String> {
        let element_type = element.get("type")
            .and_then(|t| t.as_str())
            .ok_or_else(|| DenshaError::Template("Element must have a 'type' field".into()))?;

        let mut html = format!("<{}", element_type);

        // Add attributes
        for (key, value) in element {
            if key == "type" || key == "children" || key == "component" {
                continue;
            }

            if let Some(str_value) = value.as_str() {
                html.push_str(&format!(" {}=\"{}\"", key, self.escape_html(str_value)));
            } else if let Some(num_value) = value.as_number() {
                html.push_str(&format!(" {}=\"{}\"", key, num_value));
            } else if let Some(bool_value) = value.as_bool() {
                if bool_value {
                    html.push_str(&format!(" {}", key));
                }
            }
        }

        html.push('>');

        // Add children
        if let Some(children) = element.get("children") {
            html.push_str(&self.render_children(children)?);
        }

        // Close tag (self-closing for certain elements)
        let self_closing = matches!(element_type, "input" | "img" | "br" | "hr" | "meta" | "link");
        if self_closing {
            html.push_str(" />");
        } else {
            html.push_str(&format!("</{}>", element_type));
        }

        Ok(html)
    }

    /// Render children of an element
    fn render_children(&self, children: &Value) -> Result<String> {
        let mut html = String::new();

        match children {
            Value::String(text) => {
                html.push_str(&self.escape_html(text));
            }
            Value::Array(child_array) => {
                for child in child_array {
                    match child {
                        Value::String(text) => {
                            html.push_str(&self.escape_html(text));
                        }
                        Value::Object(obj) => {
                            html.push_str(&self.render_element(obj)?);
                        }
                        _ => {
                            // Convert other types to string
                            html.push_str(&child.to_string());
                        }
                    }
                }
            }
            _ => {
                html.push_str(&children.to_string());
            }
        }

        Ok(html)
    }

    /// Render with layout
    fn render_with_layout(&mut self, content: &str, layout: &Value, title: &str, description: &str) -> Result<String> {
        let layout_obj = layout.get("template")
            .and_then(|t| t.as_object())
            .ok_or_else(|| DenshaError::Template("Layout must have a 'template' object".into()))?;

        // Replace {{{children}}} placeholder with actual content
        let layout_html = self.render_element(layout_obj)?;
        let final_html = layout_html
            .replace("{{{children}}}", content)
            .replace("{{{title}}}", title)
            .replace("{{{description}}}", description);

        Ok(final_html)
    }

    /// Render without layout
    fn render_without_layout(&self, content: &str, title: &str, description: &str) -> String {
        format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{}</title>
    <meta name="description" content="{}">
</head>
<body>
    {}
</body>
</html>"#,
            self.escape_html(title),
            self.escape_html(description),
            content
        )
    }

    /// Escape HTML special characters
    fn escape_html(&self, text: &str) -> String {
        text.replace("&", "&amp;")
            .replace("<", "&lt;")
            .replace(">", "&gt;")
            .replace("\"", "&quot;")
            .replace("'", "&#x27;")
    }

    /// Render a page from file path
    pub fn render_page_from_file(&mut self, page_path: &std::path::Path, layout_path: Option<&std::path::Path>) -> Result<String> {
        // Read page template
        let page_content = std::fs::read_to_string(page_path)
            .map_err(|e| DenshaError::Template(format!("Failed to read page file: {}", e)))?;

        let page_json: Value = serde_json::from_str(&page_content)
            .map_err(|e| DenshaError::Template(format!("Invalid JSON in page file: {}", e)))?;

        // Read layout if provided
        let layout_json_owned = if let Some(layout_path) = layout_path {
            let cache_key = layout_path.to_string_lossy().to_string();
            if !self.layout_cache.contains_key(&cache_key) {
                let layout_content = std::fs::read_to_string(layout_path)
                    .map_err(|e| DenshaError::Template(format!("Failed to read layout file: {}", e)))?;

                let layout: Value = serde_json::from_str(&layout_content)
                    .map_err(|e| DenshaError::Template(format!("Invalid JSON in layout file: {}", e)))?;

                self.layout_cache.insert(cache_key.clone(), layout);
            }
            // Clone the value to avoid borrowing issues
            self.layout_cache.get(&cache_key).cloned()
        } else {
            None
        };

        self.render_template(&page_json, layout_json_owned.as_ref())
    }
}
