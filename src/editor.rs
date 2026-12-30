//! Note panes: Document live editor, typed note views, and the reading view.

use eframe::egui::{
    self, Align, Color32, CornerRadius, FontFamily, FontId, Id, Key, Layout, RichText, Stroke,
    TextEdit, TextFormat, Ui, pos2, text::LayoutJob, vec2,
};

use crate::app::{NotesApp, open_url};
use crate::global_menu::MenuAction;
use crate::markdown::{self, InlineLink};
use crate::model::{self, Note, NoteType, TodoStyle};
use crate::storage;
use crate::style::MacPalette;

impl NotesApp {
    // ------------------------------------------------------------------
    // Central panel
    // ------------------------------------------------------------------

    pub(crate) fn render_central(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        if self.vault.notes.is_empty() {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(pal.canvas_bg))
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(120.0);
                        ui.label(
                            RichText::new("No notes yet")
                                .font(FontId::proportional(24.0))
                                .strong()
                                .color(pal.text_primary),
                        );
                        ui.label(
                            RichText::new("Create your first note. Pick a type to start.")
                                .color(pal.text_secondary),
                        );
                        ui.add_space(12.0);
                        if ui.button("+ New note").clicked() {
                            self.pending_action = Some(MenuAction::NewNotePicker);
                        }
                    });
                });
            return;
        }
        self.ensure_active();
        if self.secondary_path == self.active_path {
            self.secondary_path = None;
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.canvas_bg))
            .show(ctx, |ui| {
                if self.split_view {
                    ui.columns(2, |cols| {
                        if let Some(path) = self.active_path.clone() {
                            self.render_note_pane(&mut cols[0], &path, 0);
                        }
                        cols[1].horizontal(|ui| {
                            ui.label(
                                RichText::new("Second pane:")
                                    .small()
                                    .color(pal.text_secondary),
                            );
                            let label = self
                                .secondary_path
                                .as_deref()
                                .and_then(|p| self.vault.note(p))
                                .map(|n| format!("{} {}", n.icon, n.display_title()))
                                .unwrap_or_else(|| "Select note".into());
                            let mut selected = self.secondary_path.clone();
                            egui::ComboBox::from_id_salt("secondary_picker")
                                .selected_text(label)
                                .show_ui(ui, |ui| {
                                    for n in &self.vault.notes {
                                        if Some(&n.path) == self.active_path.as_ref() {
                                            continue;
                                        }
                                        ui.selectable_value(
                                            &mut selected,
                                            Some(n.path.clone()),
                                            format!("{} {}", n.icon, n.display_title()),
                                        );
                                    }
                                });
                            if selected != self.secondary_path {
                                self.commit_title_edits();
                                self.secondary_path = selected;
                            }
                        });
                        cols[1].separator();
                        if let Some(path) = self
                            .secondary_path
                            .clone()
                            .filter(|p| self.vault.note(p).is_some())
                        {
                            self.render_note_pane(&mut cols[1], &path, 1);
                        } else {
                            cols[1].add_space(40.0);
                            cols[1].label(
                                RichText::new("Pick a second note above to edit it side by side.")
                                    .color(pal.text_secondary),
                            );
                        }
                    });
                } else if let Some(path) = self.active_path.clone() {
                    self.render_note_pane(ui, &path, 0);
                }
            });
    }

    // ------------------------------------------------------------------
    // One note pane
    // ------------------------------------------------------------------

    pub(crate) fn render_note_pane(&mut self, ui: &mut Ui, path: &str, pane_idx: usize) {
        let Some(orig) = self.vault.note(path).cloned() else {
            return;
        };
        let pal = self.pal();
        let font_size = self.settings.font_size;
        let width = self
            .settings
            .editor_width
            .min((ui.available_width() - 36.0).max(260.0));
        let margin = ((ui.available_width() - width) * 0.5).max(12.0);

        egui::ScrollArea::vertical()
            .id_salt(("pane_scroll", pane_idx))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(margin);
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        ui.add_space(8.0);
                        let mut note = orig.clone();

                        let crumb_size = (font_size - 2.0).max(10.5);
                        if note.kind == NoteType::Scratchpad {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{}  /  Scratchpad", note.icon))
                                        .size(crumb_size)
                                        .color(pal.text_secondary),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    self.note_menu(ui, &orig, &mut note, pane_idx, &pal);
                                });
                            });
                            ui.add_space(8.0);
                        } else {
                            let mut commit_title = false;
                            // Breadcrumb: notebook / folder, with the note menu on the right.
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(&note.icon).size(font_size * 1.1),
                                        )
                                        .frame(false),
                                    )
                                    .on_hover_text("Change icon and tags")
                                    .clicked()
                                {
                                    self.open_details(&orig);
                                }
                                ui.label(
                                    RichText::new("My notebook")
                                        .size(crumb_size)
                                        .color(pal.text_secondary),
                                );
                                ui.label(RichText::new("/").size(crumb_size).color(pal.hairline));
                                let crumb = if note.folder().is_empty() {
                                    note.kind.label().to_string()
                                } else {
                                    note.folder()
                                };
                                ui.label(
                                    RichText::new(crumb)
                                        .size(crumb_size)
                                        .color(pal.text_secondary),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    self.note_menu(ui, &orig, &mut note, pane_idx, &pal);
                                });
                            });
                            ui.add_space(6.0);
                            // Large editable title.
                            let mut te = self.title_edit[pane_idx].clone();
                            if te.path.as_deref() != Some(path) {
                                te.path = Some(path.to_string());
                                te.buf = note.title.clone();
                            }
                            let resp = ui.add(
                                TextEdit::singleline(&mut te.buf)
                                    .id(Id::new(("note_title", pane_idx)))
                                    .frame(false)
                                    .font(FontId::proportional(font_size * 2.25))
                                    .hint_text("Untitled")
                                    .desired_width(width),
                            );
                            if resp.lost_focus() {
                                commit_title = true;
                            }
                            if commit_title {
                                let t = te.buf.trim().replace('\n', " ");
                                if !t.is_empty() && t != note.title {
                                    note.title = t;
                                }
                                te.buf = note.title.clone();
                            }
                            self.title_edit[pane_idx] = te;
                            // Tag pills.
                            if !note.tags.is_empty() {
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                                    for tag in &note.tags {
                                        egui::Frame::new()
                                            .fill(pal.surface_bg)
                                            .stroke(Stroke::new(1.0_f32, pal.hairline))
                                            .corner_radius(CornerRadius::same(7))
                                            .inner_margin(egui::Margin::symmetric(8, 3))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    RichText::new(format!("# {tag}"))
                                                        .size(font_size - 3.5)
                                                        .color(pal.text_secondary),
                                                );
                                            });
                                    }
                                });
                            }
                            ui.add_space(10.0);
                            let (line, _) =
                                ui.allocate_exact_size(vec2(width, 1.0), egui::Sense::hover());
                            ui.painter()
                                .rect_filled(line, CornerRadius::ZERO, pal.hairline);
                            ui.add_space(14.0);
                        }

                        match note.kind {
                            NoteType::Document => self.render_document(ui, &mut note, width, &pal),
                            NoteType::Todo => self.render_todo(ui, &mut note, width, &pal),
                            NoteType::Roadmap => self.render_roadmap(ui, &mut note, width, &pal),
                            NoteType::Scratchpad => {
                                self.render_scratchpad(ui, &mut note, width, &pal)
                            }
                            NoteType::Goal => self.render_goal(ui, &mut note, width, &pal),
                            NoteType::Journal => self.render_journal(ui, &mut note, width, &pal),
                            NoteType::Meeting => self.render_meeting(ui, &mut note, width, &pal),
                        }

                        if note.kind != NoteType::Scratchpad {
                            self.render_note_footer(ui, &note, &pal);
                        }

                        if !note.content_eq(&orig) {
                            self.apply_note_change(path, note, pane_idx);
                        }
                        ui.add_space(40.0);
                    });
                });
            });
    }

    pub(crate) fn activate_and(&mut self, ctx: &egui::Context, path: &str, action: MenuAction) {
        self.commit_title_edits();
        self.active_path = Some(path.to_string());
        self.pending_action = Some(action);
        ctx.request_repaint();
    }

    fn note_menu(
        &mut self,
        ui: &mut Ui,
        orig: &Note,
        note: &mut Note,
        _pane_idx: usize,
        pal: &MacPalette,
    ) {
        let star = if note.favorite { "★" } else { "☆" };
        let star_color = if note.favorite {
            pal.accent
        } else {
            pal.text_secondary
        };
        if ui
            .add(egui::Button::new(RichText::new(star).color(star_color)).frame(false))
            .on_hover_text("Favorite")
            .clicked()
        {
            note.favorite = !note.favorite;
        }
        let path = orig.path.clone();
        ui.menu_button("•••", |ui| {
            ui.set_min_width(220.0);
            ui.menu_button("Change type", |ui| {
                for k in NoteType::ALL {
                    if ui
                        .selectable_label(note.kind == k, format!("{}  {}", k.icon(), k.label()))
                        .clicked()
                    {
                        if note.kind != k {
                            note.body = model::convert_body(note.kind, k, &note.body);
                            note.kind = k;
                            note.icon = k.icon().to_string();
                            if k == NoteType::Todo {
                                note.todo_style = self.settings.default_todo_style;
                            }
                        }
                        ui.close_menu();
                    }
                }
            });
            if ui.button("Note details… (icon, tags, aliases)").clicked() {
                if let Some(n) = self.vault.note(&path).cloned() {
                    self.open_details(&n);
                }
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Duplicate note").clicked() {
                self.activate_and(ui.ctx(), &path, MenuAction::DuplicateNote);
                ui.close_menu();
            }
            if ui.button("Export as Markdown").clicked() {
                self.activate_and(ui.ctx(), &path, MenuAction::ExportCurrent);
                ui.close_menu();
            }
            if ui.button("Copy Markdown").clicked() {
                ui.ctx().copy_text(note.to_markdown());
                self.status_message = "Copied Markdown".into();
                ui.close_menu();
            }
            if ui.button("Reveal vault folder").clicked() {
                crate::app::open_path(&self.vault.dir);
                ui.close_menu();
            }
            ui.separator();
            if ui
                .button(RichText::new("Delete note").color(Color32::from_rgb(255, 120, 120)))
                .clicked()
            {
                self.activate_and(ui.ctx(), &path, MenuAction::DeleteNote);
                ui.close_menu();
            }
        });
    }

    fn render_note_footer(&mut self, ui: &mut Ui, note: &Note, pal: &MacPalette) {
        ui.add_space(14.0);
        ui.separator();
        ui.add_space(2.0);
        let mut clicked: Option<String> = None;
        ui.horizontal_wrapped(|ui| {
            let outgoing = storage::outgoing_links(note, &self.vault);
            if !outgoing.is_empty() {
                ui.label(RichText::new("Links:").small().color(pal.text_secondary));
                for p in outgoing {
                    if let Some(t) = self.vault.note(&p)
                        && ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!("→ {} {}", t.icon, t.display_title()))
                                        .small()
                                        .color(pal.accent),
                                )
                                .frame(false),
                            )
                            .clicked()
                    {
                        clicked = Some(p.clone());
                    }
                }
            }
            let backlinks = self.vault.backlinks_for(&note.path);
            if !backlinks.is_empty() {
                ui.label(
                    RichText::new("Backlinks:")
                        .small()
                        .color(pal.text_secondary),
                );
                for p in backlinks {
                    if let Some(t) = self.vault.note(&p)
                        && ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!("← {} {}", t.icon, t.display_title()))
                                        .small()
                                        .color(pal.accent),
                                )
                                .frame(false),
                            )
                            .clicked()
                    {
                        clicked = Some(p.clone());
                    }
                }
            }
        });
        if let Some(p) = clicked {
            self.select_note(&p);
        }
    }

    // ------------------------------------------------------------------
    // Document (live preview Markdown)
    // ------------------------------------------------------------------

    fn render_document(&mut self, ui: &mut Ui, note: &mut Note, width: f32, pal: &MacPalette) {
        if self.reading_view {
            let mut body = std::mem::take(&mut note.body);
            let path = note.path.clone();
            self.render_reading(ui, &mut body, width, &path, pal);
            note.body = body;
            return;
        }
        let font_size = self.settings.font_size;
        let line_spacing = self.settings.line_spacing;
        let mut body = std::mem::take(&mut note.body);
        let id = Id::new(("doc_editor", &note.path));
        let output = {
            let mut layouter = |ui: &egui::Ui, text: &str, _wrap: f32| {
                markdown::live_layout(ui, text, width, font_size, line_spacing, pal)
            };
            egui::TextEdit::multiline(&mut body)
                .id(id)
                .frame(false)
                .desired_width(width)
                .desired_rows(18)
                .hint_text("Write Markdown… # heading, - list, - [ ] task, **bold**, [[link]]")
                .layouter(&mut layouter)
                .show(ui)
        };

        // Draw checkboxes, bullets and rules over the hidden Markdown markers.
        let infos = markdown::analyze_lines(&body);
        let origin = output.galley_pos;
        let painter = ui.painter().clone();
        let pointer_click = ui.input(|i| i.pointer.primary_clicked());
        let pointer_pos = ui.input(|i| i.pointer.interact_pos());
        let mut line_char_starts: Vec<usize> = Vec::with_capacity(infos.len());
        {
            let mut c = 0usize;
            for line in body.split('\n') {
                line_char_starts.push(c);
                c += line.chars().count() + 1;
            }
        }
        let mut line_idx = 0usize;
        let mut first_row_of_line = true;
        let mut toggle_char: Option<usize> = None;
        for row in &output.galley.rows {
            if line_idx < infos.len() && first_row_of_line {
                let info = infos[line_idx];
                let rect = row.rect.translate(origin.to_vec2());
                // Marker bounds come from the glyphs so the drawn checkbox or
                // bullet stays in the hidden marker area before the text.
                let x_at =
                    |idx: usize| -> Option<f32> { row.glyphs.get(idx).map(|g| origin.x + g.pos.x) };
                let marker_start = x_at(info.indent_chars).unwrap_or(rect.left());
                let marker_end = x_at(info.marker_chars).unwrap_or_else(|| {
                    row.glyphs
                        .get(info.marker_chars.saturating_sub(1))
                        .map(|g| origin.x + g.pos.x + g.advance_width)
                        .unwrap_or(marker_start + font_size * 0.8)
                });
                match info.kind {
                    markdown::LineKind::Task { checked, .. } => {
                        let x = (marker_end - 20.0).max(marker_start);
                        let cb = egui::Rect::from_min_size(
                            pos2(x, rect.center().y - 8.0),
                            vec2(16.0, 16.0),
                        );
                        draw_checkbox(&painter, cb, checked, pal);
                        if pointer_click && pointer_pos.is_some_and(|p| cb.expand(2.0).contains(p))
                        {
                            toggle_char = Some(line_char_starts[line_idx] + info.indent_chars + 3);
                        }
                    }
                    markdown::LineKind::Bullet { .. } => {
                        let radius = (font_size * 0.16).clamp(2.0, 3.4);
                        let x = marker_start + (marker_end - marker_start) * 0.42;
                        painter.circle_filled(pos2(x, rect.center().y), radius, pal.accent);
                    }
                    markdown::LineKind::Rule => {
                        let y = rect.center().y;
                        painter.line_segment(
                            [pos2(rect.left(), y), pos2(rect.left() + width, y)],
                            Stroke::new(1.5_f32, pal.hairline),
                        );
                    }
                    _ => {}
                }
            }
            if row.ends_with_newline {
                line_idx += 1;
                first_row_of_line = true;
            } else {
                first_row_of_line = false;
            }
        }
        if let Some(ci) = toggle_char {
            let mut chars: Vec<char> = body.chars().collect();
            if let Some(c) = chars.get_mut(ci)
                && matches!(*c, ' ' | 'x' | 'X')
            {
                *c = if *c == ' ' { 'x' } else { ' ' };
            }
        }
        note.body = body;
    }

    // ------------------------------------------------------------------
    // Reading view
    // ------------------------------------------------------------------

    pub(crate) fn handle_link(&mut self, link: InlineLink) {
        match link {
            InlineLink::Wiki { target } => self.open_wiki(&target),
            InlineLink::Url(url) => open_url(&url),
        }
    }

    fn open_wiki(&mut self, target: &str) {
        let target = target.trim();
        if target.is_empty() {
            return;
        }
        if let Some(note) = self.vault.find_by_name(target) {
            let path = note.path.clone();
            self.select_note(&path);
            return;
        }
        let folder = self.active_folder();
        self.create_note_in(NoteType::Document, target, &folder);
    }

    fn image_texture(
        &mut self,
        ctx: &egui::Context,
        src: &str,
        note_path: &str,
    ) -> Option<(egui::TextureHandle, [u32; 2])> {
        if src.starts_with("http://") || src.starts_with("https://") {
            return None;
        }
        let resolved = if std::path::Path::new(src).is_absolute() {
            std::path::PathBuf::from(src)
        } else {
            let folder = model::note_folder(note_path);
            let base = if folder.is_empty() {
                self.vault.dir.clone()
            } else {
                self.vault.dir.join(folder)
            };
            base.join(src)
        };
        let key = resolved.to_string_lossy().to_string();
        if let Some(cached) = self.textures.get(&key) {
            return cached.clone();
        }
        let result = (|| -> Option<(egui::TextureHandle, [u32; 2])> {
            let img = image::open(&resolved).ok()?;
            let rgba = img.to_rgba8();
            let w = rgba.width() as usize;
            let h = rgba.height() as usize;
            let color = egui::ColorImage::from_rgba_unmultiplied([w, h], rgba.as_raw());
            let tex = ctx.load_texture(&key, color, egui::TextureOptions::LINEAR);
            Some((tex, [w as u32, h as u32]))
        })();
        self.textures.insert(key, result.clone());
        result
    }

    fn render_reading(
        &mut self,
        ui: &mut Ui,
        body: &mut String,
        width: f32,
        note_path: &str,
        pal: &MacPalette,
    ) {
        let fs = self.settings.font_size;
        let lines: Vec<String> = body.split('\n').map(|s| s.to_string()).collect();
        let mut i = 0usize;
        let mut toggle_line: Option<usize> = None;

        while i < lines.len() {
            let line = lines[i].clone();
            let trimmed = line.trim().to_string();
            if trimmed.is_empty() {
                ui.add_space(fs * 0.45);
                i += 1;
                continue;
            }
            // Code fence
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                let fence_char = trimmed.chars().next().unwrap_or('`');
                let lang = trimmed.trim_start_matches(fence_char).trim().to_string();
                let mut code: Vec<String> = Vec::new();
                i += 1;
                while i < lines.len() {
                    let t = lines[i].trim_start();
                    if t.starts_with("```") || t.starts_with("~~~") {
                        i += 1;
                        break;
                    }
                    code.push(lines[i].clone());
                    i += 1;
                }
                egui::Frame::new()
                    .fill(pal.code_bg)
                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(width);
                        if !lang.is_empty() {
                            ui.label(RichText::new(lang).small().color(pal.text_secondary));
                        }
                        ui.add(
                            egui::Label::new(
                                RichText::new(code.join("\n"))
                                    .monospace()
                                    .size(fs - 0.5)
                                    .color(pal.text_primary),
                            )
                            .selectable(true),
                        );
                    });
                ui.add_space(4.0);
                continue;
            }
            // Image
            if let Some((alt, src)) = markdown::parse_image(&line) {
                let tex = self.image_texture(ui.ctx(), &src, note_path);
                match tex {
                    Some((tex, size)) => {
                        let scale = (width / size[0] as f32).min(1.0);
                        let sz = vec2(size[0] as f32 * scale, size[1] as f32 * scale);
                        ui.add(egui::Image::new(egui::load::SizedTexture::new(
                            tex.id(),
                            sz,
                        )));
                        if !alt.is_empty() {
                            ui.label(RichText::new(alt).small().color(pal.text_secondary));
                        }
                    }
                    None => {
                        ui.label(
                            RichText::new(format!(
                                "🖼 {}  ({})",
                                if alt.is_empty() { "image" } else { &alt },
                                src
                            ))
                            .color(pal.text_secondary)
                            .italics(),
                        );
                    }
                }
                ui.add_space(4.0);
                i += 1;
                continue;
            }
            // Heading
            if let Some(level) = heading_level(&line) {
                let size = fs
                    * match level {
                        1 => 1.75,
                        2 => 1.5,
                        3 => 1.3,
                        4 => 1.15,
                        5 => 1.06,
                        _ => 1.0,
                    };
                let text = line
                    .trim_start()
                    .trim_start_matches('#')
                    .trim_start()
                    .to_string();
                ui.add_space(fs * 0.3);
                if let Some(link) =
                    rich_inline(ui, &text, size, width, pal, pal.text_primary, true, false)
                {
                    self.handle_link(link);
                }
                i += 1;
                continue;
            }
            // Horizontal rule
            if is_rule_str(&trimmed) {
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);
                i += 1;
                continue;
            }
            // Table
            if trimmed.starts_with('|') {
                let mut rows: Vec<Vec<String>> = Vec::new();
                while i < lines.len() && lines[i].trim().starts_with('|') {
                    let cells: Vec<String> = lines[i]
                        .trim()
                        .trim_matches('|')
                        .split('|')
                        .map(|c| c.trim().to_string())
                        .collect();
                    let is_sep = !cells.is_empty()
                        && cells
                            .iter()
                            .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':'));
                    if !is_sep {
                        rows.push(cells);
                    }
                    i += 1;
                }
                if !rows.is_empty() {
                    let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
                    let cell_w = width / cols as f32;
                    egui::Frame::new()
                        .fill(pal.surface_bg)
                        .stroke(Stroke::new(1.0_f32, pal.hairline))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            egui::Grid::new(("md_table", note_path, i))
                                .striped(true)
                                .spacing([18.0, 6.0])
                                .show(ui, |ui| {
                                    for (ri, row) in rows.iter().enumerate() {
                                        for c in 0..cols {
                                            let cell = row.get(c).cloned().unwrap_or_default();
                                            let _ = rich_inline(
                                                ui,
                                                &cell,
                                                fs,
                                                cell_w,
                                                pal,
                                                pal.text_primary,
                                                ri == 0,
                                                false,
                                            );
                                        }
                                        ui.end_row();
                                    }
                                });
                        });
                }
                ui.add_space(4.0);
                continue;
            }
            // Blockquote
            if trimmed.starts_with('>') {
                let mut quote_lines: Vec<String> = Vec::new();
                while i < lines.len() && lines[i].trim_start().starts_with('>') {
                    let q = lines[i]
                        .trim_start()
                        .trim_start_matches('>')
                        .trim_start()
                        .trim_start_matches(' ')
                        .to_string();
                    quote_lines.push(q);
                    i += 1;
                }
                ui.horizontal(|ui| {
                    let h = fs * 1.45 * quote_lines.len() as f32;
                    let (bar_rect, _) = ui.allocate_exact_size(vec2(3.0, h), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(bar_rect, CornerRadius::same(2), pal.accent);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        for ql in &quote_lines {
                            rich_inline(
                                ui,
                                ql,
                                fs,
                                width - 24.0,
                                pal,
                                pal.text_secondary,
                                false,
                                false,
                            );
                        }
                    });
                });
                ui.add_space(4.0);
                continue;
            }
            // Task
            if let Some((indent, checked, text)) = task_line(&line) {
                let mut hit = false;
                ui.horizontal(|ui| {
                    if indent > 0 {
                        ui.add_space(indent as f32 * fs * 0.5);
                    }
                    let (rect, resp) =
                        ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::click());
                    draw_checkbox(ui.painter(), rect.shrink(1.0), checked, pal);
                    if resp.clicked() {
                        hit = true;
                    }
                    rich_inline(
                        ui,
                        &text,
                        fs,
                        width - 44.0,
                        pal,
                        if checked {
                            pal.text_secondary
                        } else {
                            pal.text_primary
                        },
                        false,
                        checked,
                    );
                });
                if hit {
                    toggle_line = Some(i);
                }
                i += 1;
                continue;
            }
            // Bullet list
            if let Some((indent, text)) = bullet_line(&line) {
                ui.horizontal(|ui| {
                    if indent > 0 {
                        ui.add_space(indent as f32 * fs * 0.5);
                    }
                    ui.label(RichText::new("•").color(pal.accent));
                    rich_inline(
                        ui,
                        &text,
                        fs,
                        width - 32.0,
                        pal,
                        pal.text_primary,
                        false,
                        false,
                    );
                });
                i += 1;
                continue;
            }
            // Ordered list
            if let Some((indent, marker, text)) = ordered_line(&line) {
                ui.horizontal(|ui| {
                    if indent > 0 {
                        ui.add_space(indent as f32 * fs * 0.5);
                    }
                    ui.label(RichText::new(marker).color(pal.accent));
                    rich_inline(
                        ui,
                        &text,
                        fs,
                        width - 38.0,
                        pal,
                        pal.text_primary,
                        false,
                        false,
                    );
                });
                i += 1;
                continue;
            }
            // Paragraph
            let mut para: Vec<String> = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if t.is_empty()
                    || t.starts_with('#')
                    || t.starts_with('>')
                    || t.starts_with('|')
                    || t.starts_with("```")
                    || t.starts_with("~~~")
                    || markdown::parse_image(&lines[i]).is_some()
                    || task_line(&lines[i]).is_some()
                    || bullet_line(&lines[i]).is_some()
                    || ordered_line(&lines[i]).is_some()
                    || is_rule_str(t)
                {
                    break;
                }
                para.push(lines[i].trim_end().to_string());
                i += 1;
            }
            if para.is_empty() {
                // Defensive: never loop forever on an odd line.
                i += 1;
                continue;
            }
            let text = para.join("\n");
            if let Some(link) =
                rich_inline(ui, &text, fs, width, pal, pal.text_primary, false, false)
            {
                self.handle_link(link);
            }
        }

        if let Some(li) = toggle_line {
            toggle_task_in_body(body, li);
        }
    }

    // ------------------------------------------------------------------
    // Todo list
    // ------------------------------------------------------------------

    fn render_todo(&mut self, ui: &mut Ui, note: &mut Note, width: f32, pal: &MacPalette) {
        let fs = self.settings.font_size;
        let mut items = model::parse_tasks(&note.body);
        if items.is_empty() {
            items.push((String::new(), false));
        }
        let orig = items.clone();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Bullets:").small().color(pal.text_secondary));
            let mut style = note.todo_style;
            egui::ComboBox::from_id_salt(("todo_style", &note.path))
                .selected_text(style.label())
                .show_ui(ui, |ui| {
                    for s in TodoStyle::ALL {
                        ui.selectable_value(&mut style, s, s.label());
                    }
                });
            note.todo_style = style;
            let done = items.iter().filter(|(_, c)| *c).count();
            ui.label(
                RichText::new(format!("{done}/{} done", items.len()))
                    .small()
                    .color(pal.text_secondary),
            );
        });
        ui.add_space(4.0);
        let focus_key = note.path.clone();
        let _ = width;
        checklist_ui(
            ui,
            pal,
            fs,
            &mut items,
            &mut self.todo_focus,
            &focus_key,
            Some(note.todo_style),
        );
        if items != orig {
            note.body = model::serialize_tasks(&items);
        }
    }

    // ------------------------------------------------------------------
    // Roadmap
    // ------------------------------------------------------------------

    fn render_roadmap(&mut self, ui: &mut Ui, note: &mut Note, width: f32, pal: &MacPalette) {
        let fs = self.settings.font_size;
        let mut cols = model::parse_roadmap(&note.body);
        let orig = cols.clone();
        let mut add: Option<usize> = None;
        let mut remove: Option<(usize, usize)> = None;
        let mut moves: Vec<(usize, usize, i8)> = Vec::new();
        let col_w = ((width - 14.0) / 3.0).max(120.0);
        ui.columns(3, |uis| {
            for c in 0..3 {
                let ui = &mut uis[c];
                ui.set_width(col_w);
                ui.label(
                    RichText::new(model::ROADMAP_COLUMNS[c])
                        .strong()
                        .color(pal.text_primary),
                );
                ui.add_space(4.0);
                for (i, card) in cols[c].iter_mut().enumerate() {
                    egui::Frame::new()
                        .fill(pal.surface_bg)
                        .stroke(Stroke::new(1.0_f32, pal.hairline))
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_width((col_w - 22.0).max(80.0));
                            ui.add(
                                TextEdit::multiline(card)
                                    .id(Id::new(("roadmap_card", &note.path, c, i)))
                                    .frame(false)
                                    .desired_width((col_w - 22.0).max(80.0))
                                    .desired_rows(2)
                                    .font(FontId::proportional(fs))
                                    .hint_text("Card"),
                            );
                            ui.horizontal(|ui| {
                                if c > 0
                                    && ui
                                        .add(egui::Button::new("←").small())
                                        .on_hover_text("Move left")
                                        .clicked()
                                {
                                    moves.push((c, i, -1));
                                }
                                if c < 2
                                    && ui
                                        .add(egui::Button::new("→").small())
                                        .on_hover_text("Move right")
                                        .clicked()
                                {
                                    moves.push((c, i, 1));
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new("×").color(pal.text_secondary),
                                            )
                                            .frame(false),
                                        )
                                        .on_hover_text("Remove card")
                                        .clicked()
                                    {
                                        remove = Some((c, i));
                                    }
                                });
                            });
                        });
                    ui.add_space(6.0);
                }
                if ui
                    .add(egui::Button::new(RichText::new("+ Add card").small()).frame(false))
                    .clicked()
                {
                    add = Some(c);
                }
            }
        });
        if let Some((c, i)) = remove {
            cols[c].remove(i);
        }
        for (c, i, dir) in moves {
            let target = c as i8 + dir;
            if (0..3).contains(&target) && i < cols[c].len() {
                let card = cols[c].remove(i);
                cols[target as usize].push(card);
            }
        }
        if let Some(c) = add {
            cols[c].push(String::new());
        }
        if cols != orig {
            note.body = model::serialize_roadmap(&cols);
        }
    }

    // ------------------------------------------------------------------
    // Scratchpad
    // ------------------------------------------------------------------

    fn render_scratchpad(&mut self, ui: &mut Ui, note: &mut Note, width: f32, pal: &MacPalette) {
        let fs = self.settings.font_size;
        let mut body = std::mem::take(&mut note.body);
        let output = egui::TextEdit::multiline(&mut body)
            .id(Id::new(("scratch", &note.path)))
            .frame(false)
            .desired_width(width)
            .desired_rows(22)
            .font(FontId::monospace(fs))
            .text_color(pal.text_primary)
            .hint_text("Scratchpad. Just type. No title, no formatting.")
            .show(ui);
        let _ = output;
        note.body = body;
    }

    // ------------------------------------------------------------------
    // Goal
    // ------------------------------------------------------------------

    fn render_goal(&mut self, ui: &mut Ui, note: &mut Note, width: f32, pal: &MacPalette) {
        let fs = self.settings.font_size;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Target date")
                    .small()
                    .color(pal.text_secondary),
            );
            ui.add(
                TextEdit::singleline(&mut note.goal_date)
                    .hint_text("YYYY-MM-DD")
                    .desired_width(120.0)
                    .font(FontId::proportional(fs)),
            );
            ui.label(RichText::new("Progress").small().color(pal.text_secondary));
            ui.add(egui::Slider::new(&mut note.goal_progress, 0..=100).suffix("%"));
        });
        ui.add_space(8.0);
        let (mut milestones, mut notes) = model::parse_goal(&note.body);
        if milestones.is_empty() {
            milestones.push((String::new(), false));
        }
        let orig = (milestones.clone(), notes.clone());
        ui.label(RichText::new("Milestones").strong().color(pal.text_primary));
        let focus_key = format!("{}::goal", note.path);
        checklist_ui(
            ui,
            pal,
            fs,
            &mut milestones,
            &mut self.todo_focus,
            &focus_key,
            None,
        );
        ui.add_space(8.0);
        ui.label(RichText::new("Notes").strong().color(pal.text_primary));
        ui.add(
            TextEdit::multiline(&mut notes)
                .id(Id::new(("goal_notes", &note.path)))
                .frame(false)
                .desired_width(width)
                .desired_rows(6)
                .font(FontId::proportional(fs))
                .hint_text("Notes about this goal…"),
        );
        if milestones != orig.0 || notes != orig.1 {
            note.body = model::serialize_goal(&milestones, &notes);
        }
    }

    // ------------------------------------------------------------------
    // Journal
    // ------------------------------------------------------------------

    fn render_journal(&mut self, ui: &mut Ui, note: &mut Note, width: f32, pal: &MacPalette) {
        let fs = self.settings.font_size;
        let mut entries = model::parse_journal(&note.body);
        let orig = entries.clone();
        let fmt = if self.settings.date_format.trim().is_empty() {
            "%Y-%m-%d".to_string()
        } else {
            self.settings.date_format.clone()
        };
        let today = chrono::Utc::now().format(&fmt).to_string();
        if ui
            .button(RichText::new(format!("+ New entry ({today})")))
            .clicked()
            && !entries.iter().any(|(d, _)| d == &today)
        {
            entries.insert(0, (today.clone(), String::new()));
        }
        ui.add_space(6.0);
        let mut remove: Option<usize> = None;
        for (idx, (date, text)) in entries.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("📅 {date}"))
                        .strong()
                        .color(pal.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("×").color(pal.text_secondary))
                                .frame(false),
                        )
                        .on_hover_text("Remove entry")
                        .clicked()
                    {
                        remove = Some(idx);
                    }
                });
            });
            ui.add(
                TextEdit::multiline(text)
                    .id(Id::new(("journal_entry", &note.path, idx)))
                    .frame(false)
                    .desired_width(width)
                    .desired_rows(4)
                    .font(FontId::proportional(fs))
                    .hint_text("What happened today?"),
            );
            ui.separator();
        }
        if entries.is_empty() {
            ui.label(
                RichText::new("No entries yet. Add today's entry to start.")
                    .color(pal.text_secondary),
            );
        }
        if let Some(idx) = remove {
            entries.remove(idx);
        }
        if entries != orig {
            note.body = model::serialize_journal(&entries);
        }
    }

    // ------------------------------------------------------------------
    // Meeting
    // ------------------------------------------------------------------

    fn render_meeting(&mut self, ui: &mut Ui, note: &mut Note, width: f32, pal: &MacPalette) {
        let fs = self.settings.font_size;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Date").small().color(pal.text_secondary));
            ui.add(
                TextEdit::singleline(&mut note.meeting_date)
                    .hint_text("YYYY-MM-DD")
                    .desired_width(120.0)
                    .font(FontId::proportional(fs)),
            );
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Attendees").small().color(pal.text_secondary));
            let mut buf = note.attendees.join(", ");
            let resp = ui.add(
                TextEdit::singleline(&mut buf)
                    .hint_text("names, comma separated")
                    .desired_width((width - 110.0).max(120.0))
                    .font(FontId::proportional(fs)),
            );
            if resp.changed() {
                note.attendees = buf
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
        });
        ui.add_space(8.0);
        let (mut notes, mut actions) = model::parse_meeting(&note.body);
        if actions.is_empty() {
            actions.push((String::new(), false));
        }
        let orig = (notes.clone(), actions.clone());
        ui.label(RichText::new("Notes").strong().color(pal.text_primary));
        ui.add(
            TextEdit::multiline(&mut notes)
                .id(Id::new(("meeting_notes", &note.path)))
                .frame(false)
                .desired_width(width)
                .desired_rows(6)
                .font(FontId::proportional(fs))
                .hint_text("Meeting notes…"),
        );
        ui.add_space(8.0);
        ui.label(
            RichText::new("Action items")
                .strong()
                .color(pal.text_primary),
        );
        let focus_key = format!("{}::meet", note.path);
        checklist_ui(
            ui,
            pal,
            fs,
            &mut actions,
            &mut self.todo_focus,
            &focus_key,
            None,
        );
        if notes != orig.0 || actions != orig.1 {
            note.body = model::serialize_meeting(&notes, &actions);
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn draw_checkbox(painter: &egui::Painter, rect: egui::Rect, checked: bool, pal: &MacPalette) {
    let r = CornerRadius::same(4);
    if checked {
        painter.rect_filled(rect, r, pal.accent);
        let c = rect.center();
        let pts = vec![
            pos2(c.x - 4.0, c.y),
            pos2(c.x - 1.2, c.y + 3.0),
            pos2(c.x + 4.5, c.y - 3.6),
        ];
        painter.add(egui::Shape::line(pts, Stroke::new(2.0_f32, Color32::WHITE)));
    } else {
        painter.rect_stroke(
            rect,
            r,
            Stroke::new(1.4_f32, pal.text_secondary),
            egui::StrokeKind::Inside,
        );
    }
}

fn checkbox(ui: &mut Ui, checked: &mut bool, pal: &MacPalette) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::click());
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        draw_checkbox(ui.painter(), rect.shrink(1.0), *checked, pal);
    }
    resp
}

