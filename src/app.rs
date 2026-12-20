use std::collections::HashSet;
use std::path::PathBuf;

use chrono::Utc;
use eframe::egui::{self, Color32, CornerRadius, RichText, ScrollArea, Stroke};
use uuid::Uuid;

use crate::model::{Block, BlockKind, Page, Workspace};
use crate::storage;
use crate::style::{MacPalette, apply_macos_theme, load_macos_fonts};

const PAGE_ICONS: [(&str, &str); 12] = [
    ("📄", "Document"),
    ("🚀", "Launch / Project"),
    ("🗺", "Roadmap / Map"),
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
    MoveUp(usize),
    MoveDown(usize),
    Delete(usize),
    Convert(usize, BlockKind, String),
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

    focus_block_id: Option<Uuid>,
    dragging_block: Option<(Uuid, usize)>,
}

impl NotesApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        load_macos_fonts(&cc.egui_ctx);

        let ws_path = storage::default_workspace_path();
        let (mut ws, status_message) = match storage::load_or_seed(&ws_path) {
            Ok((w, true)) => (w, format!("Initialized workspace at {}", ws_path.display())),
            Ok((w, false)) => (w, format!("Loaded {}", ws_path.display())),
            Err(err) => (
                Workspace::seed_welcome_workspace(),
                format!("Using in-memory workspace ({err})"),
            ),
        };
        apply_macos_theme(&cc.egui_ctx, ws.dark_mode);
        let dark_mode = ws.dark_mode;
        let sidebar_open = ws.sidebar_open;

        if ws.pages.is_empty() {
            ws.pages.push(Page::new("Untitled", None));
        }
        let active_page_id = ws.pages[0].id;
        let tags_buffer = ws.pages[0].tags.join(", ");

        Self {
            ws,
            ws_path,
            status_message,
            dark_mode,
            active_page_id,
            secondary_page_id: None,
            split_view: false,
            sidebar_open,
            sidebar_search: String::new(),
            collapsed_tree: HashSet::new(),
            tags_buffer,
            cmd_palette_open: false,
            cmd_query: String::new(),
            focus_cmd_input: false,
            focus_block_id: None,
            dragging_block: None,
        }
    }

    fn save(&mut self) {
        self.ws.dark_mode = self.dark_mode;
        self.ws.sidebar_open = self.sidebar_open;
        match storage::save_to_path(&self.ws, &self.ws_path) {
            Ok(()) => self.status_message = "Saved locally".into(),
            Err(err) => self.status_message = format!("Save error: {err}"),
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

    fn duplicate_page(&mut self, id: Uuid) {
        let Some(pos) = self.ws.pages.iter().position(|p| p.id == id) else {
            return;
        };
        let copy = self.ws.pages[pos].duplicate();
        let new_id = copy.id;
        self.ws.pages.insert(pos + 1, copy);
        self.select_page(new_id);
        self.save();
    }

    fn select_page(&mut self, id: Uuid) {
        if let Some(p) = self.ws.find_page(id) {
            self.active_page_id = id;
            self.tags_buffer = p.tags.join(", ");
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
        self.save();
        id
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
        self.save();
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let open_cmd = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K))
            || ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::K));
        if open_cmd {
            self.cmd_palette_open = !self.cmd_palette_open;
            self.cmd_query.clear();
            self.focus_cmd_input = true;
        }

        let new_page = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N))
            || ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::N));
        if new_page {
            self.create_page("Untitled", None);
        }

        let save_now = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S))
            || ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::S));
        if save_now {
            self.save();
        }

        let export_now = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::E))
            || ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::E));
        if export_now {
            self.export_active_page();
        }

        let toggle_side = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::B))
            || ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::B));
        if toggle_side {
            self.toggle_sidebar();
        }

        let toggle_dark = ctx.input_mut(|i| {
            i.consume_key(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::D,
            )
        }) || ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, egui::Key::D)
        });
        if toggle_dark {
            self.toggle_theme(ctx);
        }

        if self.cmd_palette_open && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.cmd_palette_open = false;
        }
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

                    // Center: Elongated Search Bar
                    cols[1].centered_and_justified(|ui| {
                        let search_w = ui.available_width().clamp(220.0, 440.0);
                        egui::Frame::new()
                            .fill(pal.surface_bg)
                            .stroke(Stroke::new(1.0_f32, pal.hairline))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(egui::Margin::symmetric(10, 5))
                            .show(ui, |ui| {
                                ui.set_width(search_w);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("🔍").small().color(pal.text_secondary));
                                    let resp = ui.add(
                                        egui::TextEdit::singleline(&mut self.cmd_query)
                                            .frame(false)
                                            .hint_text("Search notes or jump to page...  ⌘K")
                                            .desired_width(search_w - 36.0),
                                    );
                                    if resp.gained_focus() || resp.changed() {
                                        self.cmd_palette_open = true;
                                    }
                                });
                            });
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
                            self.split_view = !self.split_view;
                            if self.split_view && self.secondary_page_id.is_none() {
                                self.secondary_page_id = self
                                    .ws
                                    .pages
                                    .iter()
                                    .find(|p| p.id != self.active_page_id)
                                    .map(|p| p.id)
                                    .or(Some(self.active_page_id));
                            }
                        }

                        ui.label(
                            RichText::new(&self.status_message)
                                .small()
                                .color(pal.text_secondary),
                        );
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
                            .on_hover_text("New page")
                            .clicked()
                        {
                            self.create_page("Untitled", None);
                        }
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
                                .filter(|p| {
                                    p.title.to_lowercase().contains(&query)
                                        || p.tags.iter().any(|t| t.to_lowercase().contains(&query))
                                        || p.blocks
                                            .iter()
                                            .any(|b| b.content.to_lowercase().contains(&query))
                                })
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
        let Some(page_snapshot) = self.ws.find_page(page_id).cloned() else {
            ui.label("Page not found.");
            return;
        };

        let pal = MacPalette::for_mode(self.dark_mode);
        let backlinks = self.ws.backlinks_for(page_id);
        let outgoing_titles = page_snapshot.wiki_links();
        let word_count = page_snapshot.word_count();
        let read_mins = (word_count / 200).max(1);

        let mut changed = false;
        let mut actions: Vec<BlockAction> = Vec::new();
        let mut navigate_to: Option<Uuid> = None;
        let mut create_linked_page: Option<String> = None;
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

                                let title_edit = egui::TextEdit::singleline(&mut page.title)
                                    .font(egui::FontId::proportional(28.0))
                                    .frame(false)
                                    .hint_text("Untitled")
                                    .desired_width(ui.available_width() - 90.0);
                                if ui.add(title_edit).changed() {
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
                                let widget_id = egui::Id::new(page.blocks[idx].id);
                                let neighbor_id = if idx > 0 {
                                    Some(page.blocks[idx - 1].id)
                                } else if idx + 1 < block_count {
                                    Some(page.blocks[idx + 1].id)
                                } else {
                                    None
                                };
                                let block = &mut page.blocks[idx];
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
                                if ui.memory(|m| m.has_focus(widget_id)) {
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
                                        let enter = ui.input_mut(|i| {
                                            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                                        });
                                        if enter {
                                            if is_list_like {
                                                if is_empty {
                                                    actions.push(BlockAction::Convert(
                                                        idx,
                                                        BlockKind::Paragraph,
                                                        String::new(),
                                                    ));
                                                } else {
                                                    actions.push(BlockAction::InsertAfter(idx, kind));
                                                }
                                            } else {
                                                actions.push(BlockAction::InsertAfter(
                                                    idx,
                                                    BlockKind::Paragraph,
                                                ));
                                            }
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
                                                    "bk_{}_{}_{}",
                                                    block.id, is_primary, idx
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
                                                let resp = ui.add(
                                                    egui::TextEdit::singleline(&mut block.content)
                                                        .id(egui::Id::new(block.id))
                                                        .font(egui::FontId::proportional(24.0))
                                                        .frame(false)
                                                        .hint_text("Heading 1")
                                                        .desired_width(width),
                                                );
                                                if should_focus {
                                                    resp.request_focus();
                                                    self.focus_block_id = None;
                                                }
                                                if resp.changed() {
                                                    changed = true;
                                                }
                                            }
                                            BlockKind::Heading2 => {
                                                let resp = ui.add(
                                                    egui::TextEdit::singleline(&mut block.content)
                                                        .id(egui::Id::new(block.id))
                                                        .font(egui::FontId::proportional(19.0))
                                                        .frame(false)
                                                        .hint_text("Heading 2")
                                                        .desired_width(width),
                                                );
                                                if should_focus {
                                                    resp.request_focus();
                                                    self.focus_block_id = None;
                                                }
                                                if resp.changed() {
                                                    changed = true;
                                                }
                                            }
                                            BlockKind::Heading3 => {
                                                let resp = ui.add(
                                                    egui::TextEdit::singleline(&mut block.content)
                                                        .id(egui::Id::new(block.id))
                                                        .font(egui::FontId::proportional(16.0))
                                                        .frame(false)
                                                        .hint_text("Heading 3")
                                                        .desired_width(width),
                                                );
                                                if should_focus {
                                                    resp.request_focus();
                                                    self.focus_block_id = None;
                                                }
                                                if resp.changed() {
                                                    changed = true;
                                                }
                                            }
                                            BlockKind::BulletedList => {
                                                ui.horizontal_top(|ui| {
                                                    ui.label(RichText::new("•").strong());
                                                    let resp = ui.add(
                                                        egui::TextEdit::multiline(&mut block.content)
                                                            .id(egui::Id::new(block.id))
                                                            .frame(false)
                                                            .desired_rows(1)
                                                            .hint_text("List item")
                                                            .desired_width(width - 20.0),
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
                                            BlockKind::NumberedList => {
                                                ui.horizontal_top(|ui| {
                                                    ui.label(RichText::new(format!("{num_idx}.")).strong());
                                                    let resp = ui.add(
                                                        egui::TextEdit::multiline(&mut block.content)
                                                            .id(egui::Id::new(block.id))
                                                            .frame(false)
                                                            .desired_rows(1)
                                                            .hint_text("List item")
                                                            .desired_width(width - 26.0),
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
                                            BlockKind::Todo => {
                                                ui.horizontal_top(|ui| {
                                                    if mac_checkbox(ui, &mut block.checked, pal).changed() {
                                                        changed = true;
                                                    }
                                                    let color = if block.checked {
                                                        pal.text_secondary
                                                    } else {
                                                        pal.text_primary
                                                    };
                                                    let resp = ui.add(
                                                        egui::TextEdit::multiline(&mut block.content)
                                                            .id(egui::Id::new(block.id))
                                                            .frame(false)
                                                            .desired_rows(1)
                                                            .text_color(color)
                                                            .hint_text("To-do")
                                                            .desired_width(width - 34.0),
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
                                                            let resp = ui.add(
                                                                egui::TextEdit::multiline(&mut block.content)
                                                                    .id(egui::Id::new(block.id))
                                                                    .frame(false)
                                                                    .desired_rows(1)
                                                                    .hint_text("Quote...")
                                                                    .desired_width(width - 42.0),
                                                            );
                                                            if resp.changed() {
                                                                changed = true;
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
                                                            if ui
                                                                .add(
                                                                    egui::TextEdit::singleline(&mut block.extra)
                                                                        .frame(false)
                                                                        .desired_width(80.0)
                                                                        .hint_text("Note"),
                                                                )
                                                                .changed()
                                                            {
                                                                changed = true;
                                                            }
                                                        });
                                                        if ui
                                                            .add(
                                                                egui::TextEdit::multiline(&mut block.content)
                                                                    .id(egui::Id::new(block.id))
                                                                    .frame(false)
                                                                    .desired_rows(2)
                                                                    .hint_text("Callout text...")
                                                                    .desired_width(width - 32.0),
                                                            )
                                                            .changed()
                                                        {
                                                            changed = true;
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
                                                                    egui::TextEdit::singleline(&mut block.extra)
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
                                                                .id(egui::Id::new(block.id))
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
                                                    let resp = ui.add(
                                                        egui::TextEdit::singleline(&mut block.content)
                                                            .id(egui::Id::new(block.id))
                                                            .frame(false)
                                                            .hint_text("Toggle heading...")
                                                            .desired_width(width - 34.0),
                                                    );
                                                    if should_focus {
                                                        resp.request_focus();
                                                        self.focus_block_id = None;
                                                    }
                                                    if resp.changed() {
                                                        changed = true;
                                                    }
                                                });
                                                if !block.collapsed {
                                                    ui.horizontal(|ui| {
                                                        ui.add_space(20.0);
                                                        if ui
                                                            .add(
                                                                egui::TextEdit::multiline(&mut block.extra)
                                                                    .frame(false)
                                                                    .desired_rows(2)
                                                                    .hint_text("Toggle body...")
                                                                    .desired_width(width - 34.0),
                                                            )
                                                            .changed()
                                                        {
                                                            changed = true;
                                                        }
                                                    });
                                                }
                                            }
                                            BlockKind::Paragraph => {
                                                let resp = ui.add(
                                                    egui::TextEdit::multiline(&mut block.content)
                                                        .id(egui::Id::new(block.id))
                                                        .frame(false)
                                                        .desired_rows(1)
                                                        .hint_text("Type '/' for commands, or Markdown (# , - , [] , > )...")
                                                        .desired_width(width),
                                                );
                                                if should_focus {
                                                    resp.request_focus();
                                                    self.focus_block_id = None;
                                                }
                                                if resp.changed() {
                                                    changed = true;
                                                    if let Some((new_kind, stripped)) =
                                                        detect_markdown_shortcut(&block.content)
                                                    {
                                                        actions.push(BlockAction::Convert(
                                                            idx,
                                                            new_kind,
                                                            stripped,
                                                        ));
                                                    }
                                                }

                                                // Inline Slash Command Menu
                                                if block.content.starts_with('/') {
                                                    let needle = block.content.trim().to_lowercase();
                                                    egui::Frame::new()
                                                        .fill(pal.surface_bg)
                                                        .stroke(Stroke::new(1.0_f32, pal.hairline))
                                                        .corner_radius(CornerRadius::same(11))
                                                        .inner_margin(egui::Margin::same(8))
                                                        .show(ui, |ui| {
                                                            ui.horizontal_wrapped(|ui| {
                                                                for k in BlockKind::ALL {
                                                                    if needle == "/"
                                                                        || k.slash_cmd().starts_with(&needle)
                                                                        || k.label()
                                                                            .to_lowercase()
                                                                            .contains(needle.trim_start_matches('/'))
                                                                    {
                                                                        if ui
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
                                                                }
                                                            });
                                                        });
                                                }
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
                            if ui.button("+ Add Block").clicked() {
                                actions.push(BlockAction::InsertAfter(
                                    block_count.saturating_sub(1),
                                    BlockKind::Paragraph,
                                ));
                            }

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
                            let mut nb = Block::new(kind, content);
                            nb.id = old_id;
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

        if let Some(target_id) = navigate_to {
            if is_primary {
                self.select_page(target_id);
            } else {
                self.secondary_page_id = Some(target_id);
            }
        }
        if let Some(new_title) = create_linked_page {
            self.create_page(new_title, None);
        }
        if changed {
            self.save();
        }
    }

    fn render_command_palette(&mut self, ctx: &egui::Context) {
        if !self.cmd_palette_open {
            return;
        }
        let mut open = self.cmd_palette_open;
        let mut jump_to: Option<Uuid> = None;
        let mut create_new: Option<String> = None;

        egui::Window::new("Command Palette")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 80.0])
            .fixed_size([440.0, 300.0])
            .show(ctx, |ui| {
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.cmd_query)
                        .hint_text("Jump to page or type a new page title...")
                        .desired_width(f32::INFINITY),
                );
                if self.focus_cmd_input {
                    resp.request_focus();
                    self.focus_cmd_input = false;
                }

                ui.add_space(6.0);
                let q = self.cmd_query.trim().to_lowercase();
                let matches: Vec<(Uuid, String, String, Option<String>)> = self
                    .ws
                    .pages
                    .iter()
                    .filter(|p| {
                        q.is_empty()
                            || p.title.to_lowercase().contains(&q)
                            || p.tags.iter().any(|t| t.to_lowercase().contains(&q))
                            || p.blocks
                                .iter()
                                .any(|b| b.content.to_lowercase().contains(&q))
                    })
                    .map(|p| (p.id, p.icon.clone(), p.title.clone(), p.search_snippet(&q)))
                    .collect();

                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if let Some((first_id, _, _, _)) = matches.first() {
                        jump_to = Some(*first_id);
                    } else if !self.cmd_query.trim().is_empty() {
                        create_new = Some(self.cmd_query.trim().to_string());
                    }
                }

                ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    for (id, icon, title, snippet) in &matches {
                        if ui
                            .selectable_label(self.active_page_id == *id, format!("{icon} {title}"))
                            .clicked()
                        {
                            jump_to = Some(*id);
                        }
                        if let Some(snippet) = snippet {
                            ui.label(RichText::new(format!("    {snippet}")).small().weak());
                        }
                    }
                    if !self.cmd_query.trim().is_empty() {
                        ui.separator();
                        if ui
                            .button(format!("+ Create page \"{}\"", self.cmd_query.trim()))
                            .clicked()
                        {
                            create_new = Some(self.cmd_query.trim().to_string());
                        }
                    }
                });
            });

        if !open {
            self.cmd_palette_open = false;
        }
        if let Some(id) = jump_to {
            self.select_page(id);
            self.cmd_palette_open = false;
        } else if let Some(title) = create_new {
            self.create_page(title, None);
            self.cmd_palette_open = false;
        }
    }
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

fn detect_markdown_shortcut(text: &str) -> Option<(BlockKind, String)> {
    if let Some(rest) = text.strip_prefix("# ") {
        return Some((BlockKind::Heading1, rest.to_string()));
    }
    if let Some(rest) = text.strip_prefix("## ") {
        return Some((BlockKind::Heading2, rest.to_string()));
    }
    if let Some(rest) = text.strip_prefix("### ") {
        return Some((BlockKind::Heading3, rest.to_string()));
    }
    if let Some(rest) = text.strip_prefix("- ") {
        return Some((BlockKind::BulletedList, rest.to_string()));
    }
    if let Some(rest) = text.strip_prefix("[] ") {
        return Some((BlockKind::Todo, rest.to_string()));
    }
    if let Some(rest) = text.strip_prefix("> ") {
        return Some((BlockKind::Quote, rest.to_string()));
    }
    if text == "---" {
        return Some((BlockKind::Divider, String::new()));
    }
    if text == "```" {
        return Some((BlockKind::Code, String::new()));
    }
    None
}

impl eframe::App for NotesApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_shortcuts(ctx);
        self.render_top_bar(ctx);
        self.render_sidebar(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.split_view {
                ui.columns(2, |cols| {
                    self.render_editor_pane(&mut cols[0], self.active_page_id, true);

                    cols[1].horizontal(|ui| {
                        ui.label(RichText::new("Secondary Pane:").small().weak());
                        let sec_id = self.secondary_page_id.unwrap_or(self.active_page_id);
                        let sec_label = self
                            .ws
                            .find_page(sec_id)
                            .map(|p| format!("{} {}", p.icon, p.title))
                            .unwrap_or_else(|| "Select page".into());
                        egui::ComboBox::from_id_salt("secondary_page_picker")
                            .selected_text(sec_label)
                            .show_ui(ui, |ui| {
                                for p in &self.ws.pages {
                                    ui.selectable_value(
                                        &mut self.secondary_page_id,
                                        Some(p.id),
                                        format!("{} {}", p.icon, p.title),
                                    );
                                }
                            });
                    });
                    cols[1].separator();
                    let sec_id = self.secondary_page_id.unwrap_or(self.active_page_id);
                    self.render_editor_pane(&mut cols[1], sec_id, false);
                });
            } else {
                self.render_editor_pane(ui, self.active_page_id, true);
            }
        });

        self.render_command_palette(ctx);
    }
}
