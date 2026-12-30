//! Main app state, global menu bar, sidebar, palettes and dialogs.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use chrono::Utc;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Id, Key, Layout, Margin, Modifiers,
    RichText, ScrollArea, Stroke, TextEdit, Ui, pos2, vec2,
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
    /// True when the app window is an X11 window (native X11 or XWayland).
    pub(crate) x11: bool,
    restart_requested: bool,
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
            x11: std::env::var_os("DISPLAY").is_some()
                && std::env::var_os("WAYLAND_DISPLAY").is_none(),
            restart_requested: false,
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
                    .fill(pal.sidebar_bg)
                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                    .inner_margin(Margin::symmetric(12, 7)),
            )
            .show(ctx, |ui| {
                let origin_left = ui.cursor().left();
                let full_w = ui.available_width();
                let row = ui.horizontal(|ui| {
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
                        if sidebar_toggle_button(ui, &pal).clicked() {
                            action = Some(MenuAction::ToggleSidebar);
                        }
                    });
                });
                if !self.settings.show_toolbar {
                    let pill_w = (full_w - 460.0).clamp(200.0, 380.0);
                    let pill = egui::Rect::from_center_size(
                        pos2(origin_left + full_w * 0.5, row.response.rect.center().y),
                        vec2(pill_w, 32.0),
                    );
                    if let Some(a) = top_search_pill(ui, pill, &pal, self.settings.font_size) {
                        action = Some(a);
                    }
                }
            });

        if self.settings.global_menu == GlobalMenuMode::SystemPanel {
            self.gm.update_menu(&entries);
        }
        if let Some(a) = action {
            self.pending_action = Some(a);
        }
    }

    fn render_status_bar(&mut self, ctx: &egui::Context) {
        if self.focus_mode {
            return;
        }
        let pal = self.pal();
        let has_error = self.save_error.is_some();
        let (text, dot) = if let Some(err) = &self.save_error {
            (err.clone(), Color32::from_rgb(255, 110, 110))
        } else if self.dirty_since.is_some() {
            ("Saving…".to_string(), Color32::from_rgb(255, 190, 100))
        } else {
            ("Saved locally".to_string(), Color32::from_rgb(52, 199, 89))
        };
        let words = if self.settings.show_word_count {
            self.active_path
                .as_deref()
                .and_then(|p| self.vault.note(p))
                .map(|n| format!("{} words", n.word_count()))
        } else {
            None
        };
        let small = (self.settings.font_size - 3.0).max(10.0);
        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                egui::Frame::new()
                    .fill(pal.sidebar_bg)
                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                    .inner_margin(Margin::symmetric(14, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if self.settings.show_status || has_error {
                        let (r, _) = ui.allocate_exact_size(vec2(9.0, 9.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 3.5, dot);
                        ui.add_space(1.0);
                        let color = if has_error { dot } else { pal.text_secondary };
                        ui.label(RichText::new(&text).size(small).color(color))
                            .on_hover_text(self.status_message.clone());
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("Markdown")
                                .size(small)
                                .color(pal.text_secondary),
                        );
                        if let Some(words) = words {
                            ui.label(RichText::new("·").size(small).color(pal.text_secondary));
                            ui.label(RichText::new(words).size(small).color(pal.text_secondary));
                        }
                    });
                });
            });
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
                let expanded = !collapsed.contains(f);
                rows.push(SidebarRow::Folder {
                    path: f.clone(),
                    depth,
                    expanded,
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
        let fs = self.settings.font_size;
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(width)
            .frame(
                egui::Frame::new()
                    .fill(pal.sidebar_bg)
                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                    .inner_margin(Margin::symmetric(10, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("📖").size(fs + 1.0).color(pal.accent));
                    ui.label(
                        RichText::new("My notebook")
                            .size(fs + 0.5)
                            .strong()
                            .color(pal.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let plus = egui::Button::new(
                            RichText::new("+")
                                .size(fs + 4.0)
                                .strong()
                                .color(contrast_text(pal.accent)),
                        )
                        .fill(pal.accent)
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(8))
                        .min_size(vec2(28.0, 26.0));
                        if ui
                            .add(plus)
                            .on_hover_text("New note — choose a type (Ctrl+N)")
                            .clicked()
                        {
                            self.pending_action = Some(MenuAction::NewNotePicker);
                        }
                    });
                });
                if !self.sidebar_search.is_empty() {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        egui::Frame::new()
                            .fill(mix(pal.sidebar_bg, pal.accent, 0.22))
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(9, 4))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(format!("Filter: {}", self.sidebar_search))
                                        .size(fs - 3.0)
                                        .color(pal.text_primary),
                                );
                            });
                        if ui
                            .add(
                                egui::Button::new(RichText::new("×").color(pal.text_secondary))
                                    .frame(false),
                            )
                            .on_hover_text("Clear filter")
                            .clicked()
                        {
                            self.sidebar_search.clear();
                        }
                    });
                }
                ui.add_space(8.0);

                // Favorites
                let favs: Vec<(String, String, String)> = self
                    .vault
                    .notes
                    .iter()
                    .filter(|n| n.favorite && n.matches_query(self.sidebar_search.trim()))
                    .map(|n| {
                        (
                            n.path.clone(),
                            n.display_title().to_string(),
                            format!("{} · {}", n.kind.label(), n.path),
                        )
                    })
                    .collect();
                if !favs.is_empty() {
                    sidebar_section(ui, &pal, "FAVORITES");
                    for (path, title, tip) in favs {
                        let selected = self.active_path.as_deref() == Some(path.as_str());
                        let resp = sidebar_row(
                            ui,
                            &pal,
                            0.0,
                            "★",
                            fs * 1.1,
                            pal.accent,
                            &title,
                            selected,
                            fs - 1.0,
                        )
                        .on_hover_text(tip);
                        if resp.clicked() {
                            self.select_note(&path);
                        }
                        self.note_context_menu(resp, &path);
                    }
                    ui.add_space(8.0);
                }

                // Tags
                let tags = self.vault.all_tags();
                if !tags.is_empty() {
                    sidebar_section(ui, &pal, "TAGS");
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                        for tag in tags {
                            let btn = egui::Button::new(
                                RichText::new(format!("#{tag}"))
                                    .size(fs - 3.5)
                                    .color(pal.accent),
                            )
                            .fill(mix(pal.sidebar_bg, pal.accent, 0.10))
                            .stroke(Stroke::new(1.0_f32, pal.hairline))
                            .corner_radius(CornerRadius::same(9));
                            if ui.add(btn).clicked() {
                                self.sidebar_search = format!("#{tag}");
                            }
                        }
                    });
                    ui.add_space(8.0);
                }

                // Pages header with new folder action
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("PAGES")
                            .size(10.5)
                            .strong()
                            .color(pal.text_secondary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("+ Folder")
                                        .size(fs - 4.0)
                                        .color(pal.text_secondary),
                                )
                                .frame(false),
                            )
                            .on_hover_text("New folder")
                            .clicked()
                        {
                            self.pending_action = Some(MenuAction::NewFolder);
                        }
                    });
                });
                ui.add_space(2.0);

                // Tree
                ScrollArea::vertical()
                    .id_salt("sidebar_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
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
                                } => {
                                    let name = path.rsplit('/').next().unwrap_or(&path);
                                    let chevron = if expanded { "▾" } else { "▸" };
                                    let label = format!("📁 {name}");
                                    let resp = sidebar_row(
                                        ui,
                                        &pal,
                                        depth as f32 * 14.0,
                                        chevron,
                                        13.0,
                                        pal.text_secondary,
                                        &label,
                                        false,
                                        fs - 1.0,
                                    );
                                    if resp.clicked() && !self.collapsed_folders.remove(&path) {
                                        self.collapsed_folders.insert(path.clone());
                                    }
                                }
                                SidebarRow::Note { path, depth } => {
                                    let Some(note) = self.vault.note(&path).cloned() else {
                                        continue;
                                    };
                                    let selected =
                                        self.active_path.as_deref() == Some(path.as_str());
                                    let title = note.display_title().to_string();
                                    let icon = note.icon.clone();
                                    let resp =
                                        sidebar_row(
                                            ui,
                                            &pal,
                                            depth as f32 * 14.0 + 2.0,
                                            &icon,
                                            fs * 1.2,
                                            if selected {
                                                pal.accent
                                            } else {
                                                pal.text_secondary
                                            },
                                            &title,
                                            selected,
                                            fs - 1.0,
                                        )
                                        .on_hover_text(
                                            format!("{} · {}", note.kind.label(), note.path),
                                        );
                                    if resp.clicked() {
                                        self.select_note(&path);
                                    }
                                    self.note_context_menu(resp, &path);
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
        let pal = self.pal();
        let q = self.cmd_query.trim().to_lowercase();
        let entries = self.palette_entries(&q);

        let down = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown));
        let up = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp));
        let enter = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        let mut moved = false;
        if !entries.is_empty() {
            if down {
                self.cmd_selected = (self.cmd_selected + 1) % entries.len();
                moved = true;
            } else if up {
                self.cmd_selected = (self.cmd_selected + entries.len() - 1) % entries.len();
                moved = true;
            }
            if self.cmd_selected >= entries.len() {
                self.cmd_selected = 0;
            }
        } else {
            self.cmd_selected = 0;
        }

        let mut chosen: Option<PaletteAction> = None;
        let frame = egui::Frame::new()
            .fill(pal.surface_bg)
            .stroke(Stroke::new(1.0_f32, pal.hairline))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(14));
        let modal = egui::Modal::new(Id::new("cmd_palette"))
            .backdrop_color(modal_backdrop(self.dark()))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width(600.0);
                egui::Frame::new()
                    .fill(pal.canvas_bg)
                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                    .corner_radius(CornerRadius::same(11))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        let resp = ui.add(
                            TextEdit::singleline(&mut self.cmd_query)
                                .id(Id::new("cmd_palette_input"))
                                .hint_text("Search notes, or type > for commands")
                                .frame(false)
                                .font(FontId::proportional(self.settings.font_size + 3.0))
                                .desired_width(f32::INFINITY),
                        );
                        if self.focus_cmd_input {
                            resp.request_focus();
                            self.focus_cmd_input = false;
                        }
                        if resp.changed() {
                            self.cmd_selected = 0;
                        }
                    });
                ui.add_space(10.0);
                ScrollArea::vertical()
                    .id_salt("cmd_palette_scroll")
                    .max_height(370.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        if entries.is_empty() {
                            ui.add_space(28.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new("No matches")
                                        .size(15.0)
                                        .color(pal.text_primary),
                                );
                                ui.label(
                                    RichText::new("Try another word, or type > for commands.")
                                        .size(12.0)
                                        .color(pal.text_secondary),
                                );
                            });
                            ui.add_space(28.0);
                        }
                        for (i, entry) in entries.iter().enumerate() {
                            let selected = i == self.cmd_selected;
                            let has_snippet = entry.snippet.is_some();
                            let h = if has_snippet { 50.0 } else { 38.0 };
                            let (rect, resp) = ui.allocate_exact_size(
                                vec2(ui.available_width(), h),
                                egui::Sense::click(),
                            );
                            if ui.is_rect_visible(rect) {
                                let painter = ui.painter();
                                if selected {
                                    painter.rect_filled(
                                        rect,
                                        CornerRadius::same(9),
                                        mix(pal.surface_bg, pal.accent, 0.24),
                                    );
                                    let bar = egui::Rect::from_min_size(
                                        pos2(rect.left() + 2.0, rect.top() + 8.0),
                                        vec2(3.0, rect.height() - 16.0),
                                    );
                                    painter.rect_filled(bar, CornerRadius::same(2), pal.accent);
                                } else if resp.hovered() {
                                    painter.rect_filled(rect, CornerRadius::same(9), pal.hover_bg);
                                }
                                let hint_color = if selected {
                                    pal.accent
                                } else {
                                    pal.text_secondary
                                };
                                let label = painter.layout(
                                    truncate_chars(&entry.label, 56),
                                    FontId::proportional(self.settings.font_size),
                                    pal.text_primary,
                                    rect.width() - 190.0,
                                );
                                let hint = painter.layout(
                                    truncate_chars(&entry.hint, 34),
                                    FontId::proportional(self.settings.font_size - 3.0),
                                    hint_color,
                                    190.0,
                                );
                                let title_y = if has_snippet {
                                    rect.top() + 6.0
                                } else {
                                    rect.center().y - label.size().y * 0.5
                                };
                                painter.galley(
                                    pos2(rect.left() + 14.0, title_y),
                                    label,
                                    pal.text_primary,
                                );
                                let hint_y = if has_snippet {
                                    rect.top() + 8.0
                                } else {
                                    rect.center().y - hint.size().y * 0.5
                                };
                                painter.galley(
                                    pos2(rect.right() - 12.0 - hint.size().x, hint_y),
                                    hint,
                                    hint_color,
                                );
                                if let Some(snippet) = &entry.snippet {
                                    let snip = painter.layout(
                                        truncate_chars(snippet, 78),
                                        FontId::proportional(self.settings.font_size - 3.5),
                                        pal.text_secondary,
                                        rect.width() - 28.0,
                                    );
                                    painter.galley(
                                        pos2(rect.left() + 14.0, rect.top() + 29.0),
                                        snip,
                                        pal.text_secondary,
                                    );
                                }
                            }
                            if resp.clicked() {
                                chosen = Some(clone_palette_action(&entry.action));
                            }
                            if selected && moved {
                                ui.scroll_to_rect(rect, Some(Align::Center));
                            }
                        }
                    });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("↑↓ navigate   ↵ open   esc close")
                            .size(11.5)
                            .color(pal.text_secondary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{} notes", self.vault.notes.len()))
                                .size(11.5)
                                .color(pal.text_secondary),
                        );
                    });
                });
            });

        if modal.should_close() {
            self.cmd_open = false;
        }
        if chosen.is_none()
            && enter
            && let Some(entry) = entries.get(self.cmd_selected)
        {
            chosen = Some(clone_palette_action(&entry.action));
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
        let mut moved = false;
        if kinds.is_empty() {
            self.new_selected = 0;
        } else {
            let n = kinds.len();
            if right || down {
                self.new_selected = (self.new_selected + 1) % n;
                moved = true;
            } else if left || up {
                self.new_selected = (self.new_selected + n - 1) % n;
                moved = true;
            }
            if self.new_selected >= n {
                self.new_selected = 0;
            }
        }

        let mut chosen: Option<NoteType> = None;
        let frame = egui::Frame::new()
            .fill(pal.surface_bg)
            .stroke(Stroke::new(1.0_f32, pal.hairline))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(14));
        let modal = egui::Modal::new(Id::new("new_note_palette"))
            .backdrop_color(modal_backdrop(self.dark()))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width(600.0);
                ui.label(
                    RichText::new("New note")
                        .size(20.0)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.label(
                    RichText::new("Pick a type to start. It is created right away.")
                        .size(12.5)
                        .color(pal.text_secondary),
                );
                ui.add_space(10.0);
                egui::Frame::new()
                    .fill(pal.canvas_bg)
                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                    .corner_radius(CornerRadius::same(11))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        let resp = ui.add(
                            TextEdit::singleline(&mut self.new_query)
                                .id(Id::new("new_note_input"))
                                .hint_text("What kind of note are you making?")
                                .frame(false)
                                .font(FontId::proportional(self.settings.font_size + 2.0))
                                .desired_width(f32::INFINITY),
                        );
                        if self.focus_new_input {
                            resp.request_focus();
                            self.focus_new_input = false;
                        }
                        if resp.changed() {
                            self.new_selected = 0;
                        }
                    });
                ui.add_space(10.0);
                ScrollArea::vertical()
                    .id_salt("new_note_scroll")
                    .max_height(380.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        if kinds.is_empty() {
                            ui.add_space(24.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new("No note types match")
                                        .size(15.0)
                                        .color(pal.text_primary),
                                );
                                ui.label(
                                    RichText::new("Try another word.")
                                        .size(12.0)
                                        .color(pal.text_secondary),
                                );
                            });
                            ui.add_space(24.0);
                        }
                        let cols = 2usize;
                        let rows = kinds.len().div_ceil(cols);
                        let spacing = 10.0;
                        let col_w = ((ui.available_width() - spacing) / 2.0).floor().max(120.0);
                        for row in 0..rows {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = spacing;
                                for col in 0..cols {
                                    let idx = row * cols + col;
                                    let Some(kind) = kinds.get(idx) else {
                                        continue;
                                    };
                                    let selected = idx == self.new_selected;
                                    let (rect, resp) = ui.allocate_exact_size(
                                        vec2(col_w, 82.0),
                                        egui::Sense::click(),
                                    );
                                    if ui.is_rect_visible(rect) {
                                        let painter = ui.painter();
                                        let bg = if selected {
                                            mix(pal.canvas_bg, pal.accent, 0.22)
                                        } else if resp.hovered() {
                                            pal.hover_bg
                                        } else {
                                            pal.canvas_bg
                                        };
                                        painter.rect_filled(rect, CornerRadius::same(12), bg);
                                        painter.rect_stroke(
                                            rect,
                                            CornerRadius::same(12),
                                            Stroke::new(
                                                if selected { 1.5_f32 } else { 1.0_f32 },
                                                if selected { pal.accent } else { pal.hairline },
                                            ),
                                            egui::StrokeKind::Inside,
                                        );
                                        let icon_c = pos2(rect.left() + 29.0, rect.top() + 25.0);
                                        painter.circle_filled(
                                            icon_c,
                                            16.0,
                                            if selected { pal.accent } else { pal.surface_bg },
                                        );
                                        painter.text(
                                            icon_c,
                                            Align2::CENTER_CENTER,
                                            kind.icon(),
                                            FontId::proportional(16.0),
                                            if selected {
                                                contrast_text(pal.accent)
                                            } else {
                                                pal.text_primary
                                            },
                                        );
                                        let title = painter.layout(
                                            kind.label().to_string(),
                                            FontId::proportional(self.settings.font_size + 0.5),
                                            pal.text_primary,
                                            col_w - 66.0,
                                        );
                                        painter.galley(
                                            pos2(rect.left() + 52.0, rect.top() + 13.0),
                                            title,
                                            pal.text_primary,
                                        );
                                        let desc = painter.layout(
                                            kind.description().to_string(),
                                            FontId::proportional(
                                                (self.settings.font_size - 3.0).max(10.5),
                                            ),
                                            pal.text_secondary,
                                            col_w - 24.0,
                                        );
                                        painter.galley(
                                            pos2(rect.left() + 12.0, rect.top() + 43.0),
                                            desc,
                                            pal.text_secondary,
                                        );
                                    }
                                    if resp.clicked() {
                                        chosen = Some(*kind);
                                    }
                                    if selected && moved {
                                        ui.scroll_to_rect(rect, Some(Align::Center));
                                    }
                                }
                            });
                            ui.add_space(spacing);
                        }
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("←→↑↓ choose   ↵ create   esc close")
                            .size(11.5)
                            .color(pal.text_secondary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "Default: {}",
                                self.settings.default_note_type.label()
                            ))
                            .size(11.5)
                            .color(pal.text_secondary),
                        );
                    });
                });
            });

        if modal.should_close() {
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
        let pal = self.pal();
        let frame = egui::Frame::new()
            .fill(pal.surface_bg)
            .stroke(Stroke::new(1.0_f32, pal.hairline))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(16));
        let modal = egui::Modal::new(Id::new("settings_modal"))
            .backdrop_color(modal_backdrop(self.dark()))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width(880.0);
                let (title, subtitle) = section_meta(sec);
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(pal.sidebar_bg)
                        .stroke(Stroke::new(1.0_f32, pal.hairline))
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_width(186.0);
                            ui.set_height(582.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("Settings")
                                        .size(17.0)
                                        .strong()
                                        .color(pal.text_primary),
                                );
                                ui.label(
                                    RichText::new("Nusty preferences")
                                        .size(11.5)
                                        .color(pal.text_secondary),
                                );
                                ui.add_space(10.0);
                                for s in SettingsSection::ALL {
                                    let selected = sec == s;
                                    let (rect, resp) = ui.allocate_exact_size(
                                        vec2(ui.available_width(), 32.0),
                                        egui::Sense::click(),
                                    );
                                    if ui.is_rect_visible(rect) {
                                        let painter = ui.painter();
                                        if selected {
                                            painter.rect_filled(
                                                rect,
                                                CornerRadius::same(8),
                                                pal.pill_selected_bg,
                                            );
                                            let bar = egui::Rect::from_min_size(
                                                pos2(rect.left(), rect.top() + 7.0),
                                                vec2(3.0, rect.height() - 14.0),
                                            );
                                            painter.rect_filled(
                                                bar,
                                                CornerRadius::same(2),
                                                pal.accent,
                                            );
                                        } else if resp.hovered() {
                                            painter.rect_filled(
                                                rect,
                                                CornerRadius::same(8),
                                                pal.hover_bg,
                                            );
                                        }
                                        painter.text(
                                            pos2(rect.left() + 14.0, rect.center().y),
                                            Align2::LEFT_CENTER,
                                            s.label(),
                                            FontId::proportional(13.5),
                                            if selected {
                                                pal.text_primary
                                            } else {
                                                pal.text_secondary
                                            },
                                        );
                                    }
                                    if resp.clicked() {
                                        sec = s;
                                    }
                                }
                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new("Changes save automatically")
                                        .size(11.0)
                                        .color(pal.text_secondary),
                                );
                            });
                        });
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        ui.set_width(636.0);
                        ui.set_height(582.0);
                        ui.label(
                            RichText::new(title)
                                .font(FontId::proportional(21.0))
                                .strong()
                                .color(pal.text_primary),
                        );
                        ui.label(RichText::new(subtitle).size(12.5).color(pal.text_secondary));
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(8.0);
                        ui.spacing_mut().slider_width = 230.0;
                        ui.spacing_mut().interact_size.y = 26.0;
                        ScrollArea::vertical()
                            .id_salt("settings_scroll")
                            .max_height(514.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_min_width(612.0);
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
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Reset to defaults").color(pal.text_secondary),
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        self.settings = Settings::default();
                        self.settings.sidebar_open = self.sidebar_open;
                        self.settings_dirty = true;
                        self.applied_theme_key.clear();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if accent_button(ui, &pal, "Done").clicked() {
                            close = true;
                        }
                    });
                });
            });
        if self.restart_requested {
            self.restart_requested = false;
            self.restart_app(ctx);
            return;
        }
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
        if close || modal.should_close() {
            self.settings_open = None;
        } else {
            self.settings_open = Some(sec);
        }
    }

    fn settings_appearance(&mut self, ui: &mut Ui) {
        let mut changed = false;
        let pal = self.pal();
        settings_group(ui, &pal, "Theme", |ui| {
            settings_row(
                ui,
                &pal,
                "Color mode",
                "Light, dark, or follow the system",
                |ui| {
                    if let Some(t) = segmented(
                        ui,
                        &[
                            (ThemePref::Light, "Light"),
                            (ThemePref::Dark, "Dark"),
                            (ThemePref::System, "System"),
                        ],
                        self.settings.theme,
                        &pal,
                    ) {
                        self.settings.theme = t;
                        changed = true;
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            settings_row(
                ui,
                &pal,
                "Accent color",
                "Used for links, selection and primary buttons",
                |ui| {
                    let presets = [
                        "#2DD4BF", "#0A84FF", "#34C759", "#FF9F0A", "#FF375F", "#BF5AF2",
                        "#5E5CE6", "#64D2FF",
                    ];
                    for hex in presets.iter().rev() {
                        let col = crate::settings::parse_hex_color(hex)
                            .unwrap_or(Color32::from_rgb(10, 132, 255));
                        let selected = self.settings.accent.eq_ignore_ascii_case(hex);
                        let (rect, resp) =
                            ui.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::click());
                        let c = rect.center();
                        if selected {
                            ui.painter().circle_stroke(
                                c,
                                11.0,
                                Stroke::new(2.0_f32, pal.text_primary),
                            );
                        }
                        ui.painter().circle_filled(c, 8.0, col);
                        if resp.clicked() {
                            self.settings.accent = hex.to_string();
                            changed = true;
                        }
                    }
                    if ui
                        .add(
                            TextEdit::singleline(&mut self.settings.accent)
                                .desired_width(84.0)
                                .font(FontId::monospace(12.5)),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                },
            );
        });
        settings_group(ui, &pal, "Typography & layout", |ui| {
            ui.add(
                egui::Slider::new(&mut self.settings.font_size, 11.0..=26.0)
                    .step_by(0.5)
                    .text("Font size"),
            );
            ui.add_space(2.0);
            ui.add(
                egui::Slider::new(&mut self.settings.line_spacing, 1.1..=2.0)
                    .step_by(0.05)
                    .text("Line spacing"),
            );
            ui.add_space(2.0);
            ui.add(
                egui::Slider::new(&mut self.settings.editor_width, 520.0..=1100.0)
                    .step_by(10.0)
                    .text("Editor width"),
            );
            ui.add_space(2.0);
            ui.add(
                egui::Slider::new(&mut self.settings.sidebar_width, 190.0..=440.0)
                    .step_by(5.0)
                    .text("Sidebar width"),
            );
        });
        settings_group(ui, &pal, "Details", |ui| {
            changed |= ui
                .checkbox(
                    &mut self.settings.show_word_count,
                    "Show word count in the note footer",
                )
                .changed();
            ui.add_space(4.0);
            changed |= ui
                .checkbox(
                    &mut self.settings.show_status,
                    "Show status text in the bottom bar",
                )
                .changed();
        });
        if changed {
            self.settings_dirty = true;
        }
    }

    fn settings_editor(&mut self, ui: &mut Ui) {
        let mut changed = false;
        let pal = self.pal();
        settings_group(ui, &pal, "New notes", |ui| {
            settings_row(
                ui,
                &pal,
                "Default note type",
                "Starting type for new note commands and the picker",
                |ui| {
                    let mut kind = self.settings.default_note_type;
                    egui::ComboBox::from_id_salt("default_note_type")
                        .selected_text(kind.label())
                        .show_ui(ui, |ui| {
                            for k in NoteType::ALL {
                                ui.selectable_value(
                                    &mut kind,
                                    k,
                                    format!("{} {}", k.icon(), k.label()),
                                );
                            }
                        });
                    if kind != self.settings.default_note_type {
                        self.settings.default_note_type = kind;
                        changed = true;
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            settings_row(
                ui,
                &pal,
                "Default todo bullets",
                "Starting bullet style for new Todo Lists",
                |ui| {
                    if let Some(style) = segmented(
                        ui,
                        &[
                            (TodoStyle::Dots, "Dots"),
                            (TodoStyle::Numbers, "Numbers"),
                            (TodoStyle::Letters, "Letters"),
                        ],
                        self.settings.default_todo_style,
                        &pal,
                    ) {
                        self.settings.default_todo_style = style;
                        changed = true;
                    }
                },
            );
        });
        settings_group(ui, &pal, "Saving & safety", |ui| {
            ui.add(
                egui::Slider::new(&mut self.settings.autosave_ms, 100..=3000)
                    .step_by(50.0)
                    .text("Autosave delay (ms)"),
            );
            ui.add_space(6.0);
            changed |= ui
                .checkbox(
                    &mut self.settings.confirm_delete,
                    "Ask before deleting a note (deleted notes go to .trash)",
                )
                .changed();
            ui.add_space(6.0);
            settings_hint(
                ui,
                &pal,
                "Document notes use live preview. Press Ctrl+Shift+R for Reading View to see images and tables rendered.",
            );
        });
        if changed {
            self.settings_dirty = true;
        }
    }

    fn settings_notes(&mut self, ui: &mut Ui) {
        let mut changed = false;
        let pal = self.pal();
        settings_group(ui, &pal, "Dates & text", |ui| {
            settings_row(
                ui,
                &pal,
                "Date format",
                "Journal and Meeting dates — example: %Y-%m-%d",
                |ui| {
                    if ui
                        .add(
                            TextEdit::singleline(&mut self.settings.date_format)
                                .desired_width(130.0)
                                .font(FontId::monospace(13.0)),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            changed |= ui
                .checkbox(
                    &mut self.settings.show_word_count,
                    "Show word count in the note footer",
                )
                .changed();
        });
        ui.horizontal(|ui| {
            stat_card(ui, &pal, &self.vault.notes.len().to_string(), "notes");
            ui.add_space(6.0);
            stat_card(ui, &pal, &self.vault.folders().len().to_string(), "folders");
            ui.add_space(6.0);
            stat_card(ui, &pal, &self.vault.all_tags().len().to_string(), "tags");
        });
        ui.add_space(12.0);
        settings_group(ui, &pal, "Note types", |ui| {
            for (i, k) in NoteType::ALL.into_iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(k.icon()).size(15.0));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(k.label()).size(13.5).color(pal.text_primary));
                        ui.label(
                            RichText::new(k.description())
                                .size(11.5)
                                .color(pal.text_secondary),
                        );
                    });
                });
                if i + 1 < NoteType::ALL.len() {
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);
                }
            }
        });
        if changed {
            self.settings_dirty = true;
        }
    }

    /// Returns true when the vault should be reloaded from disk.
    fn settings_files(&mut self, ui: &mut Ui) -> bool {
        let mut changed = false;
        let mut reload = false;
        let pal = self.pal();
        settings_group(ui, &pal, "Vault folder", |ui| {
            settings_hint(
                ui,
                &pal,
                "Every note is one .md file. Pick any folder, including an Obsidian vault.",
            );
            ui.add_space(6.0);
            ui.add(
                TextEdit::singleline(&mut self.settings.vault_path)
                    .hint_text(default_vault_hint().as_str())
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if accent_button(ui, &pal, "Use this folder").clicked() {
                    changed = true;
                    reload = true;
                }
                if ui.button("Open folder").clicked() {
                    open_path(&self.vault.dir);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Export all").clicked() {
                        self.pending_action = Some(MenuAction::ExportAll);
                    }
                });
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!("Current vault: {}", self.vault.dir.display()))
                    .size(11.5)
                    .color(pal.text_secondary),
            );
        });
        settings_group(ui, &pal, "Import & export", |ui| {
            ui.horizontal(|ui| {
                if ui.button("Import Markdown…").clicked() {
                    self.import_open = true;
                    self.import_text.clear();
                }
                if ui.button("Export all notes…").clicked() {
                    self.pending_action = Some(MenuAction::ExportAll);
                }
                if ui.button("Open export folder").clicked() {
                    let dir = storage::default_exports_dir();
                    let _ = std::fs::create_dir_all(&dir);
                    open_path(&dir);
                }
            });
            ui.add_space(6.0);
            settings_hint(
                ui,
                &pal,
                &format!("Exports go to {}", storage::default_exports_dir().display()),
            );
        });
        if !self.vault.warnings.is_empty() {
            for w in &self.vault.warnings {
                ui.label(
                    RichText::new(w)
                        .size(12.0)
                        .color(Color32::from_rgb(255, 150, 120)),
                );
            }
        }
        if changed {
            self.settings_dirty = true;
        }
        reload
    }

    fn restart_app(&mut self, ctx: &egui::Context) {
        self.commit_title_edits();
        self.flush_dirty();
        let _ = self.settings.save();
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).spawn();
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn settings_menu(&mut self, ui: &mut Ui) {
        let mut changed = false;
        let pal = self.pal();
        settings_group(ui, &pal, "Global menu", |ui| {
            settings_row(
                ui,
                &pal,
                "Menu placement",
                "Where File, View and Tools appear",
                |ui| {
                    if let Some(mode) = segmented(
                        ui,
                        &[
                            (GlobalMenuMode::InWindow, "In window"),
                            (GlobalMenuMode::SystemPanel, "System panel"),
                        ],
                        self.settings.global_menu,
                        &pal,
                    ) {
                        self.settings.global_menu = mode;
                        changed = true;
                    }
                },
            );
            ui.add_space(8.0);
            let system = self.settings.global_menu == GlobalMenuMode::SystemPanel;
            let active = system && self.gm.is_registered();
            let status_text = if system {
                self.gm.status.clone()
            } else {
                "Menu shows in the app window.".to_string()
            };
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), egui::Sense::hover());
                ui.painter().circle_filled(
                    rect.center(),
                    4.0,
                    if active {
                        Color32::from_rgb(52, 199, 89)
                    } else {
                        pal.text_secondary
                    },
                );
                ui.label(RichText::new(&status_text).size(12.0).color(if active {
                    pal.text_primary
                } else {
                    pal.text_secondary
                }));
            });
            if self.settings.global_menu == GlobalMenuMode::SystemPanel && !self.x11 {
                ui.add_space(6.0);
                settings_hint(
                    ui,
                    &pal,
                    "KDE Global Menu needs an X11 window id. Restart Nusty in X11 mode (XWayland) so File / View / Tools appear in the panel. Without a panel Global Menu applet the menu stays in the window.",
                );
                ui.add_space(6.0);
                if accent_button(ui, &pal, "Restart Nusty in X11 mode").clicked() {
                    self.restart_requested = true;
                }
            } else if active && ui.button("Restart Nusty").clicked() {
                self.restart_requested = true;
            }
        });
        settings_group(ui, &pal, "Toolbar", |ui| {
            changed |= ui
                .checkbox(
                    &mut self.settings.show_toolbar,
                    "Show toolbar buttons next to the menu",
                )
                .changed();
            ui.add_space(6.0);
            settings_hint(
                ui,
                &pal,
                "Adds Sidebar, New, Search, Export, Split, Theme and Settings buttons. With the panel global menu, hide the toolbar for a clean note area.",
            );
        });
        if changed {
            self.settings_dirty = true;
        }
    }

    fn shortcuts_table(&self, ui: &mut Ui) {
        let pal = self.pal();
        settings_group(ui, &pal, "Keyboard shortcuts", |ui| {
            for (i, (name, keys)) in SHORTCUTS.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(*name).size(13.0).color(pal.text_primary));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        egui::Frame::new()
                            .fill(pal.canvas_bg)
                            .stroke(Stroke::new(1.0_f32, pal.hairline))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(7, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(*keys)
                                        .monospace()
                                        .size(12.0)
                                        .color(pal.text_primary),
                                );
                            });
                    });
                });
                if i + 1 < SHORTCUTS.len() {
                    ui.separator();
                }
            }
        });
    }

    fn settings_about(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        settings_group(ui, &pal, "Nusty", |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Nusty")
                        .size(22.0)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.label(
                    RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .size(12.0)
                        .color(pal.text_secondary),
                );
            });
            ui.add_space(4.0);
            settings_hint(
                ui,
                &pal,
                "A local-first Markdown vault note app written in Rust with egui.",
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!("Vault: {}", self.vault.dir.display()))
                    .size(12.0)
                    .color(pal.text_secondary),
            );
            ui.label(
                RichText::new(format!("Settings: {}", Settings::path().display()))
                    .size(12.0)
                    .color(pal.text_secondary),
            );
            ui.label(
                RichText::new(format!(
                    "Exports: {}",
                    storage::default_exports_dir().display()
                ))
                .size(12.0)
                .color(pal.text_secondary),
            );
        });
        settings_group(ui, &pal, "Folders", |ui| {
            ui.horizontal(|ui| {
                if ui.button("Open vault folder").clicked() {
                    open_path(&self.vault.dir);
                }
                if ui.button("Open settings folder").clicked() {
                    let dir = Settings::path()
                        .parent()
                        .map(|p| p.to_path_buf())
                        .unwrap_or_else(storage::data_dir);
                    open_path(&dir);
                }
                if ui.button("Open export folder").clicked() {
                    let dir = storage::default_exports_dir();
                    let _ = std::fs::create_dir_all(&dir);
                    open_path(&dir);
                }
            });
        });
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
        self.render_status_bar(ctx);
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

