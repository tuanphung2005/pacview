use std::collections::HashMap;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use serde::Deserialize;

use crate::models::McpServer;

const CREATE_NO_WINDOW: u32 = 0x08000000;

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

    servers.sort_by_key(|a| a.name.to_lowercase());
    servers
}

fn validate_mcp_command(cmd: &str) -> (bool, String) {
    if cmd.is_empty() {
        return (false, "Command string is empty".to_string());
    }

    // Direct path check
    if cmd.contains('\\') || cmd.contains('/') {
        let path = Path::new(cmd);
        if path.exists() {
            return (true, "Executable exists on disk".to_string());
        } else {
            return (false, format!("File not found at specified path: {}", cmd));
        }
    }

    // Check system PATH with where.exe
    let output = Command::new("where.exe")
        .arg(cmd)
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if let Ok(out) = output {
        if out.status.success() {
            let found_paths = String::from_utf8_lossy(&out.stdout);
            let first_line = found_paths.lines().next().unwrap_or(cmd);
            return (true, format!("Found on PATH: {}", first_line));
        }
    }

    (false, format!("'{}' not found on system PATH", cmd))
}

fn parse_mcp_file(file_path: &Path, client_name: &str, out: &mut Vec<McpServer>) {
    let Ok(content) = fs::read_to_string(file_path) else { return };
    let Ok(root) = serde_json::from_str::<McpConfigRoot>(&content) else { return };

    let raw_map = root.mcp_servers.or(root.servers).unwrap_or_default();

    for (name, raw) in raw_map {
        let cmd = raw.command.unwrap_or_else(|| "stdio".to_string());
        let (is_ready, health_note) = validate_mcp_command(&cmd);

        out.push(McpServer {
            name,
            client: client_name.to_string(),
            command: cmd,
            args: raw.args.unwrap_or_default(),
            env: raw.env,
            config_path: file_path.to_string_lossy().to_string(),
            is_ready,
            health_note,
        });
    }
}

pub fn test_mcp_server(server: &McpServer) -> Result<String, String> {
    let mut cmd = Command::new("cmd");
    cmd.args(["/c", &server.command]);
    for arg in &server.args {
        cmd.arg(arg);
    }
    if let Some(envs) = &server.env {
        for (k, v) in envs {
            cmd.env(k, v);
        }
    }
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output().map_err(|e| format!("Failed to spawn process: {}", e))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    let mut result = String::new();
    result.push_str(&format!("Process exited with status: {}\n\n", output.status));
    if !stdout.trim().is_empty() {
        result.push_str(&format!("--- STDOUT ---\n{}\n", stdout.trim()));
    }
    if !stderr.trim().is_empty() {
        result.push_str(&format!("--- STDERR ---\n{}\n", stderr.trim()));
    }
    if stdout.trim().is_empty() && stderr.trim().is_empty() {
        result.push_str("(Process produced no stdout/stderr output)");
    }

    Ok(result)
}
