use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockKind {
    Paragraph,
    Heading1,
    Heading2,
    Heading3,
    BulletedList,
    NumberedList,
    Todo,
    Quote,
    Callout,
    Code,
    Toggle,
    Divider,
}

impl BlockKind {
    pub const ALL: [Self; 12] = [
        Self::Paragraph,
        Self::Heading1,
        Self::Heading2,
        Self::Heading3,
        Self::BulletedList,
        Self::NumberedList,
        Self::Todo,
        Self::Quote,
        Self::Callout,
        Self::Code,
        Self::Toggle,
        Self::Divider,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Paragraph => "Text",
            Self::Heading1 => "Heading 1",
            Self::Heading2 => "Heading 2",
            Self::Heading3 => "Heading 3",
            Self::BulletedList => "Bulleted List",
            Self::NumberedList => "Numbered List",
            Self::Todo => "To-Do",
            Self::Quote => "Quote",
            Self::Callout => "Callout",
            Self::Code => "Code Block",
            Self::Toggle => "Toggle List",
            Self::Divider => "Divider",
        }
    }

    pub fn slash_cmd(self) -> &'static str {
        match self {
            Self::Paragraph => "/text",
            Self::Heading1 => "/h1",
            Self::Heading2 => "/h2",
            Self::Heading3 => "/h3",
            Self::BulletedList => "/bullet",
            Self::NumberedList => "/num",
            Self::Todo => "/todo",
            Self::Quote => "/quote",
            Self::Callout => "/callout",
            Self::Code => "/code",
            Self::Toggle => "/toggle",
            Self::Divider => "/divider",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub id: Uuid,
    pub kind: BlockKind,
    pub content: String,
    pub checked: bool,
    pub collapsed: bool,
    pub extra: String,
}

