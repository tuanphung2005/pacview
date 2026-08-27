use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use serde::Deserialize;
use winreg::enums::*;
use winreg::RegKey;

use crate::config::CustomManager;
use crate::models::{DriveSpace, Package};

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[link(name = "kernel32")]
extern "system" {
    fn GetDiskFreeSpaceExW(
        lpDirectoryName: *const u16,
        lpFreeBytesAvailableToCaller: *mut u64,
        lpTotalNumberOfBytes: *mut u64,
        lpTotalNumberOfFreeBytes: *mut u64,
    ) -> i32;
}

pub fn get_system_drive_space() -> Option<DriveSpace> {
    let root_path: Vec<u16> = OsStr::new("C:\\\0").encode_wide().collect();
    let mut free_avail: u64 = 0;
    let mut total: u64 = 0;
    let mut free_total: u64 = 0;

    let res = unsafe {
        GetDiskFreeSpaceExW(
            root_path.as_ptr(),
            &mut free_avail,
            &mut total,
            &mut free_total,
        )
    };

    if res != 0 && total > 0 {
        Some(DriveSpace {
            total_bytes: total,
            free_bytes: free_total,
        })
    } else {
        None
    }
}

pub fn format_size(size_bytes: Option<u64>) -> String {
    match size_bytes {
        Some(bytes) => {
            if bytes >= 1024 * 1024 * 1024 {
                format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
            } else if bytes >= 1024 * 1024 {
                format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
            } else if bytes >= 1024 {
                format!("{:.0} KB", bytes as f64 / 1024.0)
            } else {
                format!("{} B", bytes)
            }
        }
        None => "—".to_string(),
    }
}

pub fn dir_size<P: AsRef<Path>>(path: P) -> u64 {
    let mut total = 0;
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    total += meta.len();
                } else if meta.is_dir() {
                    total += dir_size(entry.path());
                }
            }
        }
    }
    total
}

/// Query registry uninstall entries to match Winget / Windows app sizes
fn get_registry_sizes() -> HashMap<String, u64> {
    let mut map = HashMap::new();
    let roots = [
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
    ];

    for (hive, subkey_path) in roots {
        let root = RegKey::predef(hive);
        if let Ok(uninstall_key) = root.open_subkey_with_flags(subkey_path, KEY_READ) {
            for subkey_name in uninstall_key.enum_keys().flatten() {
                if let Ok(app_key) = uninstall_key.open_subkey_with_flags(&subkey_name, KEY_READ) {
                    let display_name: String = app_key.get_value("DisplayName").unwrap_or_default();
                    if display_name.is_empty() {
                        continue;
                    }

                    if let Ok(size_kb) = app_key.get_value::<u32, _>("EstimatedSize") {
                        let bytes = (size_kb as u64) * 1024;
                        if bytes > 0 {
                            map.insert(display_name.to_lowercase(), bytes);
                            map.insert(subkey_name.to_lowercase(), bytes);
                            continue;
                        }
                    }

                    let install_loc: String = app_key.get_value("InstallLocation").unwrap_or_default();
                    if !install_loc.is_empty() {
                        let path = Path::new(&install_loc);
                        if path.exists() && path.is_dir() {
                            let bytes = dir_size(path);
                            if bytes > 0 {
                                map.insert(display_name.to_lowercase(), bytes);
                                map.insert(subkey_name.to_lowercase(), bytes);
                            }
                        }
                    }
                }
            }
        }
    }
    map
}