// ----------------------------------------------------------------------
// Shared UI helpers
// ----------------------------------------------------------------------

fn modal_backdrop(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgba_unmultiplied(0, 0, 0, 150)
    } else {
        Color32::from_rgba_unmultiplied(15, 23, 42, 70)
    }
}

fn sidebar_toggle_button(ui: &mut Ui, pal: &MacPalette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 28.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if resp.hovered() {
            painter.rect_filled(rect, CornerRadius::same(8), pal.hover_bg);
        }
        let r = egui::Rect::from_center_size(rect.center(), vec2(17.0, 14.0));
        let col = if resp.hovered() {
            pal.text_primary
        } else {
            pal.text_secondary
        };
        painter.rect_stroke(
            r,
            CornerRadius::same(3),
            Stroke::new(1.4_f32, col),
            egui::StrokeKind::Inside,
        );
        painter.line_segment(
            [
                pos2(r.left() + 6.0, r.top() + 1.0),
                pos2(r.left() + 6.0, r.bottom() - 1.0),
            ],
            Stroke::new(1.4_f32, col),
        );
    }
    resp.on_hover_text("Toggle sidebar (Ctrl+B)")
}

fn top_search_pill(
    ui: &mut Ui,
    pill: egui::Rect,
    pal: &MacPalette,
    font_size: f32,
) -> Option<MenuAction> {
    if !ui.is_rect_visible(pill) {
        return None;
    }
    let resp = ui.interact(pill, Id::new("top_search_pill"), egui::Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter().clone();
    painter.rect_filled(pill, CornerRadius::same(10), pal.canvas_bg);
    painter.rect_stroke(
        pill,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, if hovered { pal.accent } else { pal.hairline }),
        egui::StrokeKind::Inside,
    );
    let ic = pos2(pill.left() + 16.0, pill.center().y - 1.0);
    let icon_col = if hovered {
        pal.text_primary
    } else {
        pal.text_secondary
    };
    painter.circle_stroke(ic, 4.2, Stroke::new(1.4_f32, icon_col));
    painter.line_segment(
        [pos2(ic.x + 3.0, ic.y + 3.0), pos2(ic.x + 6.2, ic.y + 6.2)],
        Stroke::new(1.4_f32, icon_col),
    );
    painter.text(
        pos2(pill.left() + 30.0, pill.center().y),
        Align2::LEFT_CENTER,
        "Find a note...",
        FontId::proportional((font_size - 0.5).max(11.0)),
        pal.text_secondary,
    );
    let key_rect = egui::Rect::from_min_size(
        pos2(pill.right() - 48.0, pill.center().y - 9.5),
        vec2(38.0, 19.0),
    );
    painter.rect_filled(key_rect, CornerRadius::same(5), pal.surface_bg);
    painter.rect_stroke(
        key_rect,
        CornerRadius::same(5),
        Stroke::new(1.0_f32, pal.hairline),
        egui::StrokeKind::Inside,
    );
    painter.text(
        key_rect.center(),
        Align2::CENTER_CENTER,
        "Ctrl K",
        FontId::proportional((font_size - 4.5).max(9.0)),
        pal.text_secondary,
    );
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Search notes and commands (Ctrl+K)");
    if resp.clicked() {
        Some(MenuAction::CommandPalette)
    } else {
        None
    }
}

