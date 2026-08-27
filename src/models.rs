use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppTab {
    Packages,
    AiSkills,
    McpServers,
}

#[derive(Debug, Clone)]
pub struct Package {
    pub name: String,
    pub id: String,
    pub version: String,
    pub source: String,
    pub size_bytes: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct AiSkill {
    pub name: String,
    pub provider: String,
    pub description: String,
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServer {
    pub name: String,
    pub client: String,
    pub command: String,
    pub args: Vec<String>,
    pub env: Option<std::collections::HashMap<String, String>>,
    pub config_path: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Version,
    Manager,
    Size,
}

#[derive(Clone)]
pub struct ConfirmTarget {
    pub name: String,
    pub source: String,
    pub id: String,
    pub size_str: String,
    pub dont_show_again: bool,
}
