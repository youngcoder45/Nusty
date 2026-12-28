use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use chrono::Utc;
use eframe::egui::{
    self, Color32, CornerRadius, FontId, RichText, ScrollArea, Stroke, TextFormat, text::LayoutJob,
};
use uuid::Uuid;

use crate::markdown::{self, InlineLink};
use crate::model::{Block, BlockKind, Page, Workspace};
use crate::storage;
use crate::style::{MacPalette, apply_macos_theme, load_macos_fonts};

const MAX_IMPORT_BYTES: usize = 5 * 1024 * 1024;

const PAGE_ICONS: [(&str, &str); 12] = [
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
];

enum BlockAction {
    InsertAfter(usize, BlockKind),
    SplitAt(usize, usize),
    ChangeIndent(usize, i16),
    MoveUp(usize),
    MoveDown(usize),
    Delete(usize),
    Convert(usize, BlockKind, String),
    ConvertTodo(usize, String, bool),
}

pub struct NotesApp {
    ws: Workspace,
    ws_path: PathBuf,
    status_message: String,
    dark_mode: bool,

    active_page_id: Uuid,
    secondary_page_id: Option<Uuid>,
    split_view: bool,
    sidebar_open: bool,

    sidebar_search: String,
    collapsed_tree: HashSet<Uuid>,
    tags_buffer: String,

    cmd_palette_open: bool,
    cmd_query: String,
    focus_cmd_input: bool,
    cmd_selected: usize,

    focus_block_id: Option<Uuid>,
    dragging_block: Option<(Uuid, usize)>,

    // Undo/redo history and autosave state.
    last_committed: Workspace,
    undo_stack: Vec<Workspace>,
    redo_stack: Vec<Workspace>,
    undo_group_open: bool,
    last_undo_time: Instant,
    dirty_since: Option<Instant>,
    workspace_changed: bool,
    force_new_undo: bool,

    import_open: bool,
    import_text: String,
    import_path: String,
    shortcuts_open: bool,

    // Visible save error and retry backoff.
    save_error: Option<String>,
    save_retries: u32,
    next_save_retry: Option<Instant>,

    // Corrupt workspace recovery: block saving until the user chooses.
    save_blocked: bool,
    recovery_error: Option<String>,
    recovery_backup: Option<PathBuf>,
}

