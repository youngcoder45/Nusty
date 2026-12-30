# Graph Report - Nusty  (2026-12-31)

## Corpus Check
- 24 files · ~29,397 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 2)

## Summary
- 580 nodes · 1254 edges · 28 communities (23 shown, 5 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 29 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f1fffefd`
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
- app.rs
- MenuAction
- updates
- style.rs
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
- PaletteAction
- Settings
- SidebarRow

## God Nodes (most connected - your core abstractions)
1. `NotesApp` - 70 edges
2. `Note` - 48 edges
3. `MenuAction` - 40 edges
4. `MacPalette` - 35 edges
5. `NoteType` - 29 edges
6. `convert_body()` - 16 edges
7. `NotesApp` - 16 edges
8. `TodoStyle` - 15 edges
9. `GlobalMenu` - 14 edges
10. `SettingsSection` - 14 edges

## Surprising Connections (you probably didn't know these)
- `all_link_targets()` --references--> `Note`  [EXTRACTED]
  src/storage.rs → src/model.rs
- `remove_note_file()` --calls--> `rel_to_abs()`  [INFERRED]
  src/storage.rs → src/model.rs
- `rename_note_file()` --calls--> `rel_to_abs()`  [INFERRED]
  src/storage.rs → src/model.rs
- `MenuAction` --references--> `NoteType`  [EXTRACTED]
  src/global_menu.rs → src/model.rs
- `Settings` --references--> `NoteType`  [EXTRACTED]
  src/settings.rs → src/model.rs

## Import Cycles
- None detected.

## Communities (28 total, 5 thin omitted)

### Community 0 - "model.rs"
Cohesion: 0.08
Nodes (39): convert_body(), document_round_trip(), file_stem_of(), goal_and_meeting_round_trip(), journal_round_trip(), NoteType, .ALL, Document (+31 more)

### Community 1 - "Note"
Cohesion: 0.10
Nodes (14): open_url(), bullet_line(), checkbox(), checklist_ui(), draw_checkbox(), heading_level(), is_rule_str(), NotesApp (+6 more)

### Community 2 - "markdown.rs"
Cohesion: 0.08
Nodes (38): analyze_line(), analyze_lines(), append_inline(), base_inline(), fences_are_tracked(), find_backtick_run(), find_char(), find_label_close() (+30 more)

### Community 3 - "NotesApp"
Cohesion: 0.08
Nodes (16): accent_button(), contrast_text(), mix(), modal_backdrop(), NotesApp, open_path(), segmented(), settings_group() (+8 more)

### Community 4 - "steps"
Cohesion: 0.06
Nodes (31): name, runs-on, steps, strategy, archive, format, os, target (+23 more)

### Community 5 - "Nusty"
Cohesion: 0.07
Nodes (25): Editor and Markdown, Files and vault, Future ideas, Global menu and desktop, Platform and testing, Settings and UI, Document syntax (Live Preview), Files and front matter (+17 more)

### Community 6 - "steps"
Cohesion: 0.10
Nodes (20): name, runs-on, steps, env, CARGO_TERM_COLOR, jobs, check, name (+12 more)

### Community 7 - "app.rs"
Cohesion: 0.16
Nodes (5): command_shortcut(), default_vault_hint(), PAGE_ICONS, SHORTCUTS, TitleEdit

### Community 8 - "MenuAction"
Cohesion: 0.08
Nodes (23): top_search_pill(), MenuAction, CommandPalette, DeleteNote, DuplicateNote, ExportAll, ExportCurrent, ImportMarkdown (+15 more)

### Community 9 - "updates"
Cohesion: 0.25
Nodes (7): interval, updates, directory, open-pull-requests-limit, package-ecosystem, schedule, version

### Community 10 - "style.rs"
Cohesion: 0.12
Nodes (3): apply_macos_theme(), load_macos_fonts(), palette_with_accent()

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
Nodes (33): extract_wiki_links(), note_folder(), rel_to_abs(), sanitize_and_unique_paths(), sanitize_stem(), strip_code_for_links(), unique_note_path(), unique_note_path_excluding() (+25 more)

### Community 18 - "Release Notes"
Cohesion: 0.12
Nodes (15): Downloads, For Obsidian-style notes, Improvements, Improvements, Modern redesign, New, New look, Panel menu fix and UI polish (+7 more)

### Community 21 - "global_menu.rs"
Cohesion: 0.20
Nodes (5): flatten_labels(), MENU_PATH, menu_tree_has_actions(), NewNote, SERVICE_NAME

### Community 22 - "MenuEntry"
Cohesion: 0.25
Nodes (3): render_menu_children(), build_nodes(), MenuEntry

### Community 23 - "SettingsSection"
Cohesion: 0.18
Nodes (10): section_meta(), SettingsSection, About, .ALL, Appearance, Editor, Files, MenuToolbar (+2 more)

### Community 25 - "PaletteAction"
Cohesion: 0.57
Nodes (6): clone_palette_action(), PaletteAction, Create, Menu, OpenNote, PaletteEntry

### Community 26 - "Settings"
Cohesion: 0.07
Nodes (19): TodoStyle, .ALL, Dots, Letters, Numbers, GlobalMenuMode, .ALL, InWindow (+11 more)

### Community 27 - "SidebarRow"
Cohesion: 0.50
Nodes (3): SidebarRow, Folder, Note

## Knowledge Gaps
- **56 isolated node(s):** `Document`, `Goal`, `Journal`, `Meeting`, `Roadmap` (+51 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 210 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **5 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `NotesApp` connect `NotesApp` to `Note`, `app.rs`, `MenuAction`, `style.rs`, `storage.rs`, `GlobalMenu`, `SettingsSection`, `PaletteAction`, `Settings`, `SidebarRow`?**
  _High betweenness centrality (0.130) - this node is a cross-community bridge._
- **What connects `Document`, `Goal`, `Journal` to the rest of the system?**
  _56 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `model.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07619738751814223 - nodes in this community are weakly interconnected._
- **Why does `MenuAction` connect `MenuAction` to `model.rs`, `Note`, `NotesApp`, `app.rs`, `GlobalMenu`, `Shared`, `global_menu.rs`, `MenuEntry`, `SettingsSection`, `PaletteAction`, `Settings`?**
  _High betweenness centrality (0.091) - this node is a cross-community bridge._
- **Should `Note` be split into smaller, more focused modules?**
  _Cohesion score 0.09948979591836735 - nodes in this community are weakly interconnected._
- **Why does `Note` connect `Note` to `model.rs`, `NotesApp`, `app.rs`, `storage.rs`, `Settings`?**
  _High betweenness centrality (0.078) - this node is a cross-community bridge._
- **Should `markdown.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08313725490196078 - nodes in this community are weakly interconnected._