/// Shared checklist used by Todo, Goal milestones and Meeting action items.
fn checklist_ui(
    ui: &mut Ui,
    pal: &MacPalette,
    fs: f32,
    items: &mut Vec<(String, bool)>,
    focus: &mut Option<(String, usize)>,
    focus_key: &str,
    style: Option<TodoStyle>,
) -> bool {
    let mut changed = false;
    let mut add_after: Option<usize> = None;
    let mut remove: Option<usize> = None;
    for (idx, (text, checked)) in items.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            let mut c = *checked;
            if checkbox(ui, &mut c, pal).changed() {
                *checked = c;
                changed = true;
            }
            if let Some(st) = style {
                ui.add_sized(
                    [30.0, 20.0],
                    egui::Label::new(
                        RichText::new(st.marker(idx))
                            .color(pal.text_secondary)
                            .monospace(),
                    ),
                );
            }
            let resp = ui.add(
                TextEdit::singleline(text)
                    .id(Id::new((focus_key, "item", idx)))
                    .frame(false)
                    .desired_width((ui.available_width() - 34.0).max(80.0))
                    .font(FontId::proportional(fs))
                    .text_color(if *checked {
                        pal.text_secondary
                    } else {
                        pal.text_primary
                    })
                    .hint_text("Item"),
            );
            if resp.changed() {
                changed = true;
            }
            if focus
                .as_ref()
                .is_some_and(|(k, i)| k == focus_key && *i == idx)
            {
                resp.request_focus();
                *focus = None;
            }
            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                add_after = Some(idx);
            }
            if ui
                .add(egui::Button::new(RichText::new("×").color(pal.text_secondary)).frame(false))
                .on_hover_text("Remove")
                .clicked()
            {
                remove = Some(idx);
            }
        });
    }
    if let Some(idx) = remove {
        items.remove(idx);
        if items.is_empty() {
            items.push((String::new(), false));
        }
        changed = true;
    }
    if let Some(idx) = add_after {
        let new_idx = (idx + 1).min(items.len());
        items.insert(new_idx, (String::new(), false));
        *focus = Some((focus_key.to_string(), new_idx));
        changed = true;
    }
    if ui
        .add(egui::Button::new(RichText::new("+ Add item").small()).frame(false))
        .clicked()
    {
        items.push((String::new(), false));
        *focus = Some((focus_key.to_string(), items.len() - 1));
        changed = true;
    }
    changed
}