impl NotesApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        load_macos_fonts(&cc.egui_ctx);

        let ws_path = storage::default_workspace_path();
        let (mut ws, status_message, save_blocked, recovery_error, recovery_backup) =
            match storage::load_or_seed(&ws_path) {
                Ok((w, true)) => (
                    w,
                    format!("Initialized workspace at {}", ws_path.display()),
                    false,
                    None,
                    None,
                ),
                Ok((w, false)) => (
                    w,
                    format!("Loaded {}", ws_path.display()),
                    false,
                    None,
                    None,
                ),
                Err(err) => (
                    Workspace::seed_welcome_workspace(),
                    "Workspace needs recovery".to_string(),
                    true,
                    Some(err),
                    storage::latest_corrupt_backup(&ws_path),
                ),
            };
        ws.normalize();
        if ws.pages.is_empty() {
            ws.pages.push(Page::new("Untitled", None));
        }
        let active_page_id = ws
            .active_page_id
            .filter(|id| ws.find_page(*id).is_some())
            .unwrap_or(ws.pages[0].id);
        let secondary_page_id = ws
            .secondary_page_id
            .filter(|id| ws.find_page(*id).is_some());
        let split_view = ws.split_view;
        apply_macos_theme(&cc.egui_ctx, ws.dark_mode);
        let dark_mode = ws.dark_mode;
        let sidebar_open = ws.sidebar_open;
        let tags_buffer = ws
            .find_page(active_page_id)
            .map(|p| p.tags.join(", "))
            .unwrap_or_default();
        let last_committed = ws.clone();

        Self {
            ws,
            ws_path,
            status_message,
            dark_mode,
            active_page_id,
            secondary_page_id,
            split_view,
            sidebar_open,
            sidebar_search: String::new(),
            collapsed_tree: HashSet::new(),
            tags_buffer,
            cmd_palette_open: false,
            cmd_query: String::new(),
            focus_cmd_input: false,
            cmd_selected: 0,
            focus_block_id: None,
            dragging_block: None,
            last_committed,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            undo_group_open: false,
            last_undo_time: Instant::now(),
            dirty_since: None,
            workspace_changed: false,
            force_new_undo: false,
            import_open: false,
            import_text: String::new(),
            import_path: String::new(),
            shortcuts_open: false,
            save_error: None,
            save_retries: 0,
            next_save_retry: None,
            save_blocked,
            recovery_error,
            recovery_backup,
        }
    }

    fn save(&mut self) {
        if self.save_blocked {
            return;
        }
        self.ws.dark_mode = self.dark_mode;
        self.ws.sidebar_open = self.sidebar_open;
        self.ws.active_page_id = Some(self.active_page_id);
        self.ws.secondary_page_id = self.secondary_page_id;
        self.ws.split_view = self.split_view;
        match storage::save_to_path(&self.ws, &self.ws_path) {
            Ok(()) => {
                self.status_message = "Saved locally".into();
                self.dirty_since = None;
                self.save_error = None;
                self.save_retries = 0;
                self.next_save_retry = None;
            }
            Err(err) => {
                let msg = format!("Save error: {err}");
                self.status_message = msg.clone();
                self.save_error = Some(msg);
                self.save_retries = self.save_retries.saturating_add(1);
                let delay_ms = match self.save_retries {
                    0 | 1 => 1000,
                    2 => 2000,
                    _ => 5000,
                };
                self.next_save_retry = Some(Instant::now() + Duration::from_millis(delay_ms));
            }
        }
    }

    fn schedule_save(&mut self) {
        if self.dirty_since.is_none() {
            self.dirty_since = Some(Instant::now());
        }
    }

    /// Mark a note edit. Text edits are grouped into one undo step per burst.
    fn mark_dirty(&mut self) {
        self.workspace_changed = true;
        self.schedule_save();
    }

    /// Mark a change that must be saved at once and becomes its own undo step.
    fn mark_structural(&mut self) {
        self.workspace_changed = true;
        self.force_new_undo = true;
    }

    fn commit_changes(&mut self, ctx: &egui::Context) {
        if self.workspace_changed {
            let now = Instant::now();
            let start_group = self.force_new_undo
                || !self.undo_group_open
                || now.duration_since(self.last_undo_time) > Duration::from_millis(1200);
            if start_group {
                self.undo_stack.push(self.last_committed.clone());
                if self.undo_stack.len() > 100 {
                    self.undo_stack.remove(0);
                }
                self.last_undo_time = now;
                self.undo_group_open = true;
            }
            self.redo_stack.clear();
            self.last_committed = self.ws.clone();
            self.force_new_undo = false;
            self.workspace_changed = false;
        }

        if let Some(since) = self.dirty_since {
            let now = Instant::now();
            let ready = since.elapsed() >= Duration::from_millis(450);
            let retry_ok = self.next_save_retry.is_none_or(|t| now >= t);
            if ready && retry_ok {
                self.save();
            }
            if self.dirty_since.is_some() {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
        }
    }

    fn restore_from_history(&mut self, _ctx: &egui::Context) {
        if self.ws.pages.is_empty() {
            self.ws.pages.push(Page::new("Untitled", None));
        }
        // Undo restores notes, not UI state. Keep the current page, split view
        // and theme unless the restored workspace no longer has that page.
        if self.ws.find_page(self.active_page_id).is_none() {
            self.active_page_id = self.ws.pages[0].id;
        }
        if let Some(sec) = self.secondary_page_id
            && self.ws.find_page(sec).is_none()
        {
            self.secondary_page_id = None;
        }
        if let Some(p) = self.ws.find_page(self.active_page_id) {
            self.tags_buffer = p.tags.join(", ");
        }
        self.focus_block_id = None;
        self.dragging_block = None;
        self.workspace_changed = false;
        self.force_new_undo = false;
        self.undo_group_open = false;
        self.save();
        self.last_committed = self.ws.clone();
    }

    fn undo(&mut self, ctx: &egui::Context) {
        if let Some(prev) = self.undo_stack.pop() {
            let current = self.ws.clone();
            self.redo_stack.push(current);
            self.ws = prev;
            self.restore_from_history(ctx);
        } else {
            self.status_message = "Nothing to undo".into();
        }
    }

    fn redo(&mut self, ctx: &egui::Context) {
        if let Some(next) = self.redo_stack.pop() {
            let current = self.ws.clone();
            self.undo_stack.push(current);
            self.ws = next;
            self.restore_from_history(ctx);
        } else {
            self.status_message = "Nothing to redo".into();
        }
    }

    fn toggle_sidebar(&mut self) {
        self.sidebar_open = !self.sidebar_open;
        self.ws.sidebar_open = self.sidebar_open;
        self.save();
    }

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.dark_mode = !self.dark_mode;
        self.ws.dark_mode = self.dark_mode;
        apply_macos_theme(ctx, self.dark_mode);
        self.save();
    }

    fn export_active_page(&mut self) {
        if let Some(page) = self.ws.find_page(self.active_page_id) {
            match storage::export_page_markdown(page) {
                Ok(path) => self.status_message = format!("Exported {}", path.display()),
                Err(err) => self.status_message = err,
            }
        }
    }

    fn export_all_pages(&mut self) {
        match storage::export_all_pages_markdown(&self.ws.pages) {
            Ok((count, dir)) => {
                self.status_message = format!("Exported {count} pages to {}", dir.display());
            }
            Err(err) => self.status_message = err,
        }
    }

    fn duplicate_page(&mut self, id: Uuid) {
        let Some(pos) = self.ws.pages.iter().position(|p| p.id == id) else {
            return;
        };
        let copy = self.ws.pages[pos].duplicate();
        let new_id = copy.id;
        self.ws.pages.insert(pos + 1, copy);
        self.select_page(new_id);
        self.mark_structural();
        self.save();
    }

    fn select_page(&mut self, id: Uuid) {
        if let Some(p) = self.ws.find_page(id) {
            if self.active_page_id != id {
                self.focus_block_id = None;
                self.dragging_block = None;
                self.undo_group_open = false;
            }
            self.active_page_id = id;
            self.tags_buffer = p.tags.join(", ");
            self.schedule_save();
        }
    }

    fn create_page(&mut self, title: impl Into<String>, parent_id: Option<Uuid>) -> Uuid {
        let page = Page::new(title, parent_id);
        let id = page.id;
        if let Some(pid) = parent_id {
            self.collapsed_tree.remove(&pid);
        }
        self.ws.pages.push(page);
        self.select_page(id);
        self.mark_structural();
        self.save();
        id
    }

    fn import_markdown_document(&mut self, title: Option<&str>, text: &str) {
        if text.len() > MAX_IMPORT_BYTES {
            self.status_message = format!(
                "Import error: file is too large (limit is {} MB)",
                MAX_IMPORT_BYTES / (1024 * 1024)
            );
            return;
        }
        let mut page = crate::markdown::markdown_to_page(title, text);
        page.created_at = Utc::now();
        page.updated_at = Utc::now();
        let id = page.id;
        let block_count = page.blocks.len();
        self.ws.pages.push(page);
        self.active_page_id = id;
        if let Some(p) = self.ws.find_page(id) {
            self.tags_buffer = p.tags.join(", ");
        }
        self.mark_structural();
        self.save();
        self.import_open = false;
        self.import_text.clear();
        self.import_path.clear();
        self.status_message = format!("Imported {block_count} blocks from Markdown");
    }

    fn import_markdown_file(&mut self, path: &PathBuf) {
        if let Ok(meta) = std::fs::metadata(path)
            && meta.len() > MAX_IMPORT_BYTES as u64
        {
            self.status_message = format!(
                "Import error: file is too large (limit is {} MB)",
                MAX_IMPORT_BYTES / (1024 * 1024)
            );
            self.import_open = true;
            return;
        }
        match std::fs::read_to_string(path) {
            Ok(text) => {
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .map(str::to_string);
                self.import_markdown_document(stem.as_deref(), &text);
            }
            Err(err) => {
                self.status_message = format!("Import error: {err}");
                self.import_open = true;
            }
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }
        let mut imported = 0usize;
        for file in dropped {
            if let Some(path) = file.path.as_ref() {
                let is_markdown = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| {
                        let e = e.to_lowercase();
                        e == "md" || e == "markdown" || e == "txt"
                    })
                    .unwrap_or(false);
                if !is_markdown {
                    self.status_message = format!(
                        "Skipped {} (only .md, .markdown and .txt files can be imported)",
                        path.display()
                    );
                    continue;
                }
                match std::fs::read_to_string(path) {
                    Ok(text) => {
                        let stem = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .map(str::to_string);
                        self.import_markdown_document(stem.as_deref(), &text);
                        imported += 1;
                    }
                    Err(err) => {
                        self.status_message = format!("Import error: {err}");
                    }
                }
            } else if let Some(text) = file.bytes.as_ref() {
                let text = String::from_utf8_lossy(text);
                self.import_markdown_document(None, &text);
                imported += 1;
            }
        }
        if imported > 0 {
            self.status_message = format!("Imported {imported} Markdown file(s)");
        }
    }

    fn delete_page_recursive(&mut self, id: Uuid) {
        let mut to_remove = vec![id];
        let mut idx = 0;
        while idx < to_remove.len() {
            let cur = to_remove[idx];
            for p in &self.ws.pages {
                if p.parent_id == Some(cur) && !to_remove.contains(&p.id) {
                    to_remove.push(p.id);
                }
            }
            idx += 1;
        }
        self.ws.pages.retain(|p| !to_remove.contains(&p.id));
        if self.ws.pages.is_empty() {
            self.ws.pages.push(Page::new("Untitled", None));
        }
        if to_remove.contains(&self.active_page_id) {
            let next_id = self.ws.pages[0].id;
            self.select_page(next_id);
        }
        if let Some(sec) = self.secondary_page_id
            && to_remove.contains(&sec)
        {
            self.secondary_page_id = None;
        }
        self.mark_structural();
        self.save();
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if self.cmd_palette_open || self.import_open || self.shortcuts_open {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.cmd_palette_open = false;
                self.import_open = false;
                self.shortcuts_open = false;
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1)) {
                self.shortcuts_open = !self.shortcuts_open;
            }
            // Let dialogs keep their own text undo/redo and typing keys.
            return;
        }
        if self.save_blocked {
            return;
        }
        if command_shortcut(ctx, egui::Modifiers::NONE, egui::Key::K) {
            self.open_command_palette();
        }

        if command_shortcut(ctx, egui::Modifiers::NONE, egui::Key::N) {
            self.create_page("Untitled", None);
        }

        if command_shortcut(ctx, egui::Modifiers::NONE, egui::Key::S) {
            self.save_error = None;
            self.next_save_retry = None;
            self.save();
        }

        if command_shortcut(ctx, egui::Modifiers::SHIFT, egui::Key::E) {
            self.export_all_pages();
        } else if command_shortcut(ctx, egui::Modifiers::NONE, egui::Key::E) {
            self.export_active_page();
        }

        if command_shortcut(ctx, egui::Modifiers::NONE, egui::Key::B) {
            self.toggle_sidebar();
        }

        if command_shortcut(ctx, egui::Modifiers::SHIFT, egui::Key::D) {
            self.toggle_theme(ctx);
        }

        if command_shortcut(ctx, egui::Modifiers::SHIFT, egui::Key::Z) {
            self.redo(ctx);
        } else if command_shortcut(ctx, egui::Modifiers::NONE, egui::Key::Z) {
            self.undo(ctx);
        } else if command_shortcut(ctx, egui::Modifiers::NONE, egui::Key::Y) {
            self.redo(ctx);
        }

        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1)) {
            self.shortcuts_open = !self.shortcuts_open;
        }

        if command_shortcut(ctx, egui::Modifiers::NONE, egui::Key::F) {
            self.open_command_palette();
        }

        if self.cmd_palette_open && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.cmd_palette_open = false;
        }
        if self.import_open && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.import_open = false;
        }
        if self.shortcuts_open && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.shortcuts_open = false;
        }
    }

    fn open_command_palette(&mut self) {
        self.cmd_palette_open = true;
        self.cmd_query.clear();
        self.focus_cmd_input = true;
        self.cmd_selected = 0;
    }

    fn toggle_split_view(&mut self) {
        self.split_view = !self.split_view;
        if self.split_view
            && (self.secondary_page_id.is_none()
                || self.secondary_page_id == Some(self.active_page_id))
        {
            // Never show the same page in both panes: widget IDs would collide.
            self.secondary_page_id = self
                .ws
                .pages
                .iter()
                .find(|p| p.id != self.active_page_id)
                .map(|p| p.id);
        }
        self.schedule_save();
    }

    fn adopt_workspace(&mut self, mut ws: Workspace, status: String) {
        ws.normalize();
        if ws.pages.is_empty() {
            ws.pages.push(Page::new("Untitled", None));
        }
        self.active_page_id = ws
            .active_page_id
            .filter(|id| ws.find_page(*id).is_some())
            .unwrap_or(ws.pages[0].id);
        self.secondary_page_id = ws
            .secondary_page_id
            .filter(|id| ws.find_page(*id).is_some() && *id != self.active_page_id);
        self.split_view = ws.split_view;
        self.dark_mode = ws.dark_mode;
        self.sidebar_open = ws.sidebar_open;
        self.tags_buffer = ws
            .find_page(self.active_page_id)
            .map(|p| p.tags.join(", "))
            .unwrap_or_default();
        self.focus_block_id = None;
        self.dragging_block = None;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.undo_group_open = false;
        self.dirty_since = None;
        self.workspace_changed = false;
        self.force_new_undo = false;
        self.last_committed = ws.clone();
        self.ws = ws;
        self.status_message = status;
    }

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        let pal = MacPalette::for_mode(self.dark_mode);
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(pal.canvas_bg)
                    .inner_margin(egui::Margin::symmetric(14, 8)),
            )
            .show(ctx, |ui| {
                ui.columns(3, |cols| {
                    // Left: Sidebar toggle + Breadcrumbs
                    cols[0].horizontal(|ui| {
                        let sb_tip = if self.sidebar_open {
                            "Hide Sidebar"
                        } else {
                            "Show Sidebar"
                        };
                        if mac_icon_button(ui, self.sidebar_open, sb_tip, pal, |painter, r, col| {
                            let s = Stroke::new(1.4_f32, col);
                            painter.rect_stroke(
                                r,
                                CornerRadius::same(3),
                                s,
                                egui::StrokeKind::Inside,
                            );
                            let x = r.left() + r.width() * 0.35;
                            painter.line_segment(
                                [
                                    egui::pos2(x, r.top() + 1.0),
                                    egui::pos2(x, r.bottom() - 1.0),
                                ],
                                s,
                            );
                        })
                        .clicked()
                        {
                            self.toggle_sidebar();
                        }

                        ui.add_space(4.0);

                        let mut chain = Vec::new();
                        let mut cur = Some(self.active_page_id);
                        let mut guard = 0;
                        while let Some(cid) = cur {
                            if guard > 16 {
                                break;
                            }
                            guard += 1;
                            if let Some(p) = self.ws.find_page(cid) {
                                chain.push((p.id, format!("{} {}", p.icon, p.title)));
                                cur = p.parent_id;
                            } else {
                                break;
                            }
                        }
                        chain.reverse();

                        for (i, (pid, label)) in chain.iter().enumerate() {
                            if i > 0 {
                                ui.label(RichText::new("›").color(pal.text_secondary));
                            }
                            if ui
                                .selectable_label(*pid == self.active_page_id, label)
                                .clicked()
                            {
                                self.select_page(*pid);
                            }
                        }
                    });

                    // Center: Search button that opens the command palette
                    cols[1].centered_and_justified(|ui| {
                        let search_w = ui.available_width().clamp(220.0, 440.0);
                        let btn = egui::Button::new(
                            RichText::new("🔍  Search notes or jump to page...    ⌘K")
                                .color(pal.text_secondary),
                        )
                        .fill(pal.surface_bg)
                        .stroke(Stroke::new(1.0_f32, pal.hairline))
                        .corner_radius(CornerRadius::same(10))
                        .min_size(egui::vec2(search_w, 0.0));
                        if ui.add(btn).on_hover_text("Search notes (Ctrl+F)").clicked() {
                            self.open_command_palette();
                        }
                    });

                    // Right: Icon-only action buttons with hover tooltips
                    cols[2].with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let theme_tip = if self.dark_mode {
                            "Switch to Light Mode"
                        } else {
                            "Switch to Dark Mode"
                        };
                        if mac_icon_button(ui, false, theme_tip, pal, |painter, r, col| {
                            let s = Stroke::new(1.4_f32, col);
                            let c = r.center();
                            if self.dark_mode {
                                painter.circle_stroke(c, 3.6, s);
                                for i in 0..8 {
                                    let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
                                    let p1 = c + egui::vec2(ang.cos(), ang.sin()) * 5.4;
                                    let p2 = c + egui::vec2(ang.cos(), ang.sin()) * 7.2;
                                    painter.line_segment([p1, p2], s);
                                }
                            } else {
                                painter.circle_stroke(c, 5.5, s);
                                painter.circle_filled(
                                    c + egui::vec2(2.6, -2.0),
                                    4.2,
                                    pal.canvas_bg,
                                );
                            }
                        })
                        .clicked()
                        {
                            self.toggle_theme(ctx);
                        }

                        if mac_icon_button(ui, false, "Export Markdown", pal, |painter, r, col| {
                            let s = Stroke::new(1.4_f32, col);
                            let cx = r.center().x;
                            // Tray
                            let y_bot = r.bottom() - 1.5;
                            let y_mid = r.center().y + 1.5;
                            painter.line_segment(
                                [
                                    egui::pos2(r.left() + 1.5, y_mid),
                                    egui::pos2(r.left() + 1.5, y_bot),
                                ],
                                s,
                            );
                            painter.line_segment(
                                [
                                    egui::pos2(r.left() + 1.5, y_bot),
                                    egui::pos2(r.right() - 1.5, y_bot),
                                ],
                                s,
                            );
                            painter.line_segment(
                                [
                                    egui::pos2(r.right() - 1.5, y_bot),
                                    egui::pos2(r.right() - 1.5, y_mid),
                                ],
                                s,
                            );
                            // Upward arrow
                            painter.line_segment(
                                [egui::pos2(cx, r.top() + 1.5), egui::pos2(cx, y_bot - 3.0)],
                                s,
                            );
                            painter.line_segment(
                                [
                                    egui::pos2(cx - 3.2, r.top() + 4.7),
                                    egui::pos2(cx, r.top() + 1.5),
                                ],
                                s,
                            );
                            painter.line_segment(
                                [
                                    egui::pos2(cx + 3.2, r.top() + 4.7),
                                    egui::pos2(cx, r.top() + 1.5),
                                ],
                                s,
                            );
                        })
                        .clicked()
                        {
                            self.export_active_page();
                        }

                        if mac_icon_button(
                            ui,
                            self.split_view,
                            "Split View",
                            pal,
                            |painter, r, col| {
                                let s = Stroke::new(1.4_f32, col);
                                painter.rect_stroke(
                                    r,
                                    CornerRadius::same(3),
                                    s,
                                    egui::StrokeKind::Inside,
                                );
                                let cx = r.center().x;
                                painter.line_segment(
                                    [
                                        egui::pos2(cx, r.top() + 1.0),
                                        egui::pos2(cx, r.bottom() - 1.0),
                                    ],
                                    s,
                                );
                            },
                        )
                        .clicked()
                        {
                            self.toggle_split_view();
                        }

                        let (status, status_color) = if let Some(err) = &self.save_error {
                            (err.as_str(), Color32::from_rgb(255, 120, 120))
                        } else if self.dirty_since.is_some() {
                            ("Saving...", pal.text_secondary)
                        } else {
                            (self.status_message.as_str(), pal.text_secondary)
                        };
                        ui.label(RichText::new(status).small().color(status_color))
                            .on_hover_text(status);
                    });
                });
            });
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        if !self.sidebar_open {
            return;
        }
        let pal = MacPalette::for_mode(self.dark_mode);
        egui::SidePanel::left("sidebar")
            .frame(
                egui::Frame::new()
                    .fill(pal.sidebar_bg)
                    .inner_margin(egui::Margin::symmetric(12, 10)),
            )
            .default_width(250.0)
            .min_width(205.0)
            .max_width(360.0)
            .show(ctx, |ui| {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Nusty")
                            .size(16.0)
                            .strong()
                            .color(pal.text_primary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(RichText::new("+").size(16.0).strong())
                            .on_hover_text("New page (Ctrl+N)")
                            .clicked()
                        {
                            self.create_page("Untitled", None);
                        }
                        ui.menu_button(RichText::new("⋯").size(15.0), |ui| {
                            if ui.button("Import Markdown...").clicked() {
                                self.import_open = true;
                                ui.close_menu();
                            }
                            if ui.button("Export current page (.md)").clicked() {
                                self.export_active_page();
                                ui.close_menu();
                            }
                            if ui.button("Export all pages (.md)").clicked() {
                                self.export_all_pages();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Keyboard shortcuts (F1)").clicked() {
                                self.shortcuts_open = true;
                                ui.close_menu();
                            }
                        })
                        .response
                        .on_hover_text("More");
                    });
                });

                ui.add_space(8.0);
                egui::Frame::new()
                    .fill(pal.surface_bg)
                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.sidebar_search)
                                .frame(false)
                                .hint_text("Search pages...")
                                .desired_width(f32::INFINITY),
                        );
                    });
                ui.add_space(10.0);

                let query = self.sidebar_search.trim().to_lowercase();
                let mut select_req: Option<Uuid> = None;
                let mut add_child_req: Option<Uuid> = None;
                let mut delete_req: Option<Uuid> = None;
                let mut duplicate_req: Option<Uuid> = None;

                ScrollArea::vertical()
                    .id_salt("sidebar_scroll")
                    .show(ui, |ui| {
                        if !query.is_empty() {
                            ui.label(RichText::new("MATCHES").small().strong().weak());
                            let matches: Vec<(Uuid, String, String, Option<String>)> = self
                                .ws
                                .pages
                                .iter()
                                .filter(|p| p.matches_query(&query))
                                .map(|p| {
                                    (
                                        p.id,
                                        p.icon.clone(),
                                        p.title.clone(),
                                        p.search_snippet(&query),
                                    )
                                })
                                .collect();
                            if matches.is_empty() {
                                ui.label(
                                    RichText::new("No pages match. Try a different word.")
                                        .small()
                                        .weak(),
                                );
                            }
                            for (id, icon, title, snippet) in matches {
                                if ui
                                    .selectable_label(
                                        self.active_page_id == id,
                                        format!("{icon} {title}"),
                                    )
                                    .clicked()
                                {
                                    select_req = Some(id);
                                }
                                if let Some(snippet) = snippet {
                                    ui.label(
                                        RichText::new(format!("    {snippet}"))
                                            .small()
                                            .color(pal.text_secondary),
                                    );
                                }
                            }
                        } else {
                            let favs: Vec<(Uuid, String, String)> = self
                                .ws
                                .pages
                                .iter()
                                .filter(|p| p.favorite)
                                .map(|p| (p.id, p.icon.clone(), p.title.clone()))
                                .collect();

                            if !favs.is_empty() {
                                ui.label(RichText::new("FAVORITES").small().strong().weak());
                                for (id, icon, title) in favs {
                                    if ui
                                        .selectable_label(
                                            self.active_page_id == id,
                                            format!("{icon} {title}"),
                                        )
                                        .clicked()
                                    {
                                        select_req = Some(id);
                                    }
                                }
                                ui.add_space(10.0);
                            }

                            ui.label(RichText::new("WORKSPACE").small().strong().weak());
                            self.render_page_tree(
                                ui,
                                None,
                                0,
                                &mut select_req,
                                &mut add_child_req,
                                &mut delete_req,
                                &mut duplicate_req,
                            );
                        }
                    });

                if let Some(id) = select_req {
                    self.select_page(id);
                }
                if let Some(pid) = add_child_req {
                    self.create_page("Untitled", Some(pid));
                }
                if let Some(did) = delete_req {
                    self.delete_page_recursive(did);
                }
                if let Some(dup_id) = duplicate_req {
                    self.duplicate_page(dup_id);
                }
            });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_page_tree(
        &mut self,
        ui: &mut egui::Ui,
        parent_id: Option<Uuid>,
        depth: usize,
        select_req: &mut Option<Uuid>,
        add_child_req: &mut Option<Uuid>,
        delete_req: &mut Option<Uuid>,
        duplicate_req: &mut Option<Uuid>,
    ) {
        let children: Vec<(Uuid, String, String)> = self
            .ws
            .pages
            .iter()
            .filter(|p| p.parent_id == parent_id)
            .map(|p| (p.id, p.icon.clone(), p.title.clone()))
            .collect();

        let pal = MacPalette::for_mode(self.dark_mode);
        for (id, icon, title) in children {
            let has_children = self.ws.pages.iter().any(|p| p.parent_id == Some(id));
            let is_collapsed = self.collapsed_tree.contains(&id);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.add_space((depth as f32) * 12.0);
                if has_children {
                    if mac_tree_toggle(ui, !is_collapsed, pal).clicked() {
                        if is_collapsed {
                            self.collapsed_tree.remove(&id);
                        } else {
                            self.collapsed_tree.insert(id);
                        }
                    }
                } else {
                    ui.add_space(18.0);
                }

                let display = if title.trim().is_empty() {
                    format!("{icon} Untitled")
                } else {
                    format!("{icon} {title}")
                };

                // Keep room for the three action buttons so the title never overlaps them.
                let title_w = (ui.available_width() - 70.0).max(36.0);
                let display = fit_row_title(ui, &display, title_w - 12.0);
                let selected = self.active_page_id == id;
                ui.allocate_ui_with_layout(
                    egui::vec2(title_w, 22.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        if ui.selectable_label(selected, display).clicked() {
                            *select_req = Some(id);
                        }
                    },
                );

                ui.spacing_mut().item_spacing.x = 2.0;
                if self.ws.pages.len() > 1
                    && mac_mini_icon_button(ui, "Delete page", pal, |painter, r, col| {
                        let s = Stroke::new(1.4_f32, col);
                        painter.line_segment([r.left_top(), r.right_bottom()], s);
                        painter.line_segment([r.right_top(), r.left_bottom()], s);
                    })
                    .clicked()
                {
                    *delete_req = Some(id);
                }
                if mac_mini_icon_button(ui, "Duplicate page", pal, |painter, r, col| {
                    let s = Stroke::new(1.3_f32, col);
                    let back = egui::Rect::from_min_size(
                        r.min,
                        egui::vec2(r.width() * 0.72, r.height() * 0.72),
                    );
                    let front = egui::Rect::from_min_size(
                        r.min + egui::vec2(r.width() * 0.28, r.height() * 0.28),
                        egui::vec2(r.width() * 0.72, r.height() * 0.72),
                    );
                    painter.rect_stroke(back, CornerRadius::same(2), s, egui::StrokeKind::Inside);
                    painter.rect_stroke(front, CornerRadius::same(2), s, egui::StrokeKind::Inside);
                })
                .clicked()
                {
                    *duplicate_req = Some(id);
                }
                if mac_mini_icon_button(ui, "Add sub-page", pal, |painter, r, col| {
                    let s = Stroke::new(1.4_f32, col);
                    let c = r.center();
                    painter
                        .line_segment([egui::pos2(r.left(), c.y), egui::pos2(r.right(), c.y)], s);
                    painter
                        .line_segment([egui::pos2(c.x, r.top()), egui::pos2(c.x, r.bottom())], s);
                })
                .clicked()
                {
                    *add_child_req = Some(id);
                }
            });

            if has_children && !is_collapsed {
                self.render_page_tree(
                    ui,
                    Some(id),
                    depth + 1,
                    select_req,
                    add_child_req,
                    delete_req,
                    duplicate_req,
                );
            }
        }
    }

    fn render_editor_pane(&mut self, ui: &mut egui::Ui, page_id: Uuid, is_primary: bool) {
        let Some(page_ref) = self.ws.find_page(page_id) else {
            ui.label("Page not found.");
            return;
        };

        let pal = MacPalette::for_mode(self.dark_mode);
        let outgoing_titles = page_ref.wiki_links();
        let word_count = page_ref.word_count();
        let read_mins = (word_count / 200).max(1);
        let backlinks = self.ws.backlinks_for(page_id);

        let mut changed = false;
        let mut actions: Vec<BlockAction> = Vec::new();
        let mut navigate_to: Option<Uuid> = None;
        let mut create_linked_page: Option<String> = None;
        let mut clicked_link: Option<InlineLink> = None;
        let mut rename_req: Option<(Uuid, String)> = None;
        let mut copied_markdown = false;
        let mut row_rects: Vec<(usize, egui::Rect)> = Vec::new();

        ScrollArea::vertical()
            .id_salt(format!("editor_scroll_{page_id}_{is_primary}"))
            .show(ui, |ui| {
                let avail = ui.available_width();
                let target_w = if self.split_view { avail } else { avail.min(820.0) };
                let side_pad = ((avail - target_w) * 0.5).max(8.0);

                ui.horizontal(|ui| {
                    ui.add_space(side_pad);
                    ui.vertical(|ui| {
                        ui.set_max_width(target_w - 16.0);
                        ui.add_space(12.0);

                        if let Some(page) = self.ws.find_page_mut(page_id) {
                            // Header: icon + title + favorite
                            ui.horizontal(|ui| {
                                egui::ComboBox::from_id_salt(format!("icon_pick_{page_id}_{is_primary}"))
                                    .selected_text(RichText::new(&page.icon).size(24.0))
                                    .width(48.0)
                                    .show_ui(ui, |ui| {
                                        for (ic, label) in PAGE_ICONS {
                                            if ui
                                                .selectable_label(page.icon == ic, RichText::new(ic).size(20.0))
                                                .on_hover_text(label)
                                                .clicked()
                                            {
                                                page.icon = ic.to_string();
                                                changed = true;
                                            }
                                        }
                                    })
                                    .response
                                    .on_hover_text("Change page icon");

                                let mut title_val = page.title.clone();
                                let title_edit = egui::TextEdit::singleline(&mut title_val)
                                    .font(egui::FontId::proportional(28.0))
                                    .frame(false)
                                    .hint_text("Untitled")
                                    .desired_width(ui.available_width() - 90.0);
                                if ui.add(title_edit).changed() {
                                    rename_req = Some((page_id, title_val));
                                    changed = true;
                                }

                                let star = if page.favorite { "★" } else { "☆" };
                                if ui
                                    .button(RichText::new(star).size(18.0))
                                    .on_hover_text("Toggle favorite")
                                    .clicked()
                                {
                                    page.favorite = !page.favorite;
                                    changed = true;
                                }
                            });

                            // Metadata & tags row
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{word_count} words • ~{read_mins} min read • Updated {}",
                                        page.updated_at.format("%Y-%m-%d %H:%M")
                                    ))
                                    .small()
                                    .weak(),
                                );
                                if is_primary {
                                    ui.add_space(12.0);
                                    ui.label(RichText::new("Tags:").small().weak());
                                    if ui
                                        .add(
                                            egui::TextEdit::singleline(&mut self.tags_buffer)
                                                .hint_text("tag1, tag2")
                                                .desired_width(160.0),
                                        )
                                        .changed()
                                    {
                                        page.tags = self
                                            .tags_buffer
                                            .split(',')
                                            .map(|s| s.trim().to_string())
                                            .filter(|s| !s.is_empty())
                                            .collect();
                                        changed = true;
                                    }
                                }
                            });

                            ui.add_space(8.0);
                            ui.separator();
                            ui.add_space(8.0);

                            // Blocks
                            let block_count = page.blocks.len();
                            let mut num_idx = 0usize;

                            for idx in 0..block_count {
                                let is_dragging = self.dragging_block == Some((page_id, idx));
                                let kind = page.blocks[idx].kind;
                                let is_empty = page.blocks[idx].content.is_empty();
                                let is_slash = page.blocks[idx].content.starts_with('/');
                                let widget_id = egui::Id::new(("block", page_id, is_primary, page.blocks[idx].id));
                                let neighbor_id = if idx > 0 {
                                    Some(page.blocks[idx - 1].id)
                                } else if idx + 1 < block_count {
                                    Some(page.blocks[idx + 1].id)
                                } else {
                                    None
                                };
                                let block = &mut page.blocks[idx];
                                let block_widget_id = widget_id;
                                if block.kind == BlockKind::NumberedList {
                                    num_idx += 1;
                                } else {
                                    num_idx = 0;
                                }

                                // Enter adds a block below. Ctrl+Enter keeps list/todo type.
                                // Backspace on an empty block removes it.
                                let is_list_like = matches!(
                                    kind,
                                    BlockKind::BulletedList
                                        | BlockKind::NumberedList
                                        | BlockKind::Todo
                                );
                                let handles_enter = !matches!(
                                    kind,
                                    BlockKind::Code | BlockKind::Divider | BlockKind::Toggle
                                );
                                let mut enter_requested = false;
                                if ui.memory(|m| m.has_focus(widget_id)) {
                                    if is_list_like
                                        && ui.input_mut(|i| {
                                            i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)
                                        })
                                    {
                                        actions.push(BlockAction::ChangeIndent(idx, 1));
                                    } else if is_list_like
                                        && ui.input_mut(|i| {
                                            i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab)
                                        })
                                    {
                                        actions.push(BlockAction::ChangeIndent(idx, -1));
                                    }
                                    let ctrl_enter = ui.input_mut(|i| {
                                        i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter)
                                            || i.consume_key(egui::Modifiers::CTRL, egui::Key::Enter)
                                    });
                                    if ctrl_enter && !is_slash {
                                        let next_kind = if is_list_like {
                                            kind
                                        } else {
                                            BlockKind::Paragraph
                                        };
                                        actions.push(BlockAction::InsertAfter(idx, next_kind));
                                    } else if handles_enter && !is_slash {
                                        if ui.input_mut(|i| {
                                            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                                        }) {
                                            enter_requested = true;
                                        } else if is_empty
                                            && block_count > 1
                                            && ui.input_mut(|i| {
                                                i.consume_key(
                                                    egui::Modifiers::NONE,
                                                    egui::Key::Backspace,
                                                )
                                            })
                                        {
                                            self.focus_block_id = neighbor_id;
                                            actions.push(BlockAction::Delete(idx));
                                        }
                                    }
                                }

                                let row_bg = if is_dragging {
                                    pal.pill_selected_bg
                                } else {
                                    egui::Color32::TRANSPARENT
                                };
                                let row_resp = egui::Frame::new()
                                    .fill(row_bg)
                                    .corner_radius(CornerRadius::same(7))
                                    .inner_margin(egui::Margin::symmetric(2, 2))
                                    .show(ui, |ui| {
                                        ui.horizontal_top(|ui| {
                                            // Left gutter controls: 6-dot drag handle + block menu
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 2.0;
                                                let handle_resp = mac_drag_handle(ui, pal, is_dragging);
                                                if handle_resp.drag_started() {
                                                    self.dragging_block = Some((page_id, idx));
                                                }
                                                egui::ComboBox::from_id_salt(format!(
                                                    "bk_{}_{}_{}_{}",
                                                    page_id, block.id, is_primary, idx
                                                ))
                                                .selected_text(RichText::new("···").color(pal.text_secondary))
                                                .width(24.0)
                                                .show_ui(ui, |ui| {
                                                    ui.label(RichText::new("Turn into").small().weak());
                                                    for k in BlockKind::ALL {
                                                        if ui
                                                            .selectable_label(block.kind == k, k.label())
                                                            .clicked()
                                                        {
                                                            actions.push(BlockAction::Convert(
                                                                idx,
                                                                k,
                                                                block.content.clone(),
                                                            ));
                                                        }
                                                    }
                                                    ui.separator();
                                                    if block.kind.is_list_like() {
                                                        if ui.button("Indent").clicked() {
                                                            actions.push(BlockAction::ChangeIndent(idx, 1));
                                                        }
                                                        if ui.button("Outdent").clicked() {
                                                            actions.push(BlockAction::ChangeIndent(idx, -1));
                                                        }
                                                        ui.separator();
                                                    }
                                                    if idx > 0 && ui.button("Move Up").clicked() {
                                                        actions.push(BlockAction::MoveUp(idx));
                                                    }
                                                    if idx + 1 < block_count && ui.button("Move Down").clicked() {
                                                        actions.push(BlockAction::MoveDown(idx));
                                                    }
                                                    if block_count > 1 && ui.button("Delete").clicked() {
                                                        actions.push(BlockAction::Delete(idx));
                                                    }
                                                })
                                                .response
                                                .on_hover_text(format!(
                                                    "{} — Block options (turn into, move, delete)",
                                                    block.kind.label()
                                                ));
                                            });

                                    // Block content
                                    ui.vertical(|ui| {
                                        let width = ui.available_width();
                                        let should_focus = self.focus_block_id == Some(block.id);

                                        match block.kind {
                                            BlockKind::Divider => {
                                                ui.add_space(6.0);
                                                ui.separator();
                                                ui.add_space(6.0);
                                            }
                                            BlockKind::Heading1 => {
                                                let res = editable_text(
                                                    ui, block_widget_id, &mut block.content,
                                                    false, 24.0, "Heading 1", width, pal, None, false,
                                                    should_focus,
                                                );
                                                if should_focus {
                                                    self.focus_block_id = None;
                                                }
                                                if res.changed {
                                                    changed = true;
                                                }
                                                if res.clicked_link.is_some() {
                                                    clicked_link = res.clicked_link;
                                                }
                                            }
                                            BlockKind::Heading2 => {
                                                let res = editable_text(
                                                    ui, block_widget_id, &mut block.content,
                                                    false, 19.0, "Heading 2", width, pal, None, false,
                                                    should_focus,
                                                );
                                                if should_focus {
                                                    self.focus_block_id = None;
                                                }
                                                if res.changed {
                                                    changed = true;
                                                }
                                                if res.clicked_link.is_some() {
                                                    clicked_link = res.clicked_link;
                                                }
                                            }
                                            BlockKind::Heading3 => {
                                                let res = editable_text(
                                                    ui, block_widget_id, &mut block.content,
                                                    false, 16.0, "Heading 3", width, pal, None, false,
                                                    should_focus,
                                                );
                                                if should_focus {
                                                    self.focus_block_id = None;
                                                }
                                                if res.changed {
                                                    changed = true;
                                                }
                                                if res.clicked_link.is_some() {
                                                    clicked_link = res.clicked_link;
                                                }
                                            }
                                            BlockKind::Heading4 => {
                                                let res = editable_text(
                                                    ui, block_widget_id, &mut block.content,
                                                    false, 15.0, "Heading 4", width, pal, None, false,
                                                    should_focus,
                                                );
                                                if should_focus {
                                                    self.focus_block_id = None;
                                                }
                                                if res.changed {
                                                    changed = true;
                                                }
                                                if res.clicked_link.is_some() {
                                                    clicked_link = res.clicked_link;
                                                }
                                            }
                                            BlockKind::Heading5 => {
                                                let res = editable_text(
                                                    ui, block_widget_id, &mut block.content,
                                                    false, 14.5, "Heading 5", width, pal, None, false,
                                                    should_focus,
                                                );
                                                if should_focus {
                                                    self.focus_block_id = None;
                                                }
                                                if res.changed {
                                                    changed = true;
                                                }
                                                if res.clicked_link.is_some() {
                                                    clicked_link = res.clicked_link;
                                                }
                                            }
                                            BlockKind::Heading6 => {
                                                let res = editable_text(
                                                    ui, block_widget_id, &mut block.content,
                                                    false, 14.0, "Heading 6", width, pal, None, false,
                                                    should_focus,
                                                );
                                                if should_focus {
                                                    self.focus_block_id = None;
                                                }
                                                if res.changed {
                                                    changed = true;
                                                }
                                                if res.clicked_link.is_some() {
                                                    clicked_link = res.clicked_link;
                                                }
                                            }
                                            BlockKind::BulletedList => {
                                                let indent_pad = block.indent as f32 * 18.0;
                                                ui.horizontal_top(|ui| {
                                                    ui.add_space(indent_pad);
                                                    ui.label(RichText::new("•").strong());
                                                    let res = editable_text(
                                                        ui, block_widget_id, &mut block.content,
                                                        true, 14.5, "List item", width - 20.0, pal,
                                                        None, false, should_focus,
                                                    );
                                                    if should_focus {
                                                        self.focus_block_id = None;
                                                    }
                                                    if res.changed {
                                                        changed = true;
                                                    }
                                                    if res.clicked_link.is_some() {
                                                        clicked_link = res.clicked_link;
                                                    }
                                                });
                                            }
                                            BlockKind::NumberedList => {
                                                let indent_pad = block.indent as f32 * 18.0;
                                                ui.horizontal_top(|ui| {
                                                    ui.add_space(indent_pad);
                                                    ui.label(RichText::new(format!("{num_idx}.")).strong());
                                                    let res = editable_text(
                                                        ui, block_widget_id, &mut block.content,
                                                        true, 14.5, "List item", width - 26.0, pal,
                                                        None, false, should_focus,
                                                    );
                                                    if should_focus {
                                                        self.focus_block_id = None;
                                                    }
                                                    if res.changed {
                                                        changed = true;
                                                    }
                                                    if res.clicked_link.is_some() {
                                                        clicked_link = res.clicked_link;
                                                    }
                                                });
                                            }
                                            BlockKind::Todo => {
                                                let indent_pad = block.indent as f32 * 18.0;
                                                ui.horizontal_top(|ui| {
                                                    ui.add_space(indent_pad);
                                                    if mac_checkbox(ui, &mut block.checked, pal).changed() {
                                                        changed = true;
                                                    }
                                                    let checked = block.checked;
                                                    let color = if checked {
                                                        pal.text_secondary
                                                    } else {
                                                        pal.text_primary
                                                    };
                                                    let res = editable_text(
                                                        ui, block_widget_id, &mut block.content,
                                                        true, 14.5, "To-do", width - 34.0, pal,
                                                        Some(color), checked, should_focus,
                                                    );
                                                    if should_focus {
                                                        self.focus_block_id = None;
                                                    }
                                                    if res.changed {
                                                        changed = true;
                                                    }
                                                    if res.clicked_link.is_some() {
                                                        clicked_link = res.clicked_link;
                                                    }
                                                });
                                            }
                                            BlockKind::Quote => {
                                                egui::Frame::new()
                                                    .fill(pal.surface_bg)
                                                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                                                    .inner_margin(egui::Margin::symmetric(12, 8))
                                                    .corner_radius(CornerRadius::same(12))
                                                    .show(ui, |ui| {
                                                        ui.horizontal_top(|ui| {
                                                            let (rect, _) = ui.allocate_exact_size(
                                                                egui::vec2(3.0, 20.0),
                                                                egui::Sense::hover(),
                                                            );
                                                            ui.painter().rect_filled(
                                                                rect,
                                                                CornerRadius::same(2),
                                                                pal.accent,
                                                            );
                                                            let res = editable_text(
                                                                ui, block_widget_id,
                                                                &mut block.content, true, 14.5,
                                                                "Quote...", width - 42.0, pal, None,
                                                                false, should_focus,
                                                            );
                                                            if should_focus {
                                                                self.focus_block_id = None;
                                                            }
                                                            if res.changed {
                                                                changed = true;
                                                            }
                                                            if res.clicked_link.is_some() {
                                                                clicked_link = res.clicked_link;
                                                            }
                                                        });
                                                    });
                                            }
                                            BlockKind::Callout => {
                                                egui::Frame::new()
                                                    .fill(pal.accent.gamma_multiply(0.10))
                                                    .stroke(Stroke::new(
                                                        1.0_f32,
                                                        pal.accent.gamma_multiply(0.32),
                                                    ))
                                                    .inner_margin(egui::Margin::same(12))
                                                    .corner_radius(CornerRadius::same(12))
                                                    .show(ui, |ui| {
                                                        ui.horizontal(|ui| {
                                                            ui.label(RichText::new("💡").strong());
                                                            let res = editable_text(
                                                                ui,
                                                                egui::Id::new(("callout_label", page_id, is_primary, block.id)),
                                                                &mut block.extra,
                                                                false, 13.5, "Note", 80.0, pal,
                                                                None, false, false,
                                                            );
                                                            if res.changed {
                                                                changed = true;
                                                            }
                                                        });
                                                        let res = editable_text(
                                                            ui, block_widget_id,
                                                            &mut block.content, true, 14.5,
                                                            "Callout text...", width - 32.0, pal,
                                                            None, false, should_focus,
                                                        );
                                                        if should_focus {
                                                            self.focus_block_id = None;
                                                        }
                                                        if res.changed {
                                                            changed = true;
                                                        }
                                                        if res.clicked_link.is_some() {
                                                            clicked_link = res.clicked_link;
                                                        }
                                                    });
                                            }
                                            BlockKind::Code => {
                                                egui::Frame::new()
                                                    .fill(pal.code_bg)
                                                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                                                    .inner_margin(egui::Margin::same(12))
                                                    .corner_radius(CornerRadius::same(12))
                                                    .show(ui, |ui| {
                                                        ui.horizontal(|ui| {
                                                            ui.label(
                                                                RichText::new("Code")
                                                                    .small()
                                                                    .color(pal.text_secondary),
                                                            );
                                                            if ui
                                                                .add(
                                                                    egui::TextEdit::singleline(
                                                                        &mut block.extra,
                                                                    )
                                                                    .id(egui::Id::new(("code_lang", page_id, is_primary, block.id)))
                                                                    .frame(false)
                                                                    .desired_width(80.0),
                                                                )
                                                                .changed()
                                                            {
                                                                changed = true;
                                                            }
                                                        });
                                                        ui.separator();
                                                        let resp = ui.add(
                                                            egui::TextEdit::multiline(&mut block.content)
                                                                .id(block_widget_id)
                                                                .code_editor()
                                                                .frame(false)
                                                                .desired_rows(3)
                                                                .desired_width(width - 32.0),
                                                        );
                                                        if should_focus {
                                                            resp.request_focus();
                                                            self.focus_block_id = None;
                                                        }
                                                        if resp.changed() {
                                                            changed = true;
                                                        }
                                                    });
                                            }
                                            BlockKind::Toggle => {
                                                ui.horizontal(|ui| {
                                                    let arrow = if block.collapsed { "▸" } else { "▾" };
                                                    if ui.small_button(arrow).clicked() {
                                                        block.collapsed = !block.collapsed;
                                                        changed = true;
                                                    }
                                                    let res = editable_text(
                                                        ui, block_widget_id,
                                                        &mut block.content, false, 14.5,
                                                        "Toggle heading...", width - 34.0, pal,
                                                        None, false, should_focus,
                                                    );
                                                    if should_focus {
                                                        self.focus_block_id = None;
                                                    }
                                                    if res.changed {
                                                        changed = true;
                                                    }
                                                    if res.clicked_link.is_some() {
                                                        clicked_link = res.clicked_link;
                                                    }
                                                });
                                                if !block.collapsed {
                                                    ui.horizontal(|ui| {
                                                        ui.add_space(20.0);
                                                        let res = editable_text(
                                                            ui,
                                                            egui::Id::new(("toggle_body", page_id, is_primary, block.id)),
                                                            &mut block.extra,
                                                            true, 14.5, "Toggle body...",
                                                            width - 34.0, pal, None, false,
                                                            false,
                                                        );
                                                        if res.changed {
                                                            changed = true;
                                                        }
                                                        if res.clicked_link.is_some() {
                                                            clicked_link = res.clicked_link;
                                                        }
                                                    });
                                                }
                                            }
                                            BlockKind::Paragraph => {
                                                let res = editable_text(
                                                    ui, block_widget_id, &mut block.content,
                                                    true, 14.5,
                                                    "Type '/' for commands, or Markdown (# , - , [] , > )...",
                                                    width, pal, None, false, should_focus,
                                                );
                                                if should_focus {
                                                    self.focus_block_id = None;
                                                }
                                                if res.changed {
                                                    changed = true;
                                                    if let Some((new_kind, stripped, checked)) =
                                                        markdown::detect_markdown_shortcut_checked(
                                                            &block.content,
                                                        )
                                                    {
                                                        if new_kind == BlockKind::Todo {
                                                            actions.push(
                                                                BlockAction::ConvertTodo(
                                                                    idx, stripped, checked,
                                                                ),
                                                            );
                                                        } else {
                                                            actions.push(BlockAction::Convert(
                                                                idx,
                                                                new_kind,
                                                                stripped,
                                                            ));
                                                        }
                                                    }
                                                }

                                                // Inline Slash Command Menu
                                                let is_editing = ui.memory(|m| {
                                                    m.has_focus(block_widget_id)
                                                });
                                                if is_editing && block.content.starts_with('/') {
                                                    let needle = block.content.trim().to_lowercase();
                                                    egui::Frame::new()
                                                        .fill(pal.surface_bg)
                                                        .stroke(Stroke::new(1.0_f32, pal.hairline))
                                                        .corner_radius(CornerRadius::same(11))
                                                        .inner_margin(egui::Margin::same(8))
                                                        .show(ui, |ui| {
                                                            ui.horizontal_wrapped(|ui| {
                                                                for k in BlockKind::ALL {
                                                                    if (needle == "/"
                                                                        || k.slash_cmd().starts_with(&needle)
                                                                        || k.label()
                                                                            .to_lowercase()
                                                                            .contains(needle.trim_start_matches('/')))
                                                                        && ui
                                                                            .small_button(format!(
                                                                                "{} ({})",
                                                                                k.label(),
                                                                                k.slash_cmd()
                                                                            ))
                                                                            .clicked()
                                                                    {
                                                                        actions.push(
                                                                            BlockAction::Convert(
                                                                                idx,
                                                                                k,
                                                                                String::new(),
                                                                            ),
                                                                        );
                                                                    }
                                                                }
                                                            });
                                                        });
                                                }
                                            }
                                        }
                                        if enter_requested {
                                            if is_list_like && is_empty {
                                                actions.push(BlockAction::Convert(
                                                    idx,
                                                    BlockKind::Paragraph,
                                                    String::new(),
                                                ));
                                            } else {
                                                let caret = text_cursor_index(ui.ctx(), widget_id)
                                                    .unwrap_or_else(|| block.content.chars().count());
                                                actions.push(BlockAction::SplitAt(idx, caret));
                                            }
                                        }
                                    });
                                });
                                    });
                                row_rects.push((idx, row_resp.response.rect));
                                ui.add_space(4.0);
                            }

                            // Handle live drag-to-reorder
                            if let Some((drag_pid, drag_idx)) = self.dragging_block
                                && drag_pid == page_id
                            {
                                if ui.ctx().input(|i| i.pointer.any_released()) {
                                    self.dragging_block = None;
                                    changed = true;
                                } else if let Some(pointer_pos) =
                                    ui.ctx().input(|i| i.pointer.interact_pos())
                                {
                                    for &(target_idx, rect) in &row_rects {
                                        if target_idx != drag_idx && rect.contains(pointer_pos) {
                                            if drag_idx < page.blocks.len()
                                                && target_idx < page.blocks.len()
                                            {
                                                let item = page.blocks.remove(drag_idx);
                                                page.blocks.insert(target_idx, item);
                                                self.dragging_block = Some((page_id, target_idx));
                                                changed = true;
                                            }
                                            break;
                                        }
                                    }
                                }
                            }

                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if ui.button("+ Add Block").clicked() {
                                    actions.push(BlockAction::InsertAfter(
                                        block_count.saturating_sub(1),
                                        BlockKind::Paragraph,
                                    ));
                                }
                                if ui
                                    .button("Copy Markdown")
                                    .on_hover_text("Copy this page as Markdown text")
                                    .clicked()
                                {
                                    ui.ctx().copy_text(page.to_markdown());
                                    copied_markdown = true;
                                }
                            });

                            if changed {
                                page.updated_at = Utc::now();
                            }
                        }

                        // Outgoing Wiki-Links & Backlinks Footer
                        if !outgoing_titles.is_empty() || !backlinks.is_empty() {
                            ui.add_space(18.0);
                            ui.separator();
                            ui.add_space(8.0);

                            if !outgoing_titles.is_empty() {
                                ui.label(RichText::new("LINKED PAGES").small().strong().weak());
                                ui.horizontal_wrapped(|ui| {
                                    for title in &outgoing_titles {
                                        if let Some(target) = self.ws.find_by_title(title) {
                                            if ui
                                                .button(format!("{} {}", target.icon, target.title))
                                                .clicked()
                                            {
                                                navigate_to = Some(target.id);
                                            }
                                        } else if ui
                                            .button(format!("+ Create \"{title}\""))
                                            .clicked()
                                        {
                                            create_linked_page = Some(title.clone());
                                        }
                                    }
                                });
                                ui.add_space(8.0);
                            }

                            if !backlinks.is_empty() {
                                ui.label(RichText::new("BACKLINKS (REFERENCED BY)").small().strong().weak());
                                ui.horizontal_wrapped(|ui| {
                                    for (bid, btitle) in &backlinks {
                                        if ui.button(format!("↩ {btitle}")).clicked() {
                                            navigate_to = Some(*bid);
                                        }
                                    }
                                });
                            }
                        }

                        ui.add_space(40.0);
                    });
                });
            });

        if let Some((pid, new_title)) = rename_req {
            self.ws.rename_page(pid, &new_title);
            changed = true;
        }

        // Apply deferred block actions
        if !actions.is_empty() {
            if let Some(page) = self.ws.find_page_mut(page_id) {
                for action in actions {
                    match action {
                        BlockAction::InsertAfter(idx, kind) => {
                            let new_b = Block::new(kind, "");
                            self.focus_block_id = Some(new_b.id);
                            let insert_at = (idx + 1).min(page.blocks.len());
                            page.blocks.insert(insert_at, new_b);
                        }
                        BlockAction::SplitAt(idx, caret) if idx < page.blocks.len() => {
                            let (new_kind, indent, right) = {
                                let b = &mut page.blocks[idx];
                                let (left, right) =
                                    crate::model::split_text_at_char(&b.content, caret);
                                b.content = left;
                                let new_kind = if b.kind.is_list_like() {
                                    b.kind
                                } else {
                                    BlockKind::Paragraph
                                };
                                let indent = if b.kind.is_list_like() { b.indent } else { 0 };
                                (new_kind, indent, right)
                            };
                            let mut nb = Block::new(new_kind, right);
                            nb.indent = indent;
                            self.focus_block_id = Some(nb.id);
                            page.blocks.insert(idx + 1, nb);
                        }
                        BlockAction::ChangeIndent(idx, delta) if idx < page.blocks.len() => {
                            let b = &mut page.blocks[idx];
                            let next = (b.indent as i16 + delta).clamp(0, 6) as u8;
                            if next != b.indent {
                                b.indent = next;
                            }
                        }
                        BlockAction::MoveUp(idx) if idx > 0 && idx < page.blocks.len() => {
                            page.blocks.swap(idx, idx - 1);
                        }
                        BlockAction::MoveDown(idx) if idx + 1 < page.blocks.len() => {
                            page.blocks.swap(idx, idx + 1);
                        }
                        BlockAction::Delete(idx)
                            if page.blocks.len() > 1 && idx < page.blocks.len() =>
                        {
                            page.blocks.remove(idx);
                        }
                        BlockAction::Convert(idx, kind, content) if idx < page.blocks.len() => {
                            let old_id = page.blocks[idx].id;
                            let old_extra = page.blocks[idx].extra.clone();
                            let old_indent = page.blocks[idx].indent;
                            let mut nb = Block::new(kind, content);
                            nb.id = old_id;
                            if matches!(kind, BlockKind::Code | BlockKind::Callout)
                                && !old_extra.trim().is_empty()
                            {
                                nb.extra = old_extra;
                            }
                            if kind.is_list_like() {
                                nb.indent = old_indent;
                            }
                            page.blocks[idx] = nb;
                            self.focus_block_id = Some(old_id);
                        }
                        BlockAction::ConvertTodo(idx, content, checked)
                            if idx < page.blocks.len() =>
                        {
                            let old_id = page.blocks[idx].id;
                            let mut nb = Block::new(BlockKind::Todo, content);
                            nb.id = old_id;
                            nb.checked = checked;
                            page.blocks[idx] = nb;
                            self.focus_block_id = Some(old_id);
                        }
                        _ => {}
                    }
                }
                page.updated_at = Utc::now();
            }
            changed = true;
        }

        if let Some(link) = clicked_link {
            match link {
                InlineLink::Wiki { target: title } => {
                    if let Some(target) = self.ws.find_by_title(&title) {
                        navigate_to = Some(target.id);
                    } else {
                        create_linked_page = Some(title);
                    }
                }
                InlineLink::Url(url) => {
                    if url_scheme_allowed(&url) {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                    } else {
                        self.status_message =
                            "Blocked link: only http, https and mailto links can open".into();
                    }
                }
            }
        }

        if let Some(target_id) = navigate_to {
            if is_primary {
                self.select_page(target_id);
            } else if target_id != self.active_page_id {
                self.secondary_page_id = Some(target_id);
                self.schedule_save();
            }
        }
        if let Some(new_title) = create_linked_page {
            self.create_page(new_title, None);
        }
        if copied_markdown {
            self.status_message = "Copied Markdown to clipboard".into();
        }
        if changed {
            self.mark_dirty();
        }
    }

    fn render_command_palette(&mut self, ctx: &egui::Context) {
        if !self.cmd_palette_open {
            return;
        }
        let mut open = self.cmd_palette_open;
        let q = self.cmd_query.trim().to_lowercase();
        let entries = self.palette_entries(&q);

        let down = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown));
        let up = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp));
        let enter = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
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
            .anchor(egui::Align2::CENTER_TOP, [0.0, 80.0])
            .fixed_size([460.0, 340.0])
            .show(ctx, |ui| {
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.cmd_query)
                        .hint_text("Search notes, or type > for commands...")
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
                            chosen = Some(entry.action.clone());
                        }
                        if let Some(snippet) = &entry.snippet {
                            ui.label(RichText::new(format!("    {snippet}")).small().weak());
                        }
                    }
                    if self.cmd_query.trim().is_empty() {
                        ui.separator();
                        ui.label(
                            RichText::new("Type a title to create a new page, or > for commands")
                                .small()
                                .weak(),
                        );
                    } else if !self.cmd_query.starts_with('>') {
                        ui.separator();
                        let create_label = format!("+ Create page \"{}\"", self.cmd_query.trim());
                        if ui.button(create_label).clicked() {
                            chosen = Some(PaletteAction::Create(self.cmd_query.trim().to_string()));
                        }
                    }
                });
            });

        if !open {
            self.cmd_palette_open = false;
        }
        if chosen.is_none() && enter {
            if let Some(entry) = entries.get(self.cmd_selected) {
                chosen = Some(entry.action.clone());
            } else if !self.cmd_query.trim().is_empty() && !self.cmd_query.starts_with('>') {
                chosen = Some(PaletteAction::Create(self.cmd_query.trim().to_string()));
            }
        }

        if let Some(action) = chosen {
            self.cmd_palette_open = false;
            self.run_palette_action(ctx, action);
        }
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
            for p in self.ws.pages.iter().filter(|p| p.matches_query(needle)) {
                let title = if p.title.trim().is_empty() {
                    "Untitled".to_string()
                } else {
                    p.title.clone()
                };
                entries.push(PaletteEntry {
                    label: format!("{} {title}", p.icon),
                    hint: "Open page".to_string(),
                    snippet: p.search_snippet(needle),
                    action: PaletteAction::Jump(p.id),
                });
            }
        }

        let commands: [(&str, &str, PaletteAction); 11] = [
            ("New page", "Create a new page", PaletteAction::NewPage),
            (
                "Import Markdown",
                "Import a .md file or pasted Markdown",
                PaletteAction::ImportMarkdown,
            ),
            (
                "Export current page",
                "Export the open page to Markdown",
                PaletteAction::ExportPage,
            ),
            (
                "Export all pages",
                "Export every page to Markdown",
                PaletteAction::ExportAll,
            ),
            (
                "Copy page Markdown",
                "Copy the open page as Markdown",
                PaletteAction::CopyMarkdown,
            ),
            (
                "Toggle split view",
                "Show two pages side by side",
                PaletteAction::ToggleSplit,
            ),
            (
                "Toggle sidebar",
                "Show or hide the sidebar",
                PaletteAction::ToggleSidebar,
            ),
            (
                "Toggle theme",
                "Switch between dark and light mode",
                PaletteAction::ToggleTheme,
            ),
            ("Undo", "Undo the last change", PaletteAction::Undo),
            ("Redo", "Redo the last undone change", PaletteAction::Redo),
            (
                "Keyboard shortcuts",
                "Show the shortcut list",
                PaletteAction::ShowShortcuts,
            ),
        ];
        let command_label = if commands_only { "" } else { "> " };
        for (name, hint, action) in commands {
            if name.to_lowercase().contains(needle) {
                entries.push(PaletteEntry {
                    label: format!("{command_label}{name}"),
                    hint: hint.to_string(),
                    snippet: None,
                    action,
                });
            }
        }

        entries
    }

    fn run_palette_action(&mut self, ctx: &egui::Context, action: PaletteAction) {
        match action {
            PaletteAction::Jump(id) => {
                self.select_page(id);
                self.focus_block_id = None;
            }
            PaletteAction::Create(title) => {
                self.create_page(title, None);
            }
            PaletteAction::NewPage => {
                self.create_page("Untitled", None);
            }
            PaletteAction::ImportMarkdown => {
                self.import_open = true;
            }
            PaletteAction::ExportPage => self.export_active_page(),
            PaletteAction::ExportAll => self.export_all_pages(),
            PaletteAction::ToggleSplit => self.toggle_split_view(),
            PaletteAction::ToggleSidebar => self.toggle_sidebar(),
            PaletteAction::ToggleTheme => self.toggle_theme(ctx),
            PaletteAction::CopyMarkdown => {
                if let Some(page) = self.ws.find_page(self.active_page_id) {
                    ctx.copy_text(page.to_markdown());
                    self.status_message = "Copied Markdown to clipboard".into();
                }
            }
            PaletteAction::Undo => self.undo(ctx),
            PaletteAction::Redo => self.redo(ctx),
            PaletteAction::ShowShortcuts => self.shortcuts_open = true,
        }
    }

    fn render_import_dialog(&mut self, ctx: &egui::Context) {
        if !self.import_open {
            return;
        }
        let mut open = self.import_open;
        let mut import_file = false;
        let mut import_text = false;
        let mut close = false;
        egui::Window::new("Import Markdown")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(520.0)
            .show(ctx, |ui| {
                ui.label("Import a Markdown file from disk, or paste Markdown text. You can also drop .md files on the window.");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label("File path:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.import_path)
                            .hint_text("/home/me/note.md")
                            .desired_width(320.0),
                    );
                    if ui.button("Import file").clicked() {
                        import_file = true;
                    }
                });
                ui.add_space(8.0);
                ui.label("Paste Markdown:");
                ui.add(
                    egui::TextEdit::multiline(&mut self.import_text)
                        .hint_text("# My Note\n\n- item one\n- [ ] task")
                        .desired_rows(10)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            !self.import_text.trim().is_empty(),
                            egui::Button::new("Import pasted Markdown"),
                        )
                        .clicked()
                    {
                        import_text = true;
                    }
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            });

        self.import_open = open && !close;
        if import_file {
            let path_text = self.import_path.trim().to_string();
            if path_text.is_empty() {
                self.status_message = "Enter a file path first".into();
            } else {
                self.import_markdown_file(&PathBuf::from(path_text));
            }
        }
        if import_text {
            let text = self.import_text.clone();
            self.import_markdown_document(None, &text);
        }
    }

    fn render_shortcuts_window(&mut self, ctx: &egui::Context) {
        if !self.shortcuts_open {
            return;
        }
        let mut open = self.shortcuts_open;
        egui::Window::new("Keyboard shortcuts")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(420.0)
            .show(ctx, |ui| {
                egui::Grid::new("shortcuts_grid")
                    .num_columns(2)
                    .striped(true)
                    .spacing([24.0, 7.0])
                    .show(ui, |ui| {
                        for (keys, what) in SHORTCUTS {
                            ui.label(RichText::new(*keys).strong());
                            ui.label(*what);
                            ui.end_row();
                        }
                    });
            });
        self.shortcuts_open = open;
    }

    fn render_recovery_dialog(&mut self, ctx: &egui::Context) {
        if !self.save_blocked {
            return;
        }
        let mut retry = false;
        let mut use_demo = false;
        let mut quit = false;
        egui::Window::new("Workspace recovery")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(RichText::new("Your workspace file could not be read.").strong());
                if let Some(err) = &self.recovery_error {
                    ui.label(RichText::new(err).small());
                }
                ui.add_space(6.0);
                ui.label(format!("Workspace file: {}", self.ws_path.display()));
                if let Some(backup) = &self.recovery_backup {
                    ui.label(format!("Backup copy: {}", backup.display()));
                }
                ui.add_space(6.0);
                ui.label("Saving is paused so the broken file is not overwritten.");
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Retry loading").clicked() {
                        retry = true;
                    }
                    if ui.button("Start with demo notes").clicked() {
                        use_demo = true;
                    }
                    if ui.button("Quit").clicked() {
                        quit = true;
                    }
                });
                ui.label(
                    RichText::new("Fix the file by hand, then click Retry loading.")
                        .small()
                        .weak(),
                );
            });
        if retry {
            let loaded = std::fs::read_to_string(&self.ws_path)
                .map_err(|e| e.to_string())
                .and_then(|raw| serde_json::from_str::<Workspace>(&raw).map_err(|e| e.to_string()));
            match loaded {
                Ok(ws) => {
                    self.save_blocked = false;
                    self.recovery_error = None;
                    self.recovery_backup = None;
                    self.adopt_workspace(ws, format!("Loaded {}", self.ws_path.display()));
                    self.save();
                }
                Err(err) => {
                    self.recovery_error =
                        Some(format!("Failed to parse {}: {err}", self.ws_path.display()));
                }
            }
        }
        if use_demo {
            self.save_blocked = false;
            self.recovery_error = None;
            self.recovery_backup = None;
            self.status_message = "Starting with demo notes".into();
            self.save();
        }
        if quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl Drop for NotesApp {
    fn drop(&mut self) {
        if self.dirty_since.is_some() || self.workspace_changed {
            self.save();
        }
    }
}

