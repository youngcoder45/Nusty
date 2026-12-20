use std::fs;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;

use crate::model::{Page, Workspace};

pub fn default_workspace_path() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("io", "Nusty", "Nusty") {
        proj.data_dir().join("workspace.json")
    } else {
        std::env::temp_dir().join("nusty").join("workspace.json")
    }
}

pub fn load_or_seed(path: &Path) -> Result<(Workspace, bool), String> {
    if !path.exists() {
        let ws = Workspace::seed_welcome_workspace();
        save_to_path(&ws, path)?;
        return Ok((ws, true));
    }

    let raw =
        fs::read_to_string(path).map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    let ws: Workspace = serde_json::from_str(&raw)
        .map_err(|e| format!("Failed to parse {}: {e}", path.display()))?;
    Ok((ws, false))
}

pub fn save_to_path(ws: &Workspace, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
    }

    let json = serde_json::to_string_pretty(ws)
        .map_err(|e| format!("Failed to serialize workspace: {e}"))?;

    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json)
        .map_err(|e| format!("Failed to write {}: {e}", tmp_path.display()))?;
    fs::rename(&tmp_path, path)
        .map_err(|e| format!("Failed to replace {}: {e}", path.display()))?;

    Ok(())
}

pub fn export_page_markdown(page: &Page) -> Result<PathBuf, String> {
    let dir = default_workspace_path()
        .parent()
        .map(|p| p.join("exports"))
        .unwrap_or_else(|| std::env::temp_dir().join("nusty").join("exports"));
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create {}: {e}", dir.display()))?;

    let safe_name: String = page
        .title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let filename = if safe_name.is_empty() {
        "untitled.md".to_string()
    } else {
        format!("{safe_name}.md")
    };
    let out_path = dir.join(filename);
    fs::write(&out_path, page.to_markdown())
        .map_err(|e| format!("Failed to write {}: {e}", out_path.display()))?;
    Ok(out_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_workspace() {
        let dir = std::env::temp_dir().join(format!("nusty_test_{}", uuid::Uuid::new_v4()));
        let path = dir.join("workspace.json");

        let (seeded, was_seeded) = load_or_seed(&path).expect("seed should succeed");
        assert!(was_seeded);
        assert_eq!(seeded.pages.len(), 3);

        let (loaded, was_seeded_again) = load_or_seed(&path).expect("load should succeed");
        assert!(!was_seeded_again);
        assert_eq!(loaded.pages.len(), 3);

        let _ = fs::remove_dir_all(dir);
    }
}
