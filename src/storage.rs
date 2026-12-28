use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use directories::ProjectDirs;

use crate::model::{Page, Workspace};

pub fn default_workspace_path() -> PathBuf {
    if let Ok(data_dir) = std::env::var("NUSTY_DATA_DIR")
        && !data_dir.trim().is_empty()
    {
        return PathBuf::from(data_dir).join("workspace.json");
    }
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
        Ok(mut ws) => {
            ws.normalize();
            Ok((ws, false))
        }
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

/// Return the newest corrupt backup next to the workspace file, if any.
pub fn latest_corrupt_backup(path: &Path) -> Option<PathBuf> {
    let dir = path.parent()?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("workspace");
    let prefix = format!("{stem}.corrupt-");
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for entry in fs::read_dir(dir).ok()? {
        let entry = entry.ok()?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(&prefix) && name.ends_with(".json") {
            let modified = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH);
            if best.as_ref().is_none_or(|(t, _)| modified > *t) {
                best = Some((modified, entry.path()));
            }
        }
    }
    best.map(|(_, path)| path)
}

fn corrupt_backup_path(path: &Path) -> PathBuf {
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S-%3f");
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("workspace");
    let mut candidate = path.with_file_name(format!("{name}.corrupt-{stamp}.json"));
    let mut counter = 1u32;
    while candidate.exists() {
        candidate = path.with_file_name(format!("{name}.corrupt-{stamp}-{counter}.json"));
        counter += 1;
    }
    candidate
}

fn unique_temp_path(path: &Path) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("workspace.json");
    path.with_file_name(format!(".{name}.{pid}.{nanos}.tmp"))
}

pub fn save_to_path(ws: &Workspace, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
    }

    let json = serde_json::to_string_pretty(ws)
        .map_err(|e| format!("Failed to serialize workspace: {e}"))?;

    let tmp_path = unique_temp_path(path);
    let write_result = (|| -> Result<(), String> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&tmp_path)
            .map_err(|e| format!("Failed to write {}: {e}", tmp_path.display()))?;
        file.write_all(json.as_bytes())
            .map_err(|e| format!("Failed to write {}: {e}", tmp_path.display()))?;
        // Flush to disk before the rename so a crash can not leave an empty file.
        file.sync_all()
            .map_err(|e| format!("Failed to flush {}: {e}", tmp_path.display()))?;
        Ok(())
    })();
    if let Err(err) = write_result {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    // Rust's rename replaces an existing destination on Unix and Windows, so
    // never remove the old workspace first. A crash can not leave a missing file.
    fs::rename(&tmp_path, path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!("Failed to replace {}: {e}", path.display())
    })?;

    #[cfg(unix)]
    if let Some(parent) = path.parent()
        && let Ok(dir) = fs::File::open(parent)
    {
        let _ = dir.sync_all();
    }

    Ok(())
}

pub fn exports_dir() -> PathBuf {
    default_workspace_path()
        .parent()
        .map(|p| p.join("exports"))
        .unwrap_or_else(|| std::env::temp_dir().join("nusty").join("exports"))
}

/// Make a safe file stem for a Markdown export. Caps the length, removes
/// Windows-reserved names and avoids overwriting another page with the same name.
pub fn safe_markdown_stem(title: &str) -> String {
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
    let trimmed = safe_name
        .trim_matches(|c| c == '_' || c == ' ' || c == '.')
        .trim_end_matches('.');
    let capped: String = trimmed.chars().take(80).collect();
    let capped = capped.trim_end_matches('.').to_string();
    let is_reserved = {
        let upper = capped.to_ascii_uppercase();
        matches!(
            upper.as_str(),
            "CON"
                | "PRN"
                | "AUX"
                | "NUL"
                | "COM1"
                | "COM2"
                | "COM3"
                | "COM4"
                | "COM5"
                | "COM6"
                | "COM7"
                | "COM8"
                | "COM9"
                | "LPT1"
                | "LPT2"
                | "LPT3"
                | "LPT4"
                | "LPT5"
                | "LPT6"
                | "LPT7"
                | "LPT8"
                | "LPT9"
        )
    };
    if capped.is_empty() {
        "untitled".to_string()
    } else if is_reserved {
        format!("{capped}_")
    } else {
        capped
    }
}

pub fn safe_markdown_filename(title: &str) -> String {
    format!("{}.md", safe_markdown_stem(title))
}

