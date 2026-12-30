# Graph Report - Nusty  (2026-12-31)

## Corpus Check
- 24 files · ~28,242 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 2)

## Summary
- 572 nodes · 1218 edges · 31 communities (25 shown, 6 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 29 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `bd2868df`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- model.rs
- Note
- markdown.rs
- NotesApp
- steps
- Nusty
- steps
- settings.rs
- MenuAction
- updates
- app.rs
- Contributing to Nusty
- bug_report.md
- feature_request.md
- PULL_REQUEST_TEMPLATE.md
- AGENTS.md
- nusty
- storage.rs
- Release Notes
- GlobalMenu
- Shared
- global_menu.rs
- MenuEntry
- SettingsSection
- DbusMenu
- ThemePref
- Settings
- Vault
- unique_note_path
- GlobalMenuMode
- PaletteAction

## God Nodes (most connected - your core abstractions)
1. `NotesApp` - 69 edges
2. `Note` - 48 edges
3. `MenuAction` - 39 edges
4. `MacPalette` - 31 edges
5. `NoteType` - 29 edges
6. `NotesApp` - 16 edges
7. `convert_body()` - 16 edges
8. `TodoStyle` - 15 edges
9. `GlobalMenu` - 14 edges
10. `SettingsSection` - 14 edges

## Surprising Connections (you probably didn't know these)
- `all_link_targets()` --references--> `Note`  [EXTRACTED]
  src/storage.rs → src/model.rs
- `duplicate_note()` --calls--> `note_folder()`  [INFERRED]
  src/storage.rs → src/model.rs
- `remove_note_file()` --calls--> `rel_to_abs()`  [INFERRED]
  src/storage.rs → src/model.rs
- `rename_note_file()` --calls--> `rel_to_abs()`  [INFERRED]
  src/storage.rs → src/model.rs
- `PaletteAction` --references--> `MenuAction`  [EXTRACTED]
  src/app.rs → src/global_menu.rs

## Import Cycles
- None detected.

## Communities (31 total, 6 thin omitted)

### Community 0 - "model.rs"
Cohesion: 0.06
Nodes (44): convert_body(), document_round_trip(), file_stem_of(), goal_and_meeting_round_trip(), journal_round_trip(), NoteType, .ALL, Document (+36 more)

### Community 1 - "Note"
Cohesion: 0.17
Nodes (6): checkbox(), checklist_ui(), draw_checkbox(), NotesApp, Note, MacPalette

### Community 2 - "markdown.rs"
Cohesion: 0.09
Nodes (35): analyze_line(), analyze_lines(), append_inline(), base_inline(), fences_are_tracked(), find_backtick_run(), find_char(), find_label_close() (+27 more)

### Community 3 - "NotesApp"
Cohesion: 0.08
Nodes (13): accent_button(), contrast_text(), default_vault_hint(), mix(), modal_backdrop(), NotesApp, open_path(), segmented() (+5 more)

### Community 4 - "steps"
Cohesion: 0.06
Nodes (31): name, runs-on, steps, strategy, archive, format, os, target (+23 more)

### Community 5 - "Nusty"
Cohesion: 0.07
Nodes (24): Editor and Markdown, Files and vault, Future ideas, Global menu and desktop, Platform and testing, Settings and UI, Document syntax (Live Preview), Files and front matter (+16 more)

### Community 6 - "steps"
Cohesion: 0.10
Nodes (20): name, runs-on, steps, env, CARGO_TERM_COLOR, jobs, check, name (+12 more)

### Community 8 - "MenuAction"
Cohesion: 0.09
Nodes (22): MenuAction, CommandPalette, DeleteNote, DuplicateNote, ExportAll, ExportCurrent, ImportMarkdown, NewFolder (+14 more)

### Community 9 - "updates"
Cohesion: 0.25
Nodes (7): interval, updates, directory, open-pull-requests-limit, package-ecosystem, schedule, version

### Community 10 - "app.rs"
Cohesion: 0.06
Nodes (22): command_shortcut(), open_url(), PAGE_ICONS, SHORTCUTS, SidebarRow, Folder, Note, TitleEdit (+14 more)

### Community 11 - "Contributing to Nusty"
Cohesion: 0.33
Nodes (5): Code Quality Checks, Contributing to Nusty, Development Setup, Guidelines, Submitting a Pull Request

### Community 12 - "bug_report.md"
Cohesion: 0.33
Nodes (5): Describe the Bug, Environment, Expected Behavior, Screenshots / Logs, Steps to Reproduce

### Community 13 - "feature_request.md"
Cohesion: 0.50
Nodes (3): Alternatives Considered, Problem / Motivation, Proposed Solution

### Community 14 - "PULL_REQUEST_TEMPLATE.md"
Cohesion: 0.50
Nodes (3): Checklist, Related Issues, Summary

### Community 17 - "storage.rs"
Cohesion: 0.14
Nodes (13): rel_to_abs(), all_link_targets(), load_vault(), MAX_IMPORT_BYTES, remove_note_file(), rename_note_file(), seed_creates_notes_once(), seed_vault() (+5 more)

### Community 18 - "Release Notes"
Cohesion: 0.13
Nodes (14): Downloads, For Obsidian-style notes, Improvements, Improvements, Modern redesign, New, Panel menu fix and UI polish, Release Notes (+6 more)

### Community 21 - "global_menu.rs"
Cohesion: 0.22
Nodes (5): flatten_labels(), MENU_PATH, menu_tree_has_actions(), NewNote, SERVICE_NAME

### Community 22 - "MenuEntry"
Cohesion: 0.25
Nodes (3): render_menu_children(), build_nodes(), MenuEntry

### Community 23 - "SettingsSection"
Cohesion: 0.18
Nodes (10): section_meta(), SettingsSection, About, .ALL, Appearance, Editor, Files, MenuToolbar (+2 more)

### Community 25 - "ThemePref"
Cohesion: 0.25
Nodes (6): system_prefers_dark(), ThemePref, .ALL, Dark, Light, System

### Community 26 - "Settings"
Cohesion: 0.29
Nodes (5): Settings, shellexpand_home(), data_dir(), default_exports_dir(), export_notes()

### Community 27 - "Vault"
Cohesion: 0.21
Nodes (5): extract_wiki_links(), note_folder(), strip_code_for_links(), Vault, outgoing_links()

### Community 28 - "unique_note_path"
Cohesion: 0.23
Nodes (12): sanitize_and_unique_paths(), sanitize_stem(), unique_note_path(), unique_note_path_excluding(), atomic_write(), duplicate_note(), export_note_markdown(), import_file_gets_unique_path() (+4 more)

### Community 29 - "GlobalMenuMode"
Cohesion: 0.29
Nodes (4): GlobalMenuMode, .ALL, InWindow, SystemPanel

### Community 30 - "PaletteAction"
Cohesion: 0.57
Nodes (6): clone_palette_action(), PaletteAction, Create, Menu, OpenNote, PaletteEntry

## Knowledge Gaps
- **56 isolated node(s):** `Folder`, `Note`, `Document`, `Goal`, `Journal` (+51 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 207 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **6 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `NotesApp` connect `NotesApp` to `Note`, `MenuAction`, `app.rs`, `GlobalMenu`, `SettingsSection`, `Settings`, `Vault`, `GlobalMenuMode`, `PaletteAction`?**
  _High betweenness centrality (0.132) - this node is a cross-community bridge._
- **What connects `Folder`, `Note`, `Document` to the rest of the system?**
  _56 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `model.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06284153005464481 - nodes in this community are weakly interconnected._
- **Why does `MenuAction` connect `MenuAction` to `model.rs`, `Note`, `NotesApp`, `app.rs`, `GlobalMenu`, `Shared`, `global_menu.rs`, `MenuEntry`, `SettingsSection`, `ThemePref`, `PaletteAction`?**
  _High betweenness centrality (0.092) - this node is a cross-community bridge._
- **Should `markdown.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08953900709219859 - nodes in this community are weakly interconnected._
- **Why does `Note` connect `Note` to `model.rs`, `NotesApp`, `app.rs`, `storage.rs`, `Settings`, `Vault`, `unique_note_path`?**
  _High betweenness centrality (0.078) - this node is a cross-community bridge._
- **Should `NotesApp` be split into smaller, more focused modules?**
  _Cohesion score 0.08058608058608059 - nodes in this community are weakly interconnected._