const SHORTCUTS: &[(&str, &str)] = &[
    (
        "Ctrl+K / Ctrl+F",
        "Open the command palette (search pages and commands)",
    ),
    ("Ctrl+N", "New page"),
    ("Ctrl+S", "Save the workspace now"),
    ("Ctrl+E", "Export the open page to Markdown"),
    ("Ctrl+Shift+E", "Export all pages to Markdown"),
    ("Ctrl+B", "Show or hide the sidebar"),
    ("Ctrl+Shift+D", "Switch between dark and light mode"),
    ("Ctrl+Z", "Undo"),
    ("Ctrl+Shift+Z / Ctrl+Y", "Redo"),
    ("F1", "Show this shortcut list"),
    ("Ctrl+Enter", "Add the next line of the same block type"),
    ("Enter", "Add the next item in a list or to-do"),
    ("Backspace in empty block", "Remove the block"),
    ("Click a block", "Edit the block source, including Markdown"),
    ("Click outside a block", "Show the rendered Markdown"),
];

#[derive(Clone)]
struct PaletteEntry {
    label: String,
    hint: String,
    snippet: Option<String>,
    action: PaletteAction,
}

#[derive(Clone)]
enum PaletteAction {
    Jump(Uuid),
    Create(String),
    NewPage,
    ImportMarkdown,
    ExportPage,
    ExportAll,
    ToggleSplit,
    ToggleSidebar,
    ToggleTheme,
    CopyMarkdown,
    Undo,
    Redo,
    ShowShortcuts,
}