impl Block {
    pub fn new(kind: BlockKind, content: impl Into<String>) -> Self {
        let extra = match kind {
            BlockKind::Code => "rust".to_string(),
            BlockKind::Callout => "Note".to_string(),
            _ => String::new(),
        };
        Self {
            id: Uuid::new_v4(),
            kind,
            content: content.into(),
            checked: false,
            collapsed: false,
            extra,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
    pub title: String,
    pub icon: String,
    pub tags: Vec<String>,
    pub favorite: bool,
    pub blocks: Vec<Block>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Page {
    pub fn new(title: impl Into<String>, parent_id: Option<Uuid>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            parent_id,
            title: title.into(),
            icon: "📄".into(),
            tags: Vec::new(),
            favorite: false,
            blocks: vec![Block::new(BlockKind::Paragraph, "")],
            created_at: now,
            updated_at: now,
        }
    }

    pub fn word_count(&self) -> usize {
        let title_words = self.title.split_whitespace().count();
        let block_words: usize = self
            .blocks
            .iter()
            .map(|b| {
                let mut words = b.content.split_whitespace().count();
                // Toggle body and callout label are real text. A code block's
                // `extra` is only the language name, so do not count it.
                if matches!(b.kind, BlockKind::Toggle | BlockKind::Callout) {
                    words += b.extra.split_whitespace().count();
                }
                words
            })
            .sum();
        title_words + block_words
    }

    pub fn matches_query(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        self.title.to_lowercase().contains(&q)
            || self.tags.iter().any(|t| t.to_lowercase().contains(&q))
            || self.blocks.iter().any(|b| {
                b.content.to_lowercase().contains(&q) || b.extra.to_lowercase().contains(&q)
            })
    }

    pub fn wiki_links(&self) -> Vec<String> {
        let mut links = Vec::new();
        for block in &self.blocks {
            extract_wiki_links(&block.content, &mut links);
            if block.kind == BlockKind::Toggle {
                extract_wiki_links(&block.extra, &mut links);
            }
        }
        links
    }

    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        let title = single_line(&self.title);
        let title = if title.is_empty() { "Untitled" } else { &title };
        out.push_str(&format!("# {title}\n\n"));
        if !self.tags.is_empty() {
            out.push_str(&format!("Tags: {}\n\n", self.tags.join(", ")));
        }

        let mut num_counter = 0usize;
        let mut last_was_list = false;
        for block in &self.blocks {
            let list_like = matches!(
                block.kind,
                BlockKind::BulletedList | BlockKind::NumberedList | BlockKind::Todo
            );
            if block.kind == BlockKind::NumberedList {
                num_counter += 1;
            } else {
                num_counter = 0;
            }

            let piece = match block.kind {
                BlockKind::Paragraph => block.content.clone(),
                BlockKind::Heading1 => format!("# {}", single_line(&block.content)),
                BlockKind::Heading2 => format!("## {}", single_line(&block.content)),
                BlockKind::Heading3 => format!("### {}", single_line(&block.content)),
                BlockKind::BulletedList => indent_list_item(&block.content, "- "),
                BlockKind::NumberedList => {
                    indent_list_item(&block.content, &format!("{num_counter}. "))
                }
                BlockKind::Todo => {
                    let mark = if block.checked { "x" } else { " " };
                    indent_list_item(&block.content, &format!("- [{mark}] "))
                }
                BlockKind::Quote => quote_lines(&block.content),
                BlockKind::Callout => {
                    let label = if block.extra.trim().is_empty() {
                        "NOTE"
                    } else {
                        block.extra.trim()
                    };
                    let mut lines = block.content.lines();
                    let first = lines.next().unwrap_or("");
                    let mut text = format!("> **{label}:** {first}");
                    for line in lines {
                        text.push('\n');
                        if line.trim().is_empty() {
                            text.push('>');
                        } else {
                            text.push_str(&format!("> {line}"));
                        }
                    }
                    text
                }
                BlockKind::Code => {
                    let lang = block.extra.trim();
                    let longest_run = block
                        .content
                        .split(|c: char| c != '`')
                        .map(str::len)
                        .max()
                        .unwrap_or(0);
                    let fence = "`".repeat((longest_run + 1).max(3));
                    format!("{fence}{lang}\n{}\n{fence}", block.content)
                }
                BlockKind::Toggle => format!(
                    "<details>\n<summary>{}</summary>\n\n{}\n\n</details>",
                    single_line(&block.content),
                    block.extra.trim()
                ),
                BlockKind::Divider => "---".to_string(),
            };

            if !out.is_empty() && !out.ends_with("\n\n") {
                if list_like && last_was_list {
                    out.push('\n');
                } else {
                    out.push_str("\n\n");
                }
            }
            out.push_str(&piece);
            // Headings and paragraphs always end with a blank line after them.
            if !list_like {
                out.push_str("\n\n");
            }
            last_was_list = list_like;
        }
        // Normalize the end of the document to one trailing newline.
        while out.ends_with('\n') {
            out.pop();
        }
        out.push('\n');
        out
    }

    pub fn search_snippet(&self, query: &str) -> Option<String> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return None;
        }
        for block in &self.blocks {
            for text in [block.content.as_str(), block.extra.as_str()] {
                if let Some(snippet) = snippet_for(text, &q) {
                    return Some(snippet);
                }
            }
        }
        None
    }

    pub fn duplicate(&self) -> Page {
        let mut copy = self.clone();
        copy.id = Uuid::new_v4();
        copy.title = format!("{} copy", self.title);
        copy.favorite = false;
        let now = Utc::now();
        copy.created_at = now;
        copy.updated_at = now;
        for block in &mut copy.blocks {
            block.id = Uuid::new_v4();
        }
        copy
    }
}

fn single_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ").trim().to_string()
}

fn indent_list_item(content: &str, marker: &str) -> String {
    let pad = " ".repeat(marker.chars().count());
    let mut lines = content.lines();
    let first = lines.next().unwrap_or("");
    let mut out = format!("{marker}{first}");
    for line in lines {
        out.push('\n');
        if !line.is_empty() {
            out.push_str(&pad);
            out.push_str(line);
        }
    }
    out
}

