# Nusty

A fast, local-first note app in Rust with `eframe` / `egui`. Notes are plain
Markdown files in a vault folder, and every note has a type: Document, Todo
List, Roadmap, Scratchpad, Goal, Journal or Meeting.

Version 2.0 is a full redesign. It replaces the old single-file block editor
(`workspace.json`) with an Obsidian-style vault of `.md` files, and gives the
app a modern dark navy look with a teal accent (changeable in Settings).

## Screenshots

![Welcome document with the notebook sidebar and Markdown formatting](Screenshots/Interface.png)

![Getting Started to-do list with checkboxes and progress](Screenshots/Starter.png)

![Appearance settings for theme, accent color, and typography](Screenshots/Settings.png)

## Features

- **Markdown vault**: each note is one `.md` file in the vault folder
  (default: `<data dir>/vault`). Subfolders group notes. Extra note data lives
  in YAML front matter, so the same folder opens in Obsidian. You can pick a
  different folder in **Settings → Files**.
- **Note types**: click the **+** button in the sidebar or press `Ctrl+N` to
  open the note type picker. Type a word to filter, use the arrow keys and
  `Enter`, or click a card. The note is created with its default title at once.
  Change the type later from the note's **•••** menu.
  - **Document**: one live-preview Markdown editor. Headings, bold, italic,
    strike, inline code, links, wiki-links, quotations, bullet and numbered
    lists, task checkboxes (`- [ ]`) and dividers are styled in place while
    the Markdown characters stay in the text. **Reading View**
    (`Ctrl+Shift+R`) renders images, tables, code blocks and clickable links.
  - **Todo List**: checkboxes with a bullet style menu (**Dots**, **Numbers**,
    **Letters**). Press `Enter` in an item to add the next item.
  - **Roadmap**: a Now / Next / Later board with editable cards. Move cards
    with arrows, add and remove cards.
  - **Scratchpad**: plain monospaced text for quick thoughts. No title and no
    formatting.
  - **Goal**: target date, progress slider (0–100%), milestones and notes.
  - **Journal**: dated entries, one section per day, with a
    **+ New entry (today)** button.
  - **Meeting**: date, attendees, notes and action items.
- **Layout**: a dark navy theme with deep sidebar, top bar with **File / View /
  Tools** on the left, a centered **Find a note...** search pill (`Ctrl K`), and
  a sidebar toggle icon on the right. The sidebar shows **My notebook**, a
  **+** new note button, **FAVORITES**, **TAGS** and a **PAGES** folder tree
  with rounded rows and a teal highlight for the open note. The note pane
  shows a breadcrumb, a large title, tag pills, a hairline, the content, and
  links/backlinks below. The bottom status bar shows a green dot with **Saved
  locally** (or **Saving…** / an error) on the left and **Markdown** with the
  word count on the right.
- **Global menu**: **File**, **View** and **Tools** in the top bar.
  - **File**: New Note…, New (each type), New Folder…, Import Markdown…, Save,
    Export Current/All as Markdown, Duplicate Note, Delete Note, Reveal Vault
    Folder, Quit.
  - **View**: Sidebar, Split View, Reading View, Focus Mode, Theme
    (Light/Dark/System), Zoom In/Out/Reset, Command Palette.
  - **Tools**: Export as Markdown (current/all), Import Markdown…,
    Appearance…, Preferences… (`Ctrl+,`), Menu & Toolbar…, Command Palette,
    Keyboard Shortcuts.
  - **KDE panel global menu**: set **Settings → Menu & Toolbar → Global menu**
    to **System panel**. Nusty exports File / View / Tools over DBus
    (`com.canonical.dbusmenu` at `/MenuBar`) and registers its window with
    `com.canonical.AppMenu.Registrar`, which the KDE Global Menu panel applet
    reads. The app needs an X11 window id for this. On a Wayland session Nusty
    starts itself through XWayland when this option is on (and restarts itself
    when you switch to it). If the app was already open in Wayland mode,
    Settings → Menu & Toolbar shows a **Restart Nusty in X11 mode** button. If
    the panel has no Global Menu applet, or no X display exists, the menu stays
    in the app window. The DBus side was tested with the KDE registrar on X11
    and through XWayland: the window registers and the menu tree can be read
    back. The panel display itself is not covered by the automated checks.
  - **Toolbar**: off by default. Turn on **Settings → Menu & Toolbar → Show
    toolbar buttons** to get Sidebar, New, Search, Export, Split, Theme and
    Settings buttons next to the menu.
- **Settings dialog** (`Ctrl+,`): a large centered modal over the note with a
  side navigation and cards for each section: **Appearance**, **Editor**,
  **Notes**, **Files**, **Menu & Toolbar**, **Shortcuts** and **About**, plus
  **Reset to defaults**. Change
  theme, accent color, font size, line spacing, editor width, sidebar width,
  word count, status text, default note type, default todo bullet style,
  autosave delay, delete confirmation, date format, vault folder, toolbar and
  global menu mode. Settings are saved in a separate `settings.json`.
