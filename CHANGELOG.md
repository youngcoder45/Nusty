# Release Notes

## Unreleased

### For Obsidian-style notes

- Export and import YAML front matter (`title`, `tags`, `aliases`). Old `Tags:` exports still import.
- Support H4–H6 headings, nested lists (indent field, `Tab` / `Shift+Tab`, indented Markdown) and Obsidian callouts (`> [!NOTE]`). The old callout syntax still imports.
- Wiki-link aliases and heading targets (`[[Page|Alias]]`, `[[Page#Heading]]`) work in display, links and backlinks. Renaming a page updates links across the workspace.
- Backlinks now ignore code blocks and inline code.
- Code fences accept 3+ backticks or tildes with matching length, so code that contains ```` ``` ```` round-trips.
- Search requires all words, skips code block language names, returns title/tag snippets and slices snippets safely for Unicode text.

### Safety and fixes

- `Enter` now splits the block at the cursor (also for lists and to-dos). Empty blocks still behave as before.
- Saving uses unique temp files, renames directly and syncs the parent folder on Unix. Save errors stay visible and retry with backoff instead of showing "Saving..." forever.
- A corrupt workspace now opens a recovery dialog instead of silently replacing the file on the first edit. Backup names are unique.
- Split view no longer puts the same page in both panes and salts widget IDs per pane.
- Exports avoid duplicate overwrites, cap file names at 80 characters and handle Windows reserved names. Import files are limited to 5 MB.
- Only `http`, `https` and `mailto` links open from the app.
- Old workspaces with missing fields or unknown block kinds load without failing; schema version and parent repair run on load.
- Font loading now looks in Linux, macOS and Windows font folders.
- Markdown and README claims now match the supported subset. See `docs/markdown.md`.

## v1.2.0

### New

- **Markdown import**: Drop `.md`, `.markdown` and `.txt` files on the window, use **Import Markdown...** in the sidebar menu, or paste Markdown text. Headings, lists, to-dos, quotes, callouts, code fences, toggles, dividers, tags and wiki-links become blocks.
- **Rendered Markdown while reading**: Blocks show formatted bold, italic, code, strike-through, links and wiki-links when you are not editing them. Click a block to edit its Markdown source. Click a wiki-link or link to open it.
- **Undo and redo**: `Ctrl+Z` and `Ctrl+Shift+Z` (or `Ctrl+Y`) cover text edits, block actions, page deletes and imports.
- **Copy Markdown** button for the open page, and **Export all pages** (`Ctrl+Shift+E`).
- **Command palette commands**: Type `>` in the palette to run commands. Arrow keys and `Enter` pick results.
- **Keyboard shortcut window**: Press `F1`.

### Improvements

- Autosave waits for a short pause instead of writing on every keystroke. Edits are also saved when the app closes.
- The open page, split view and secondary page are saved between sessions.
- Markdown shortcuts now accept `* `, `1. `, `- [ ] `, `- [x] ` and `***` as well as the old prefixes. To-do state is kept when a shortcut converts a paragraph.
- Search now looks in toggle bodies, callout labels and tags.
- Word count no longer counts a code block's language name.
- Markdown export now separates lists from surrounding blocks, quotes multi-line text correctly, handles code that contains backticks, and joins with the importer for lossless round-trips.
- A workspace file that fails to parse is now copied to a backup file instead of being silently overwritten. Saves flush to disk before the rename.
- The top bar search opens the command palette instead of typing into it twice.

## v1.1.0

### Improvements

- Fixed the sidebar page list. Page titles no longer overlap the action buttons, long titles are cut with `…`, and the collapse, delete, duplicate and add buttons are drawn as icons that work on all systems.
- Pressing `Ctrl+Enter` now adds the next line of the same block type. In a bulleted list, numbered list or to-do list it adds a new item of the same type. In other blocks it adds a normal paragraph.
- Pressing `Enter` in a list or to-do item also adds the next item of the same type. Pressing `Enter` in an empty item turns it back into a normal paragraph.
- Updated the welcome page text and the docs to match the new editing behavior.

### Downloads

- Linux: `nusty-linux.tar.gz`
- macOS (Apple Silicon): `nusty-macos.tar.gz`
- Windows: `nusty-windows-x86_64.zip`

## v1.0.0

- First stable release of Nusty.
- Local-first block-based notes app with 12 block types, slash commands, Markdown shortcuts, drag-to-reorder, nested pages, favorites, wiki-links, backlinks, split view, command palette, Markdown export, and dark and light themes.
- Added cross-platform release builds for Linux, macOS, and Windows.
