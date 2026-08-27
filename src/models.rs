use std::collections::HashSet;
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
    pub latest_version: Option<String>,
    pub source: String,
    pub size_bytes: Option<u64>,
}

impl Package {
    pub fn is_outdated(&self) -> bool {
        if let Some(latest) = &self.latest_version {
            !latest.is_empty() && latest != &self.version && latest != "Unknown"
        } else {
            false
        }
    }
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
    #[serde(default)]
    pub is_ready: bool,
    #[serde(default)]
    pub health_note: String,
}

#[derive(Debug, Clone, Copy)]
pub struct DriveSpace {
    pub total_bytes: u64,
    pub free_bytes: u64,
}

impl DriveSpace {
    pub fn used_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.free_bytes)
    }

    pub fn used_ratio(&self) -> f32 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.used_bytes() as f32) / (self.total_bytes as f32)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Version,
    Manager,
    Size,
}

#[derive(Clone)]
pub enum ConfirmActionType {
    SingleUninstall { name: String, source: String, id: String, size_str: String },
    BatchUninstall { packages: Vec<(String, String, String, Option<u64>)>, total_size_str: String },
}

#[derive(Clone)]
pub struct ConfirmTarget {
    pub action: ConfirmActionType,
    pub dont_show_again: bool,
}

pub struct PackagesViewParams<'a> {
    pub packages: &'a [Package],
    pub filter_query: &'a str,
    pub disabled_sources: &'a HashSet<String>,
    pub show_only_outdated: bool,
    pub selected_ids: &'a HashSet<String>,
    pub sort_column: SortColumn,
    pub sort_ascending: bool,
    pub drive_space: Option<DriveSpace>,
}

pub enum PackageTabAction {
    Sort(SortColumn),
    ToggleSelect(String),
    SelectAll(Vec<String>),
    ClearSelection,
    RequestSingleUninstall { name: String, source: String, id: String, size_str: String },
    RequestUpdate { source: String, id: String },
    RequestBatchUninstall { pkgs: Vec<(String, String, String, Option<u64>)>, total_size_str: String },
}

#[derive(Default)]
pub struct SettingsFormState {
    pub new_manager_name: String,
    pub new_manager_list: String,
    pub new_manager_uninstall: String,
    pub new_skill_path: String,
    pub form_error: Option<String>,
}
