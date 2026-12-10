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
            .map(|b| b.content.split_whitespace().count() + b.extra.split_whitespace().count())
            .sum();
        title_words + block_words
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
        out.push_str(&format!("# {}\n\n", self.title));
        if !self.tags.is_empty() {
            out.push_str(&format!("Tags: {}\n\n", self.tags.join(", ")));
        }

        let mut num_counter = 0usize;
        for block in &self.blocks {
            if block.kind != BlockKind::NumberedList {
                num_counter = 0;
            }
            match block.kind {
                BlockKind::Paragraph => out.push_str(&format!("{}\n\n", block.content)),
                BlockKind::Heading1 => out.push_str(&format!("# {}\n\n", block.content)),
                BlockKind::Heading2 => out.push_str(&format!("## {}\n\n", block.content)),
                BlockKind::Heading3 => out.push_str(&format!("### {}\n\n", block.content)),
                BlockKind::BulletedList => out.push_str(&format!("- {}\n", block.content)),
                BlockKind::NumberedList => {
                    num_counter += 1;
                    out.push_str(&format!("{num_counter}. {}\n", block.content));
                }
                BlockKind::Todo => {
                    let mark = if block.checked { "x" } else { " " };
                    out.push_str(&format!("- [{mark}] {}\n", block.content));
                }
                BlockKind::Quote => out.push_str(&format!("> {}\n\n", block.content)),
                BlockKind::Callout => {
                    let label = if block.extra.trim().is_empty() {
                        "NOTE"
                    } else {
                        block.extra.trim()
                    };
                    out.push_str(&format!("> **{label}:** {}\n\n", block.content));
                }
                BlockKind::Code => {
                    let lang = block.extra.trim();
                    out.push_str(&format!("```{lang}\n{}\n```\n\n", block.content));
                }
                BlockKind::Toggle => {
                    out.push_str(&format!(
                        "<details>\n<summary>{}</summary>\n\n{}\n\n</details>\n\n",
                        block.content, block.extra
                    ));
                }
                BlockKind::Divider => out.push_str("---\n\n"),
            }
        }
        out
    }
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

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Workspace {
    pub pages: Vec<Page>,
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
        self.pages.iter().find(|p| p.title.trim().to_lowercase() == target)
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
        let mut welcome = Page::new("Welcome to notes-rs", None);
        welcome.icon = "🚀".into();
        welcome.favorite = true;
        welcome.tags = vec!["guide".into(), "workspace".into()];
        welcome.blocks = vec![
            Block::new(
                BlockKind::Callout,
                "A fast, local-first, block-based workspace built in Rust. Everything is stored locally on your machine with instant search and zero cloud lag.",
            ),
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
                "Press Ctrl+K anytime to open the Command Palette and jump between pages.",
            ),
            Block::new(BlockKind::Divider, ""),
            Block::new(BlockKind::Heading2, "Interactive Blocks"),
            {
                let mut t = Block::new(BlockKind::Todo, "Try checking off this task");
                t.checked = false;
                t
            },
            {
                let mut tog = Block::new(BlockKind::Toggle, "Click to expand hidden architecture notes");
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
                "See [[Welcome to notes-rs]] for keyboard shortcuts.",
            ),
        ];

        let mut scratch = Page::new("Daily Scratchpad", None);
        scratch.icon = "📝".into();
        scratch.tags = vec!["daily".into()];
        scratch.blocks = vec![
            Block::new(BlockKind::Quote, "Simplicity is prerequisite for reliability. — Edsger W. Dijkstra"),
            Block::new(
                BlockKind::Paragraph,
                "Drafting ideas for [[Project Roadmap]] and reviewing [[Welcome to notes-rs]].",
            ),
            Block::new(BlockKind::NumberedList, "Capture raw thoughts quickly"),
            Block::new(BlockKind::NumberedList, "Organize into nested sub-pages"),
            Block::new(BlockKind::NumberedList, "Export to Markdown whenever needed"),
        ];

        Self {
            pages: vec![welcome, roadmap, scratch],
        }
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
    fn markdown_export_includes_title_and_blocks() {
        let ws = Workspace::seed_welcome_workspace();
        let md = ws.pages[1].to_markdown();
        assert!(md.contains("# Project Roadmap"));
        assert!(md.contains("```rust"));
        assert!(md.contains("- [ ] Block-based editor with slash commands"));
    }
}
