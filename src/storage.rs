//! Vault file storage. Every note is one `.md` file. Saves are atomic.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use directories::ProjectDirs;

use crate::model::{
    Note, NoteType, Vault, convert_body, extract_wiki_links, note_folder, rel_to_abs,
    sanitize_stem, unique_note_path,
};

pub const MAX_IMPORT_BYTES: u64 = 5 * 1024 * 1024;

pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("NUSTY_DATA_DIR")
        && !dir.trim().is_empty()
    {
        return PathBuf::from(dir);
    }
    if let Some(proj) = ProjectDirs::from("io", "Nusty", "Nusty") {
        proj.data_dir().to_path_buf()
    } else {
        std::env::temp_dir().join("nusty")
    }
}

pub fn default_exports_dir() -> PathBuf {
    data_dir().join("exports")
}

fn unique_temp_path(path: &Path) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("file");
    path.with_file_name(format!(".{name}.{pid}.{nanos}.tmp"))
}

/// Write a file with a temp file + rename so a crash never leaves half a note.
pub fn atomic_write(path: &Path, contents: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
    }
    let tmp = unique_temp_path(path);
    let result = (|| -> Result<(), String> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&tmp)
            .map_err(|e| format!("Failed to write {}: {e}", tmp.display()))?;
        file.write_all(contents.as_bytes())
            .map_err(|e| format!("Failed to write {}: {e}", tmp.display()))?;
        file.sync_all()
            .map_err(|e| format!("Failed to flush {}: {e}", tmp.display()))?;
        Ok(())
    })();
    if let Err(err) = result {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Failed to replace {}: {e}", path.display())
    })?;
    Ok(())
}

fn walk_md(dir: &Path, prefix: &str, notes: &mut Vec<Note>, warnings: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    for path in paths {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            let rel = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            walk_md(&path, &rel, notes, warnings);
        } else if name.to_lowercase().ends_with(".md") {
            let rel = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            match fs::read_to_string(&path) {
                Ok(raw) => {
                    let mut note = Note::from_markdown(&rel, &raw);
                    if note.title.trim().is_empty() {
                        note.title = note.file_stem();
                    }
                    notes.push(note);
                }
                Err(err) => warnings.push(format!("Could not read {rel}: {err}")),
            }
        }
    }
}