fn fit_row_title(ui: &egui::Ui, text: &str, max_width: f32) -> String {
    let font = egui::FontId::proportional(13.5);
    let measure = |s: &str| {
        ui.fonts(|f| {
            f.layout_no_wrap(s.to_owned(), font.clone(), Color32::PLACEHOLDER)
                .size()
                .x
        })
    };
    if max_width <= 0.0 {
        return String::new();
    }
    if measure(text) <= max_width {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut cut = chars.len();
    while cut > 0 {
        cut -= 1;
        let mut candidate: String = chars[..cut].iter().collect();
        candidate.push('…');
        if measure(&candidate) <= max_width {
            return candidate;
        }
    }
    "…".to_string()
}

fn mac_tree_toggle(ui: &mut egui::Ui, expanded: bool, pal: MacPalette) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(16.0, 18.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if response.hovered() {
            painter.rect_filled(rect, CornerRadius::same(5), pal.hover_bg);
        }
        let col = if response.hovered() {
            pal.text_primary
        } else {
            pal.text_secondary
        };
        let s = Stroke::new(1.5_f32, col);
        let c = rect.center();
        if expanded {
            painter.line_segment(
                [egui::pos2(c.x - 3.2, c.y - 1.6), egui::pos2(c.x, c.y + 1.8)],
                s,
            );
            painter.line_segment(
                [egui::pos2(c.x, c.y + 1.8), egui::pos2(c.x + 3.2, c.y - 1.6)],
                s,
            );
        } else {
            painter.line_segment(
                [egui::pos2(c.x - 1.6, c.y - 3.2), egui::pos2(c.x + 1.8, c.y)],
                s,
            );
            painter.line_segment(
                [egui::pos2(c.x + 1.8, c.y), egui::pos2(c.x - 1.6, c.y + 3.2)],
                s,
            );
        }
    }
    response.on_hover_text(if expanded { "Collapse" } else { "Expand" })
}

