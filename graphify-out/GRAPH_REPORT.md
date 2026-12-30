# Graph Report - Nusty  (2026-12-31)

## Corpus Check
- 24 files · ~29,370 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 2)

## Summary
- 579 nodes · 1253 edges · 25 communities (19 shown, 6 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 29 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `fc872422`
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
- Settings

## God Nodes (most connected - your core abstractions)
1. `NotesApp` - 70 edges
2. `Note` - 48 edges
3. `MenuAction` - 40 edges
4. `MacPalette` - 35 edges
5. `NoteType` - 29 edges
6. `NotesApp` - 16 edges
7. `convert_body()` - 16 edges
8. `TodoStyle` - 15 edges
9. `Settings` - 14 edges
10. `GlobalMenu` - 14 edges

## Surprising Connections (you probably didn't know these)
- `remove_note_file()` --calls--> `rel_to_abs()`  [INFERRED]
  src/storage.rs → src/model.rs
- `rename_note_file()` --calls--> `rel_to_abs()`  [INFERRED]
  src/storage.rs → src/model.rs
- `PaletteAction` --references--> `MenuAction`  [EXTRACTED]
  src/app.rs → src/global_menu.rs
- `NotesApp` --references--> `GlobalMenu`  [EXTRACTED]
  src/app.rs → src/global_menu.rs
- `NotesApp` --references--> `MenuAction`  [EXTRACTED]
  src/app.rs → src/global_menu.rs

## Import Cycles
- None detected.

## Communities (25 total, 6 thin omitted)

### Community 0 - "model.rs"
Cohesion: 0.06
Nodes (44): convert_body(), document_round_trip(), file_stem_of(), goal_and_meeting_round_trip(), journal_round_trip(), NoteType, .ALL, Document (+36 more)

### Community 1 - "Note"
Cohesion: 0.11
Nodes (11): checkbox(), checklist_ui(), draw_checkbox(), NotesApp, extract_wiki_links(), Note, strip_code_for_links(), Vault (+3 more)

### Community 2 - "markdown.rs"
Cohesion: 0.09
Nodes (35): analyze_line(), analyze_lines(), append_inline(), base_inline(), fences_are_tracked(), find_backtick_run(), find_char(), find_label_close() (+27 more)

### Community 3 - "NotesApp"
Cohesion: 0.08
Nodes (18): accent_button(), contrast_text(), mix(), modal_backdrop(), NotesApp, open_path(), render_menu_children(), segmented() (+10 more)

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
Nodes (28): clone_palette_action(), command_shortcut(), default_vault_hint(), open_url(), PAGE_ICONS, PaletteAction, Create, Menu (+20 more)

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
Cohesion: 0.07
Nodes (30): note_folder(), rel_to_abs(), sanitize_and_unique_paths(), sanitize_stem(), unique_note_path(), unique_note_path_excluding(), hex_color_parses(), parse_hex_color() (+22 more)

### Community 18 - "Release Notes"
Cohesion: 0.12
Nodes (15): Downloads, For Obsidian-style notes, Improvements, Improvements, Modern redesign, New, New look, Panel menu fix and UI polish (+7 more)

### Community 21 - "global_menu.rs"
Cohesion: 0.22
Nodes (5): flatten_labels(), MENU_PATH, menu_tree_has_actions(), NewNote, SERVICE_NAME

### Community 23 - "SettingsSection"
Cohesion: 0.18
Nodes (10): section_meta(), SettingsSection, About, .ALL, Appearance, Editor, Files, MenuToolbar (+2 more)

### Community 26 - "Settings"
Cohesion: 0.10
Nodes (12): GlobalMenuMode, .ALL, InWindow, SystemPanel, Settings, shellexpand_home(), system_prefers_dark(), ThemePref (+4 more)

## Knowledge Gaps
- **56 isolated node(s):** `Folder`, `Note`, `Light`, `Dark`, `System` (+51 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 209 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **6 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `NotesApp` connect `NotesApp` to `Note`, `MenuAction`, `app.rs`, `GlobalMenu`, `MenuEntry`, `SettingsSection`, `Settings`?**
  _High betweenness centrality (0.131) - this node is a cross-community bridge._
- **What connects `Folder`, `Note`, `Light` to the rest of the system?**
  _56 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `model.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06384180790960452 - nodes in this community are weakly interconnected._
- **Why does `MenuAction` connect `MenuAction` to `model.rs`, `Note`, `NotesApp`, `app.rs`, `GlobalMenu`, `Shared`, `global_menu.rs`, `MenuEntry`, `SettingsSection`, `Settings`?**
  _High betweenness centrality (0.091) - this node is a cross-community bridge._
- **Should `Note` be split into smaller, more focused modules?**
  _Cohesion score 0.10852713178294573 - nodes in this community are weakly interconnected._
- **Why does `Note` connect `Note` to `model.rs`, `NotesApp`, `app.rs`, `storage.rs`?**
  _High betweenness centrality (0.078) - this node is a cross-community bridge._
- **Should `markdown.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08953900709219859 - nodes in this community are weakly interconnected._