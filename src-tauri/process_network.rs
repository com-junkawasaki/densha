//! Process Network Manager for Densha
//!
//! Merkle DAGベースのプロセスネットワーク管理を実装します。

use crate::error::DenshaError;
use crate::Result;
use std::boxed::Box;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Process Network Node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessNode {
    pub id: String,
    pub name: String,
    pub node_type: String,
    pub description: String,
    pub hash: String,
    pub dependencies: Vec<String>,
    pub provides: Vec<String>,
    pub build_order: u32,
    pub status: String,
}

/// Process Network Edge
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessEdge {
    pub from: String,
    pub to: String,
    pub edge_type: String,
    pub weight: u32,
}

/// Process Network Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessNetwork {
    pub version: String,
    pub merkle_root: String,
    pub nodes: Vec<ProcessNode>,
    pub edges: Vec<ProcessEdge>,
    pub topological_order: Vec<String>,
    pub reverse_topological_order: Vec<String>,
    pub build_config: BuildConfig,
    pub merkle_dag: MerkleDagConfig,
}

/// Build Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildConfig {
    pub parallel_build: bool,
    pub cache_enabled: bool,
    pub incremental_build: bool,
    pub fail_fast: bool,
}

/// Merkle DAG Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerkleDagConfig {
    pub enabled: bool,
    pub consistency_check: bool,
    pub change_detection: bool,
    pub content_addressing: bool,
}

/// Process Network Manager
pub struct ProcessNetworkManager {
    network: Arc<RwLock<ProcessNetwork>>,
    node_cache: Arc<RwLock<HashMap<String, ProcessNode>>>,
    dependency_graph: Arc<RwLock<HashMap<String, HashSet<String>>>>,
    reverse_dependency_graph: Arc<RwLock<HashMap<String, HashSet<String>>>>,
}

impl ProcessNetworkManager {
    /// Create new Process Network Manager
    pub fn new(network: ProcessNetwork) -> Self {
        let mut node_cache = HashMap::new();
        let mut dependency_graph = HashMap::new();
        let mut reverse_dependency_graph = HashMap::new();

        // Build caches
        for node in &network.nodes {
            node_cache.insert(node.id.clone(), node.clone());

            let mut deps = HashSet::new();
            for dep in &node.dependencies {
                deps.insert(dep.clone());
                reverse_dependency_graph
                    .entry(dep.clone())
                    .or_insert_with(HashSet::new)
                    .insert(node.id.clone());
            }
            dependency_graph.insert(node.id.clone(), deps);
        }

        Self {
            network: Arc::new(RwLock::new(network)),
            node_cache: Arc::new(RwLock::new(node_cache)),
            dependency_graph: Arc::new(RwLock::new(dependency_graph)),
            reverse_dependency_graph: Arc::new(RwLock::new(reverse_dependency_graph)),
        }
    }

    /// Get topological build order
    pub async fn get_build_order(&self) -> Result<Vec<String>> {
        let network = self.network.read().await;
        Ok(network.topological_order.clone())
    }

    /// Get reverse topological order (for cleanup/teardown)
    pub async fn get_reverse_build_order(&self) -> Result<Vec<String>> {
        let network = self.network.read().await;
        Ok(network.reverse_topological_order.clone())
    }

    /// Get dependencies for a node
    pub async fn get_dependencies(&self, node_id: &str) -> Result<HashSet<String>> {
        let deps = self.dependency_graph.read().await;
        Ok(deps.get(node_id).cloned().unwrap_or_default())
    }

    /// Get nodes that depend on the given node
    pub async fn get_dependents(&self, node_id: &str) -> Result<HashSet<String>> {
        let deps = self.reverse_dependency_graph.read().await;
        Ok(deps.get(node_id).cloned().unwrap_or_default())
    }

    /// Get node by ID
    pub async fn get_node(&self, node_id: &str) -> Result<ProcessNode> {
        let cache = self.node_cache.read().await;
        Ok(cache.get(node_id)
            .cloned()
            .ok_or_else(|| Box::new(DenshaError::Config(format!("Node '{}' not found", node_id))) as Box<dyn std::error::Error + Send + Sync>)?)
    }

    /// Validate dependency graph (check for cycles)
    pub async fn validate_dependencies(&self) -> Result<()> {
        let network = self.network.read().await;

        // Simple cycle detection using DFS
        let mut visited = HashSet::new();
        let mut rec_stack = HashSet::new();

        for node in &network.nodes {
            if self.has_cycle(&node.id, &mut visited, &mut rec_stack).await? {
                return Err(Box::new(DenshaError::Config(format!("Cycle detected in dependency graph at node '{}'", node.id))));
            }
        }

        Ok(())
    }

