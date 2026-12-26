use std::fs;
use std::io::Write;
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
    match serde_json::from_str::<Workspace>(&raw) {
        Ok(ws) => Ok((ws, false)),
        Err(err) => {
            // Keep the broken file so the user can recover it. Never silently
            // overwrite notes that failed to parse.
            let backup = corrupt_backup_path(path);
            let backup_note = match fs::copy(path, &backup) {
                Ok(_) => format!("Kept a copy at {}", backup.display()),
                Err(copy_err) => format!("Could not copy the broken file: {copy_err}"),
            };
            Err(format!(
                "Failed to parse {}: {err}. {backup_note}",
                path.display()
            ))
        }
    }
}

fn corrupt_backup_path(path: &Path) -> PathBuf {
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("workspace");
    path.with_file_name(format!("{name}.corrupt-{stamp}.json"))
}

pub fn save_to_path(ws: &Workspace, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
    }

    let json = serde_json::to_string_pretty(ws)
        .map_err(|e| format!("Failed to serialize workspace: {e}"))?;

    let tmp_path = path.with_extension("json.tmp");
    {
        let mut file = fs::File::create(&tmp_path)
            .map_err(|e| format!("Failed to write {}: {e}", tmp_path.display()))?;
        file.write_all(json.as_bytes())
            .map_err(|e| format!("Failed to write {}: {e}", tmp_path.display()))?;
        // Flush to disk before the rename so a crash can not leave an empty file.
        file.sync_all()
            .map_err(|e| format!("Failed to flush {}: {e}", tmp_path.display()))?;
    }

    if let Err(err) = fs::rename(&tmp_path, path) {
        // On some systems (for example Windows) rename can not replace an
        // existing file. Remove the old file and try again.
        if path.exists()
            && let Ok(()) = fs::remove_file(path)
            && fs::rename(&tmp_path, path).is_ok()
        {
            return Ok(());
        }
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed to replace {}: {err}", path.display()));
    }

    Ok(())
}

pub fn exports_dir() -> PathBuf {
    default_workspace_path()
        .parent()
        .map(|p| p.join("exports"))
        .unwrap_or_else(|| std::env::temp_dir().join("nusty").join("exports"))
}

pub fn safe_markdown_filename(title: &str) -> String {
    let safe_name: String = title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = safe_name.trim_matches('_');
    if trimmed.is_empty() {
        "untitled.md".to_string()
    } else {
        format!("{trimmed}.md")
    }
}

pub fn export_page_markdown(page: &Page) -> Result<PathBuf, String> {
    let dir = exports_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create {}: {e}", dir.display()))?;

    let out_path = dir.join(safe_markdown_filename(&page.title));
    fs::write(&out_path, page.to_markdown())
        .map_err(|e| format!("Failed to write {}: {e}", out_path.display()))?;
    Ok(out_path)
}

pub fn export_all_pages_markdown(pages: &[Page]) -> Result<(usize, PathBuf), String> {
    let dir = exports_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create {}: {e}", dir.display()))?;
    let mut count = 0usize;
    for page in pages {
        export_page_markdown(page)?;
        count += 1;
    }
    Ok((count, dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        std::env::temp_dir().join(format!("nusty_test_{}", uuid::Uuid::new_v4()))
    }

    #[test]
    fn round_trip_workspace() {
        let dir = temp_dir();
        let path = dir.join("workspace.json");

        let (seeded, was_seeded) = load_or_seed(&path).expect("seed should succeed");
        assert!(was_seeded);
        assert_eq!(seeded.pages.len(), 3);

        let (loaded, was_seeded_again) = load_or_seed(&path).expect("load should succeed");
        assert!(!was_seeded_again);
        assert_eq!(loaded.pages.len(), 3);

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn corrupt_workspace_is_backed_up_not_lost() {
        let dir = temp_dir();
        let path = dir.join("workspace.json");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&path, "{ not valid json").unwrap();

        let err = load_or_seed(&path).expect_err("corrupt file must fail");
        assert!(err.contains("Kept a copy"));

        let backups: Vec<PathBuf> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.contains(".corrupt-"))
            })
            .collect();
        assert_eq!(backups.len(), 1);
        assert_eq!(fs::read_to_string(&backups[0]).unwrap(), "{ not valid json");
        // The original file is left alone too.
        assert_eq!(fs::read_to_string(&path).unwrap(), "{ not valid json");

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn save_overwrites_existing_workspace() {
        let dir = temp_dir();
        let path = dir.join("workspace.json");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&path, "old data").unwrap();

        let ws = Workspace::seed_welcome_workspace();
        save_to_path(&ws, &path).expect("save should replace old file");
        let loaded = load_or_seed(&path).expect("load should succeed").0;
        assert_eq!(loaded.pages.len(), 3);
        assert!(!path.with_extension("json.tmp").exists());

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn filename_sanitizing() {
        assert_eq!(safe_markdown_filename("My Note!"), "My_Note.md");
        assert_eq!(safe_markdown_filename("  "), "untitled.md");
        assert_eq!(safe_markdown_filename("__"), "untitled.md");
        assert_eq!(safe_markdown_filename("a/b"), "a_b.md");
    }
}