fn mac_mini_icon_button(
    ui: &mut egui::Ui,
    tooltip: &str,
    pal: MacPalette,
    draw_icon: impl FnOnce(&egui::Painter, egui::Rect, Color32),
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if response.hovered() {
            painter.rect_filled(rect, CornerRadius::same(5), pal.hover_bg);
        }
        let col = if response.hovered() {
            pal.text_primary
        } else {
            pal.text_secondary
        };
        draw_icon(painter, rect.shrink(4.5), col);
    }
    response.on_hover_text(tooltip)
}

fn mac_drag_handle(ui: &mut egui::Ui, pal: MacPalette, is_dragging: bool) -> egui::Response {
    let size = egui::vec2(18.0, 22.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::drag());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if is_dragging || response.hovered() {
            painter.rect_filled(rect, CornerRadius::same(5), pal.hover_bg);
        }
        let dot_color = if is_dragging {
            pal.accent
        } else if response.hovered() {
            pal.text_primary
        } else {
            pal.text_secondary.gamma_multiply(0.75)
        };
        let cx = rect.center().x;
        let cy = rect.center().y;
        for dx in [-2.5_f32, 2.5_f32] {
            for dy in [-4.5_f32, 0.0_f32, 4.5_f32] {
                painter.circle_filled(egui::pos2(cx + dx, cy + dy), 1.35, dot_color);
            }
        }
    }
    let cursor = if is_dragging {
        egui::CursorIcon::Grabbing
    } else {
        egui::CursorIcon::Grab
    };
    response
        .on_hover_cursor(cursor)
        .on_hover_text("Drag to reorder")
}

