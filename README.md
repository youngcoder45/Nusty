# Nusty

A fast, local-first, block-based note-taking desktop application built in Rust with `eframe` / `egui`.

## Features

![Interface Overview](Screenshots/Interface.png)

The application provides a clean, modern interface designed for efficient note management:

- **Local-First Storage**: Notes are stored locally as JSON (`workspace.json` in your XDG data directory) with atomic, synced writes and zero cloud latency. Autosave keeps your work safe, and a broken file is backed up instead of being overwritten.
- **Block-Based Editor**: Supports 12 block types — Text, Headings (`H1`–`H3`), Bulleted List, Numbered List, interactive To-Do checkboxes, Quote, Callout, Code Block (with language tag), collapsible Toggle, and Divider.
- **Markdown Support**: Blocks render Markdown while you are not editing them (`**bold**`, `*italic*`, `` `code` ``, `~~strike~~`, `[links](https://example.com)`, `[[Wiki Links]]`). Click a block to edit its Markdown source, and click outside it to see the rendered text again.
- **Markdown Import**: Import `.md`, `.markdown` and `.txt` files by dropping them on the window, from the sidebar menu (**Import Markdown...**), or by pasting Markdown text. Bullet lists, numbered lists, to-dos, headings, quotes, callouts, code fences, toggles, dividers, tags and wiki-links all import into blocks. Export and import round-trip without data loss.
- **Slash Commands & Markdown Shortcuts**: Type `/` in a text block for the inline block picker, or use Markdown prefixes (`# `, `## `, `### `, `- `, `* `, `1. `, `[] `, `[x] `, `> `, `---`, ````` ``` ````) to convert blocks automatically.
- **Fast Block Editing**: Press `Enter` to add the next item in a list or to-do (or a new block below in other blocks). Press `Ctrl+Enter` / `Cmd+Enter` to add the next line of the same block type. Press `Backspace` in an empty block to remove it.
- **Undo & Redo**: `Ctrl+Z` undoes text edits, block changes, page edits, deletes and imports. `Ctrl+Shift+Z` or `Ctrl+Y` redoes them.
- **Drag-to-Reorder**: Hold and drag the 6-dot grip handle on any block to reorder it live.
- **Nested Pages & Favorites**: Organize pages in a collapsible hierarchy with sub-pages, duplicate pages, pinned favorites, custom page icons, and tags.
- **Wiki-Links & Backlinks**: Link between pages with `[[Page Title]]`. Rendered blocks make links clickable, and the footer shows clickable outgoing links and automatic backlinks. Clicking a missing link creates that page.
- **Split View & Command Palette**

![Split View](Screenshots/SplitView.png)

Open two pages side by side (`Split`) or press `Ctrl+K` / `Ctrl+F` to search page titles, tags and note text, jump to a page, create a page, or run commands (`> ` for commands). Use the arrow keys and `Enter` to pick a result.

- **Markdown Export**: Export any page to `.md` with one click or `Ctrl+E`, copy a page as Markdown with **Copy Markdown**, or export all pages with `Ctrl+Shift+E`.
- **Dark & Light Modes**: Dark and light themes are saved between sessions, along with sidebar state, the open page and split view.
- **Shortcut List**: Press `F1` to see all keyboard shortcuts inside the app.

### Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Command palette or search | `Ctrl+K` / `Ctrl+F` |
| New page | `Ctrl+N` / `Cmd+N` |
| Save workspace | `Ctrl+S` / `Cmd+S` |
| Export page to Markdown | `Ctrl+E` / `Cmd+E` |
| Export all pages to Markdown | `Ctrl+Shift+E` |
| Toggle sidebar | `Ctrl+B` / `Cmd+B` |
| Switch light or dark theme | `Ctrl+Shift+D` / `Cmd+Shift+D` |
| Undo | `Ctrl+Z` / `Cmd+Z` |
| Redo | `Ctrl+Shift+Z` or `Ctrl+Y` |
| Show keyboard shortcuts | `F1` |
| Next item in a list or to-do | `Enter` |
| New line of the same block type | `Ctrl+Enter` / `Cmd+Enter` |
| Remove an empty block | `Backspace` |
| Edit a block source | Click the block |
| Render a block | Click outside the block |

## Installation

### Prebuilt binaries (GitHub Releases)

Download the archive for your platform from the [latest release](https://github.com/youngcoder45/Nusty/releases/latest):

- Linux x86_64: `nusty-linux.tar.gz`
- macOS (Apple Silicon): `nusty-macos.tar.gz`
- Windows x86_64: `nusty-windows-x86_64.zip`

On Linux and macOS:
```bash
tar -xzf nusty-<platform>.tar.gz
chmod +x nusty
./nusty
```

On Windows, extract `nusty-windows-x86_64.zip` and run `nusty.exe`.

The app stores your workspace in the standard user data directory, so it runs from any folder.

Release notes for each version are in [CHANGELOG.md](CHANGELOG.md).

### Install with Cargo
```bash
cargo install --git https://github.com/youngcoder45/Nusty
nusty
```

## Getting Started

### Prerequisites

- Rust toolchain (Edition 2024, `rustc` / `cargo`)

### Run Locally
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

- `src/main.rs` — Native window entrypoint (`eframe::run_native`)
- `src/app.rs` — Workspace UI, block editor, Markdown rendering, drag-and-drop, split view, command palette, undo/redo, and import dialog
- `src/markdown.rs` — Markdown to blocks parser, inline Markdown parser, and Markdown block shortcuts
- `src/model.rs` — `Workspace`, `Page`, `Block`, `BlockKind`, search, wiki-link parsing, and Markdown export
- `src/storage.rs` — Atomic JSON persistence and `.md` file export
- `src/style.rs` — Dark/Light color palette, font loading, and `egui` visual styling

## License

Licensed under the [MIT License](LICENSE).