fn sidebar_section(ui: &mut Ui, pal: &MacPalette, text: &str) {
    ui.add_space(4.0);
    ui.label(
        RichText::new(text)
            .size(10.5)
            .strong()
            .color(pal.text_secondary),
    );
    ui.add_space(2.0);
}

#[allow(clippy::too_many_arguments)]
fn sidebar_row(
    ui: &mut Ui,
    pal: &MacPalette,
    indent: f32,
    icon: &str,
    icon_w: f32,
    icon_color: Color32,
    label: &str,
    selected: bool,
    font_size: f32,
) -> egui::Response {
    let h = (font_size + 14.0).max(28.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if selected {
            painter.rect_filled(
                rect,
                CornerRadius::same(8),
                mix(pal.sidebar_bg, pal.accent, 0.22),
            );
            let bar = egui::Rect::from_min_size(
                pos2(rect.left(), rect.top() + 6.0),
                vec2(2.5, rect.height() - 12.0),
            );
            painter.rect_filled(bar, CornerRadius::same(2), pal.accent);
        } else if resp.hovered() {
            painter.rect_filled(rect, CornerRadius::same(8), pal.hover_bg);
        }
        let x = rect.left() + 10.0 + indent;
        let text_x = if icon.is_empty() {
            x
        } else {
            painter.text(
                pos2(x, rect.center().y),
                Align2::LEFT_CENTER,
                icon,
                FontId::proportional(font_size),
                icon_color,
            );
            x + icon_w
        };
        let max_w = (rect.right() - 8.0 - text_x).max(40.0);
        let galley = painter.layout(
            truncate_chars(label, 42),
            FontId::proportional(font_size),
            pal.text_primary,
            max_w,
        );
        painter.galley(
            pos2(text_x, rect.center().y - galley.size().y * 0.5),
            galley,
            pal.text_primary,
        );
    }
    resp
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let lerp = |x: u8, y: u8| {
        (f32::from(x) + (f32::from(y) - f32::from(x)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
}

fn contrast_text(bg: Color32) -> Color32 {
    let luminance =
        0.299 * f32::from(bg.r()) + 0.587 * f32::from(bg.g()) + 0.114 * f32::from(bg.b());
    if luminance > 150.0 {
        Color32::from_rgb(16, 16, 18)
    } else {
        Color32::WHITE
    }
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn clone_palette_action(action: &PaletteAction) -> PaletteAction {
    match action {
        PaletteAction::OpenNote(p) => PaletteAction::OpenNote(p.clone()),
        PaletteAction::Create(t) => PaletteAction::Create(t.clone()),
        PaletteAction::Menu(a) => PaletteAction::Menu(a.clone()),
    }
}

fn accent_button(ui: &mut Ui, pal: &MacPalette, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .strong()
                .color(contrast_text(pal.accent)),
        )
        .fill(pal.accent)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(9))
        .min_size(vec2(78.0, 30.0)),
    )
}

/// A pill-style two or three way selector.
fn segmented<T: Copy + PartialEq>(
    ui: &mut Ui,
    options: &[(T, &str)],
    selected: T,
    pal: &MacPalette,
) -> Option<T> {
    let mut out = None;
    egui::Frame::new()
        .fill(pal.canvas_bg)
        .stroke(Stroke::new(1.0_f32, pal.hairline))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (value, label) in options {
                    let on = *value == selected;
                    let text_color = if on {
                        contrast_text(pal.accent)
                    } else {
                        pal.text_secondary
                    };
                    let btn = egui::Button::new(RichText::new(*label).size(12.5).color(text_color))
                        .fill(if on { pal.accent } else { Color32::TRANSPARENT })
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(7))
                        .min_size(vec2(72.0, 26.0));
                    if ui.add(btn).clicked() {
                        out = Some(*value);
                    }
                }
            });
        });
    out
}