pub fn list_winget() -> Vec<Package> {
    let reg_sizes = get_registry_sizes();
    let mut packages = Vec::new();
    let output = Command::new("winget")
        .args(["list", "--accept-source-agreements"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut data_started = false;
        for line in stdout.lines() {
            let line = line.trim();
            if line.starts_with("---") {
                data_started = true;
                continue;
            }
            if data_started && !line.is_empty() {
                let parts: Vec<&str> = line.split("  ").filter(|s| !s.trim().is_empty()).collect();
                if parts.len() >= 3 {
                    let name = parts[0].trim().to_string();
                    let id = parts[1].trim().to_string();
                    let version = parts[2].trim().to_string();

                    // If winget outputs Available version column (e.g. len >= 4 and not just "winget")
                    let latest_version = if parts.len() >= 4 && parts[3] != "winget" && parts[3] != "msstore" {
                        Some(parts[3].trim().to_string())
                    } else {
                        None
                    };

                    let name_lower = name.to_lowercase();
                    let id_lower = id.to_lowercase();
                    
                    let size_bytes = reg_sizes.get(&name_lower)
                        .or_else(|| reg_sizes.get(&id_lower))
                        .copied();

                    packages.push(Package {
                        name,
                        id,
                        version,
                        latest_version,
                        source: "Winget".to_string(),
                        size_bytes,
                    });
                }
            }
        }
    }
    packages
}

pub fn uninstall_winget(id: &str) -> Result<(), String> {
    let status = Command::new("winget")
        .args(["uninstall", "--id", id, "--silent", "--accept-source-agreements"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
    
    if status.success() { Ok(()) } else { Err("Failed to uninstall via Winget".into()) }
}

pub fn update_winget(id: &str) -> Result<(), String> {
    let status = Command::new("winget")
        .args(["upgrade", "--id", id, "--silent", "--accept-source-agreements"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() { Ok(()) } else { Err("Failed to update via Winget".into()) }
}

#[derive(Deserialize)]
struct NpmList {
    dependencies: Option<std::collections::HashMap<String, NpmDep>>,
}
#[derive(Deserialize)]
struct NpmDep {
    version: Option<String>,
}

#[derive(Deserialize)]
struct NpmOutdatedItem {
    current: Option<String>,
    latest: Option<String>,
}

fn get_npm_root() -> Option<PathBuf> {
    let output = Command::new("cmd")
        .args(["/c", "npm root -g"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !stdout.is_empty() {
        let p = PathBuf::from(stdout);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn get_npm_outdated() -> HashMap<String, String> {
    let mut map = HashMap::new();
    let output = Command::new("cmd")
        .args(["/c", "npm outdated -g --json"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(parsed) = serde_json::from_str::<HashMap<String, NpmOutdatedItem>>(&stdout) {
            for (pkg, item) in parsed {
                if let Some(latest) = item.latest {
                    if let Some(current) = item.current {
                        if latest != current {
                            map.insert(pkg, latest);
                        }
                    }
                }
            }
        }
    }
    map
}

pub fn list_npm() -> Vec<Package> {
    let mut packages = Vec::new();
    let npm_root = get_npm_root();
    let outdated = get_npm_outdated();

    let output = Command::new("cmd")
        .args(["/c", "npm ls -g --depth=0 --json"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(parsed) = serde_json::from_str::<NpmList>(&stdout) {
            if let Some(deps) = parsed.dependencies {
                for (name, dep) in deps {
                    let mut size_bytes = None;
                    if let Some(root) = &npm_root {
                        let pkg_dir = root.join(&name);
                        if pkg_dir.exists() {
                            let sz = dir_size(&pkg_dir);
                            if sz > 0 {
                                size_bytes = Some(sz);
                            }
                        }
                    }

                    let latest_version = outdated.get(&name).cloned();

                    packages.push(Package {
                        name: name.clone(),
                        id: name,
                        version: dep.version.unwrap_or_default(),
                        latest_version,
                        source: "NPM".to_string(),
                        size_bytes,
                    });
                }
            }
        }
    }
    packages
}

pub fn uninstall_npm(id: &str) -> Result<(), String> {
    let status = Command::new("cmd")
        .args(["/c", &format!("npm uninstall -g {}", id)])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
        
    if status.success() { Ok(()) } else { Err("Failed to uninstall via NPM".into()) }
}

pub fn update_npm(id: &str) -> Result<(), String> {
    let status = Command::new("cmd")
        .args(["/c", &format!("npm install -g {}@latest", id)])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() { Ok(()) } else { Err("Failed to update via NPM".into()) }
}

#[derive(Deserialize)]
struct PipPackage {
    name: String,
    version: String,
}

pub fn list_pip() -> Vec<Package> {
    let mut packages = Vec::new();
    let output = Command::new("cmd")
        .args(["/c", "pip list --format=json"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(parsed) = serde_json::from_str::<Vec<PipPackage>>(&stdout) {
            for pkg in parsed {
                packages.push(Package {
                    name: pkg.name.clone(),
                    id: pkg.name,
                    version: pkg.version,
                    latest_version: None,
                    source: "Pip".to_string(),
                    size_bytes: None,
                });
            }
        }
    }
    packages
}

pub fn uninstall_pip(id: &str) -> Result<(), String> {
    let status = Command::new("cmd")
        .args(["/c", &format!("pip uninstall -y {}", id)])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
        
    if status.success() { Ok(()) } else { Err("Failed to uninstall via Pip".into()) }
}

pub fn update_pip(id: &str) -> Result<(), String> {
    let status = Command::new("cmd")
        .args(["/c", &format!("pip install --upgrade {}", id)])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() { Ok(()) } else { Err("Failed to update via Pip".into()) }
}

fn get_choco_outdated() -> HashMap<String, String> {
    let mut map = HashMap::new();
    let output = Command::new("cmd")
        .args(["/c", "choco outdated --limit-output"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() >= 3 {
                let name = parts[0].trim().to_string();
                let latest = parts[2].trim().to_string();
                map.insert(name, latest);
            }
        }
    }
    map
}

pub fn list_choco() -> Vec<Package> {
    let mut packages = Vec::new();
    let choco_lib = Path::new(r"C:\ProgramData\chocolatey\lib");
    let outdated = get_choco_outdated();

    let output = Command::new("cmd")
        .args(["/c", "choco list --local-only --limit-output"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let line = line.trim();
            if line.is_empty() { continue; }
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() == 2 {
                let name = parts[0].to_string();
                let version = parts[1].to_string();

                let mut size_bytes = None;
                if choco_lib.exists() {
                    let pkg_dir = choco_lib.join(&name);
                    if pkg_dir.exists() {
                        let sz = dir_size(&pkg_dir);
                        if sz > 0 {
                            size_bytes = Some(sz);
                        }
                    }
                }

                let latest_version = outdated.get(&name).cloned();

                packages.push(Package {
                    name: name.clone(),
                    id: name,
                    version,
                    latest_version,
                    source: "Choco".to_string(),
                    size_bytes,
                });
            }
        }
    }
    packages
}

pub fn uninstall_choco(id: &str) -> Result<(), String> {
    let status = Command::new("cmd")
        .args(["/c", &format!("choco uninstall -y {}", id)])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
        
    if status.success() { Ok(()) } else { Err("Failed to uninstall via Choco".into()) }
}

pub fn update_choco(id: &str) -> Result<(), String> {
    let status = Command::new("cmd")
        .args(["/c", &format!("choco upgrade -y {}", id)])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() { Ok(()) } else { Err("Failed to update via Choco".into()) }
}

fn get_bun_global_modules() -> Option<PathBuf> {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let path = PathBuf::from(profile).join(".bun").join("install").join("global").join("node_modules");
        if path.exists() {
            return Some(path);
        }
    }
    None
}

pub fn list_bun() -> Vec<Package> {
    let mut packages = Vec::new();
    let bun_dir = get_bun_global_modules();

    let output = Command::new("cmd")
        .args(["/c", "bun pm ls -g"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let line = line.trim();
            if line.contains("── ") {
                if let Some(pkg_str) = line.split("── ").last() {
                    if let Some(last_at) = pkg_str.rfind('@') {
                        if last_at > 0 {
                            let name = &pkg_str[0..last_at];
                            let version = &pkg_str[last_at + 1..];

                            let mut size_bytes = None;
                            if let Some(dir) = &bun_dir {
                                let pkg_path = dir.join(name);
                                if pkg_path.exists() {
                                    let sz = dir_size(&pkg_path);
                                    if sz > 0 {
                                        size_bytes = Some(sz);
                                    }
                                }
                            }

                            packages.push(Package {
                                name: name.to_string(),
                                id: name.to_string(),
                                version: version.to_string(),
                                latest_version: None,
                                source: "Bun".to_string(),
                                size_bytes,
                            });
                        }
                    }
                }
            }
        }
    }
    packages
}

pub fn uninstall_bun(id: &str) -> Result<(), String> {
    let status = Command::new("cmd")
        .args(["/c", &format!("bun rm -g {}", id)])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
        
    if status.success() { Ok(()) } else { Err("Failed to uninstall via Bun".into()) }
}

pub fn update_bun(id: &str) -> Result<(), String> {
    let status = Command::new("cmd")
        .args(["/c", &format!("bun add -g {}@latest", id)])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() { Ok(()) } else { Err("Failed to update via Bun".into()) }
}

pub fn list_custom(custom: &CustomManager) -> Vec<Package> {
    let mut packages = Vec::new();
    let output = Command::new("cmd")
        .args(["/c", &custom.list_cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with('-') {
                continue;
            }

            if line.contains('|') {
                let parts: Vec<&str> = line.split('|').collect();
                if parts.len() >= 2 {
                    packages.push(Package {
                        name: parts[0].trim().to_string(),
                        id: parts[0].trim().to_string(),
                        version: parts[1].trim().to_string(),
                        latest_version: None,
                        source: custom.name.clone(),
                        size_bytes: None,
                    });
                    continue;
                }
            }

            let parts: Vec<&str> = line.split_whitespace().collect();
            if !parts.is_empty() {
                let raw_name = parts[0].trim_end_matches(':');
                let raw_version = if parts.len() > 1 {
                    parts[1].trim_matches(|c| c == '(' || c == ')' || c == ':' || c == 'v')
                } else {
                    ""
                };
                packages.push(Package {
                    name: raw_name.to_string(),
                    id: raw_name.to_string(),
                    version: raw_version.to_string(),
                    latest_version: None,
                    source: custom.name.clone(),
                    size_bytes: None,
                });
            }
        }
    }
    packages
}

pub fn uninstall_custom(custom: &CustomManager, id: &str) -> Result<(), String> {
    let cmd_str = custom.uninstall_cmd
        .replace("{id}", id)
        .replace("{name}", id);

    let status = Command::new("cmd")
        .args(["/c", &cmd_str])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("Failed to uninstall via {}", custom.name))
    }
}

pub fn scan_all_local(custom_managers: &[CustomManager]) -> Vec<Package> {
    let mut all = Vec::new();
    all.extend(list_winget());
    all.extend(list_npm());
    all.extend(list_pip());
    all.extend(list_choco());
    all.extend(list_bun());

    for custom in custom_managers {
        if custom.enabled {
            all.extend(list_custom(custom));
        }
    }

    all.sort_by_key(|a| a.name.to_lowercase());
    all
}

pub fn uninstall(source: &str, id: &str, custom_managers: &[CustomManager]) -> Result<(), String> {
    match source {
        "Winget" => uninstall_winget(id),
        "NPM" => uninstall_npm(id),
        "Pip" => uninstall_pip(id),
        "Choco" => uninstall_choco(id),
        "Bun" => uninstall_bun(id),
        other => {
            if let Some(custom) = custom_managers.iter().find(|m| m.name == other) {
                uninstall_custom(custom, id)
            } else {
                Err(format!("Unknown package manager: {}", other))
            }
        }
    }
}

pub fn update(source: &str, id: &str) -> Result<(), String> {
    match source {
        "Winget" => update_winget(id),
        "NPM" => update_npm(id),
        "Pip" => update_pip(id),
        "Choco" => update_choco(id),
        "Bun" => update_bun(id),
        other => Err(format!("Automatic update not supported for {}", other)),
    }
}
