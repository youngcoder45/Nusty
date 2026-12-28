# Markdown in Nusty

Nusty stores notes as blocks in `workspace.json`. Markdown is used for display,
import and export. It supports a documented subset of CommonMark plus common
Obsidian syntax. It is not a full CommonMark editor and it does not open an
Obsidian vault folder.

## Import and export format

Each exported page starts with YAML-style front matter:

```markdown
---
title: My Note
tags: [rust, notes]
aliases: [my note, project]
---

# My Note

Body text.
```

- `title` sets the page title. A leading `# Heading 1` is removed when it matches
  the title or when front matter has no title.
- `tags` sets page tags. Old exports with a leading `Tags: a, b` paragraph still
  import.
- `aliases` sets other page names. Wiki-links that use an alias resolve to the page.
- Export files are written to `<data dir>/exports/`. Duplicate titles get `-2`,
  `-3`, and so on. Names are capped at 80 characters and avoid Windows reserved
  names.

## Blocks

- Headings `#` to `######` (H1 to H6).
- Bulleted lists (`-`, `*`, `+`), numbered lists (`1.`, `1)`), and to-dos
  (`- [ ]`, `- [x]`).
- Nested lists use 2 spaces per level. In the editor, press `Tab` / `Shift+Tab`
  in a list or to-do item to indent or outdent it.
- Quotes: lines starting with `>`.
- Obsidian callouts: `> [!NOTE]`, `> [!WARNING] title`, and so on. The old
  `> **Label:** text` form still imports.
- Toggles: `<details><summary>title</summary>body</details>`.
- Code fences: 3 or more backticks or tildes, with a matching closing fence. A
  code block that contains ```` ``` ```` exports with a longer fence.
- Dividers: `---`, `***`, `___`.
- Paragraphs: consecutive lines. Paragraph lines that start with block syntax are
  escaped with `\` on export and restore as normal text.

## Inline syntax

- `**bold**`, `__bold__`
- `*italic*`, `_italic_`
- `~~strike~~`
- `` `code` `` and multi-backtick code spans
- `[label](https://example.com)` (balanced parentheses are allowed in the URL)
- `[[Page]]`, `[[Page|Alias]]`, `[[Page#Heading|Label]]`
- Backslash escapes such as `\*`

Only `http`, `https` and `mailto` links open from the app. Other link schemes
are blocked.

## Limits

- Multi-line paragraphs with a blank line inside become two paragraphs on import.
- Inline tags (`#tag`) inside text are not separate page tags. Use the page tags
  field or front matter.
- Embeds (`![[file]]`), images, tables, YAML types, math, Mermaid, footnotes and
  nested callouts are not supported.
- Tables and raw HTML are shown as plain text.
- Import files are limited to 5 MB.
- Search is case-insensitive and requires every word. Search does not match a
  code block's language name.
