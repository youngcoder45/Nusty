# Release Notes

## v2.0.0

### Modern redesign

- Notes are now an Obsidian-style vault: every note is one `.md` file in the vault folder (default `<data dir>/vault`, changeable in Settings → Files). Subfolders group notes; YAML front matter stores extra data. Old block-based `workspace.json` notes are no longer read.
- Removed the old block editor, block toolbar and slash-block picker.
- **Note types**: Document, Todo List, Roadmap, Scratchpad, Goal, Journal and Meeting. The sidebar **+** button opens a full-size note type picker with cards and search; the note is created at once. The type can be changed later from the note's ••• menu.
  - Document: single-buffer live-preview Markdown editor (headings, bold/italic/strike/code, links, wiki-links, quotes, lists, task checkboxes drawn in place with click-to-toggle, dividers, code fences). Reading View renders images, tables, code blocks and clickable links.
  - Todo List: checkboxes with Dots / Numbers / Letters bullet styles.
  - Roadmap: Now / Next / Later card board with move, add and remove.
  - Scratchpad: plain monospaced text, no title and no formatting.
  - Goal: target date, progress slider, milestones and notes.
  - Journal: dated entries with a today button.
  - Meeting: date, attendees, notes and action items.
- **Global menu**: File, View and Tools menus. Export as Markdown (current/all) is in Tools; file operations are in File; view options are in View; Appearance, Preferences and Menu & Toolbar are in Tools.
- **Desktop panel menu**: Settings → Menu & Toolbar → Global menu → System panel exports a DBusMenu and registers the window with `com.canonical.AppMenu.Registrar`, so the KDE Plasma Global Menu applet can show File/View/Tools (X11; falls back to the in-window menu when unavailable).
- **Toolbar**: optional (Settings → Menu & Toolbar): Sidebar, New, Search, Export, Split, Theme, Settings buttons next to the menu.
- **Settings dialog**: large modal with Appearance, Editor, Notes, Files, Menu & Toolbar, Shortcuts and About sections, plus reset to defaults. Stored in a separate `settings.json`.
- Kept features: split view, wiki-links and backlinks, command palette, sidebar tree, favorites, tags, Markdown import (menu, modal, drag-and-drop), Markdown export, copy Markdown, undo/redo, autosave, atomic writes, deleted notes moved to `.trash`, recovery from unreadable files, light/dark theme.
- New shortcuts: `Ctrl+,` settings, `Ctrl+Shift+R` reading view, `Ctrl+Shift+F` focus mode, zoom, `Ctrl+Alt+N` note picker.
- Added `docs/future.md` for planned work.

### Panel menu fix and UI polish

- KDE panel global menu now works on Wayland sessions too: with **System panel** selected, Nusty starts through XWayland to get an X11 window id and register with the panel. If the app is already open in native Wayland mode, Settings → Menu & Toolbar shows a **Restart Nusty in X11 mode** button. Without an X display the menu stays in the window.
- Redesigned Settings dialog: centered modal with a side navigation rail, section header and short description, grouped cards, pill selectors for theme and menu placement, accent swatches, stat cards, key-cap shortcut list, and Reset / Done footer buttons.
- Redesigned command palette: centered dialog with a large search field, result rows with accent bar and tint for the selected item, right-aligned type/path hints, snippets, a centered empty state and a footer hint line.
- Redesigned new-note picker: centered dialog with header, search field, icon cards with accent tint and border for the selected type, hover states, and a footer hint line.
- Both palettes now shrink to their content and close on backdrop click.
- Fixed live preview list markers: bullets and task checkboxes now sit in the reserved marker space before the text instead of drawing over the first letters.

### New look

- New dark navy palette (sidebar `#131522`, canvas `#0F111C`, cards `#1B1F30`) with a teal accent (`#2DD4BF`) as the default. Teal is now the first accent swatch in Settings → Appearance. Existing `settings.json` files keep their saved accent. Light mode uses matching cool grey tones.
- Top bar: File / View / Tools on the left, centered rounded **Find a note...** search pill with a `Ctrl K` key cap (opens the command palette), and a sidebar toggle icon on the right. The status text moved out of the top bar.
- Sidebar: **My notebook** header with a book icon and a `+` new note button, filter chip when a tag filter is active, **FAVORITES**, **TAGS** pills, and a **PAGES** section with a `+ Folder` action. Note and folder rows are full-width rounded rows with hover, an accent bar and tint for the active note. The sidebar search box was removed; the top search pill / command palette handles search, and tag clicks filter with a clearable chip.
- Note pane: breadcrumb (`My notebook / folder or type`), large bold editable title, rounded tag pills, hairline divider. Word count moved to the bottom status bar; links and backlinks stay under the note.
- New bottom status bar: green dot with **Saved locally** (hover shows the last status message), **Saving…** while edits are pending, and **Markdown** plus word count on the right.

## v1.3.0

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
