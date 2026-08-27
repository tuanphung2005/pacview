use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use serde::Deserialize;

use crate::models::McpServer;

#[derive(Deserialize)]
struct McpConfigRoot {
    #[serde(rename = "mcpServers", default)]
    mcp_servers: Option<HashMap<String, McpRawServer>>,
    #[serde(default)]
    servers: Option<HashMap<String, McpRawServer>>,
}

#[derive(Deserialize)]
struct McpRawServer {
    command: Option<String>,
    args: Option<Vec<String>>,
    env: Option<HashMap<String, String>>,
}

pub fn scan_all_mcp_servers(custom_paths: &[String]) -> Vec<McpServer> {
    let mut servers = Vec::new();
    let user_profile = std::env::var("USERPROFILE").unwrap_or_default();
    let app_data = std::env::var("APPDATA").unwrap_or_default();

    let candidates: Vec<(&str, PathBuf)> = vec![
        ("Gemini / Antigravity", PathBuf::from(&user_profile).join(".gemini").join("antigravity").join("mcp_config.json")),
        ("Gemini / Antigravity", PathBuf::from(&user_profile).join(".gemini").join("antigravity").join("mcp.json")),
        ("Gemini / Antigravity", PathBuf::from(&user_profile).join(".gemini").join("config").join("mcp_config.json")),
        ("Claude Desktop", PathBuf::from(&app_data).join("Claude").join("claude_desktop_config.json")),
        ("Claude Code", PathBuf::from(&user_profile).join(".claude").join("mcp.json")),
        ("Cursor", PathBuf::from(&user_profile).join(".cursor").join("mcp.json")),
        ("Windsurf", PathBuf::from(&user_profile).join(".codeium").join("windsurf").join("mcp_config.json")),
        ("Windsurf", PathBuf::from(&user_profile).join(".windsurf").join("mcp.json")),
        ("VSCode (Cline)", PathBuf::from(&app_data).join("Code").join("User").join("globalStorage").join("saoudrizwan.claude-dev").join("settings").join("cline_mcp_settings.json")),
        ("VSCode (Roo Code)", PathBuf::from(&app_data).join("Code").join("User").join("globalStorage").join("rooveterinaryinc.roo-cline").join("settings").join("cline_mcp_settings.json")),
        ("OpenCode", PathBuf::from(&user_profile).join(".opencode").join("mcp.json")),
    ];

    for (client_name, file_path) in candidates {
        if file_path.exists() && file_path.is_file() {
            parse_mcp_file(&file_path, client_name, &mut servers);
        }
    }

    for custom_str in custom_paths {
        let p = PathBuf::from(custom_str);
        if p.exists() && p.is_file() {
            parse_mcp_file(&p, "Custom Client", &mut servers);
        }
    }

    servers.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    servers
}

fn parse_mcp_file(file_path: &Path, client_name: &str, out: &mut Vec<McpServer>) {
    let Ok(content) = fs::read_to_string(file_path) else { return };
    let Ok(root) = serde_json::from_str::<McpConfigRoot>(&content) else { return };

    let raw_map = root.mcp_servers.or(root.servers).unwrap_or_default();

    for (name, raw) in raw_map {
        out.push(McpServer {
            name,
            client: client_name.to_string(),
            command: raw.command.unwrap_or_else(|| "stdio".to_string()),
            args: raw.args.unwrap_or_default(),
            env: raw.env,
            config_path: file_path.to_string_lossy().to_string(),
        });
    }
}
