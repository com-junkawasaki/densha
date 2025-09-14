//! API route example for Densha
//!
//! This demonstrates how to create API routes in Densha.
//! In a real application, this would be a Rust module that gets compiled.

use densha::ssr::{ApiHandler, PageComponent};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
pub struct HelloResponse {
    pub message: String,
    pub timestamp: String,
    pub user_agent: Option<String>,
}

pub struct HelloApiHandler;

#[async_trait]
impl ApiHandler for HelloApiHandler {
    async fn get(&self, params: &HashMap<String, String>) -> densha::Result<serde_json::Value> {
        let name = params.get("name").unwrap_or(&"World".to_string());

        let response = HelloResponse {
            message: format!("Hello, {}!", name),
            timestamp: chrono::Utc::now().to_rfc3339(),
            user_agent: None, // Would be populated from request headers
        };

        Ok(serde_json::to_value(response)?)
    }

    async fn post(&self, params: &HashMap<String, String>, body: serde_json::Value) -> densha::Result<serde_json::Value> {
        let greeting = body.get("greeting")
            .and_then(|v| v.as_str())
            .unwrap_or("Hello");

        let response = serde_json::json!({
            "received": body,
            "echo": format!("{} from Densha API!", greeting),
            "method": "POST"
        });

        Ok(response)
    }
}

/// Example of how this would be used in the main application
pub fn example_usage() {
    // In the real framework, this would be automatically discovered
    // and instantiated based on the file structure

    println!("API Route: /api/hello");
    println!("Methods: GET, POST");
    println!("Example: GET /api/hello?name=Rust");
    println!("Example: POST /api/hello with body {{\"greeting\": \"Hi\"}}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_hello_api_get() {
        let handler = HelloApiHandler;
        let mut params = HashMap::new();
        params.insert("name".to_string(), "Test".to_string());

        let result = handler.get(&params).await.unwrap();
        let response: HelloResponse = serde_json::from_value(result).unwrap();

        assert_eq!(response.message, "Hello, Test!");
        assert!(response.timestamp.len() > 0);
    }

    #[tokio::test]
    async fn test_hello_api_post() {
        let handler = HelloApiHandler;
        let params = HashMap::new();
        let body = serde_json::json!({"greeting": "Hey"});

        let result = handler.post(&params, body).await.unwrap();

        assert_eq!(result["echo"], "Hey from Densha API!");
        assert_eq!(result["method"], "POST");
    }
}
