//! MCP session management

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::mcp::types::SessionInfo;

pub type SessionStore = Arc<RwLock<HashMap<String, SessionInfo>>>;

/// Create a new session store
pub fn create_session_store() -> SessionStore {
    Arc::new(RwLock::new(HashMap::new()))
}