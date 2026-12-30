//! Main app state, global menu bar, sidebar, palettes and dialogs.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use chrono::Utc;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Id, Key, Layout, Margin, Modifiers,
    RichText, ScrollArea, Stroke, TextEdit, Ui, vec2,
};

use crate::global_menu::{GlobalMenu, MenuAction, MenuEntry, SettingsSection};
use crate::model::{self, Note, NoteType, TodoStyle, Vault};
use crate::settings::{GlobalMenuMode, Settings, ThemePref};
use crate::storage;
use crate::style::{MacPalette, apply_macos_theme, load_macos_fonts, palette_with_accent};

const PAGE_ICONS: [(&str, &str); 18] = [
    ("📄", "Document"),
    ("🚀", "Launch / Project"),
    ("🗺️", "Roadmap / Map"),
    ("📝", "Notes / Scratchpad"),
    ("💡", "Idea"),
    ("📚", "Library / Docs"),
    ("🧠", "Knowledge / Brain"),
    ("⚡", "Quick / Sprint"),
    ("🔧", "Engineering / Tools"),
    ("🎯", "Goals / Target"),
    ("📌", "Pinned / Todo"),
    ("🌿", "Growth / Personal"),
    ("✅", "Done / Tasks"),
    ("📓", "Journal"),
    ("👥", "Meeting"),
    ("🔥", "Hot / Urgent"),
    ("📦", "Archive / Box"),
    ("🎨", "Design / Creative"),
];

pub(crate) const SHORTCUTS: [(&str, &str); 19] = [
    ("New note picker", "Ctrl+N / Ctrl+Alt+N"),
    ("Command palette or search", "Ctrl+K / Ctrl+F"),
    ("Save all notes", "Ctrl+S"),
    ("Export current note as Markdown", "Ctrl+E"),
    ("Export all notes as Markdown", "Ctrl+Shift+E"),
    ("Import Markdown", "File → Import Markdown…"),
    ("Toggle sidebar", "Ctrl+B"),
    ("Split view", "View → Split View"),
    ("Reading view", "Ctrl+Shift+R"),
    ("Focus mode", "Ctrl+Shift+F"),
    ("Switch light / dark theme", "Ctrl+Shift+D"),
    ("Zoom in / out / reset", "Ctrl+= / Ctrl+- / Ctrl+0"),
    ("Settings", "Ctrl+,"),
    ("Keyboard shortcuts", "F1"),
    ("Undo", "Ctrl+Z"),
    ("Redo", "Ctrl+Shift+Z / Ctrl+Y"),
    ("Add todo item", "Enter in an item"),
    ("Close dialog or palette", "Esc"),
    ("Quit", "Ctrl+Q"),
];

#[derive(Clone, Default)]
pub(crate) struct TitleEdit {
    pub path: Option<String>,
    pub buf: String,
}

pub(crate) enum PaletteAction {
    OpenNote(String),
    Create(String),
    Menu(MenuAction),
}

pub(crate) struct PaletteEntry {
    pub label: String,
    pub hint: String,
    pub snippet: Option<String>,
    pub action: PaletteAction,
}

pub(crate) enum SidebarRow {
    Folder {
        path: String,
        depth: usize,
        expanded: bool,
        count: usize,
    },
    Note {
        path: String,
        depth: usize,
    },
}

pub struct NotesApp {
    pub(crate) settings: Settings,
    pub(crate) settings_dirty: bool,
    applied_theme_key: String,

    pub(crate) vault: Vault,
    pub(crate) active_path: Option<String>,
    pub(crate) secondary_path: Option<String>,
    pub(crate) split_view: bool,
    pub(crate) reading_view: bool,
    pub(crate) focus_mode: bool,

    pub(crate) sidebar_open: bool,
    pub(crate) sidebar_search: String,
    collapsed_folders: HashSet<String>,

    pub(crate) title_edit: [TitleEdit; 2],

    pub(crate) cmd_open: bool,
    cmd_query: String,
    cmd_selected: usize,
    focus_cmd_input: bool,

    pub(crate) new_open: bool,
    new_query: String,
    new_selected: usize,
    focus_new_input: bool,

    pub(crate) settings_open: Option<SettingsSection>,
    shortcuts_open: bool,
    import_open: bool,
    import_text: String,
    import_path: String,
    import_title: String,
    new_folder_open: bool,
    new_folder_name: String,
    folder_error: String,
    details_open: bool,
    details_tags: String,
    details_aliases: String,
    details_icon: String,
    confirm_delete: Option<String>,

    undo_stack: Vec<Vec<Note>>,
    redo_stack: Vec<Vec<Note>>,
    last_undo_time: Instant,
    dirty_notes: HashSet<String>,
    dirty_since: Option<Instant>,
    pub(crate) status_message: String,
    pub(crate) save_error: Option<String>,

    pub(crate) textures: HashMap<String, Option<(egui::TextureHandle, [u32; 2])>>,
    pub(crate) todo_focus: Option<(String, usize)>,

    gm: GlobalMenu,
    pub(crate) pending_action: Option<MenuAction>,
}