- **Sidebar**: **+** new note button (opens the type picker), search box,
  new folder, favorites, tags and the folder tree. Right-click a note to
  duplicate, export or delete it.
- **Command palette** (`Ctrl+K` / `Ctrl+F`): a centered dialog with a search
  field and result rows. Search notes by title, tags, aliases and text, or
  type `>` for commands. Typing a new title creates a Document.
- **Wiki-links and backlinks**: `[[Page]]`, `[[Page|Alias]]`,
  `[[Page#Heading]]`. The footer shows outgoing links and backlinks. Clicking
  a missing link creates a Document with that title. Renaming a note updates
  links to it.
- **Import and export**: import `.md`, `.markdown` and `.txt` files from
  **File → Import Markdown…**, from a modal with pasted text, or by dropping
  files on the window (5 MB limit). **Copy Markdown** is in the **•••** menu.
  Exports go to `<data dir>/exports/`.
- **Undo and redo**: `Ctrl+Z`, `Ctrl+Shift+Z` / `Ctrl+Y` cover text edits,
  creates, deletes, type changes and imports.
- **Split view, focus mode, reading view, zoom and light/dark/system themes**.
- **Local-first safety**: atomic writes (temp file + rename + fsync), debounced
  autosave, and deleted notes move to `<vault>/.trash/` instead of being
  erased.

## Data locations

Default data folder:

- Linux: `~/.local/share/nusty` (set `NUSTY_DATA_DIR` to change it)
- macOS / Windows: the standard app data folder

Files:

- `settings.json` — user settings
- `vault/` — your notes as `.md` files (with subfolders and `.trash/`)
- `exports/` — Markdown exports

Nusty 1.x stored blocks in `workspace.json`. Version 2 does not read that
file. It is left untouched on disk; delete it yourself if you do not need it.

## Markdown and Obsidian interop

Each note is a Markdown file. Document notes are plain Markdown with optional
front matter. Other types store their data in Markdown plus front matter keys
(`nusty-type: todo`, `todo-style`, `goal-date`, `goal-progress`,
`meeting-date`, `attendees`). Obsidian ignores those keys. See
[docs/markdown.md](docs/markdown.md) for the exact supported subset and limits.
Ideas that are not done yet are listed in [docs/future.md](docs/future.md).

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| New note type picker | `Ctrl+N` / `Ctrl+Alt+N` |
| Command palette or search | `Ctrl+K` / `Ctrl+F` |
| Save all notes | `Ctrl+S` |
| Export current note as Markdown | `Ctrl+E` |
| Export all notes as Markdown | `Ctrl+Shift+E` |
| Toggle sidebar | `Ctrl+B` |
| Reading view | `Ctrl+Shift+R` |
| Focus mode | `Ctrl+Shift+F` |
| Switch light / dark theme | `Ctrl+Shift+D` |
| Zoom in / out / reset | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |
| Settings | `Ctrl+,` |
| Keyboard shortcuts | `F1` |
| Undo / redo | `Ctrl+Z` / `Ctrl+Shift+Z` or `Ctrl+Y` |
| Close dialog or palette | `Esc` |
| Quit | `Ctrl+Q` |

## Installation

### Prebuilt binaries (GitHub Releases)

Download the archive for your platform from the
[latest release](https://github.com/youngcoder45/Nusty/releases/latest):

- Linux x86_64: `nusty-linux.tar.gz`
- macOS (Apple Silicon): `nusty-macos.tar.gz`
- Windows x86_64: `nusty-windows-x86_64.zip`

### Install with Cargo

```bash
cargo install --git https://github.com/youngcoder45/Nusty
nusty
```

### Run Locally

Requirements: a Rust toolchain (Edition 2024, `rustc` / `cargo`).

```bash
git clone https://github.com/youngcoder45/Nusty
cd Nusty
cargo run
```

### Run Tests

```bash
cargo test
```

## Project Structure

- `src/main.rs` — native window entrypoint (`eframe::run_native`)
- `src/app.rs` — app state, global menu bar, toolbar, sidebar, palettes,
  settings/dialogs, shortcuts, undo/redo, autosave
- `src/editor.rs` — note panes: Document live editor, typed note views,
  Reading View, Markdown reading renderer, image loading
- `src/markdown.rs` — inline Markdown parser, line analysis, live preview
  layout
- `src/model.rs` — note types, note model, front matter, vault helpers,
  structured todo/roadmap/goal/journal/meeting bodies, wiki-links
- `src/storage.rs` — vault scanning, atomic file writes, trash, import,
  export, seeding
- `src/settings.rs` — settings model and `settings.json`
- `src/global_menu.rs` — menu model and DBus menu export for the desktop panel
- `src/style.rs` — color palette, fonts, egui theme

## License

Licensed under the [MIT License](LICENSE).