pub fn export_page_markdown_to(
    page: &Page,
    dir: &Path,
    used_names: &mut HashSet<String>,
) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("Failed to create {}: {e}", dir.display()))?;
    let stem = safe_markdown_stem(&page.title);
    let mut filename = safe_markdown_filename(&page.title);
    let mut counter = 2u32;
    while used_names.contains(&filename.to_lowercase()) {
        filename = format!("{stem}-{counter}.md");
        counter += 1;
    }
    used_names.insert(filename.to_lowercase());
    let out_path = dir.join(filename);
    fs::write(&out_path, page.to_markdown())
        .map_err(|e| format!("Failed to write {}: {e}", out_path.display()))?;
    Ok(out_path)
}

pub fn export_page_markdown(page: &Page) -> Result<PathBuf, String> {
    let dir = exports_dir();
    let mut used = HashSet::new();
    export_page_markdown_to(page, &dir, &mut used)
}

pub fn export_all_pages_markdown(pages: &[Page]) -> Result<(usize, PathBuf), String> {
    let dir = exports_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create {}: {e}", dir.display()))?;
    let mut used = HashSet::new();
    let mut count = 0usize;
    for page in pages {
        export_page_markdown_to(page, &dir, &mut used)?;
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
        assert_eq!(seeded.schema_version, crate::model::CURRENT_SCHEMA_VERSION);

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

        // A second failure in the same second must not overwrite the first copy.
        let err2 = load_or_seed(&path).expect_err("corrupt file must still fail");
        assert!(err2.contains("Kept a copy"));

        let backups: Vec<PathBuf> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.contains(".corrupt-"))
            })
            .collect();
        assert_eq!(backups.len(), 2);
        for backup in &backups {
            assert_eq!(fs::read_to_string(backup).unwrap(), "{ not valid json");
        }
        // The original file is left alone too.
        assert_eq!(fs::read_to_string(&path).unwrap(), "{ not valid json");
        assert!(latest_corrupt_backup(&path).is_some());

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
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty());

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn old_workspace_without_new_fields_loads_and_normalizes() {
        let dir = temp_dir();
        let path = dir.join("workspace.json");
        fs::create_dir_all(&dir).unwrap();
        let old = r#"{
            "pages": [
                {
                    "id": "00000000-0000-0000-0000-000000000000",
                    "parent_id": "11111111-1111-1111-1111-111111111111",
                    "title": "Old",
                    "icon": "📄",
                    "tags": ["a"],
                    "favorite": false,
                    "blocks": [
                        {"id": "22222222-2222-2222-2222-222222222222", "kind": "FutureBlock", "content": "hello", "checked": false, "collapsed": false, "extra": ""}
                    ]
                }
            ]
        }"#;
        fs::write(&path, old).unwrap();
        let (ws, seeded) = load_or_seed(&path).expect("old file should load");
        assert!(!seeded);
        assert_eq!(ws.schema_version, crate::model::CURRENT_SCHEMA_VERSION);
        assert_eq!(ws.pages.len(), 1);
        assert_eq!(ws.pages[0].parent_id, None, "orphan parent is detached");
        assert!(!ws.pages[0].id.is_nil(), "nil id is repaired");
        assert!(ws.pages[0].aliases.is_empty());
        assert_eq!(
            ws.pages[0].blocks[0].kind,
            crate::model::BlockKind::Paragraph
        );
        assert_eq!(ws.pages[0].blocks[0].indent, 0);

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn filename_sanitizing() {
        assert_eq!(safe_markdown_filename("My Note!"), "My_Note.md");
        assert_eq!(safe_markdown_filename("  "), "untitled.md");
        assert_eq!(safe_markdown_filename("__"), "untitled.md");
        assert_eq!(safe_markdown_filename("a/b"), "a_b.md");
        assert_eq!(safe_markdown_filename("CON"), "CON_.md");
        assert_eq!(safe_markdown_filename("note..."), "note.md");
        let long = safe_markdown_filename(&"a".repeat(200));
        assert_eq!(long.len(), 80 + 3);
    }

    #[test]
    fn export_duplicate_titles_get_unique_names() {
        let dir = temp_dir();
        let mut used = HashSet::new();
        let page = Page::new("Same Title", None);
        let a = export_page_markdown_to(&page, &dir, &mut used).unwrap();
        let b = export_page_markdown_to(&page, &dir, &mut used).unwrap();
        assert_ne!(a, b);
        assert!(a.ends_with("Same_Title.md"));
        assert!(b.ends_with("Same_Title-2.md"));
        let _ = fs::remove_dir_all(dir);
    }
}
