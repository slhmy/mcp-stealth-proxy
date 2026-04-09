//! MCP protocol constants and helpers

pub const PROTOCOL_VERSION: &str = "2024-11-05";

/// MCP method names
pub mod methods {
    pub const INITIALIZE: &str = "initialize";
    pub const LIST_TOOLS: &str = "tools/list";
    pub const CALL_TOOL: &str = "tools/call";
    pub const LIST_RESOURCES: &str = "resources/list";
    pub const READ_RESOURCE: &str = "resources/read";
    pub const LIST_PROMPTS: &str = "prompts/list";
    pub const GET_PROMPT: &str = "prompts/get";
}

/// MCP capability flags
pub mod capabilities {
    pub const TOOLS: &str = "tools";
    pub const RESOURCES: &str = "resources";
    pub const PROMPTS: &str = "prompts";
}