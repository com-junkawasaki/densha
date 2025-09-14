//! Hello API Route Example
//!
//! This demonstrates how to create API routes in Densha.
//! API routes are created as Rust modules that can handle different HTTP methods.

use densha::ssr::{ApiHandler, PageComponent};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
pub struct HelloResponse {
    pub message: String,
    pub timestamp: String,
    pub method: String,
    pub user_agent: Option<String>,
    pub query_params: HashMap<String, String>,
}

#[derive(Serialize, Deserialize)]
pub struct HelloRequest {
    pub name: Option<String>,
    pub message: Option<String>,
}

pub struct HelloApiHandler;

#[async_trait]
impl ApiHandler for HelloApiHandler {
    async fn get(&self, params: &HashMap<String, String>) -> densha::Result<serde_json::Value> {
        let name = params.get("name").unwrap_or(&"World".to_string());

        let response = HelloResponse {
            message: format!("Hello, {}! 👋", name),
            timestamp: chrono::Utc::now().to_rfc3339(),
            method: "GET".to_string(),
            user_agent: None, // Would be populated from request headers
            query_params: params.clone(),
        };

        Ok(serde_json::to_value(response)?)
    }

    async fn post(&self, params: &HashMap<String, String>, body: serde_json::Value) -> densha::Result<serde_json::Value> {
        // Parse the request body
        let request: Result<HelloRequest, _> = serde_json::from_value(body.clone());

        let (name, custom_message) = match request {
            Ok(req) => (
                req.name.unwrap_or_else(|| "World".to_string()),
                req.message
            ),
            Err(_) => ("World".to_string(), None)
        };

        let message = if let Some(custom) = custom_message {
            format!("{} - {}", custom, name)
        } else {
            format!("Hello, {}! 👋", name)
        };

        let response = serde_json::json!({
            "message": message,
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "method": "POST",
            "received_body": body,
            "query_params": params
        });

        Ok(response)
    }

    async fn put(&self, params: &HashMap<String, String>, body: serde_json::Value) -> densha::Result<serde_json::Value> {
        let response = serde_json::json!({
            "message": "PUT request received",
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "method": "PUT",
            "body": body,
            "params": params
        });

        Ok(response)
    }

    async fn delete(&self, params: &HashMap<String, String>) -> densha::Result<serde_json::Value> {
        let id = params.get("id").unwrap_or(&"unknown".to_string());

        let response = serde_json::json!({
            "message": format!("Deleted item: {}", id),
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "method": "DELETE",
            "params": params
        });

        Ok(response)
    }
}

/// Example usage documentation
pub fn api_documentation() {
    println!("Hello API Route Documentation:");
    println!("=============================");
    println!("");
    println!("GET /api/hello");
    println!("  - Basic hello message");
    println!("  - Query params: ?name=YourName");
    println!("");
    println!("POST /api/hello");
    println!("  - Send JSON body with custom message");
    println!("  - Body: {{\"name\": \"YourName\", \"message\": \"Custom message\"}}");
    println!("");
    println!("PUT /api/hello");
    println!("  - Update operation example");
    println!("");
    println!("DELETE /api/hello?id=123");
    println!("  - Delete operation example");
    println!("");
    println!("Example curl commands:");
    println!("  curl http://localhost:3000/api/hello");
    println!("  curl http://localhost:3000/api/hello?name=Rust");
    println!("  curl -X POST http://localhost:3000/api/hello -H 'Content-Type: application/json' -d '{\"name\":\"Rust\",\"message\":\"Hello from API\"}'");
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

        assert!(response.message.contains("Test"));
        assert_eq!(response.method, "GET");
        assert!(response.timestamp.len() > 0);
    }

    #[tokio::test]
    async fn test_hello_api_post() {
        let handler = HelloApiHandler;
        let params = HashMap::new();
        let body = serde_json::json!({"name": "Test", "message": "Hello"});

        let result = handler.post(&params, body).await.unwrap();

        assert!(result["message"].as_str().unwrap().contains("Hello"));
        assert_eq!(result["method"], "POST");
    }

    #[tokio::test]
    async fn test_hello_api_delete() {
        let handler = HelloApiHandler;
        let mut params = HashMap::new();
        params.insert("id".to_string(), "123".to_string());

        let result = handler.delete(&params).await.unwrap();

        assert!(result["message"].as_str().unwrap().contains("123"));
        assert_eq!(result["method"], "DELETE");
    }
}
