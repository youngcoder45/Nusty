# Nusty

A fast, local-first, block-based note-taking desktop application built in Rust with `eframe` / `egui`.

## Features

![Interface Overview](Screenshots/Interface.png)

The application provides a clean, modern interface designed for efficient note management:

- **Local-First Storage**: Notes are stored locally as JSON (`workspace.json` in your XDG data directory) with atomic writes and zero cloud latency.
- **Block-Based Editor**: Supports 12 block types — Text, Headings (`H1`–`H3`), Bulleted List, Numbered List, interactive To-Do checkboxes, Quote, Callout, Code Block (with language tag), collapsible Toggle, and Divider.
- **Slash Commands & Markdown Shortcuts**: Type `/` in a text block for the inline block picker, or use Markdown prefixes (`# `, `## `, `### `, `- `, `[] `, `> `, `---`, ```` ``` ````) to convert blocks automatically.
- **Fast Block Editing**: Press `Enter` to add the next item in a list or to-do (or a new block below in other blocks). Press `Ctrl+Enter` / `Cmd+Enter` to add the next line of the same block type. Press `Backspace` in an empty block to remove it.
- **Drag-to-Reorder**: Hold and drag the 6-dot grip handle on any block to reorder it live.
- **Nested Pages & Favorites**: Organize pages in a collapsible hierarchy with sub-pages, duplicate pages, pinned favorites, custom page icons, and tags.
- **Wiki-Links & Backlinks**: Link between pages with `[[Page Title]]` to see clickable outgoing links and automatic backlinks.
- **Split View & Command Palette**



Open two pages side by side (`Split`) or press `Ctrl+K` / `Cmd+K` to jump to or create any page, or search page text.**



Open two pages side by side (`Split`) or press `Ctrl+K` / `Cmd+K` to jump to or create any page, or search page text.




- **Markdown Export**: Export any page to `.md` with one click or `Ctrl+E`.
- **Dark & Light Modes**: Dark and light themes are saved between sessions, along with sidebar state.

### Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Command palette | `Ctrl+K` / `Cmd+K` |
| New page | `Ctrl+N` / `Cmd+N` |
| Save workspace | `Ctrl+S` / `Cmd+S` |
| Export page to Markdown | `Ctrl+E` / `Cmd+E` |
| Toggle sidebar | `Ctrl+B` / `Cmd+B` |
| Switch light or dark theme | `Ctrl+Shift+D` / `Cmd+Shift+D` |
| Next item in a list or to-do | `Enter` |
| New line of the same block type | `Ctrl+Enter` / `Cmd+Enter` |
| Remove an empty block | `Backspace` |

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
- `src/app.rs` — Workspace UI, block editor, drag-and-drop, split view, and command palette
- `src/model.rs` — `Workspace`, `Page`, `Block`, `BlockKind`, wiki-link parsing, and Markdown export
- `src/storage.rs` — Atomic JSON persistence and `.md` file export
- `src/style.rs` — Dark/Light color palette, font loading, and `egui` visual styling

## License

Licensed under the [MIT License](LICENSE).