fn heading_level(line: &str) -> Option<u8> {
    let t = line.trim_start();
    let hashes = t.chars().take_while(|c| *c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest: String = t.chars().skip(hashes).collect();
    if rest.is_empty() || rest.starts_with(' ') {
        Some(hashes as u8)
    } else {
        None
    }
}

fn is_rule_str(t: &str) -> bool {
    let t = t.trim();
    let mut chars = t.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    matches!(first, '-' | '*' | '_') && t.len() >= 3 && chars.all(|c| c == first)
}

fn task_line(line: &str) -> Option<(usize, bool, String)> {
    let ws = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
    let rest: String = line.chars().skip(ws).collect();
    let mut it = rest.chars();
    let bullet = it.next()?;
    let space = it.next()?;
    let open = it.next()?;
    let mark = it.next()?;
    let close = it.next()?;
    if matches!(bullet, '-' | '*' | '+')
        && space == ' '
        && open == '['
        && matches!(mark, ' ' | 'x' | 'X')
        && close == ']'
    {
        let after: String = rest.chars().skip(5).collect();
        let text = after.strip_prefix(' ').unwrap_or(&after).to_string();
        Some((ws, matches!(mark, 'x' | 'X'), text))
    } else {
        None
    }
}

fn bullet_line(line: &str) -> Option<(usize, String)> {
    let ws = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
    let rest: String = line.chars().skip(ws).collect();
    for prefix in ["- ", "* ", "+ "] {
        if let Some(text) = rest.strip_prefix(prefix) {
            return Some((ws, text.to_string()));
        }
    }
    None
}

fn ordered_line(line: &str) -> Option<(usize, String, String)> {
    let ws = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
    let rest: String = line.chars().skip(ws).collect();
    let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    let after: String = rest.chars().skip(digits).collect();
    let punct = after.chars().next()?;
    if punct != '.' && punct != ')' {
        return None;
    }
    let after_punct: String = after.chars().skip(1).collect();
    let text = after_punct.strip_prefix(' ')?.to_string();
    let marker: String = rest.chars().take(digits + 1).collect();
    Some((ws, marker, text))
}

fn toggle_task_in_body(body: &mut String, line_idx: usize) {
    let mut lines: Vec<String> = body.split('\n').map(|s| s.to_string()).collect();
    if let Some(line) = lines.get_mut(line_idx) {
        let ws = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
        let mut chars: Vec<char> = line.chars().collect();
        if let Some(c) = chars.get_mut(ws + 3) {
            if *c == ' ' {
                *c = 'x';
            } else if matches!(*c, 'x' | 'X') {
                *c = ' ';
            }
        }
        *line = chars.into_iter().collect();
    }
    *body = lines.join("\n");
}

/// Render inline Markdown with clickable links. Returns a clicked link.
#[allow(clippy::too_many_arguments)]
fn rich_inline(
    ui: &mut Ui,
    text: &str,
    size: f32,
    wrap_width: f32,
    pal: &MacPalette,
    color: Color32,
    force_bold: bool,
    strike: bool,
) -> Option<InlineLink> {
    let bold_family = FontFamily::Name("bold".into());
    let has_bold = ui.fonts(|f| f.families().contains(&bold_family));
    let segments = markdown::parse_inline(text);
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width.max(40.0);
    let mut ranges: Vec<(usize, usize, InlineLink)> = Vec::new();
    let mut char_pos = 0usize;
    for seg in &segments {
        let is_link = seg.link.is_some();
        let col = if is_link || seg.code {
            pal.accent
        } else if strike || seg.strike {
            pal.text_secondary
        } else {
            color
        };
        let family = if seg.code {
            FontFamily::Monospace
        } else if (seg.bold || force_bold) && has_bold {
            bold_family.clone()
        } else {
            FontFamily::Proportional
        };
        let mut fmt = TextFormat {
            font_id: FontId::new(if seg.code { size * 0.92 } else { size }, family),
            color: col,
            italics: seg.italic,
            background: if seg.code {
                pal.code_bg
            } else {
                Color32::TRANSPARENT
            },
            ..Default::default()
        };
        if is_link {
            fmt.underline = Stroke::new(1.0_f32, pal.accent);
        }
        if seg.strike || strike {
            fmt.strikethrough = Stroke::new(1.0_f32, col);
        }
        let len = seg.text.chars().count();
        if let Some(link) = &seg.link {
            ranges.push((char_pos, char_pos + len, link.clone()));
        }
        job.append(&seg.text, 0.0, fmt);
        char_pos += len;
    }
    let galley = ui.fonts(|f| f.layout_job(job));
    let desired = galley.size().max(vec2(1.0, 1.0));
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    let link_at = |pos: egui::Pos2| -> Option<InlineLink> {
        if !rect.contains(pos) {
            return None;
        }
        let cursor = galley.cursor_from_pos(pos - rect.min);
        ranges
            .iter()
            .find(|(s, e, _)| cursor.ccursor.index >= *s && cursor.ccursor.index < *e)
            .map(|(_, _, l)| l.clone())
    };
    let hovered = ui
        .ctx()
        .input(|i| i.pointer.hover_pos())
        .and_then(link_at)
        .is_some();
    let clicked = if resp.clicked() {
        resp.interact_pointer_pos().and_then(link_at)
    } else {
        None
    };
    if ui.is_rect_visible(rect) {
        ui.painter().galley(rect.min, galley, color);
    }
    if hovered {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    clicked
}