impl NotesApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        load_macos_fonts(&cc.egui_ctx);
        let settings = Settings::load();
        let vault_dir = settings.vault_dir();
        let mut vault = storage::load_vault(&vault_dir);
        let marker = vault_dir.join(".nusty-seeded");
        let mut status_message = format!("Vault: {}", vault_dir.display());
        if vault.notes.is_empty() && !marker.exists() && vault.warnings.is_empty() {
            let seeded = storage::seed_vault(&vault_dir);
            if !seeded.is_empty() {
                vault.notes = seeded;
                let _ = std::fs::write(&marker, "1");
                vault.warnings.clear();
                status_message = "Welcome! New Markdown vault created.".into();
            }
        }
        let active_path = vault
            .notes
            .iter()
            .find(|n| n.favorite)
            .or_else(|| vault.notes.first())
            .map(|n| n.path.clone());
        let sidebar_open = settings.sidebar_open;
        let mut app = Self {
            settings,
            settings_dirty: false,
            applied_theme_key: String::new(),
            vault,
            active_path,
            secondary_path: None,
            split_view: false,
            reading_view: false,
            focus_mode: false,
            sidebar_open,
            sidebar_search: String::new(),
            collapsed_folders: HashSet::new(),
            title_edit: [TitleEdit::default(), TitleEdit::default()],
            cmd_open: false,
            cmd_query: String::new(),
            cmd_selected: 0,
            focus_cmd_input: false,
            new_open: false,
            new_query: String::new(),
            new_selected: 0,
            focus_new_input: false,
            settings_open: None,
            shortcuts_open: false,
            import_open: false,
            import_text: String::new(),
            import_path: String::new(),
            import_title: String::new(),
            new_folder_open: false,
            new_folder_name: String::new(),
            folder_error: String::new(),
            details_open: false,
            details_tags: String::new(),
            details_aliases: String::new(),
            details_icon: String::new(),
            confirm_delete: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_undo_time: Instant::now() - Duration::from_secs(10),
            dirty_notes: HashSet::new(),
            dirty_since: None,
            status_message,
            save_error: None,
            textures: HashMap::new(),
            todo_focus: None,
            gm: GlobalMenu::connect(),
            pending_action: None,
        };
        app.refresh_theme(&cc.egui_ctx);
        app
    }

    // ------------------------------------------------------------------
    // Theme and palette
    // ------------------------------------------------------------------

    pub(crate) fn refresh_theme(&mut self, ctx: &egui::Context) {
        let dark = self.settings.theme.resolve_dark();
        let accent = self.settings.accent_color();
        let key = format!("{dark}-{:?}-{}", accent, self.settings.font_size);
        if key != self.applied_theme_key {
            apply_macos_theme(ctx, dark, accent, self.settings.font_size);
            self.applied_theme_key = key;
        }
    }

    pub(crate) fn dark(&self) -> bool {
        self.settings.theme.resolve_dark()
    }

    pub(crate) fn pal(&self) -> MacPalette {
        palette_with_accent(self.dark(), self.settings.accent_color())
    }

    // ------------------------------------------------------------------
    // Note helpers
    // ------------------------------------------------------------------

    pub(crate) fn active_note(&self) -> Option<&Note> {
        self.active_path
            .as_deref()
            .and_then(|p| self.vault.note(p))
            .or_else(|| self.vault.notes.first())
    }

    pub(crate) fn active_folder(&self) -> String {
        self.active_note().map(|n| n.folder()).unwrap_or_default()
    }

    pub(crate) fn select_note(&mut self, path: &str) {
        if self.active_path.as_deref() != Some(path) {
            self.commit_title_edits();
            self.active_path = Some(path.to_string());
            if self.secondary_path.as_deref() == Some(path) {
                self.secondary_path = None;
            }
        }
    }

    pub(crate) fn ensure_active(&mut self) {
        if self
            .active_path
            .as_deref()
            .and_then(|p| self.vault.note(p))
            .is_none()
        {
            self.active_path = self.vault.notes.first().map(|n| n.path.clone());
        }
    }

    pub(crate) fn snapshot(&mut self, force: bool) {
        let now = Instant::now();
        if !force
            && now.duration_since(self.last_undo_time) < Duration::from_millis(650)
            && !self.undo_stack.is_empty()
        {
            self.last_undo_time = now;
            return;
        }
        self.undo_stack.push(self.vault.notes.clone());
        if self.undo_stack.len() > 80 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        self.last_undo_time = now;
    }

    pub(crate) fn apply_note_change(&mut self, original_path: &str, mut new: Note, _pane: usize) {
        let Some(idx) = self.vault.note_index(original_path) else {
            return;
        };
        let old = self.vault.notes[idx].clone();
        if old.content_eq(&new) {
            return;
        }
        let structural = old.title != new.title || old.kind != new.kind;
        self.snapshot(!structural);
        let dir = self.vault.dir.clone();

        let trimmed = new.title.trim().replace('\n', " ");
        new.title = if trimmed.is_empty() {
            old.file_stem()
        } else {
            trimmed
        };

        let folder = old.folder();
        let mut new_path = old.path.clone();
        if new.title != old.title {
            let stem = model::sanitize_stem(&new.title);
            let candidate = if folder.is_empty() {
                format!("{stem}.md")
            } else {
                format!("{folder}/{stem}.md")
            };
            let taken =
                self.vault.notes.iter().any(|n| {
                    n.path != old.path && n.path.to_lowercase() == candidate.to_lowercase()
                });
            new_path = if taken {
                model::unique_note_path_excluding(&self.vault.notes, &folder, &new.title, &old.path)
            } else {
                candidate
            };
        }
        new.path = new_path.clone();
        new.updated = Utc::now().to_rfc3339();

        if new.path != old.path {
            if let Err(e) = storage::rename_note_file(&dir, &old.path, &new.path) {
                self.save_error = Some(e);
                return;
            }
            self.dirty_notes.remove(&old.path);
            if self.active_path.as_deref() == Some(&old.path) {
                self.active_path = Some(new.path.clone());
            }
            if self.secondary_path.as_deref() == Some(&old.path) {
                self.secondary_path = Some(new.path.clone());
            }
            for te in self.title_edit.iter_mut() {
                if te.path.as_deref() == Some(&old.path) {
                    te.path = Some(new.path.clone());
                }
            }
        }
        self.vault.notes[idx] = new.clone();
        self.dirty_notes.insert(new.path.clone());
        if self.dirty_since.is_none() {
            self.dirty_since = Some(Instant::now());
        }
    }

    pub(crate) fn commit_title_edits(&mut self) {
        for pane in 0..2 {
            let te = self.title_edit[pane].clone();
            let Some(path) = te.path else { continue };
            let Some(note) = self.vault.note(&path).cloned() else {
                continue;
            };
            let new_title = te.buf.trim().replace('\n', " ");
            if new_title.is_empty() || new_title == note.title {
                continue;
            }
            let mut updated = note;
            updated.title = new_title;
            self.apply_note_change(&path, updated, pane);
        }
    }

    pub(crate) fn flush_dirty(&mut self) -> bool {
        self.dirty_since = None;
        let paths: Vec<String> = self.dirty_notes.drain().collect();
        let mut ok = true;
        for path in paths {
            if let Some(note) = self.vault.note(&path).cloned()
                && let Err(e) = storage::write_note(&self.vault.dir, &note)
            {
                self.save_error = Some(e);
                ok = false;
            }
        }
        if ok {
            self.save_error = None;
        }
        ok
    }

    fn restore_notes(&mut self, notes: Vec<Note>) {
        let dir = self.vault.dir.clone();
        for note in &notes {
            let _ = storage::write_note(&dir, note);
        }
        for cur in &self.vault.notes {
            if !notes.iter().any(|n| n.path == cur.path) {
                let _ = storage::remove_note_file(&dir, &cur.path);
            }
        }
        self.vault.notes = notes;
        self.dirty_notes.clear();
        self.dirty_since = None;
        self.title_edit[0].path = None;
        self.title_edit[1].path = None;
        self.ensure_active();
        if let Some(sec) = self.secondary_path.clone()
            && self.vault.note(&sec).is_none()
        {
            self.secondary_path = None;
        }
    }

    fn undo(&mut self) {
        let Some(prev) = self.undo_stack.pop() else {
            self.status_message = "Nothing to undo".into();
            return;
        };
        self.redo_stack.push(self.vault.notes.clone());
        self.restore_notes(prev);
        self.status_message = "Undo".into();
    }

    fn redo(&mut self) {
        let Some(next) = self.redo_stack.pop() else {
            self.status_message = "Nothing to redo".into();
            return;
        };
        self.undo_stack.push(self.vault.notes.clone());
        self.restore_notes(next);
        self.status_message = "Redo".into();
    }

    // ------------------------------------------------------------------
    // Creating, deleting, importing, exporting
    // ------------------------------------------------------------------

    fn unique_folder_for_new_note(&self) -> String {
        self.active_folder()
    }

    pub(crate) fn create_note(&mut self, kind: NoteType, title: Option<&str>) {
        self.commit_title_edits();
        let folder = self.unique_folder_for_new_note();
        let title = title.unwrap_or(kind.default_title()).to_string();
        self.create_note_in(kind, &title, &folder);
    }

    pub(crate) fn create_note_in(&mut self, kind: NoteType, title: &str, folder: &str) {
        self.snapshot(true);
        let path = model::unique_note_path(&self.vault.notes, folder, title);
        let stem = model::file_stem_of(&path);
        let mut note = Note::new(kind, &stem, path.clone());
        if kind == NoteType::Todo {
            note.todo_style = self.settings.default_todo_style;
        }
        if let Err(e) = storage::write_note(&self.vault.dir, &note) {
            self.save_error = Some(e);
            return;
        }
        self.vault.notes.push(note.clone());
        self.active_path = Some(path);
        self.title_edit[0].path = None;
        self.title_edit[1].path = None;
        self.status_message = format!("Created {}", note.title);
        self.dirty_since = None;
    }

    fn duplicate_active(&mut self) {
        self.commit_title_edits();
        let Some(source) = self.active_note().cloned() else {
            return;
        };
        self.snapshot(true);
        match storage::duplicate_note(&self.vault.dir, &self.vault.notes, &source) {
            Ok(copy) => {
                self.vault.notes.push(copy.clone());
                self.active_path = Some(copy.path.clone());
                self.title_edit[0].path = None;
                self.status_message = format!("Duplicated as \"{}\"", copy.title);
            }
            Err(e) => self.save_error = Some(e),
        }
    }

    fn request_delete_active(&mut self) {
        let Some(path) = self.active_path.clone() else {
            return;
        };
        if self.settings.confirm_delete {
            self.confirm_delete = Some(path);
        } else {
            self.delete_note(&path);
        }
    }

    fn delete_note(&mut self, path: &str) {
        self.commit_title_edits();
        let Some(idx) = self.vault.note_index(path) else {
            return;
        };
        self.snapshot(true);
        let note = self.vault.notes.remove(idx);
        if let Err(e) = storage::trash_note(&self.vault.dir, &note.path) {
            self.save_error = Some(e);
        }
        self.dirty_notes.remove(&note.path);
        if self.active_path.as_deref() == Some(note.path.as_str()) {
            self.active_path = self.vault.notes.first().map(|n| n.path.clone());
        }
        if self.secondary_path.as_deref() == Some(note.path.as_str()) {
            self.secondary_path = None;
        }
        self.title_edit[0].path = None;
        self.title_edit[1].path = None;
        if self.cmd_open {
            // palette will refresh next frame
        }
        self.status_message = format!("\"{}\" moved to .trash", note.title);
    }

    fn export_current(&mut self) {
        let Some(note) = self.active_note().cloned() else {
            return;
        };
        let mut used = HashSet::new();
        match storage::export_note_markdown(&note, &storage::default_exports_dir(), &mut used) {
            Ok(path) => self.status_message = format!("Exported to {}", path.display()),
            Err(e) => self.save_error = Some(e),
        }
    }

    fn export_all(&mut self) {
        match storage::export_notes(&self.vault.notes) {
            Ok((count, dir)) => {
                self.status_message = format!("Exported {count} notes to {}", dir.display())
            }
            Err(e) => self.save_error = Some(e),
        }
    }

    fn import_file(&mut self, path: PathBuf) {
        let folder = self.active_folder();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if !matches!(ext.as_str(), "md" | "markdown" | "txt") {
            self.status_message = format!("Skipped {}: not a Markdown file", path.display());
            return;
        }
        self.snapshot(true);
        match storage::import_markdown_file(&self.vault.dir, &self.vault.notes, &path, &folder) {
            Ok(note) => {
                self.vault.notes.push(note.clone());
                self.active_path = Some(note.path.clone());
                self.title_edit[0].path = None;
                self.status_message = format!("Imported {}", note.title);
            }
            Err(e) => self.status_message = format!("Import failed: {e}"),
        }
    }

    fn import_pasted(&mut self) {
        if self.import_text.trim().is_empty() {
            self.status_message = "Nothing to import: paste some Markdown first".into();
            return;
        }
        let folder = self.active_folder();
        let text = self.import_text.clone();
        let title = self.import_title.clone();
        self.snapshot(true);
        match storage::import_markdown_text(
            &self.vault.dir,
            &self.vault.notes,
            &title,
            &text,
            &folder,
        ) {
            Ok(note) => {
                self.vault.notes.push(note.clone());
                self.active_path = Some(note.path.clone());
                self.title_edit[0].path = None;
                self.import_text.clear();
                self.import_title.clear();
                self.import_open = false;
                self.status_message = format!("Imported {}", note.title);
            }
            Err(e) => self.status_message = format!("Import failed: {e}"),
        }
    }

    // ------------------------------------------------------------------
    // Palettes and details
    // ------------------------------------------------------------------

    fn open_cmd_palette(&mut self) {
        self.cmd_open = true;
        self.cmd_query.clear();
        self.cmd_selected = 0;
        self.focus_cmd_input = true;
        self.new_open = false;
    }

    fn open_new_palette(&mut self) {
        self.new_open = true;
        self.new_query.clear();
        self.new_selected = 0;
        self.focus_new_input = true;
        self.cmd_open = false;
    }

    pub(crate) fn open_details(&mut self, note: &Note) {
        self.details_open = true;
        self.details_tags = note.tags.join(", ");
        self.details_aliases = note.aliases.join(", ");
        self.details_icon = note.icon.clone();
    }

    fn palette_entries(&self, q: &str) -> Vec<PaletteEntry> {
        let commands_only = q.starts_with('>');
        let needle = if commands_only {
            q.trim_start_matches('>').trim()
        } else {
            q
        };
        let mut entries: Vec<PaletteEntry> = Vec::new();
        if !commands_only {
            for note in self.vault.notes.iter().filter(|n| n.matches_query(needle)) {
                let snippet = if needle.is_empty() {
                    None
                } else {
                    let n = needle.to_lowercase();
                    note.body
                        .lines()
                        .find(|l| l.to_lowercase().contains(&n))
                        .map(|l| l.trim().chars().take(90).collect::<String>())
                };
                entries.push(PaletteEntry {
                    label: format!("{} {}", note.icon, note.display_title()),
                    hint: format!("{} · {}", note.kind.label(), note.path),
                    snippet,
                    action: PaletteAction::OpenNote(note.path.clone()),
                });
            }
            if !needle.is_empty() {
                entries.push(PaletteEntry {
                    label: format!("+ Create Document \"{needle}\""),
                    hint: "New Markdown note".into(),
                    snippet: None,
                    action: PaletteAction::Create(needle.to_string()),
                });
            }
        } else {
            let cmds: [(&str, &str, MenuAction); 18] = [
                ("New Note…", "Ctrl+N", MenuAction::NewNotePicker),
                ("New Folder…", "", MenuAction::NewFolder),
                ("Import Markdown…", "", MenuAction::ImportMarkdown),
                ("Save", "Ctrl+S", MenuAction::SaveAll),
                (
                    "Export Current as Markdown",
                    "Ctrl+E",
                    MenuAction::ExportCurrent,
                ),
                (
                    "Export All as Markdown",
                    "Ctrl+Shift+E",
                    MenuAction::ExportAll,
                ),
                ("Toggle Sidebar", "Ctrl+B", MenuAction::ToggleSidebar),
                ("Split View", "", MenuAction::ToggleSplit),
                ("Reading View", "Ctrl+Shift+R", MenuAction::ToggleReading),
                ("Focus Mode", "Ctrl+Shift+F", MenuAction::ToggleFocus),
                (
                    "Appearance…",
                    "",
                    MenuAction::OpenSettings(SettingsSection::Appearance),
                ),
                (
                    "Preferences…",
                    "Ctrl+,",
                    MenuAction::OpenSettings(SettingsSection::Editor),
                ),
                (
                    "Menu & Toolbar…",
                    "",
                    MenuAction::OpenSettings(SettingsSection::MenuToolbar),
                ),
                ("Keyboard Shortcuts", "F1", MenuAction::Shortcuts),
                ("Duplicate Note", "", MenuAction::DuplicateNote),
                ("Delete Note", "", MenuAction::DeleteNote),
                ("Reveal Vault Folder", "", MenuAction::RevealVault),
                ("Quit", "Ctrl+Q", MenuAction::Quit),
            ];
            let n = needle.to_lowercase();
            for (label, shortcut, action) in cmds {
                if n.is_empty() || label.to_lowercase().contains(&n) {
                    entries.push(PaletteEntry {
                        label: label.to_string(),
                        hint: if shortcut.is_empty() {
                            "Command".into()
                        } else {
                            format!("Command · {shortcut}")
                        },
                        snippet: None,
                        action: PaletteAction::Menu(action),
                    });
                }
            }
        }
        entries
    }

    // ------------------------------------------------------------------
    // Actions
    // ------------------------------------------------------------------

    pub(crate) fn handle_action(&mut self, ctx: &egui::Context, action: MenuAction) {
        match action {
            MenuAction::NewNotePicker => self.open_new_palette(),
            MenuAction::NewNote(kind) => self.create_note(kind, None),
            MenuAction::NewFolder => {
                self.new_folder_open = true;
                self.new_folder_name.clear();
                self.folder_error.clear();
            }
            MenuAction::ImportMarkdown => {
                self.import_open = true;
                self.import_title.clear();
            }
            MenuAction::SaveAll => {
                self.commit_title_edits();
                if self.flush_dirty() {
                    self.status_message = "Saved".into();
                }
            }
            MenuAction::ExportCurrent => self.export_current(),
            MenuAction::ExportAll => self.export_all(),
            MenuAction::DuplicateNote => self.duplicate_active(),
            MenuAction::DeleteNote => self.request_delete_active(),
            MenuAction::RevealVault => open_path(&self.vault.dir),
            MenuAction::Quit => {
                self.commit_title_edits();
                self.flush_dirty();
                let _ = self.settings.save();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            MenuAction::ToggleSidebar => {
                self.sidebar_open = !self.sidebar_open;
                self.settings.sidebar_open = self.sidebar_open;
                self.settings_dirty = true;
            }
            MenuAction::ToggleSplit => {
                self.split_view = !self.split_view;
                if self.split_view
                    && (self.secondary_path.is_none() || self.secondary_path == self.active_path)
                {
                    self.secondary_path = self
                        .vault
                        .notes
                        .iter()
                        .find(|n| Some(&n.path) != self.active_path.as_ref())
                        .map(|n| n.path.clone());
                }
            }
            MenuAction::ToggleReading => self.reading_view = !self.reading_view,
            MenuAction::ToggleFocus => self.focus_mode = !self.focus_mode,
            MenuAction::SetTheme(theme) => {
                self.settings.theme = theme;
                self.settings_dirty = true;
                self.refresh_theme(ctx);
            }
            MenuAction::ZoomIn => {
                self.settings.font_size = (self.settings.font_size + 1.0).min(26.0);
                self.settings_dirty = true;
                self.refresh_theme(ctx);
            }
            MenuAction::ZoomOut => {
                self.settings.font_size = (self.settings.font_size - 1.0).max(11.0);
                self.settings_dirty = true;
                self.refresh_theme(ctx);
            }
            MenuAction::ZoomReset => {
                self.settings.font_size = 15.0;
                self.settings_dirty = true;
                self.refresh_theme(ctx);
            }
            MenuAction::CommandPalette => self.open_cmd_palette(),
            MenuAction::OpenSettings(section) => self.settings_open = Some(section),
            MenuAction::Shortcuts => self.shortcuts_open = true,
        }
    }

    // ------------------------------------------------------------------
    // Global menu model
    // ------------------------------------------------------------------

    fn build_menu(&self) -> Vec<MenuEntry> {
        use MenuAction as A;
        let new_sub = MenuEntry::submenu(
            "New",
            NoteType::ALL
                .iter()
                .map(|k| MenuEntry::item(&format!("{}  {}", k.icon(), k.label()), A::NewNote(*k)))
                .collect(),
        );
        vec![
            MenuEntry::submenu(
                "File",
                vec![
                    MenuEntry::item("New Note…", A::NewNotePicker).with_shortcut("Ctrl+N"),
                    new_sub,
                    MenuEntry::item("New Folder…", A::NewFolder),
                    MenuEntry::sep(),
                    MenuEntry::item("Import Markdown…", A::ImportMarkdown),
                    MenuEntry::item("Save", A::SaveAll).with_shortcut("Ctrl+S"),
                    MenuEntry::sep(),
                    MenuEntry::item("Export Current as Markdown", A::ExportCurrent)
                        .with_shortcut("Ctrl+E"),
                    MenuEntry::item("Export All as Markdown", A::ExportAll)
                        .with_shortcut("Ctrl+Shift+E"),
                    MenuEntry::sep(),
                    MenuEntry::item("Duplicate Note", A::DuplicateNote),
                    MenuEntry::item("Delete Note", A::DeleteNote),
                    MenuEntry::item("Reveal Vault Folder", A::RevealVault),
                    MenuEntry::sep(),
                    MenuEntry::item("Quit", A::Quit).with_shortcut("Ctrl+Q"),
                ],
            ),
            MenuEntry::submenu(
                "View",
                vec![
                    MenuEntry::toggle("Sidebar", A::ToggleSidebar, self.sidebar_open)
                        .with_shortcut("Ctrl+B"),
                    MenuEntry::toggle("Split View", A::ToggleSplit, self.split_view),
                    MenuEntry::toggle("Reading View", A::ToggleReading, self.reading_view)
                        .with_shortcut("Ctrl+Shift+R"),
                    MenuEntry::toggle("Focus Mode", A::ToggleFocus, self.focus_mode)
                        .with_shortcut("Ctrl+Shift+F"),
                    MenuEntry::sep(),
                    MenuEntry::submenu(
                        "Theme",
                        ThemePref::ALL
                            .iter()
                            .map(|t| {
                                MenuEntry::toggle(
                                    t.label(),
                                    A::SetTheme(*t),
                                    self.settings.theme == *t,
                                )
                            })
                            .collect(),
                    ),
                    MenuEntry::sep(),
                    MenuEntry::item("Zoom In", A::ZoomIn).with_shortcut("Ctrl+="),
                    MenuEntry::item("Zoom Out", A::ZoomOut).with_shortcut("Ctrl+-"),
                    MenuEntry::item("Reset Zoom", A::ZoomReset).with_shortcut("Ctrl+0"),
                    MenuEntry::sep(),
                    MenuEntry::item("Command Palette", A::CommandPalette).with_shortcut("Ctrl+K"),
                ],
            ),
            MenuEntry::submenu(
                "Tools",
                vec![
                    MenuEntry::submenu(
                        "Export as Markdown",
                        vec![
                            MenuEntry::item("Current Note", A::ExportCurrent)
                                .with_shortcut("Ctrl+E"),
                            MenuEntry::item("All Notes", A::ExportAll)
                                .with_shortcut("Ctrl+Shift+E"),
                        ],
                    ),
                    MenuEntry::item("Import Markdown…", A::ImportMarkdown),
                    MenuEntry::sep(),
                    MenuEntry::item("Appearance…", A::OpenSettings(SettingsSection::Appearance)),
                    MenuEntry::item("Preferences…", A::OpenSettings(SettingsSection::Editor))
                        .with_shortcut("Ctrl+,"),
                    MenuEntry::item(
                        "Menu & Toolbar…",
                        A::OpenSettings(SettingsSection::MenuToolbar),
                    ),
                    MenuEntry::sep(),
                    MenuEntry::item("Command Palette", A::CommandPalette).with_shortcut("Ctrl+K"),
                    MenuEntry::item("Keyboard Shortcuts", A::Shortcuts).with_shortcut("F1"),
                ],
            ),
        ]
    }

    // ------------------------------------------------------------------
    // Top bar (global menu + optional toolbar)
    // ------------------------------------------------------------------

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        if self.focus_mode {
            egui::Area::new(Id::new("focus_exit"))
                .anchor(Align2::RIGHT_TOP, [-12.0, 12.0])
                .show(ctx, |ui| {
                    if ui.button("Exit focus (Esc)").clicked() {
                        self.focus_mode = false;
                    }
                });
            return;
        }
        let entries = self.build_menu();
        let system_active =
            self.settings.global_menu == GlobalMenuMode::SystemPanel && self.gm.is_registered();
        let mut action: Option<MenuAction> = None;

        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(pal.canvas_bg)
                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                    .inner_margin(Margin::symmetric(10, 5)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if !system_active {
                        ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                        for entry in &entries {
                            if entry.children.is_empty() {
                                continue;
                            }
                            ui.menu_button(&entry.label, |ui| {
                                render_menu_children(ui, &entry.children, &mut action, &pal);
                            });
                        }
                    }
                    if self.settings.show_toolbar {
                        ui.separator();
                        ui.spacing_mut().button_padding = vec2(7.0, 3.0);
                        let btn = |ui: &mut Ui, label: &str| {
                            ui.add(egui::Button::new(RichText::new(label).small()).frame(false))
                        };
                        if btn(ui, "Sidebar")
                            .on_hover_text("Toggle sidebar (Ctrl+B)")
                            .clicked()
                        {
                            action = Some(MenuAction::ToggleSidebar);
                        }
                        if btn(ui, "New").on_hover_text("New note (Ctrl+N)").clicked() {
                            action = Some(MenuAction::NewNotePicker);
                        }
                        if btn(ui, "Search")
                            .on_hover_text("Search notes and commands (Ctrl+K)")
                            .clicked()
                        {
                            action = Some(MenuAction::CommandPalette);
                        }
                        if btn(ui, "Export")
                            .on_hover_text("Export as Markdown (Ctrl+E)")
                            .clicked()
                        {
                            action = Some(MenuAction::ExportCurrent);
                        }
                        if btn(ui, "Split").on_hover_text("Split view").clicked() {
                            action = Some(MenuAction::ToggleSplit);
                        }
                        let theme_label = if self.dark() { "Light" } else { "Dark" };
                        if btn(ui, theme_label)
                            .on_hover_text("Switch theme (Ctrl+Shift+D)")
                            .clicked()
                        {
                            let next = if self.dark() {
                                ThemePref::Light
                            } else {
                                ThemePref::Dark
                            };
                            action = Some(MenuAction::SetTheme(next));
                        }
                        if btn(ui, "Settings")
                            .on_hover_text("Settings (Ctrl+,)")
                            .clicked()
                        {
                            action = Some(MenuAction::OpenSettings(SettingsSection::Appearance));
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.settings.show_status {
                            let (status, color) = if let Some(err) = &self.save_error {
                                (err.as_str(), Color32::from_rgb(255, 120, 120))
                            } else if self.dirty_since.is_some() {
                                ("Saving…", pal.text_secondary)
                            } else {
                                (self.status_message.as_str(), pal.text_secondary)
                            };
                            ui.label(RichText::new(status).small().color(color))
                                .on_hover_text(status);
                        }
                    });
                });
            });

        if self.settings.global_menu == GlobalMenuMode::SystemPanel {
            self.gm.update_menu(&entries);
        }
        if let Some(a) = action {
            self.pending_action = Some(a);
        }
    }

    // ------------------------------------------------------------------
    // Sidebar
    // ------------------------------------------------------------------

    fn sidebar_rows(&self) -> Vec<SidebarRow> {
        let q = self.sidebar_search.trim().to_lowercase();
        let filtered: Vec<&Note> = self
            .vault
            .notes
            .iter()
            .filter(|n| q.is_empty() || n.matches_query(&q))
            .collect();
        let mut rows = Vec::new();
        fn children(
            rows: &mut Vec<SidebarRow>,
            filtered: &[&Note],
            folders: &[String],
            parent: &str,
            depth: usize,
            collapsed: &HashSet<String>,
        ) {
            let mut subs: Vec<&String> = folders
                .iter()
                .filter(|f| model::note_folder(f) == parent)
                .collect();
            subs.sort();
            for f in subs {
                let count = filtered
                    .iter()
                    .filter(|n| {
                        n.folder() == f.as_str() || n.folder().starts_with(&format!("{f}/"))
                    })
                    .count();
                if count == 0 && !filtered.is_empty() && filtered.len() < 100000 {
                    // keep empty folders out only when a search hides all notes
                }
                let expanded = !collapsed.contains(f);
                let name = f.rsplit('/').next().unwrap_or(f).to_string();
                let _ = name;
                rows.push(SidebarRow::Folder {
                    path: f.clone(),
                    depth,
                    expanded,
                    count,
                });
                if expanded {
                    children(rows, filtered, folders, f, depth + 1, collapsed);
                }
            }
            let mut notes: Vec<&&Note> = filtered.iter().filter(|n| n.folder() == parent).collect();
            notes.sort_by_key(|a| a.title.to_lowercase());
            for n in notes {
                rows.push(SidebarRow::Note {
                    path: n.path.clone(),
                    depth,
                });
            }
        }
        children(
            &mut rows,
            &filtered,
            &self.vault.folders(),
            "",
            0,
            &self.collapsed_folders,
        );
        rows
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        if !self.sidebar_open || self.focus_mode {
            return;
        }
        let pal = self.pal();
        let width = self.settings.sidebar_width.clamp(190.0, 440.0);
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(width)
            .frame(
                egui::Frame::new()
                    .fill(pal.sidebar_bg)
                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                    .inner_margin(Margin::symmetric(10, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let plus = egui::Button::new(
                        RichText::new("+")
                            .size(self.settings.font_size + 5.0)
                            .strong(),
                    )
                    .fill(pal.accent)
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(8))
                    .min_size(vec2(32.0, 28.0));
                    if ui
                        .add(plus)
                        .on_hover_text("New note — choose a type (Ctrl+N)")
                        .clicked()
                    {
                        self.pending_action = Some(MenuAction::NewNotePicker);
                    }
                    let search_w = (ui.available_width() - 4.0).max(60.0);
                    ui.add(
                        TextEdit::singleline(&mut self.sidebar_search)
                            .hint_text("Search notes…")
                            .desired_width(search_w)
                            .font(FontId::proportional(self.settings.font_size - 1.0)),
                    );
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(RichText::new("+ Folder").small()).frame(false))
                        .on_hover_text("New folder")
                        .clicked()
                    {
                        self.pending_action = Some(MenuAction::NewFolder);
                    }
                    let n = self.vault.notes.len();
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{n} notes"))
                                .small()
                                .color(pal.text_secondary),
                        );
                    });
                });
                ui.separator();

                // Favorites
                let favs: Vec<(String, String, String)> = self
                    .vault
                    .notes
                    .iter()
                    .filter(|n| n.favorite && n.matches_query(self.sidebar_search.trim()))
                    .map(|n| {
                        (
                            n.path.clone(),
                            format!("{} {}", n.icon, n.display_title()),
                            format!("{} {}", n.kind.label(), n.path),
                        )
                    })
                    .collect();
                if !favs.is_empty() {
                    ui.label(
                        RichText::new("FAVORITES")
                            .small()
                            .strong()
                            .color(pal.text_secondary),
                    );
                    for (path, label, tip) in favs {
                        let selected = self.active_path.as_deref() == Some(path.as_str());
                        let resp = ui.selectable_label(
                            selected,
                            RichText::new(label).size(self.settings.font_size - 1.0),
                        );
                        let resp = resp.on_hover_text(tip);
                        if resp.clicked() {
                            self.select_note(&path);
                        }
                        self.note_context_menu(resp, &path);
                    }
                    ui.add_space(6.0);
                }

                // Tags
                let tags = self.vault.all_tags();
                if !tags.is_empty() {
                    ui.label(
                        RichText::new("TAGS")
                            .small()
                            .strong()
                            .color(pal.text_secondary),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for tag in tags {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!("#{tag}")).small().color(pal.accent),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                self.sidebar_search = format!("#{tag}");
                            }
                        }
                    });
                    ui.add_space(4.0);
                }

                // Tree
                ScrollArea::vertical()
                    .id_salt("sidebar_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let rows = self.sidebar_rows();
                        if rows.is_empty() {
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new("No notes match your search.")
                                    .small()
                                    .color(pal.text_secondary),
                            );
                        }
                        for row in rows {
                            match row {
                                SidebarRow::Folder {
                                    path,
                                    depth,
                                    expanded,
                                    count,
                                } => {
                                    ui.horizontal(|ui| {
                                        ui.add_space(depth as f32 * 12.0);
                                        let arrow = if expanded { "▾" } else { "▸" };
                                        let name = path.rsplit('/').next().unwrap_or(&path);
                                        let label = format!("{arrow} 📁 {name}  ({count})");
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(label)
                                                        .size(self.settings.font_size - 1.0)
                                                        .color(pal.text_primary),
                                                )
                                                .frame(false),
                                            )
                                            .clicked()
                                            && !self.collapsed_folders.remove(&path)
                                        {
                                            self.collapsed_folders.insert(path.clone());
                                        }
                                    });
                                }
                                SidebarRow::Note { path, depth } => {
                                    let Some(note) = self.vault.note(&path).cloned() else {
                                        continue;
                                    };
                                    ui.horizontal(|ui| {
                                        ui.add_space(depth as f32 * 12.0 + 4.0);
                                        let selected =
                                            self.active_path.as_deref() == Some(path.as_str());
                                        let label =
                                            format!("{} {}", note.icon, note.display_title());
                                        let resp = ui
                                            .selectable_label(
                                                selected,
                                                RichText::new(label)
                                                    .size(self.settings.font_size - 1.0),
                                            )
                                            .on_hover_text(format!(
                                                "{} · {}",
                                                note.kind.label(),
                                                note.path
                                            ));
                                        if resp.clicked() {
                                            self.select_note(&path);
                                        }
                                        self.note_context_menu(resp, &path);
                                    });
                                }
                            }
                        }
                    });
            });
    }

    fn note_context_menu(&mut self, resp: egui::Response, path: &str) {
        resp.context_menu(|ui| {
            ui.set_min_width(160.0);
            if ui.button("Duplicate").clicked() {
                self.active_path = Some(path.to_string());
                self.pending_action = Some(MenuAction::DuplicateNote);
                ui.close_menu();
            }
            if ui.button("Export as Markdown").clicked() {
                self.active_path = Some(path.to_string());
                self.pending_action = Some(MenuAction::ExportCurrent);
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Delete").clicked() {
                self.active_path = Some(path.to_string());
                self.pending_action = Some(MenuAction::DeleteNote);
                ui.close_menu();
            }
        });
    }

    // ------------------------------------------------------------------
    // Palettes
    // ------------------------------------------------------------------

    fn render_command_palette(&mut self, ctx: &egui::Context) {
        if !self.cmd_open {
            return;
        }
        let mut open = self.cmd_open;
        let q = self.cmd_query.trim().to_lowercase();
        let entries = self.palette_entries(&q);

        let down = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown));
        let up = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp));
        let enter = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        if !entries.is_empty() {
            if down {
                self.cmd_selected = (self.cmd_selected + 1) % entries.len();
            } else if up {
                self.cmd_selected = (self.cmd_selected + entries.len() - 1) % entries.len();
            }
            if self.cmd_selected >= entries.len() {
                self.cmd_selected = 0;
            }
        } else {
            self.cmd_selected = 0;
        }

        let mut chosen: Option<PaletteAction> = None;
        egui::Window::new("Command Palette")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_TOP, [0.0, 80.0])
            .fixed_size([460.0, 340.0])
            .show(ctx, |ui| {
                let resp = ui.add(
                    TextEdit::singleline(&mut self.cmd_query)
                        .hint_text("Search notes, or type > for commands…")
                        .desired_width(f32::INFINITY),
                );
                if self.focus_cmd_input {
                    resp.request_focus();
                    self.focus_cmd_input = false;
                }
                if resp.changed() {
                    self.cmd_selected = 0;
                }
                ui.add_space(6.0);
                ScrollArea::vertical().max_height(250.0).show(ui, |ui| {
                    if entries.is_empty() {
                        ui.label(RichText::new("No matches").small().weak());
                    }
                    for (i, entry) in entries.iter().enumerate() {
                        let selected = i == self.cmd_selected;
                        if ui
                            .selectable_label(selected, &entry.label)
                            .on_hover_text(&entry.hint)
                            .clicked()
                        {
                            chosen = Some(match &entry.action {
                                PaletteAction::OpenNote(p) => PaletteAction::OpenNote(p.clone()),
                                PaletteAction::Create(t) => PaletteAction::Create(t.clone()),
                                PaletteAction::Menu(a) => PaletteAction::Menu(a.clone()),
                            });
                        }
                        if let Some(snippet) = &entry.snippet {
                            ui.label(RichText::new(format!("    {snippet}")).small().weak());
                        }
                    }
                });
                ui.separator();
                ui.label(
                    RichText::new("Type a title to create a Document, or > for commands")
                        .small()
                        .weak(),
                );
            });

        if !open {
            self.cmd_open = false;
        }
        if chosen.is_none()
            && enter
            && let Some(entry) = entries.get(self.cmd_selected)
        {
            chosen = Some(match &entry.action {
                PaletteAction::OpenNote(p) => PaletteAction::OpenNote(p.clone()),
                PaletteAction::Create(t) => PaletteAction::Create(t.clone()),
                PaletteAction::Menu(a) => PaletteAction::Menu(a.clone()),
            });
        }
        if let Some(action) = chosen {
            self.cmd_open = false;
            match action {
                PaletteAction::OpenNote(path) => self.select_note(&path),
                PaletteAction::Create(title) => self.create_note(NoteType::Document, Some(&title)),
                PaletteAction::Menu(menu_action) => self.handle_action(ctx, menu_action),
            }
        }
    }

    fn render_new_note_palette(&mut self, ctx: &egui::Context) {
        if !self.new_open {
            return;
        }
        let pal = self.pal();
        let mut open = self.new_open;
        let q = self.new_query.trim().to_lowercase();
        let kinds: Vec<NoteType> = NoteType::ALL
            .into_iter()
            .filter(|k| {
                q.is_empty()
                    || k.label().to_lowercase().contains(&q)
                    || k.description().to_lowercase().contains(&q)
                    || k.key().contains(&q)
            })
            .collect();

        let right = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowRight));
        let left = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowLeft));
        let down = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown));
        let up = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp));
        let enter = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        if kinds.is_empty() {
            self.new_selected = 0;
        } else {
            let n = kinds.len();
            if right || down {
                self.new_selected = (self.new_selected + 1) % n;
            } else if left || up {
                self.new_selected = (self.new_selected + n - 1) % n;
            }
            if self.new_selected >= n {
                self.new_selected = 0;
            }
        }

        let mut chosen: Option<NoteType> = None;
        egui::Window::new("New Note")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_TOP, [0.0, 80.0])
            .fixed_size([460.0, 340.0])
            .show(ctx, |ui| {
                let resp = ui.add(
                    TextEdit::singleline(&mut self.new_query)
                        .hint_text("What kind of note are you making?")
                        .desired_width(f32::INFINITY),
                );
                if self.focus_new_input {
                    resp.request_focus();
                    self.focus_new_input = false;
                }
                if resp.changed() {
                    self.new_selected = 0;
                }
                ui.add_space(6.0);
                ScrollArea::vertical().max_height(238.0).show(ui, |ui| {
                    if kinds.is_empty() {
                        ui.label(RichText::new("No note types match.").small().weak());
                    }
                    let cols = 2usize;
                    let rows = kinds.len().div_ceil(cols);
                    let spacing = 8.0;
                    let col_w = ((ui.available_width() - spacing) / 2.0 - 8.0).max(120.0);
                    for row in 0..rows {
                        ui.horizontal(|ui| {
                            for col in 0..cols {
                                let idx = row * cols + col;
                                let Some(kind) = kinds.get(idx) else {
                                    continue;
                                };
                                let selected = idx == self.new_selected;
                                let fill = if selected {
                                    pal.pill_selected_bg
                                } else {
                                    pal.surface_bg
                                };
                                let stroke_col = if selected { pal.accent } else { pal.hairline };
                                let (rect, resp) =
                                    ui.allocate_exact_size(vec2(col_w, 70.0), egui::Sense::click());
                                if ui.is_rect_visible(rect) {
                                    let painter = ui.painter();
                                    painter.rect_filled(rect, CornerRadius::same(10), fill);
                                    painter.rect_stroke(
                                        rect,
                                        CornerRadius::same(10),
                                        Stroke::new(
                                            if selected { 1.4_f32 } else { 1.0_f32 },
                                            stroke_col,
                                        ),
                                        egui::StrokeKind::Inside,
                                    );
                                    let title = painter.layout(
                                        format!("{}  {}", kind.icon(), kind.label()),
                                        FontId::proportional(self.settings.font_size),
                                        pal.text_primary,
                                        col_w - 20.0,
                                    );
                                    let desc = painter.layout(
                                        kind.description().to_string(),
                                        FontId::proportional(
                                            (self.settings.font_size - 3.0).max(10.0),
                                        ),
                                        pal.text_secondary,
                                        col_w - 20.0,
                                    );
                                    let pos = rect.min + vec2(10.0, 7.0);
                                    let title_h = title.size().y;
                                    painter.galley(pos, title, pal.text_primary);
                                    painter.galley(
                                        pos + vec2(0.0, title_h + 4.0),
                                        desc,
                                        pal.text_secondary,
                                    );
                                }
                                if resp.clicked() {
                                    chosen = Some(*kind);
                                }
                            }
                        });
                        ui.add_space(5.0);
                    }
                });
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Arrows to choose · Enter to create · Esc to close")
                        .small()
                        .color(pal.text_secondary),
                );
            });

        if !open {
            self.new_open = false;
        }
        if chosen.is_none()
            && enter
            && let Some(kind) = kinds.get(self.new_selected)
        {
            chosen = Some(*kind);
        }
        if let Some(kind) = chosen {
            self.new_open = false;
            self.create_note(kind, None);
        }
    }

    // ------------------------------------------------------------------
    // Modals
    // ------------------------------------------------------------------

    fn render_settings_modal(&mut self, ctx: &egui::Context) {
        let Some(mut sec) = self.settings_open else {
            return;
        };
        let mut close = false;
        let mut reload_vault = false;
        let modal = egui::Modal::new(Id::new("settings_modal")).show(ctx, |ui| {
            ui.set_width(860.0);
            let pal = self.pal();
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(168.0);
                    ui.label(
                        RichText::new("Settings")
                            .font(FontId::proportional(20.0))
                            .strong(),
                    );
                    ui.add_space(8.0);
                    for s in SettingsSection::ALL {
                        if ui
                            .selectable_label(sec == s, RichText::new(s.label()).size(14.0))
                            .clicked()
                        {
                            sec = s;
                        }
                    }
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Changes apply immediately and are saved to settings.json.")
                            .small()
                            .color(pal.text_secondary),
                    );
                });
                ui.separator();
                ScrollArea::vertical()
                    .id_salt("settings_scroll")
                    .max_height(500.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_min_width(620.0);
                            ui.add_space(2.0);
                            match sec {
                                SettingsSection::Appearance => self.settings_appearance(ui),
                                SettingsSection::Editor => self.settings_editor(ui),
                                SettingsSection::Notes => self.settings_notes(ui),
                                SettingsSection::Files => {
                                    reload_vault = self.settings_files(ui);
                                }
                                SettingsSection::MenuToolbar => self.settings_menu(ui),
                                SettingsSection::Shortcuts => self.shortcuts_table(ui),
                                SettingsSection::About => self.settings_about(ui),
                            }
                        });
                    });
            });
            ui.add_space(6.0);
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Reset settings to defaults").clicked() {
                    self.settings = Settings::default();
                    self.settings.sidebar_open = self.sidebar_open;
                    self.settings_dirty = true;
                    self.applied_theme_key.clear();
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            });
        });
        let _ = modal;
        if reload_vault {
            let dir = self.settings.vault_dir();
            self.commit_title_edits();
            self.dirty_notes.clear();
            self.dirty_since = None;
            self.vault = storage::load_vault(&dir);
            self.ensure_active();
            self.title_edit[0].path = None;
            self.title_edit[1].path = None;
            self.status_message = format!(
                "Loaded vault {} ({} notes)",
                dir.display(),
                self.vault.notes.len()
            );
        }
        if close || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.settings_open = None;
        } else {
            self.settings_open = Some(sec);
        }
    }

    fn settings_appearance(&mut self, ui: &mut Ui) {
        let mut changed = false;
        ui.label(
            RichText::new("Appearance")
                .font(FontId::proportional(18.0))
                .strong(),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Theme");
            for t in ThemePref::ALL {
                if ui
                    .selectable_label(self.settings.theme == t, t.label())
                    .clicked()
                {
                    self.settings.theme = t;
                    changed = true;
                }
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Accent color");
            let presets = [
                "#0A84FF", "#34C759", "#FF9F0A", "#FF375F", "#BF5AF2", "#5E5CE6", "#64D2FF",
            ];
            for hex in presets {
                let col = crate::settings::parse_hex_color(hex)
                    .unwrap_or(Color32::from_rgb(10, 132, 255));
                let selected = self.settings.accent.eq_ignore_ascii_case(hex);
                let (rect, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::click());
                ui.painter().circle_filled(rect.center(), 9.0, col);
                if selected {
                    ui.painter().circle_stroke(
                        rect.center(),
                        10.5,
                        Stroke::new(1.5_f32, self.pal().text_primary),
                    );
                }
                if resp.clicked() {
                    self.settings.accent = hex.to_string();
                    changed = true;
                }
            }
            if ui
                .add(TextEdit::singleline(&mut self.settings.accent).desired_width(90.0))
                .changed()
            {
                changed = true;
            }
        });
        ui.add_space(6.0);
        ui.add(
            egui::Slider::new(&mut self.settings.font_size, 11.0..=26.0)
                .step_by(0.5)
                .text("Font size"),
        );
        ui.add(
            egui::Slider::new(&mut self.settings.line_spacing, 1.1..=2.0)
                .step_by(0.05)
                .text("Line spacing"),
        );
        ui.add(
            egui::Slider::new(&mut self.settings.editor_width, 520.0..=1100.0)
                .step_by(10.0)
                .text("Editor width"),
        );
        ui.add(
            egui::Slider::new(&mut self.settings.sidebar_width, 190.0..=440.0)
                .step_by(5.0)
                .text("Sidebar width"),
        );
        changed |= ui
            .checkbox(&mut self.settings.show_word_count, "Show word count")
            .changed();
        changed |= ui
            .checkbox(
                &mut self.settings.show_status,
                "Show status text in the top bar",
            )
            .changed();
        if changed {
            self.settings_dirty = true;
        }
    }

    fn settings_editor(&mut self, ui: &mut Ui) {
        let mut changed = false;
        ui.label(
            RichText::new("Editor")
                .font(FontId::proportional(18.0))
                .strong(),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Default note type");
            let mut kind = self.settings.default_note_type;
            egui::ComboBox::from_id_salt("default_note_type")
                .selected_text(kind.label())
                .show_ui(ui, |ui| {
                    for k in NoteType::ALL {
                        ui.selectable_value(&mut kind, k, format!("{} {}", k.icon(), k.label()));
                    }
                });
            if kind != self.settings.default_note_type {
                self.settings.default_note_type = kind;
                changed = true;
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Default todo bullet style");
            let mut style = self.settings.default_todo_style;
            egui::ComboBox::from_id_salt("default_todo_style")
                .selected_text(style.label())
                .show_ui(ui, |ui| {
                    for s in TodoStyle::ALL {
                        ui.selectable_value(&mut style, s, s.label());
                    }
                });
            if style != self.settings.default_todo_style {
                self.settings.default_todo_style = style;
                changed = true;
            }
        });
        ui.add_space(6.0);
        ui.add(
            egui::Slider::new(&mut self.settings.autosave_ms, 100..=3000)
                .step_by(50.0)
                .text("Autosave delay (ms)"),
        );
        changed |= ui
            .checkbox(
                &mut self.settings.confirm_delete,
                "Ask before deleting a note (deleted notes go to .trash)",
            )
            .changed();
        ui.add_space(8.0);
        ui.label(
            RichText::new("Document notes use live preview. Press Ctrl+Shift+R for Reading View to see images and tables rendered.")
                .small()
                .color(self.pal().text_secondary),
        );
        if changed {
            self.settings_dirty = true;
        }
    }

    fn settings_notes(&mut self, ui: &mut Ui) {
        let mut changed = false;
        let pal = self.pal();
        ui.label(
            RichText::new("Notes")
                .font(FontId::proportional(18.0))
                .strong(),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Date format (journal and meeting):");
            if ui
                .add(TextEdit::singleline(&mut self.settings.date_format).desired_width(140.0))
                .changed()
            {
                changed = true;
            }
            ui.label(
                RichText::new("example: %Y-%m-%d")
                    .small()
                    .color(pal.text_secondary),
            );
        });
        changed |= ui
            .checkbox(
                &mut self.settings.show_word_count,
                "Show word count in the note footer",
            )
            .changed();
        changed |= ui
            .checkbox(
                &mut self.settings.confirm_delete,
                "Confirm before moving a note to .trash",
            )
            .changed();
        ui.add_space(10.0);
        ui.label(RichText::new("Note types").strong());
        for k in NoteType::ALL {
            ui.label(
                RichText::new(format!("{}  {} — {}", k.icon(), k.label(), k.description()))
                    .small()
                    .color(pal.text_secondary),
            );
        }
        ui.add_space(8.0);
        ui.label(
            RichText::new(format!(
                "{} notes in {} folders. Each note is one .md file.",
                self.vault.notes.len(),
                self.vault.folders().len()
            ))
            .small()
            .color(pal.text_secondary),
        );
        if changed {
            self.settings_dirty = true;
        }
    }

    /// Returns true when the vault should be reloaded from disk.
    fn settings_files(&mut self, ui: &mut Ui) -> bool {
        let mut changed = false;
        let mut reload = false;
        let pal = self.pal();
        ui.label(
            RichText::new("Files")
                .font(FontId::proportional(18.0))
                .strong(),
        );
        ui.add_space(6.0);
        ui.label("Vault folder (one .md file per note)");
        ui.add(
            TextEdit::singleline(&mut self.settings.vault_path)
                .hint_text(default_vault_hint().as_str())
                .desired_width(f32::INFINITY),
        );
        if ui.button("Use this folder").clicked() {
            changed = true;
            reload = true;
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!("Current vault: {}", self.vault.dir.display()))
                .small()
                .color(pal.text_secondary),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Open vault folder").clicked() {
                open_path(&self.vault.dir);
            }
            if ui.button("Export all notes…").clicked() {
                self.pending_action = Some(MenuAction::ExportAll);
            }
        });
        if !self.vault.warnings.is_empty() {
            ui.add_space(6.0);
            for w in &self.vault.warnings {
                ui.label(
                    RichText::new(w)
                        .small()
                        .color(Color32::from_rgb(255, 150, 120)),
                );
            }
        }
        if changed {
            self.settings_dirty = true;
        }
        reload
    }

    fn settings_menu(&mut self, ui: &mut Ui) {
        let mut changed = false;
        let pal = self.pal();
        ui.label(
            RichText::new("Menu & Toolbar")
                .font(FontId::proportional(18.0))
                .strong(),
        );
        ui.add_space(6.0);
        ui.label("Global menu");
        for mode in GlobalMenuMode::ALL {
            if ui
                .radio(self.settings.global_menu == mode, mode.label())
                .changed()
            {
                self.settings.global_menu = mode;
                changed = true;
            }
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "System panel exports File / View / Tools to the KDE Plasma Global Menu applet on X11. If the panel has no Global Menu, or the session is Wayland, the menu stays in the app window. You can also keep the in-window menu with System panel on some setups by switching back.",
            )
            .small()
            .color(pal.text_secondary),
        );
        ui.label(
            RichText::new(&self.gm.status)
                .small()
                .color(pal.text_secondary),
        );
        ui.add_space(10.0);
        changed |= ui
            .checkbox(
                &mut self.settings.show_toolbar,
                "Show toolbar buttons next to the menu (sidebar, new, search, export, split, theme, settings)",
            )
            .changed();
        ui.add_space(8.0);
        ui.label(
            RichText::new("The menu bar is always available. With no toolbar and the panel global menu, the app has more room for the note.")
                .small()
                .color(pal.text_secondary),
        );
        if changed {
            self.settings_dirty = true;
        }
    }

    fn shortcuts_table(&self, ui: &mut Ui) {
        ui.label(
            RichText::new("Keyboard Shortcuts")
                .font(FontId::proportional(18.0))
                .strong(),
        );
        ui.add_space(6.0);
        egui::Grid::new("shortcuts_grid")
            .num_columns(2)
            .spacing([24.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                for (name, keys) in SHORTCUTS {
                    ui.label(name);
                    ui.label(RichText::new(keys).monospace());
                    ui.end_row();
                }
            });
    }

    fn settings_about(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        ui.label(
            RichText::new("About Nusty")
                .font(FontId::proportional(18.0))
                .strong(),
        );
        ui.add_space(6.0);
        ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
        ui.label("A local-first Markdown vault note app in Rust with egui.");
        ui.add_space(8.0);
        ui.label(format!("Notes: {}", self.vault.notes.len()));
        ui.label(format!("Vault: {}", self.vault.dir.display()));
        ui.label(format!("Settings: {}", Settings::path().display()));
        ui.add_space(8.0);
        ui.label(RichText::new("Export folder").strong());
        ui.label(
            RichText::new(storage::default_exports_dir().display().to_string())
                .small()
                .color(pal.text_secondary),
        );
        ui.add_space(8.0);
        if ui.button("Open export folder").clicked() {
            let dir = storage::default_exports_dir();
            let _ = std::fs::create_dir_all(&dir);
            open_path(&dir);
        }
    }

    fn render_import_modal(&mut self, ctx: &egui::Context) {
        if !self.import_open {
            return;
        }
        let mut close = false;
        let mut import_path: Option<PathBuf> = None;
        let modal = egui::Modal::new(Id::new("import_modal")).show(ctx, |ui| {
            ui.set_width(540.0);
            ui.label(
                RichText::new("Import Markdown")
                    .font(FontId::proportional(18.0))
                    .strong(),
            );
            ui.add_space(4.0);
            ui.label("From a file (.md, .markdown, .txt — max 5 MB)");
            ui.horizontal(|ui| {
                ui.add(
                    TextEdit::singleline(&mut self.import_path)
                        .hint_text("/path/to/note.md")
                        .desired_width(380.0),
                );
                if ui.button("Import file").clicked() {
                    let p = PathBuf::from(self.import_path.trim());
                    if p.as_os_str().is_empty() {
                        self.status_message = "Enter a file path first".into();
                    } else {
                        import_path = Some(p);
                    }
                }
            });
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            ui.label("Or paste Markdown text");
            ui.add(
                TextEdit::singleline(&mut self.import_title)
                    .hint_text("Note title (optional)")
                    .desired_width(f32::INFINITY),
            );
            ui.add(
                TextEdit::multiline(&mut self.import_text)
                    .hint_text("Paste Markdown here…")
                    .desired_width(f32::INFINITY)
                    .desired_rows(8),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Import text").clicked() {
                    self.import_pasted();
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            });
        });
        let _ = modal;
        if let Some(path) = import_path {
            self.import_file(path);
            if self.save_error.is_none() {
                self.import_open = false;
            }
        }
        if close || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.import_open = false;
        }
    }

    fn render_new_folder_modal(&mut self, ctx: &egui::Context) {
        if !self.new_folder_open {
            return;
        }
        let mut close = false;
        let mut create = false;
        let parent = self.active_folder();
        let modal = egui::Modal::new(Id::new("folder_modal")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(
                RichText::new("New Folder")
                    .font(FontId::proportional(18.0))
                    .strong(),
            );
            ui.label(
                RichText::new(if parent.is_empty() {
                    "Inside the vault root".to_string()
                } else {
                    format!("Inside {parent}/")
                })
                .small()
                .color(self.pal().text_secondary),
            );
            let resp = ui.add(
                TextEdit::singleline(&mut self.new_folder_name)
                    .hint_text("Folder name (use / for subfolders)")
                    .desired_width(f32::INFINITY),
            );
            if !self.folder_error.is_empty() {
                ui.label(
                    RichText::new(&self.folder_error)
                        .small()
                        .color(Color32::from_rgb(255, 120, 120)),
                );
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if ui.button("Create").clicked() || enter {
                    create = true;
                }
                if ui.button("Cancel").clicked() {
                    close = true;
                }
            });
        });
        let _ = modal;
        if create {
            let name = self.new_folder_name.trim().to_string();
            if name.is_empty() {
                self.folder_error = "Enter a folder name".into();
            } else {
                let folder = if parent.is_empty() {
                    name
                } else {
                    format!("{parent}/{name}")
                };
                match storage::create_folder(&self.vault.dir, &folder) {
                    Ok(()) => {
                        self.status_message = format!("Created folder {folder}");
                        self.new_folder_open = false;
                        self.folder_error.clear();
                    }
                    Err(e) => self.folder_error = e,
                }
            }
        }
        if close || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.new_folder_open = false;
            self.folder_error.clear();
        }
    }

    fn render_details_modal(&mut self, ctx: &egui::Context) {
        if !self.details_open {
            return;
        }
        let pal = self.pal();
        let mut close = false;
        let modal = egui::Modal::new(Id::new("details_modal")).show(ctx, |ui| {
            ui.set_width(480.0);
            ui.label(
                RichText::new("Note Details")
                    .font(FontId::proportional(18.0))
                    .strong(),
            );
            ui.add_space(4.0);
            ui.label("Icon");
            ui.horizontal_wrapped(|ui| {
                for (icon, name) in PAGE_ICONS {
                    let selected = self.details_icon == icon;
                    if ui
                        .selectable_label(selected, RichText::new(icon).size(18.0))
                        .on_hover_text(name)
                        .clicked()
                    {
                        self.details_icon = icon.to_string();
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Custom icon:");
                ui.add(TextEdit::singleline(&mut self.details_icon).desired_width(80.0));
            });
            ui.add_space(6.0);
            ui.label("Tags (comma separated)");
            ui.add(
                TextEdit::singleline(&mut self.details_tags)
                    .hint_text("work, ideas")
                    .desired_width(f32::INFINITY),
            );
            ui.label("Aliases for wiki links (comma separated)");
            ui.add(
                TextEdit::singleline(&mut self.details_aliases)
                    .hint_text("other names for this note")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Done").clicked() {
                    close = true;
                }
                if ui.button("Cancel").clicked() {
                    self.details_open = false;
                }
            });
        });
        let _ = modal;
        if close {
            if let Some(path) = self.active_path.clone()
                && let Some(mut note) = self.vault.note(&path).cloned()
            {
                let tags: Vec<String> = self
                    .details_tags
                    .split(',')
                    .map(|s| s.trim().trim_start_matches('#').to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                let aliases: Vec<String> = self
                    .details_aliases
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                note.icon = if self.details_icon.trim().is_empty() {
                    note.kind.icon().to_string()
                } else {
                    self.details_icon.trim().to_string()
                };
                note.tags = tags;
                note.aliases = aliases;
                self.apply_note_change(&path, note, 0);
            }
            self.details_open = false;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.details_open = false;
        }
        let _ = pal;
    }

    fn render_confirm_delete_modal(&mut self, ctx: &egui::Context) {
        let Some(path) = self.confirm_delete.clone() else {
            return;
        };
        let title = self
            .vault
            .note(&path)
            .map(|n| n.display_title().to_string())
            .unwrap_or_else(|| path.clone());
        let mut close = false;
        let mut delete = false;
        let modal = egui::Modal::new(Id::new("delete_modal")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.label(RichText::new("Delete Note").font(FontId::proportional(18.0)).strong());
            ui.add_space(4.0);
            ui.label(format!(
                "Move \"{title}\" to the vault .trash folder? You can undo this with Ctrl+Z or recover the file from .trash."
            ));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Delete").clicked() {
                    delete = true;
                }
                if ui.button("Cancel").clicked() {
                    close = true;
                }
            });
        });
        let _ = modal;
        if delete {
            self.delete_note(&path);
            self.confirm_delete = None;
        } else if close || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.confirm_delete = None;
        }
    }

    fn render_shortcuts_window(&mut self, ctx: &egui::Context) {
        if !self.shortcuts_open {
            return;
        }
        let mut open = self.shortcuts_open;
        egui::Window::new("Keyboard Shortcuts")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(430.0)
            .show(ctx, |ui| {
                self.shortcuts_table(ui);
            });
        self.shortcuts_open = open && !ctx.input(|i| i.key_pressed(Key::Escape));
    }

    fn render_modals(&mut self, ctx: &egui::Context) {
        self.render_command_palette(ctx);
        self.render_new_note_palette(ctx);
        self.render_settings_modal(ctx);
        self.render_import_modal(ctx);
        self.render_new_folder_modal(ctx);
        self.render_details_modal(ctx);
        self.render_confirm_delete_modal(ctx);
        self.render_shortcuts_window(ctx);
    }

    // ------------------------------------------------------------------
    // Keyboard shortcuts
    // ------------------------------------------------------------------

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.settings_open.is_some() {
                self.settings_open = None;
            } else if self.details_open {
                self.details_open = false;
            } else if self.import_open {
                self.import_open = false;
            } else if self.new_folder_open {
                self.new_folder_open = false;
            } else if self.confirm_delete.is_some() {
                self.confirm_delete = None;
            } else if self.shortcuts_open {
                self.shortcuts_open = false;
            } else if self.cmd_open {
                self.cmd_open = false;
            } else if self.new_open {
                self.new_open = false;
            } else if self.focus_mode {
                self.focus_mode = false;
            }
        }
        let modal_open = self.settings_open.is_some()
            || self.details_open
            || self.import_open
            || self.new_folder_open
            || self.confirm_delete.is_some();
        if modal_open {
            // Still allow Ctrl+, to toggle settings.
            if command_shortcut(ctx, Modifiers::NONE, Key::Comma) {
                self.settings_open = None;
            }
            return;
        }

        if command_shortcut(ctx, Modifiers::ALT, Key::N)
            || command_shortcut(ctx, Modifiers::NONE, Key::N)
        {
            self.handle_action(ctx, MenuAction::NewNotePicker);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1)) {
            self.shortcuts_open = !self.shortcuts_open;
        }
        if command_shortcut(ctx, Modifiers::NONE, Key::K)
            || command_shortcut(ctx, Modifiers::NONE, Key::F)
        {
            self.open_cmd_palette();
        }
        if command_shortcut(ctx, Modifiers::NONE, Key::Comma) {
            self.settings_open = Some(SettingsSection::Appearance);
        }
        if command_shortcut(ctx, Modifiers::SHIFT, Key::E) {
            self.handle_action(ctx, MenuAction::ExportAll);
        } else if command_shortcut(ctx, Modifiers::NONE, Key::E) {
            self.handle_action(ctx, MenuAction::ExportCurrent);
        }
        if command_shortcut(ctx, Modifiers::NONE, Key::S) {
            self.handle_action(ctx, MenuAction::SaveAll);
        }
        if command_shortcut(ctx, Modifiers::NONE, Key::B) {
            self.handle_action(ctx, MenuAction::ToggleSidebar);
        }
        if command_shortcut(ctx, Modifiers::SHIFT, Key::D) {
            let next = if self.dark() {
                ThemePref::Light
            } else {
                ThemePref::Dark
            };
            self.handle_action(ctx, MenuAction::SetTheme(next));
        }
        if command_shortcut(ctx, Modifiers::SHIFT, Key::Z)
            || command_shortcut(ctx, Modifiers::NONE, Key::Y)
        {
            self.redo();
        } else if command_shortcut(ctx, Modifiers::NONE, Key::Z) {
            self.undo();
        }
        if command_shortcut(ctx, Modifiers::SHIFT, Key::R) {
            self.handle_action(ctx, MenuAction::ToggleReading);
        }
        if command_shortcut(ctx, Modifiers::SHIFT, Key::F) {
            self.handle_action(ctx, MenuAction::ToggleFocus);
        }
        if command_shortcut(ctx, Modifiers::NONE, Key::Equals)
            || command_shortcut(ctx, Modifiers::NONE, Key::Plus)
        {
            self.handle_action(ctx, MenuAction::ZoomIn);
        }
        if command_shortcut(ctx, Modifiers::NONE, Key::Minus) {
            self.handle_action(ctx, MenuAction::ZoomOut);
        }
        if command_shortcut(ctx, Modifiers::NONE, Key::Num0) {
            self.handle_action(ctx, MenuAction::ZoomReset);
        }
        if command_shortcut(ctx, Modifiers::NONE, Key::Q) {
            self.handle_action(ctx, MenuAction::Quit);
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        for path in dropped {
            if path.is_file() {
                self.import_file(path);
            }
        }
    }

    fn poll_global_menu(&mut self, frame: &eframe::Frame) {
        if self.settings.global_menu == GlobalMenuMode::SystemPanel
            && self.gm.is_available()
            && !self.gm.is_registered()
            && let Some(xid) = window_xid(frame)
        {
            self.gm.register_window(xid);
        }
        for action in self.gm.take_actions() {
            self.pending_action = Some(action);
        }
    }
}