fn settings_group(ui: &mut Ui, pal: &MacPalette, title: &str, body: impl FnOnce(&mut Ui)) {
    ui.label(
        RichText::new(title)
            .size(12.0)
            .strong()
            .color(pal.text_secondary),
    );
    ui.add_space(5.0);
    egui::Frame::new()
        .fill(pal.canvas_bg)
        .stroke(Stroke::new(1.0_f32, pal.hairline))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            body(ui);
        });
    ui.add_space(8.0);
}

fn settings_row(ui: &mut Ui, pal: &MacPalette, title: &str, hint: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width(300.0);
            ui.label(RichText::new(title).size(14.0).color(pal.text_primary));
            if !hint.is_empty() {
                ui.label(RichText::new(hint).size(11.5).color(pal.text_secondary));
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            add(ui);
        });
    });
}

fn settings_hint(ui: &mut Ui, pal: &MacPalette, text: &str) {
    ui.label(RichText::new(text).size(11.5).color(pal.text_secondary));
}

fn stat_card(ui: &mut Ui, pal: &MacPalette, value: &str, label: &str) {
    egui::Frame::new()
        .fill(pal.canvas_bg)
        .stroke(Stroke::new(1.0_f32, pal.hairline))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(value)
                        .size(18.0)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.label(RichText::new(label).size(11.0).color(pal.text_secondary));
            });
        });
}

fn section_meta(sec: SettingsSection) -> (&'static str, &'static str) {
    match sec {
        SettingsSection::Appearance => ("Appearance", "Theme, colors and text size."),
        SettingsSection::Editor => ("Editor", "Defaults for new notes, saving and safety."),
        SettingsSection::Notes => ("Notes", "Date format, counts and note types."),
        SettingsSection::Files => ("Files", "Vault folder, import and export."),
        SettingsSection::MenuToolbar => ("Menu & Toolbar", "Global menu, panel menu and toolbar."),
        SettingsSection::Shortcuts => ("Shortcuts", "Every keyboard shortcut."),
        SettingsSection::About => ("About", "Version, folders and reset."),
    }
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
