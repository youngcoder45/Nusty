# Nusty

A fast, local-first, block-based note-taking desktop application built in Rust with `eframe` / `egui`.

## Features

- **Local-First Storage**: Notes are stored locally as JSON (`workspace.json` in your XDG data directory) with atomic writes and zero cloud latency.
- **Block-Based Editor**: Supports 12 block types — Text, Headings (`H1`–`H3`), Bulleted List, Numbered List, interactive To-Do checkboxes, Quote, Callout, Code Block (with language tag), collapsible Toggle, and Divider.
- **Slash Commands & Markdown Shortcuts**: Type `/` in a text block for the inline block picker, or use Markdown prefixes (`# `, `## `, `### `, `- `, `[] `, `> `, `---`, ```` ``` ````) to convert blocks automatically.
- **Drag-to-Reorder**: Hold and drag the 6-dot grip handle on any block to reorder it live.
- **Nested Pages & Favorites**: Organize pages in a collapsible hierarchy with sub-pages, pinned favorites, custom page icons, and tags.
- **Wiki-Links & Backlinks**: Link between pages with `[[Page Title]]` to see clickable outgoing links and automatic backlinks.
- **Split View & Command Palette**: Open two pages side by side (`Split`) or press `Ctrl+K` / `Cmd+K` to jump to or create any page.
- **Markdown Export**: Export any page to `.md` with one click.
- **Dark & Light Modes**: macOS-inspired dark and light themes with system font loading and smooth rounded surfaces.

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