impl Drop for NotesApp {
    fn drop(&mut self) {
        self.commit_title_edits();
        self.flush_dirty();
        let _ = self.settings.save();
    }
}

impl eframe::App for NotesApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.refresh_theme(ctx);
        self.poll_global_menu(frame);
        self.handle_shortcuts(ctx);
        self.handle_dropped_files(ctx);

        self.render_top_bar(ctx);
        self.render_sidebar(ctx);
        self.render_central(ctx);
        self.render_modals(ctx);

        if let Some(action) = self.pending_action.take() {
            self.handle_action(ctx, action);
        }

        // Autosave dirty notes after the configured delay.
        if let Some(since) = self.dirty_since
            && since.elapsed() >= Duration::from_millis(self.settings.autosave_ms.max(100))
            && self.flush_dirty()
        {
            self.status_message = "Saved".into();
        }
        if self.settings_dirty {
            self.settings.sidebar_open = self.sidebar_open;
            if let Err(e) = self.settings.save() {
                self.save_error = Some(e);
            }
            self.settings_dirty = false;
        }
    }
}

// ---------------------------------------------------------------------------
// Free UI helpers
// ---------------------------------------------------------------------------

pub(crate) fn render_menu_children(
    ui: &mut Ui,
    entries: &[MenuEntry],
    action: &mut Option<MenuAction>,
    _pal: &MacPalette,
) {
    for entry in entries {
        if entry.separator {
            ui.separator();
            continue;
        }
        if !entry.children.is_empty() {
            ui.menu_button(&entry.label, |ui| {
                render_menu_children(ui, &entry.children, action, _pal);
            });
            continue;
        }
        let prefix = match entry.toggle {
            Some(true) => "✓ ",
            Some(false) => "   ",
            None => "",
        };
        let text = if let Some(sc) = &entry.shortcut {
            format!("{prefix}{}    {sc}", entry.label)
        } else {
            format!("{prefix}{}", entry.label)
        };
        if ui.button(text).clicked() {
            if let Some(a) = &entry.action {
                *action = Some(a.clone());
            }
            ui.close_menu();
        }
    }
}

pub(crate) fn open_path(path: &std::path::Path) {
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer").arg(path).spawn();
    }
}

pub(crate) fn open_url(url: &str) {
    let url = url.trim();
    let lower = url.to_lowercase();
    if !(lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:"))
    {
        return;
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
}

fn command_shortcut(ctx: &egui::Context, mods: Modifiers, key: Key) -> bool {
    ctx.input_mut(|i| i.consume_key(mods | Modifiers::COMMAND, key))
}

fn default_vault_hint() -> String {
    storage::data_dir().join("vault").display().to_string()
}

#[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
fn window_xid(frame: &eframe::Frame) -> Option<u32> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match frame.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(h) => Some(h.window as u32),
        RawWindowHandle::Xcb(h) => Some(h.window.get()),
        _ => None,
    }
}

#[cfg(any(target_os = "macos", target_arch = "wasm32"))]
fn window_xid(_frame: &eframe::Frame) -> Option<u32> {
    None
}
