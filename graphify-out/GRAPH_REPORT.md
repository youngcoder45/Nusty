# Graph Report - Nusty  (2026-12-31)

## Corpus Check
- 24 files · ~26,554 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 2)

## Summary
- 558 nodes · 1187 edges · 31 communities (24 shown, 7 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 29 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `b439e1c9`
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
- load_vault
- unique_note_path
- GlobalMenuMode
- rel_to_abs

## God Nodes (most connected - your core abstractions)
1. `NotesApp` - 68 edges
2. `Note` - 48 edges
3. `MenuAction` - 39 edges
4. `NoteType` - 29 edges
5. `MacPalette` - 25 edges
6. `convert_body()` - 17 edges
7. `NotesApp` - 16 edges
8. `TodoStyle` - 15 edges
9. `DbusMenu` - 14 edges
10. `GlobalMenu` - 14 edges

## Surprising Connections (you probably didn't know these)
- `all_link_targets()` --references--> `Note`  [EXTRACTED]
  src/storage.rs → src/model.rs
- `duplicate_note()` --calls--> `note_folder()`  [INFERRED]
  src/storage.rs → src/model.rs
- `trash_note()` --calls--> `rel_to_abs()`  [INFERRED]
  src/storage.rs → src/model.rs
- `export_note_markdown()` --calls--> `sanitize_stem()`  [INFERRED]
  src/storage.rs → src/model.rs
- `duplicate_note()` --calls--> `unique_note_path()`  [INFERRED]
  src/storage.rs → src/model.rs

## Import Cycles
- None detected.

## Communities (31 total, 7 thin omitted)

### Community 0 - "model.rs"
Cohesion: 0.06
Nodes (44): convert_body(), document_round_trip(), file_stem_of(), goal_and_meeting_round_trip(), journal_round_trip(), NoteType, .ALL, Document (+36 more)

### Community 1 - "Note"
Cohesion: 0.11
Nodes (11): checkbox(), checklist_ui(), draw_checkbox(), NotesApp, extract_wiki_links(), Note, note_folder(), strip_code_for_links() (+3 more)

### Community 2 - "markdown.rs"
Cohesion: 0.09
Nodes (35): analyze_line(), analyze_lines(), append_inline(), base_inline(), fences_are_tracked(), find_backtick_run(), find_char(), find_label_close() (+27 more)

### Community 3 - "NotesApp"
Cohesion: 0.08
Nodes (7): NotesApp, open_path(), window_xid(), duplicate_note(), import_markdown_text(), seed_vault(), write_note()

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
Cohesion: 0.05
Nodes (26): command_shortcut(), open_url(), PAGE_ICONS, PaletteAction, Create, Menu, OpenNote, PaletteEntry (+18 more)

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
Cohesion: 0.15
Nodes (10): default_vault_hint(), all_link_targets(), atomic_write(), create_folder(), data_dir(), default_exports_dir(), export_note_markdown(), export_notes() (+2 more)

### Community 18 - "Release Notes"
Cohesion: 0.14
Nodes (13): Downloads, For Obsidian-style notes, Improvements, Improvements, Modern redesign, New, Release Notes, Safety and fixes (+5 more)

### Community 21 - "global_menu.rs"
Cohesion: 0.22
Nodes (5): flatten_labels(), MENU_PATH, menu_tree_has_actions(), NewNote, SERVICE_NAME

### Community 22 - "MenuEntry"
Cohesion: 0.27
Nodes (3): render_menu_children(), build_nodes(), MenuEntry

### Community 23 - "SettingsSection"
Cohesion: 0.20
Nodes (9): SettingsSection, About, .ALL, Appearance, Editor, Files, MenuToolbar, Notes (+1 more)

### Community 25 - "ThemePref"
Cohesion: 0.25
Nodes (6): system_prefers_dark(), ThemePref, .ALL, Dark, Light, System

### Community 27 - "load_vault"
Cohesion: 0.33
Nodes (7): load_vault(), seed_creates_notes_once(), temp_dir(), trash_note(), uuid_like(), vault_round_trip_with_folders(), walk_md()

### Community 28 - "unique_note_path"
Cohesion: 0.40
Nodes (6): sanitize_and_unique_paths(), sanitize_stem(), unique_note_path(), unique_note_path_excluding(), import_file_gets_unique_path(), import_markdown_file()

### Community 29 - "GlobalMenuMode"
Cohesion: 0.40
Nodes (4): GlobalMenuMode, .ALL, InWindow, SystemPanel

### Community 30 - "rel_to_abs"
Cohesion: 0.50
Nodes (3): rel_to_abs(), remove_note_file(), rename_note_file()

## Knowledge Gaps
- **56 isolated node(s):** `nusty`, `Folder`, `Note`, `NewNotePicker`, `NewFolder` (+51 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 207 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `NotesApp` connect `NotesApp` to `Note`, `MenuAction`, `app.rs`, `GlobalMenu`, `MenuEntry`, `SettingsSection`, `Settings`?**
  _High betweenness centrality (0.136) - this node is a cross-community bridge._
- **What connects `nusty`, `Folder`, `Note` to the rest of the system?**
  _56 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `model.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06384180790960452 - nodes in this community are weakly interconnected._
- **Why does `MenuAction` connect `MenuAction` to `model.rs`, `Note`, `NotesApp`, `app.rs`, `GlobalMenu`, `Shared`, `global_menu.rs`, `MenuEntry`, `SettingsSection`, `ThemePref`?**
  _High betweenness centrality (0.093) - this node is a cross-community bridge._
- **Should `Note` be split into smaller, more focused modules?**
  _Cohesion score 0.10676532769556026 - nodes in this community are weakly interconnected._
- **Why does `Note` connect `Note` to `model.rs`, `NotesApp`, `app.rs`, `storage.rs`, `load_vault`, `unique_note_path`, `rel_to_abs`?**
  _High betweenness centrality (0.074) - this node is a cross-community bridge._
- **Should `markdown.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08953900709219859 - nodes in this community are weakly interconnected._