fn mac_icon_button(
    ui: &mut egui::Ui,
    active: bool,
    tooltip: &str,
    pal: MacPalette,
    draw_icon: impl FnOnce(&egui::Painter, egui::Rect, Color32),
) -> egui::Response {
    let size = egui::vec2(30.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let bg = if active {
            pal.pill_selected_bg
        } else if response.hovered() {
            pal.hover_bg
        } else {
            Color32::TRANSPARENT
        };
        if bg != Color32::TRANSPARENT {
            painter.rect_filled(rect, CornerRadius::same(8), bg);
        }
        let icon_color = if active { pal.accent } else { pal.text_primary };
        let icon_rect = rect.shrink2(egui::vec2(7.0, 6.5));
        draw_icon(painter, icon_rect, icon_color);
    }
    response.on_hover_text(tooltip)
}

fn mac_checkbox(ui: &mut egui::Ui, checked: &mut bool, pal: MacPalette) -> egui::Response {
    let desired_size = egui::vec2(18.0, 18.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *checked = !*checked;
        response.mark_changed();
    }

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let radius = CornerRadius::same(5);
        if *checked {
            painter.rect_filled(rect, radius, pal.accent);
            let p1 = egui::pos2(rect.left() + 4.5, rect.center().y + 0.5);
            let p2 = egui::pos2(rect.left() + 7.5, rect.bottom() - 4.5);
            let p3 = egui::pos2(rect.right() - 4.0, rect.top() + 5.0);
            let stroke = Stroke::new(2.0_f32, Color32::WHITE);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p2, p3], stroke);
        } else {
            let stroke_color = if response.hovered() {
                pal.accent
            } else {
                pal.text_secondary
            };
            painter.rect_filled(rect, radius, pal.surface_bg);
            painter.rect_stroke(
                rect,
                radius,
                Stroke::new(1.5_f32, stroke_color),
                egui::StrokeKind::Inside,
            );
        }
    }

    response
}

