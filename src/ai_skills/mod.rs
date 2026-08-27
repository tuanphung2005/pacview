use std::fs;
use std::path::{Path, PathBuf};

use crate::managers::dir_size;
use crate::models::AiSkill;

pub fn scan_all_skills(custom_paths: &[String]) -> Vec<AiSkill> {
    let mut skills = Vec::new();
    let user_profile = std::env::var("USERPROFILE").unwrap_or_default();
    let app_data = std::env::var("APPDATA").unwrap_or_default();

    let standard_roots: Vec<(&str, PathBuf)> = vec![
        ("Gemini / Antigravity", PathBuf::from(&user_profile).join(".gemini").join("antigravity").join("builtin").join("skills")),
        ("Gemini / Antigravity", PathBuf::from(&user_profile).join(".gemini").join("antigravity").join("skills")),
        ("Gemini / Antigravity", PathBuf::from(&user_profile).join(".gemini").join("skills")),
        ("Claude", PathBuf::from(&user_profile).join(".claude").join("skills")),
        ("Claude", PathBuf::from(&app_data).join("Claude").join("skills")),
        ("Agents Ecosystem", PathBuf::from(&user_profile).join(".agents").join("skills")),
        ("OpenAI Codex", PathBuf::from(&user_profile).join(".codex").join("skills")),
        ("OpenCode", PathBuf::from(&user_profile).join(".opencode").join("skills")),
        ("Kimi", PathBuf::from(&user_profile).join(".kimi").join("skills")),
        ("Kimi", PathBuf::from(&app_data).join("Kimi").join("skills")),
        ("Grok", PathBuf::from(&user_profile).join(".grok").join("skills")),
        ("Grok", PathBuf::from(&app_data).join("Grok").join("skills")),
        ("Copilot", PathBuf::from(&user_profile).join(".copilot").join("skills")),
    ];

    for (provider, root_path) in standard_roots {
        if root_path.exists() && root_path.is_dir() {
            scan_skill_directory(&root_path, provider, &mut skills);
        }
    }

    for custom_str in custom_paths {
        let p = PathBuf::from(custom_str);
        if p.exists() && p.is_dir() {
            scan_skill_directory(&p, "Custom", &mut skills);
        }
    }

    skills.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    skills
}

fn scan_skill_directory(dir: &Path, provider: &str, out: &mut Vec<AiSkill>) {
    let Ok(entries) = fs::read_dir(dir) else { return };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let folder_name = entry.file_name().to_string_lossy().to_string();
        if folder_name.starts_with('.') {
            continue;
        }

        let skill_md = path.join("SKILL.md");
        let (name, description) = if skill_md.exists() {
            parse_skill_md(&skill_md, &folder_name)
        } else {
            (folder_name.clone(), "No description provided (folder only)".to_string())
        };

        let size_bytes = dir_size(&path);

        out.push(AiSkill {
            name,
            provider: provider.to_string(),
            description,
            path: path.to_string_lossy().to_string(),
            size_bytes,
        });
    }
}

fn parse_skill_md(file_path: &Path, fallback_name: &str) -> (String, String) {
    let Ok(content) = fs::read_to_string(file_path) else {
        return (fallback_name.to_string(), "Could not read SKILL.md".to_string());
    };

    let mut name = fallback_name.to_string();
    let mut description = String::new();

    let lines: Vec<&str> = content.lines().collect();

    // Check for frontmatter --- ... ---
    if lines.first().map(|l| l.trim()) == Some("---") {
        let mut desc_lines = Vec::new();
        let mut collecting_multiline_desc = false;

        for line in lines.iter().skip(1) {
            let trimmed = line.trim();
            if trimmed == "---" {
                break;
            }

            if collecting_multiline_desc {
                if line.starts_with("  ") || line.starts_with('\t') {
                    desc_lines.push(trimmed);
                    continue;
                } else {
                    collecting_multiline_desc = false;
                }
            }

            if let Some(rest) = trimmed.strip_prefix("name:") {
                let parsed_name = rest.trim().trim_matches(|c| c == '"' || c == '\'');
                if !parsed_name.is_empty() {
                    name = parsed_name.to_string();
                }
            } else if let Some(rest) = trimmed.strip_prefix("description:") {
                let parsed_desc = rest.trim().trim_matches(|c| c == '"' || c == '\'');
                if parsed_desc.is_empty() || parsed_desc == "|" || parsed_desc == ">" {
                    collecting_multiline_desc = true;
                } else {
                    description = parsed_desc.to_string();
                }
            }
        }

        if !desc_lines.is_empty() {
            description = desc_lines.join(" ");
        }
    }

    if description.is_empty() {
        // Fallback: search for first non-heading, non-empty line
        for line in &lines {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('#') && trimmed != "---" {
                description = trimmed.to_string();
                break;
            }
        }
    }

    if description.is_empty() {
        description = "AI agent capability skill".to_string();
    }

    (name, description)
}
