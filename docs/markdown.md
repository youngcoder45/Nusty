# Markdown in Nusty

Every note is one `.md` file in the vault folder. Document notes are plain
Markdown. Other note types use Markdown bodies plus a small YAML front matter
block. The vault folder can also be opened in Obsidian; Obsidian ignores the
`nusty-*` front matter keys.

## Files and front matter

A note starts with front matter only when it has extra data:

```markdown
---
nusty-type: todo
title: My Tasks
nusty-icon: "📌"
tags: [work, urgent]
aliases: [tasks, todo]
favorite: true
todo-style: numbers
goal-date: 2027-03-01
goal-progress: 40
meeting-date: 2026-12-30
attendees: [Ada, Linus]
---

- [ ] First item
- [x] Done item
```

- `nusty-type`: `document`, `todo`, `roadmap`, `scratchpad`, `goal`,
  `journal` or `meeting`. Missing means `document`.
- `title`: display title when it differs from the file name. The file name is
  the title otherwise.
- `nusty-icon`: custom icon.
- `tags`, `aliases`, `favorite`: sidebar, search and wiki-link data.
- `todo-style`: `dots`, `numbers` or `letters` (display style only; items stay
  `- [ ]` Markdown tasks so Obsidian reads them).
- `goal-date`, `goal-progress`: Goal fields.
- `meeting-date`, `attendees`: Meeting fields.

Document notes with no tags, aliases, favorite flag or custom icon have no
front matter at all.

## Document syntax (Live Preview)

The Document editor is one text buffer. Markdown markers stay in the text so
the cursor never moves, but markers of inactive markup are hidden:

- Headings `#` to `######` (H1 to H6), shown larger.
- `**bold**`, `__bold__`, `*italic*`, `_italic_`, `~~strike~~`.
- `` `inline code` `` and multi-backtick code spans.
- `[label](https://example.com)` and `[[Page]]`, `[[Page|Alias]]`,
  `[[Page#Heading|Label]]` (links are clickable in Reading View).
- Bullet lists (`-`, `*`, `+`) with a drawn bullet.
- Numbered lists (`1.`, `1)`).
- Task list items (`- [ ]`, `- [x]`) with a clickable checkbox drawn in the
  editor. Clicking toggles the item in the file.
- Quotes (`>`).
- Code fences: 3 or more backticks or tildes, with a matching closing fence.
  Fences are tracked so lines inside them are not parsed as headings or lists.
- Dividers: `---`, `***`, `___` (drawn as a line).
- Table rows (`| a | b |`) are shown in place; **Reading View** renders them as
  a real striped table.
- Images (`![alt](pics/a.png)`) are shown in **Reading View**. Local paths are
  resolved relative to the note's folder. Remote (`http`) images and embeds
  (`![[...]]`) are not loaded.
- Inline tags (`#tag`) inside text are plain text. Use the note tags field.

## Reading View (`Ctrl+Shift+R`)

Reading View renders the same Markdown with real widgets: heading sizes,
paragraph line wrapping with clickable links and wiki-links, code blocks in a
frame, blockquotes with an accent bar, task checkboxes (click to toggle),
bullets, numbered lists, tables, dividers and local images. Unsaved edits in
the editor are visible immediately when you switch.

## Other note types

- **Todo List**: `- [ ] text` / `- [x] text` lines. Empty list shows one empty
  item.
- **Roadmap**:

  ```markdown
  ## Now
  - Ship v2

  ## Next
  - Write docs

  ## Later
  - Mobile app
  ```

- **Scratchpad**: the file body is the plain text. No parsing.
- **Goal**:

  ```markdown
  ## Milestones
  - [ ] Step one

  ## Notes
  Free text
  ```

- **Journal**:

  ```markdown
  ## 2026-12-30
  Body for the day

  ## 2026-12-29
  Older entry
  ```

- **Meeting**:

  ```markdown
  ## Notes
  What was said

  ## Action items
  - [ ] Send notes
  ```

## Limits

- Math, Mermaid diagrams, footnotes, raw HTML, nested callouts and embeds are
  not supported.
- Tables are not editable as a grid in Live Preview; edit the pipe lines or
  use Reading View to read them.
- Remote images are shown as a text placeholder.
- Code fence lines remain visible in Live Preview; only Reading View draws
  them as a code block frame.
- Import files are limited to 5 MB.
- Search is case-insensitive and requires every word. A term that starts with
  `#` matches note tags. Search includes note text and ignores nothing except
  front matter.
- Only `http`, `https` and `mailto` links open from the app.