fn command_shortcut(ctx: &egui::Context, mods: egui::Modifiers, key: egui::Key) -> bool {
    ctx.input_mut(|i| i.consume_key(mods | egui::Modifiers::COMMAND, key))
}

fn text_cursor_index(ctx: &egui::Context, id: egui::Id) -> Option<usize> {
    let state = egui::text_edit::TextEditState::load(ctx, id)?;
    let range = state.cursor.char_range()?;
    Some(range.primary.index)
}

fn url_scheme_allowed(url: &str) -> bool {
    let lower = url.trim().to_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
}

struct EditableTextResult {
    changed: bool,
    clicked_link: Option<InlineLink>,
}

#[allow(clippy::too_many_arguments)]
fn editable_text(
    ui: &mut egui::Ui,
    id: egui::Id,
    text: &mut String,
    multiline: bool,
    font_size: f32,
    hint: &str,
    width: f32,
    pal: MacPalette,
    text_color: Option<Color32>,
    strike: bool,
    force_focus: bool,
) -> EditableTextResult {
    let focused = ui.memory(|m| m.has_focus(id));
    let width = width.max(24.0);

    if !focused && !force_focus && !text.is_empty() {
        let color = text_color.unwrap_or(pal.text_primary);
        let rich = rich_text_ui(ui, text, font_size, width, pal, color, strike, pal.accent);
        let clicked_link = rich.clicked_link.clone();
        if rich.response.clicked() && clicked_link.is_none() {
            ui.memory_mut(|m| m.request_focus(id));
        }
        return EditableTextResult {
            changed: false,
            clicked_link,
        };
    }

    let mut widget = if multiline {
        egui::TextEdit::multiline(text)
            .id(id)
            .frame(false)
            .desired_rows(1)
            .hint_text(hint)
            .desired_width(width)
            .font(FontId::proportional(font_size))
    } else {
        egui::TextEdit::singleline(text)
            .id(id)
            .frame(false)
            .hint_text(hint)
            .desired_width(width)
            .font(FontId::proportional(font_size))
    };
    if let Some(color) = text_color {
        widget = widget.text_color(color);
    }
    let resp = ui.add(widget);
    if force_focus && !focused {
        resp.request_focus();
    }
    EditableTextResult {
        changed: resp.changed(),
        clicked_link: None,
    }
}