pub fn load_vault(dir: &Path) -> Vault {
    let mut notes = Vec::new();
    let mut warnings = Vec::new();
    if let Err(err) = fs::create_dir_all(dir) {
        warnings.push(format!("Could not create vault {}: {err}", dir.display()));
    }
    if dir.exists() {
        walk_md(dir, "", &mut notes, &mut warnings);
    }
    notes.sort_by(|a, b| {
        a.folder()
            .to_lowercase()
            .cmp(&b.folder().to_lowercase())
            .then(a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    Vault {
        dir: dir.to_path_buf(),
        notes,
        warnings,
    }
}

pub fn write_note(dir: &Path, note: &Note) -> Result<(), String> {
    atomic_write(&note.abs_path(dir), &note.to_markdown())
}

/// Move a note file to `<vault>/.trash/` instead of deleting it for good.
pub fn trash_note(dir: &Path, rel_path: &str) -> Result<(), String> {
    let src = rel_to_abs(dir, rel_path);
    if !src.exists() {
        return Ok(());
    }
    let trash = dir.join(".trash");
    fs::create_dir_all(&trash).map_err(|e| format!("Failed to create trash: {e}"))?;
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("note.md");
    let stem = name.strip_suffix(".md").unwrap_or(name);
    let mut target = trash.join(format!("{stem}-{stamp}.md"));
    let mut counter = 2u32;
    while target.exists() {
        target = trash.join(format!("{stem}-{stamp}-{counter}.md"));
        counter += 1;
    }
    fs::rename(&src, &target).map_err(|e| format!("Failed to delete note: {e}"))?;
    Ok(())
}

pub fn remove_note_file(dir: &Path, rel_path: &str) -> Result<(), String> {
    let path = rel_to_abs(dir, rel_path);
    if path.exists() {
        fs::remove_file(&path).map_err(|e| format!("Failed to remove {}: {e}", path.display()))?;
    }
    Ok(())
}

pub fn rename_note_file(dir: &Path, old_rel: &str, new_rel: &str) -> Result<(), String> {
    let old = rel_to_abs(dir, old_rel);
    let new = rel_to_abs(dir, new_rel);
    if old == new {
        return Ok(());
    }
    if let Some(parent) = new.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create folder: {e}"))?;
    }
    fs::rename(&old, &new).map_err(|e| format!("Failed to rename note: {e}"))
}

pub fn create_folder(dir: &Path, folder: &str) -> Result<(), String> {
    let rel: Vec<&str> = folder
        .split('/')
        .map(|p| p.trim())
        .filter(|p| !p.is_empty() && *p != "." && *p != "..")
        .collect();
    if rel.is_empty() {
        return Err("Folder name is empty".into());
    }
    let path = rel.iter().fold(dir.to_path_buf(), |p, part| p.join(part));
    fs::create_dir_all(&path).map_err(|e| format!("Failed to create folder: {e}"))
}

/// Export one note to the exports folder. Duplicate names get `-2`, `-3`, ...
pub fn export_note_markdown(
    note: &Note,
    exports_dir: &Path,
    used: &mut HashSet<String>,
) -> Result<PathBuf, String> {
    fs::create_dir_all(exports_dir)
        .map_err(|e| format!("Failed to create {}: {e}", exports_dir.display()))?;
    let stem = sanitize_stem(&note.title);
    let mut filename = format!("{stem}.md");
    let mut counter = 2u32;
    while used.contains(&filename.to_lowercase()) {
        filename = format!("{stem}-{counter}.md");
        counter += 1;
    }
    used.insert(filename.to_lowercase());
    let path = exports_dir.join(filename);
    atomic_write(&path, &note.to_markdown())?;
    Ok(path)
}

pub fn export_notes(notes: &[Note]) -> Result<(usize, PathBuf), String> {
    let dir = default_exports_dir();
    let mut used = HashSet::new();
    let mut count = 0;
    for note in notes {
        export_note_markdown(note, &dir, &mut used)?;
        count += 1;
    }
    Ok((count, dir))
}

/// Import a Markdown file into the vault. Returns the new note (already written).
pub fn import_markdown_file(
    vault_dir: &Path,
    existing: &[Note],
    source: &Path,
    folder: &str,
) -> Result<Note, String> {
    let meta =
        fs::metadata(source).map_err(|e| format!("Failed to read {}: {e}", source.display()))?;
    if meta.len() > MAX_IMPORT_BYTES {
        return Err("File is larger than 5 MB".into());
    }
    let raw = fs::read_to_string(source)
        .map_err(|e| format!("Failed to read {}: {e}", source.display()))?;
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported");
    let mut note = Note::from_markdown(&format!("{stem}.md"), &raw);
    note.title = note.title.trim().to_string();
    if note.title.is_empty() {
        note.title = stem.to_string();
    }
    note.path = unique_note_path(existing, folder, &note.title);
    write_note(vault_dir, &note)?;
    Ok(note)
}

/// Import pasted Markdown text as a new note.
pub fn import_markdown_text(
    vault_dir: &Path,
    existing: &[Note],
    title: &str,
    text: &str,
    folder: &str,
) -> Result<Note, String> {
    let title = title.trim();
    let mut note = if title.is_empty() {
        Note::from_markdown("Imported.md", text)
    } else {
        Note::from_markdown(&format!("{title}.md"), text)
    };
    if !title.is_empty() {
        note.title = title.to_string();
    }
    note.title = note.title.trim().to_string();
    if note.title.is_empty() {
        note.title = "Imported".into();
    }
    note.path = unique_note_path(existing, folder, &note.title);
    write_note(vault_dir, &note)?;
    Ok(note)
}

/// Add demo notes to an empty vault.
pub fn seed_vault(dir: &Path) -> Vec<Note> {
    let mut existing = Vec::new();
    let welcome = {
        let mut n = Note::new(NoteType::Document, "Welcome", "Welcome.md".into());
        n.icon = "👋".into();
        n.favorite = true;
        n.tags = vec!["start".into()];
        n.body = "# Welcome to Nusty\n\nThis is a **Markdown vault**. Each note is one `.md` file in the vault folder, so you can open the same folder in Obsidian.\n\n## Try the editor\n\n- Click the **+** button in the sidebar to pick a note type: Document, Todo, Roadmap, Scratchpad, Goal, Journal or Meeting.\n- Use **File**, **View** and **Tools** in the top menu (or the KDE panel global menu on X11).\n- Press `Ctrl+K` to search notes and run commands.\n- Press `Ctrl+,` to open Settings.\n- Link notes with [[Getting Started]] and [[Welcome|wiki links]].\n\n> Tip: open **View → Reading View** (`Ctrl+Shift+R`) to see images and tables rendered.\n\n## Markdown\n\n| Feature | Works |\n| --- | --- |\n| Headings, bold, italic | Yes |\n| Lists and checkboxes | Yes |\n| Code blocks | Yes |\n| Images and tables | In Reading View |\n\n```rust\nfn main() {\n    println!(\"Hello from Nusty\");\n}\n```\n".to_string();
        existing.push(n.clone());
        n
    };
    let getting_started = {
        let mut n = Note::new(
            NoteType::Todo,
            "Getting Started",
            "Getting Started.md".into(),
        );
        n.tags = vec!["start".into()];
        n.body = "- [x] Open the note type picker\n- [ ] Create a Todo note\n- [ ] Write a Document in Markdown\n- [ ] Plan a Roadmap\n- [ ] Try a Scratchpad\n".into();
        existing.push(n.clone());
        n
    };
    let mut written = Vec::new();
    for note in [welcome, getting_started] {
        if write_note(dir, &note).is_ok() {
            written.push(note);
        }
    }
    written
}

/// Copy a note to a new file inside the same folder.
pub fn duplicate_note(dir: &Path, notes: &[Note], source: &Note) -> Result<Note, String> {
    let mut copy = source.clone();
    let title = format!("{} copy", source.title);
    copy.title = title.clone();
    copy.path = unique_note_path(notes, note_folder(&source.path), &title);
    copy.favorite = false;
    write_note(dir, &copy)?;
    Ok(copy)
}

/// Re-export helper for other modules that convert note bodies.
pub fn convert_type(note: &Note, to: NoteType) -> Note {
    let mut out = note.clone();
    out.body = convert_body(note.kind, to, &note.body);
    out.kind = to;
    out.icon = to.icon().to_string();
    out
}

/// All note titles and aliases for quick link resolution.
pub fn all_link_targets(notes: &[Note]) -> Vec<String> {
    let mut out = Vec::new();
    for note in notes {
        out.push(note.title.clone());
        out.push(note.file_stem());
        out.extend(note.aliases.iter().cloned());
    }
    out
}

/// Outgoing links from a note that point to real notes in the vault.
pub fn outgoing_links(note: &Note, vault: &Vault) -> Vec<String> {
    let mut out = Vec::new();
    for link in extract_wiki_links(&note.body) {
        if let Some(target) = vault.find_by_name(&link)
            && !out.contains(&target.path)
        {
            out.push(target.path.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        std::env::temp_dir().join(format!("nusty_vault_test_{}", uuid_like()))
    }

    fn uuid_like() -> String {
        format!(
            "{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )
    }

    #[test]
    fn vault_round_trip_with_folders() {
        let dir = temp_dir();
        let mut note = Note::new(NoteType::Todo, "Plan", "Projects/Plan.md".into());
        note.body = "- [ ] one\n".into();
        write_note(&dir, &note).unwrap();

        let vault = load_vault(&dir);
        assert_eq!(vault.notes.len(), 1);
        assert_eq!(vault.notes[0].path, "Projects/Plan.md");
        assert_eq!(vault.notes[0].kind, NoteType::Todo);
        assert_eq!(vault.notes[0].body, "- [ ] one");
        assert_eq!(vault.folders(), vec!["Projects".to_string()]);
        assert!(vault.warnings.is_empty());

        trash_note(&dir, "Projects/Plan.md").unwrap();
        assert!(load_vault(&dir).notes.is_empty());
        assert!(dir.join(".trash").exists());

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn seed_creates_notes_once() {
        let dir = temp_dir();
        let seeded = seed_vault(&dir);
        assert_eq!(seeded.len(), 2);
        let vault = load_vault(&dir);
        assert_eq!(vault.notes.len(), 2);
        assert!(vault.note("Welcome.md").is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn import_file_gets_unique_path() {
        let dir = temp_dir();
        let src_dir = temp_dir();
        fs::create_dir_all(&src_dir).unwrap();
        let src = src_dir.join("Ideas.md");
        fs::write(&src, "# Ideas\n\nSome text\n").unwrap();
        let existing = vec![Note::new(NoteType::Document, "Ideas", "Ideas.md".into())];
        let note = import_markdown_file(&dir, &existing, &src, "").unwrap();
        assert_eq!(note.path, "Ideas 2.md");
        assert!(dir.join("Ideas 2.md").exists());
        let _ = fs::remove_dir_all(dir);
        let _ = fs::remove_dir_all(src_dir);
    }
}
