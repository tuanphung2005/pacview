use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomManager {
    pub name: String,
    pub list_cmd: String,
    pub uninstall_cmd: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub confirm_uninstall: bool,
    #[serde(default)]
    pub custom_managers: Vec<CustomManager>,
    #[serde(default)]
    pub custom_skill_paths: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            confirm_uninstall: true,
            custom_managers: Vec::new(),
            custom_skill_paths: Vec::new(),
        }
    }
}

fn config_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let mut path = PathBuf::from(appdata);
        path.push("PacView");
        let _ = fs::create_dir_all(&path);
        path.push("config.json");
        path
    } else {
        PathBuf::from("pacview_config.json")
    }
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<AppConfig>(&content) {
            return cfg;
        }
    }
    let default_cfg = AppConfig::default();
    save_config(&default_cfg);
    default_cfg
}

pub fn save_config(cfg: &AppConfig) {
    let path = config_path();
    if let Ok(content) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(path, content);
    }
}
