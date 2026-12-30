# Future ideas

Things that are not done yet, or that were cut from the 2.0 redesign on
purpose. Add new ideas at the bottom.

## Editor and Markdown

- Hide code fence lines and syntax markers on the active line only, closer to
  Obsidian's live preview.
- Render images inline in Live Preview (not only in Reading View).
- Editable tables in Live Preview or Reading View (add rows/columns, tab
  between cells).
- Obsidian extras: math, Mermaid diagrams, footnotes, nested callouts,
  transclusion embeds (`![[Note]]`), callout rendering.
- Remote images (`https://...`) in Reading View, with a cache.
- Paste image from clipboard into the vault and insert `![](path)`.
- Spellcheck (system dictionaries) and autocorrect.
- Search and replace inside a note, jump to heading, outline panel.
- Drag to reorder Todo items and Roadmap cards; drag cards between columns.
- Todo due dates, priority, filters and recurring tasks.
- Goal check-in history chart; Journal calendar picker; Meeting templates.
- Per-type templates and user-defined note types.
- Selection-aware formatting shortcuts (Ctrl+B bold, etc.).
- Tab / Shift+Tab indent and outdent in Markdown lists.
- Autocomplete for `[[` wiki-links.

## Global menu and desktop

- Native Wayland global menu for KDE Plasma. Today the panel menu works by
  starting Nusty through XWayland (the DBus registration needs an X11 window
  id). A native Wayland path would avoid XWayland.
- macOS native menu bar and Windows native menu integration.
- Move menu items into the desktop panel when the title bar is disabled (asking
  the window manager for server-side decorations off), so KDE's Global Menu
  works on Wayland too where supported.
- Per-menu keyboard accelerators shown inside the DBus menu (for example
  `_File`), and dynamic enable/disable (Delete/Duplicate with no note open).
- Recent files list and "Open vault" switcher.

## Files and vault

- File watcher: reload notes changed by Obsidian or an editor outside Nusty.
- Multiple vaults with a quick switcher; remember last vault.
- Optional "make this folder an Obsidian vault" helper (`.obsidian/`).
- In-app restore from `.trash` with a trash panel.
- Conflict handling when the same note changed on disk.
- Git auto-commit / backup option.
- Per-folder settings (templates, default note type).

## Settings and UI

- Custom accent themes and CSS-like snippets; import/export settings.
- Keyboard shortcut remapping.
- Optional compact icon toolbar and a title-bar-only mode (server-side
  decorations off) for tiling window managers.
- Sidebar resize by dragging the edge (currently set in Settings).
- Inline tag add/remove chips in the note header (currently in details modal).
- Command palette: fuzzy matching, recent commands, pinned notes.
- Graph view of wiki-links.
- Plugin API for custom note types and exporters.
- Color emoji font support and bundled icon set for consistent glyphs on all
  platforms.

## Platform and testing

- Golden screenshot tests for each note type and dialog.
- Integration tests for the note picker, settings persistence and DBus menu
  clicks.
- Wayland smoke test in CI.