    /// Check for cycles in dependency graph
    async fn has_cycle(
        &self,
        node_id: &str,
        visited: &mut HashSet<String>,
        rec_stack: &mut HashSet<String>,
    ) -> Result<bool> {
        if rec_stack.contains(node_id) {
            return Ok(true);
        }

        if visited.contains(node_id) {
            return Ok(false);
        }

        visited.insert(node_id.to_string());
        rec_stack.insert(node_id.to_string());

        let dependencies = self.get_dependencies(node_id).await?;
        for dep in dependencies.iter() {
            if Box::pin(self.has_cycle(dep, visited, rec_stack)).await? {
                return Ok(true);
            }
        }

        rec_stack.remove(node_id);
        Ok(false)
    }

    /// Update node hash (for Merkle DAG consistency)
    pub async fn update_node_hash(&self, node_id: &str, new_hash: String) -> Result<()> {
        let mut network = self.network.write().await;

        if let Some(node) = network.nodes.iter_mut().find(|n| n.id == node_id) {
            node.hash = new_hash;
            // TODO: Recalculate Merkle root
            Ok(())
        } else {
            Err(Box::new(DenshaError::Config(format!("Node '{}' not found", node_id))))
        }
    }

    /// Get nodes that need rebuilding based on dependency changes
    pub async fn get_nodes_to_rebuild(&self, changed_nodes: &[String]) -> Result<HashSet<String>> {
        let mut to_rebuild = HashSet::from_iter(changed_nodes.iter().cloned());

        for changed_node in changed_nodes {
            let dependents = self.get_dependents(changed_node).await?;
            to_rebuild.extend(dependents);
        }

        Ok(to_rebuild)
    }

    /// Get Merkle root
    pub async fn get_merkle_root(&self) -> Result<String> {
        let network = self.network.read().await;
        Ok(network.merkle_root.clone())
    }

    /// Check if content addressing is enabled
    pub async fn is_content_addressing_enabled(&self) -> Result<bool> {
        let network = self.network.read().await;
        Ok(network.merkle_dag.content_addressing)
    }
}

impl Default for ProcessNetworkManager {
    fn default() -> Self {
        let network = ProcessNetwork {
            version: "1.0.0".to_string(),
            merkle_root: "sha256:default".to_string(),
            nodes: vec![],
            edges: vec![],
            topological_order: vec![],
            reverse_topological_order: vec![],
            build_config: BuildConfig {
                parallel_build: true,
                cache_enabled: true,
                incremental_build: true,
                fail_fast: false,
            },
            merkle_dag: MerkleDagConfig {
                enabled: true,
                consistency_check: true,
                change_detection: true,
                content_addressing: true,
            },
        };

        Self::new(network)
    }
}

/// Load Process Network from densha.kotobas file
pub async fn load_from_kotobas_file<P: AsRef<std::path::Path>>(path: P) -> Result<ProcessNetworkManager> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| Box::new(DenshaError::Io(e)))?;

    let config: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| Box::new(DenshaError::Parse(format!("Failed to parse kotobas config: {}", e))))?;

    let process_network: ProcessNetwork = serde_json::from_value(
        config.get("process_network")
            .ok_or_else(|| Box::new(DenshaError::Config("process_network not found in config".to_string())))?
            .clone()
    ).map_err(|e| Box::new(DenshaError::Parse(format!("Failed to parse process_network: {}", e))))?;

    Ok(ProcessNetworkManager::new(process_network))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_process_network_creation() {
        let manager = ProcessNetworkManager::default();
        assert!(manager.get_build_order().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_cycle_detection() {
        let mut network = ProcessNetwork::default();
        network.nodes = vec![
            ProcessNode {
                id: "a".to_string(),
                name: "A".to_string(),
                node_type: "test".to_string(),
                description: "Test node A".to_string(),
                hash: "hash_a".to_string(),
                dependencies: vec!["b".to_string()],
                provides: vec![],
                build_order: 1,
                status: "active".to_string(),
            },
            ProcessNode {
                id: "b".to_string(),
                name: "B".to_string(),
                node_type: "test".to_string(),
                description: "Test node B".to_string(),
                hash: "hash_b".to_string(),
                dependencies: vec!["a".to_string()], // Cycle: a -> b -> a
                provides: vec![],
                build_order: 2,
                status: "active".to_string(),
            },
        ];

        let manager = ProcessNetworkManager::new(network);
        assert!(manager.validate_dependencies().await.is_err());
    }
}