fn quote_lines(content: &str) -> String {
    content
        .lines()
        .map(|line| {
            if line.trim().is_empty() {
                ">".to_string()
            } else {
                format!("> {line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn snippet_for(text: &str, q: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let lower = text.to_lowercase();
    let pos = lower.find(q)?;
    let char_start = lower[..pos].chars().count();
    let start = char_start.saturating_sub(24);
    let snippet: String = text.chars().skip(start).take(72).collect();
    let prefix = if start > 0 { "..." } else { "" };
    let suffix = if text.chars().count() > start + 72 {
        "..."
    } else {
        ""
    };
    Some(format!(
        "{prefix}{}{suffix}",
        snippet.replace(['\n', '\r'], " ")
    ))
}

fn extract_wiki_links(text: &str, out: &mut Vec<String>) {
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        let after_start = &rest[start + 2..];
        if let Some(end) = after_start.find("]]") {
            let target = after_start[..end].trim();
            if !target.is_empty() {
                out.push(target.to_string());
            }
            rest = &after_start[end + 2..];
        } else {
            break;
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
    pub pages: Vec<Page>,
    #[serde(default = "default_true")]
    pub dark_mode: bool,
    #[serde(default = "default_true")]
    pub sidebar_open: bool,
    #[serde(default)]
    pub active_page_id: Option<Uuid>,
    #[serde(default)]
    pub secondary_page_id: Option<Uuid>,
    #[serde(default)]
    pub split_view: bool,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            pages: Vec::new(),
            dark_mode: true,
            sidebar_open: true,
            active_page_id: None,
            secondary_page_id: None,
            split_view: false,
        }
    }
}

impl Workspace {
    pub fn find_page(&self, id: Uuid) -> Option<&Page> {
        self.pages.iter().find(|p| p.id == id)
    }

    pub fn find_page_mut(&mut self, id: Uuid) -> Option<&mut Page> {
        self.pages.iter_mut().find(|p| p.id == id)
    }

    pub fn find_by_title(&self, title: &str) -> Option<&Page> {
        let target = title.trim().to_lowercase();
        self.pages
            .iter()
            .find(|p| p.title.trim().to_lowercase() == target)
    }

    pub fn backlinks_for(&self, page_id: Uuid) -> Vec<(Uuid, String)> {
        let Some(target) = self.find_page(page_id) else {
            return Vec::new();
        };
        let needle = target.title.trim().to_lowercase();
        if needle.is_empty() {
            return Vec::new();
        }

        self.pages
            .iter()
            .filter(|p| p.id != page_id)
            .filter(|p| p.wiki_links().iter().any(|l| l.to_lowercase() == needle))
            .map(|p| (p.id, p.title.clone()))
            .collect()
    }

    pub fn seed_welcome_workspace() -> Self {
        let mut welcome = Page::new("Welcome to Nusty", None);
        welcome.icon = "🚀".into();
        welcome.favorite = true;
        welcome.tags = vec!["guide".into(), "workspace".into()];
        welcome.blocks = vec![
            {
                let mut callout = Block::new(
                    BlockKind::Callout,
                    "Nusty is a fast, local-first, block-based workspace built in Rust. Everything is stored locally on your machine with instant search and zero cloud lag.",
                );
                callout.extra = "Welcome".into();
                callout
            },
            Block::new(BlockKind::Heading2, "Quick Shortcuts"),
            Block::new(
                BlockKind::BulletedList,
                "Type / at the start of any block (or click +) to open the Slash Command menu.",
            ),
            Block::new(
                BlockKind::BulletedList,
                "Type Markdown prefixes like # , ## , - , [] , > , --- , or ``` to auto-convert blocks.",
            ),
            Block::new(
                BlockKind::BulletedList,
                "Link pages with [[Project Roadmap]] or [[Daily Scratchpad]] to build automatic Backlinks.",
            ),
            Block::new(
                BlockKind::BulletedList,
                "Press Ctrl+K (Cmd+K on macOS) to open the Command Palette. It searches page titles, tags, and note text.",
            ),
            Block::new(
                BlockKind::BulletedList,
                "Press Enter to add the next item in a list or to-do. Press Ctrl+Enter to add the next line of the same type. Press Backspace in an empty block to remove it.",
            ),
            Block::new(
                BlockKind::BulletedList,
                "Shortcuts: Ctrl+N new page, Ctrl+S save, Ctrl+E export Markdown, Ctrl+B toggle sidebar, Ctrl+Shift+D switch theme.",
            ),
            Block::new(BlockKind::Divider, ""),
            Block::new(BlockKind::Heading2, "Interactive Blocks"),
            {
                let mut t = Block::new(BlockKind::Todo, "Try checking off this task");
                t.checked = false;
                t
            },
            {
                let mut tog = Block::new(
                    BlockKind::Toggle,
                    "Click to expand hidden architecture notes",
                );
                tog.extra = "Each page is a tree of typed blocks serialized to JSON, with one-click Markdown export.".into();
                tog
            },
        ];

        let mut roadmap = Page::new("Project Roadmap", Some(welcome.id));
        roadmap.icon = "🗺️".into();
        roadmap.favorite = true;
        roadmap.tags = vec!["roadmap".into(), "rust".into()];
        roadmap.blocks = vec![
            Block::new(BlockKind::Heading1, "Q1 Milestones"),
            Block::new(BlockKind::Todo, "Block-based editor with slash commands"),
            Block::new(BlockKind::Todo, "Nested page tree & favorites"),
            Block::new(BlockKind::Todo, "Wiki-links and automatic backlinks"),
            Block::new(BlockKind::Heading2, "Sample Rust Snippet"),
            {
                let mut code = Block::new(
                    BlockKind::Code,
                    "fn main() {\n    println!(\"Local-first notes in Rust!\");\n}",
                );
                code.extra = "rust".into();
                code
            },
            Block::new(
                BlockKind::Paragraph,
                "See [[Welcome to Nusty]] for keyboard shortcuts.",
            ),
        ];

        let mut scratch = Page::new("Daily Scratchpad", None);
        scratch.icon = "📝".into();
        scratch.tags = vec!["daily".into()];
        scratch.blocks = vec![
            Block::new(
                BlockKind::Quote,
                "Simplicity is prerequisite for reliability. — Edsger W. Dijkstra",
            ),
            Block::new(
                BlockKind::Paragraph,
                "Drafting ideas for [[Project Roadmap]] and reviewing [[Welcome to Nusty]].",
            ),
            Block::new(BlockKind::NumberedList, "Capture raw thoughts quickly"),
            Block::new(BlockKind::NumberedList, "Organize into nested sub-pages"),
            Block::new(
                BlockKind::NumberedList,
                "Export to Markdown whenever needed",
            ),
        ];

        let mut ws = Self {
            pages: vec![welcome, roadmap, scratch],
            dark_mode: true,
            sidebar_open: true,
            active_page_id: None,
            secondary_page_id: None,
            split_view: false,
        };
        ws.active_page_id = ws.pages.first().map(|p| p.id);
        ws
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wiki_links_and_backlinks_work() {
        let ws = Workspace::seed_welcome_workspace();
        let welcome_id = ws.pages[0].id;
        let backlinks = ws.backlinks_for(welcome_id);
        assert_eq!(backlinks.len(), 2);
    }

    #[test]
    fn duplicate_page_gets_new_ids() {
        let ws = Workspace::seed_welcome_workspace();
        let original = &ws.pages[0];
        let copy = original.duplicate();
        assert_ne!(copy.id, original.id);
        assert_eq!(copy.title, format!("{} copy", original.title));
        assert_eq!(copy.blocks.len(), original.blocks.len());
        assert!(
            copy.blocks
                .iter()
                .all(|b| original.blocks.iter().all(|o| o.id != b.id))
        );
    }

    #[test]
    fn search_snippet_finds_block_text() {
        let ws = Workspace::seed_welcome_workspace();
        let snippet = ws.pages[0].search_snippet("local-first").expect("snippet");
        assert!(snippet.to_lowercase().contains("local-first"));
        assert!(ws.pages[0].search_snippet("no-such-word").is_none());
    }

    #[test]
    fn markdown_export_includes_title_and_blocks() {
        let ws = Workspace::seed_welcome_workspace();
        let md = ws.pages[1].to_markdown();
        assert!(md.contains("# Project Roadmap"));
        assert!(md.contains("```rust"));
        assert!(md.contains("- [ ] Block-based editor with slash commands"));
    }

    #[test]
    fn markdown_export_separates_lists_from_other_blocks() {
        let mut page = Page::new("Lists", None);
        page.blocks = vec![
            Block::new(BlockKind::Paragraph, "Intro"),
            Block::new(BlockKind::BulletedList, "one"),
            Block::new(BlockKind::BulletedList, "two"),
            Block::new(BlockKind::Paragraph, "After"),
            Block::new(BlockKind::NumberedList, "first"),
            Block::new(BlockKind::NumberedList, "second"),
        ];
        let md = page.to_markdown();
        assert!(md.contains("Intro\n\n- one\n- two\n\nAfter\n\n1. first\n2. second\n"));
        assert!(md.ends_with("2. second\n"));
        assert!(!md.ends_with("\n\n"));
    }

    #[test]
    fn markdown_export_round_trips_through_importer() {
        let ws = Workspace::seed_welcome_workspace();
        for page in &ws.pages {
            let md = page.to_markdown();
            let parsed = crate::markdown::markdown_to_page(Some(&page.title), &md);
            assert_eq!(parsed.title, page.title);
            assert_eq!(parsed.tags, page.tags);
            assert_eq!(parsed.blocks.len(), page.blocks.len(), "page {}", page.title);
            for (a, b) in parsed.blocks.iter().zip(page.blocks.iter()) {
                assert_eq!(a.kind, b.kind, "page {}", page.title);
                assert_eq!(a.content, b.content, "page {}", page.title);
                assert_eq!(a.checked, b.checked, "page {}", page.title);
                assert_eq!(a.extra, b.extra, "page {}", page.title);
            }
        }
    }

    #[test]
    fn markdown_export_uses_long_fence_when_code_has_backticks() {
        let mut page = Page::new("Code", None);
        let mut code = Block::new(BlockKind::Code, "```\ninner\n```");
        code.extra = "md".into();
        page.blocks = vec![code];
        let md = page.to_markdown();
        assert!(md.contains("````md\n```\ninner\n```\n````"));
    }

    #[test]
    fn markdown_export_handles_empty_page_and_callout_lines() {
        let mut page = Page::new("", None);
        page.blocks = vec![
            Block::new(BlockKind::Callout, "first line\nsecond line"),
            Block::new(BlockKind::Paragraph, ""),
        ];
        let md = page.to_markdown();
        assert!(md.starts_with("# Untitled\n\n"));
        assert!(md.contains("> **Note:** first line\n> second line"));
        assert!(md.ends_with('\n'));
    }

    #[test]
    fn export_search_snippet_handles_unicode() {
        let mut page = Page::new("Unicode", None);
        page.blocks = vec![Block::new(BlockKind::Paragraph, "日本語のテキストと search term です")];
        let snippet = page.search_snippet("SEARCH").expect("snippet");
        assert!(snippet.contains("search"));
    }

    #[test]
    fn markdown_export_prefixes_every_quote_line() {
        let mut page = Page::new("Quote", None);
        page.blocks = vec![Block::new(BlockKind::Quote, "line one\nline two")];
        let md = page.to_markdown();
        assert!(md.contains("> line one\n> line two"));
    }

    #[test]
    fn search_matches_extra_text_and_titles() {
        let ws = Workspace::seed_welcome_workspace();
        assert!(ws.pages[0].matches_query("LocAl-FiRsT"));
        assert!(ws.pages[0].matches_query("guide"));
        let toggle_text = ws.pages[0]
            .search_snippet("serialized to JSON")
            .expect("toggle body snippet");
        assert!(toggle_text.contains("serialized to JSON"));
    }

    #[test]
    fn word_count_ignores_code_language_name() {
        let mut page = Page::new("", None);
        let mut code = Block::new(BlockKind::Code, "let x = 1;");
        code.extra = "rust".into();
        page.blocks = vec![code];
        assert_eq!(page.word_count(), 4);
    }
}