struct RichTextResponse {
    response: egui::Response,
    clicked_link: Option<InlineLink>,
}

#[allow(clippy::too_many_arguments)]
fn rich_text_ui(
    ui: &mut egui::Ui,
    text: &str,
    font_size: f32,
    wrap_width: f32,
    pal: MacPalette,
    base_color: Color32,
    strike: bool,
    link_color: Color32,
) -> RichTextResponse {
    let bold_family = egui::FontFamily::Name("bold".into());
    let has_bold = ui.fonts(|f| f.families().contains(&bold_family));
    let segments = markdown::parse_inline(text);
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    let mut ranges: Vec<(usize, usize, InlineLink)> = Vec::new();
    let mut char_pos = 0usize;

    for seg in &segments {
        let is_link = seg.link.is_some();
        let color = if is_link {
            link_color
        } else if seg.code {
            pal.accent
        } else if strike {
            pal.text_secondary
        } else if seg.bold && !has_bold && !seg.code {
            ui.visuals().strong_text_color()
        } else {
            base_color
        };
        let family = if seg.code {
            egui::FontFamily::Monospace
        } else if seg.bold && has_bold {
            bold_family.clone()
        } else {
            egui::FontFamily::Proportional
        };
        let size = if seg.code {
            font_size * 0.92
        } else {
            font_size
        };
        let mut fmt = TextFormat {
            font_id: FontId::new(size, family),
            color,
            italics: seg.italic,
            background: if seg.code {
                pal.code_bg
            } else {
                Color32::TRANSPARENT
            },
            ..Default::default()
        };
        if is_link {
            fmt.underline = Stroke::new(1.0_f32, link_color);
        }
        if seg.strike || strike {
            fmt.strikethrough = Stroke::new(1.0_f32, color);
        }
        let len = seg.text.chars().count();
        if let Some(link) = &seg.link {
            ranges.push((char_pos, char_pos + len, link.clone()));
        }
        job.append(&seg.text, 0.0, fmt);
        char_pos += len;
    }

    let galley = ui.fonts(|f| f.layout_job(job));
    let desired = galley.size().max(egui::vec2(1.0, 1.0));
    let (rect, response) = ui.allocate_exact_size(desired, egui::Sense::click());

    let link_at = |pos: egui::Pos2| -> Option<InlineLink> {
        if !rect.contains(pos) {
            return None;
        }
        let cursor = galley.cursor_from_pos(pos - rect.min);
        ranges
            .iter()
            .find(|(start, end, _)| cursor.ccursor.index >= *start && cursor.ccursor.index < *end)
            .map(|(_, _, link)| link.clone())
    };

    let hover_pos = ui.ctx().input(|i| i.pointer.hover_pos());
    let hovered_link = hover_pos.and_then(link_at).is_some();
    let clicked_link = if response.clicked() {
        response.interact_pointer_pos().and_then(link_at)
    } else {
        None
    };

    if ui.is_rect_visible(rect) {
        ui.painter().galley(rect.min, galley, base_color);
    }
    let response = if hovered_link {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    RichTextResponse {
        response,
        clicked_link,
    }
}

impl eframe::App for NotesApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_dropped_files(ctx);
        self.handle_shortcuts(ctx);
        self.render_top_bar(ctx);
        self.render_sidebar(ctx);

        if self.secondary_page_id == Some(self.active_page_id) {
            self.secondary_page_id = None;
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.split_view {
                ui.columns(2, |cols| {
                    self.render_editor_pane(&mut cols[0], self.active_page_id, true);

                    cols[1].horizontal(|ui| {
                        ui.label(RichText::new("Secondary Pane:").small().weak());
                        let sec_label = self
                            .secondary_page_id
                            .and_then(|id| self.ws.find_page(id))
                            .map(|p| format!("{} {}", p.icon, p.title))
                            .unwrap_or_else(|| "Select page".into());
                        let before = self.secondary_page_id;
                        egui::ComboBox::from_id_salt("secondary_page_picker")
                            .selected_text(sec_label)
                            .show_ui(ui, |ui| {
                                for p in &self.ws.pages {
                                    if p.id == self.active_page_id {
                                        continue;
                                    }
                                    ui.selectable_value(
                                        &mut self.secondary_page_id,
                                        Some(p.id),
                                        format!("{} {}", p.icon, p.title),
                                    );
                                }
                            });
                        if self.secondary_page_id != before {
                            self.schedule_save();
                        }
                    });
                    cols[1].separator();
                    if let Some(sec_id) = self.secondary_page_id {
                        self.render_editor_pane(&mut cols[1], sec_id, false);
                    } else {
                        cols[1].vertical_centered(|ui| {
                            ui.add_space(60.0);
                            ui.label(
                                RichText::new("Open a second page in split view.")
                                    .color(MacPalette::for_mode(self.dark_mode).text_secondary),
                            );
                            ui.label(
                                RichText::new("Create another page first, then pick it above.")
                                    .small()
                                    .weak(),
                            );
                        });
                    }
                });
            } else {
                self.render_editor_pane(ui, self.active_page_id, true);
            }
        });

        self.render_command_palette(ctx);
        self.render_import_dialog(ctx);
        self.render_shortcuts_window(ctx);
        self.render_recovery_dialog(ctx);
        self.commit_changes(ctx);
    }
}
