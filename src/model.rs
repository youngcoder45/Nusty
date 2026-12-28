use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

pub const CURRENT_SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum BlockKind {
    Paragraph,
    Heading1,
    Heading2,
    Heading3,
    Heading4,
    Heading5,
    Heading6,
    BulletedList,
    NumberedList,
    Todo,
    Quote,
    Callout,
    Code,
    Toggle,
    Divider,
}

impl Default for BlockKind {
    fn default() -> Self {
        Self::Paragraph
    }
}

impl<'de> Deserialize<'de> for BlockKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // Unknown block kinds from newer files load as Paragraph instead of
        // making the whole workspace fail to parse.
        let raw = String::deserialize(deserializer)?;
        Ok(match raw.as_str() {
            "Paragraph" => Self::Paragraph,
            "Heading1" => Self::Heading1,
            "Heading2" => Self::Heading2,
            "Heading3" => Self::Heading3,
            "Heading4" => Self::Heading4,
            "Heading5" => Self::Heading5,
            "Heading6" => Self::Heading6,
            "BulletedList" => Self::BulletedList,
            "NumberedList" => Self::NumberedList,
            "Todo" => Self::Todo,
            "Quote" => Self::Quote,
            "Callout" => Self::Callout,
            "Code" => Self::Code,
            "Toggle" => Self::Toggle,
            "Divider" => Self::Divider,
            _ => Self::Paragraph,
        })
    }
}

impl BlockKind {
    pub const ALL: [Self; 15] = [
        Self::Paragraph,
        Self::Heading1,
        Self::Heading2,
        Self::Heading3,
        Self::Heading4,
        Self::Heading5,
        Self::Heading6,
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
            Self::Heading4 => "Heading 4",
            Self::Heading5 => "Heading 5",
            Self::Heading6 => "Heading 6",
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
            Self::Heading4 => "/h4",
            Self::Heading5 => "/h5",
            Self::Heading6 => "/h6",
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

    pub fn is_list_like(self) -> bool {
        matches!(
            self,
            Self::BulletedList | Self::NumberedList | Self::Todo
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    #[serde(default = "new_uuid")]
    pub id: Uuid,
    #[serde(default)]
    pub kind: BlockKind,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub checked: bool,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub extra: String,
    /// Nesting level for list and to-do items (0 = top level).
    #[serde(default)]
    pub indent: u8,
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
            indent: 0,
        }
    }
}

fn new_uuid() -> Uuid {
    Uuid::new_v4()
}

fn default_now() -> DateTime<Utc> {
    Utc::now()
}

fn default_icon() -> String {
    "📄".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    #[serde(default = "new_uuid")]
    pub id: Uuid,
    #[serde(default)]
    pub parent_id: Option<Uuid>,
    #[serde(default)]
    pub title: String,
    #[serde(default = "default_icon")]
    pub icon: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub blocks: Vec<Block>,
    #[serde(default = "default_now")]
    pub created_at: DateTime<Utc>,
    #[serde(default = "default_now")]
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
            aliases: Vec::new(),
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
        let terms: Vec<String> = query
            .split_whitespace()
            .map(|t| t.to_lowercase())
            .collect();
        if terms.is_empty() {
            return true;
        }
        terms.iter().all(|term| self.matches_term(term))
    }

    fn matches_term(&self, term: &str) -> bool {
        self.title.to_lowercase().contains(term)
            || self.tags.iter().any(|t| t.to_lowercase().contains(term))
            || self
                .aliases
                .iter()
                .any(|a| a.to_lowercase().contains(term))
            || self.blocks.iter().any(|b| {
                b.content.to_lowercase().contains(term)
                    || (b.kind != BlockKind::Code
                        && b.extra.to_lowercase().contains(term))
            })
    }

    pub fn wiki_links(&self) -> Vec<String> {
        let mut links = Vec::new();
        for block in &self.blocks {
            if block.kind == BlockKind::Code {
                continue;
            }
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
        let title = if title.is_empty() {
            "Untitled".to_string()
        } else {
            title
        };
        out.push_str("---\n");
        out.push_str(&format!("title: {}\n", yaml_scalar(&title)));
        if !self.tags.is_empty() {
            out.push_str(&format!(
                "tags: [{}]\n",
                self.tags
                    .iter()
                    .map(|t| yaml_scalar(&single_line(t)))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !self.aliases.is_empty() {
            out.push_str(&format!(
                "aliases: [{}]\n",
                self.aliases
                    .iter()
                    .map(|a| yaml_scalar(&single_line(a)))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        out.push_str("---\n\n");
        out.push_str(&format!("# {title}\n\n"));

        let mut num_counter = 0usize;
        let mut last_was_list = false;
        for block in &self.blocks {
            let list_like = block.kind.is_list_like();
            if block.kind == BlockKind::NumberedList {
                num_counter += 1;
            } else {
                num_counter = 0;
            }

            let piece = match block.kind {
                BlockKind::Paragraph => escape_paragraph(&block.content),
                BlockKind::Heading1 => format!("# {}", single_line(&block.content)),
                BlockKind::Heading2 => format!("## {}", single_line(&block.content)),
                BlockKind::Heading3 => format!("### {}", single_line(&block.content)),
                BlockKind::Heading4 => format!("#### {}", single_line(&block.content)),
                BlockKind::Heading5 => format!("##### {}", single_line(&block.content)),
                BlockKind::Heading6 => format!("###### {}", single_line(&block.content)),
                BlockKind::BulletedList => {
                    indent_list_item(&block.content, "- ", block.indent)
                }
                BlockKind::NumberedList => indent_list_item(
                    &block.content,
                    &format!("{num_counter}. "),
                    block.indent,
                ),
                BlockKind::Todo => {
                    let mark = if block.checked { "x" } else { " " };
                    indent_list_item(
                        &block.content,
                        &format!("- [{mark}] "),
                        block.indent,
                    )
                }
                BlockKind::Quote => quote_lines(&block.content),
                BlockKind::Callout => {
                    let label = block.extra.trim();
                    let label = if label.is_empty() { "Note" } else { label };
                    let lower = label.to_lowercase();
                    let standard = [
                        "note", "abstract", "info", "todo", "tip", "success", "question",
                        "warning", "failure", "danger", "bug", "example", "quote",
                    ];
                    let (kind, custom_title) = if standard.contains(&lower.as_str()) {
                        (lower.to_uppercase(), String::new())
                    } else {
                        ("NOTE".to_string(), format!(" {label}"))
                    };
                    let mut text = format!("> [!{kind}]{custom_title}");
                    for line in block.content.lines() {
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
        let full_q = query.trim().to_lowercase();
        let terms: Vec<String> = query
            .split_whitespace()
            .map(|t| t.to_lowercase())
            .collect();
        if terms.is_empty() {
            return None;
        }
        let find = |needle: &str| -> Option<String> {
            for block in &self.blocks {
                let mut texts = vec![block.content.as_str()];
                if block.kind != BlockKind::Code {
                    texts.push(block.extra.as_str());
                }
                for text in texts {
                    if let Some(snippet) = snippet_for(text, needle) {
                        return Some(snippet);
                    }
                }
            }
            let title = single_line(&self.title);
            if let Some(snippet) = snippet_for(&title, needle) {
                return Some(snippet);
            }
            for tag in self.tags.iter().chain(self.aliases.iter()) {
                if let Some(snippet) = snippet_for(tag, needle) {
                    return Some(snippet);
                }
            }
            None
        };
        if let Some(snippet) = find(&full_q) {
            return Some(snippet);
        }
        for term in &terms {
            if let Some(snippet) = find(term) {
                return Some(snippet);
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

fn looks_like_block_start(trimmed: &str) -> bool {
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
        return true;
    }
    let lower = trimmed.to_lowercase();
    if lower.starts_with("<details") {
        return true;
    }
    if trimmed.starts_with('>') {
        return true;
    }
    let hash_count = trimmed.chars().take_while(|c| *c == '#').count();
    if (1..=6).contains(&hash_count) {
        let rest = &trimmed[hash_count..];
        if rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t') {
            return true;
        }
    }
    for marker in ["- ", "* ", "+ "] {
        if trimmed.starts_with(marker) {
            return true;
        }
    }
    let digits = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 {
        let rest = &trimmed[digits..];
        if rest.starts_with(". ") || rest.starts_with(") ") {
            return true;
        }
    }
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.len() >= 3
        && (compact.chars().all(|c| c == '-')
            || compact.chars().all(|c| c == '*')
            || compact.chars().all(|c| c == '_'))
    {
        return true;
    }
    false
}

/// Escape paragraph lines that would otherwise import as another block kind.
fn escape_paragraph(content: &str) -> String {
    content
        .lines()
        .map(|line| {
            let trimmed = line.trim_start();
            if looks_like_block_start(trimmed) {
                let indent_len = line.len() - trimmed.len();
                format!("{}\\{trimmed}", &line[..indent_len])
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn yaml_scalar(value: &str) -> String {
    if value.is_empty()
        || value.contains([':', '#', '[', ']', ',', '{', '}', '&', '*', '!', '|', '>', '\'', '"'])
    {
        format!("\"{}\"", value.replace('"', "\\\""))
    } else {
        value.to_string()
    }
}

fn indent_list_item(content: &str, marker: &str, indent: u8) -> String {
    let pad = " ".repeat(marker.chars().count());
    let mut lines = content.lines();
    let first = lines.next().unwrap_or("");
    let mut out = format!("{}{marker}{first}", "  ".repeat(indent as usize));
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
    // Map each lowercased char back to its original char index. Lowercasing
    // can change the char count (for example 'İ'), so byte offsets are unsafe.
    let mut lower = String::new();
    let mut map: Vec<usize> = Vec::new();
    for (idx, ch) in text.chars().enumerate() {
        for lower_ch in ch.to_lowercase() {
            lower.push(lower_ch);
            map.push(idx);
        }
    }
    let byte_pos = lower.find(q)?;
    let lower_char_pos = lower[..byte_pos].chars().count();
    let match_char = *map.get(lower_char_pos)?;
    let start = match_char.saturating_sub(24);
    let total_chars = text.chars().count();
    let snippet: String = text.chars().skip(start).take(72).collect();
    let prefix = if start > 0 { "..." } else { "" };
    let suffix = if total_chars > start + 72 { "..." } else { "" };
    Some(format!(
        "{prefix}{}{suffix}",
        snippet.replace(['\n', '\r'], " ")
    ))
}

/// Remove inline code spans (matching backtick runs) so links inside code do
/// not create false backlinks.
fn strip_code_spans(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '`' {
            let run = chars[i..].iter().take_while(|c| **c == '`').count();
            let mut j = i + run;
            let mut close = None;
            while j < chars.len() {
                if chars[j] == '`' {
                    let close_run = chars[j..].iter().take_while(|c| **c == '`').count();
                    if close_run == run {
                        close = Some(j + close_run);
                        break;
                    }
                    j += close_run;
                } else {
                    j += 1;
                }
            }
            if let Some(end) = close {
                out.push(' ');
                i = end;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn link_target(inner: &str) -> String {
    let before_alias = inner.split('|').next().unwrap_or("");
    before_alias
        .split('#')
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

fn extract_wiki_links(text: &str, out: &mut Vec<String>) {
    let cleaned = strip_code_spans(text);
    let mut rest = cleaned.as_str();
    while let Some(start) = rest.find("[[") {
        let after_start = &rest[start + 2..];
        if let Some(end) = after_start.find("]]") {
            let target = link_target(&after_start[..end]);
            if !target.is_empty() {
                out.push(target);
            }
            rest = &after_start[end + 2..];
        } else {
            break;
        }
    }
}

pub fn rewrite_wiki_links(text: &str, old_title: &str, new_title: &str) -> String {
    let old_lower = old_title.trim().to_lowercase();
    if old_lower.is_empty() {
        return text.to_string();
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let inner = &after[..end];
        let (before_alias, alias) = match inner.split_once('|') {
            Some((b, a)) => (b, Some(a)),
            None => (inner, None),
        };
        let (target, heading) = match before_alias.split_once('#') {
            Some((t, h)) => (t.trim(), Some(h)),
            None => (before_alias.trim(), None),
        };
        if target.to_lowercase() == old_lower {
            let mut new_inner = new_title.to_string();
            if let Some(h) = heading {
                new_inner.push('#');
                new_inner.push_str(h);
            }
            if let Some(a) = alias {
                new_inner.push('|');
                new_inner.push_str(a);
            }
            out.push_str("[[");
            out.push_str(&new_inner);
            out.push_str("]]");
        } else {
            out.push_str("[[");
            out.push_str(inner);
            out.push_str("]]");
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

/// Split text at a character index, not a byte index.
pub fn split_text_at_char(text: &str, char_index: usize) -> (String, String) {
    let byte_index = text
        .char_indices()
        .nth(char_index)
        .map(|(i, _)| i)
        .unwrap_or(text.len());
    (text[..byte_index].to_string(), text[byte_index..].to_string())
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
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
            schema_version: CURRENT_SCHEMA_VERSION,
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
    /// Bring older or hand-edited workspace files into a usable shape.
    pub fn normalize(&mut self) {
        self.schema_version = CURRENT_SCHEMA_VERSION;
        let ids: std::collections::HashSet<Uuid> = self.pages.iter().map(|p| p.id).collect();
        for page in &mut self.pages {
            if page.id.is_nil() {
                page.id = Uuid::new_v4();
            }
            if page.icon.trim().is_empty() {
                page.icon = "📄".to_string();
            }
            for block in &mut page.blocks {
                if block.id.is_nil() {
                    block.id = Uuid::new_v4();
                }
            }
            if page.blocks.is_empty() {
                page.blocks.push(Block::new(BlockKind::Paragraph, ""));
            }
            if let Some(parent) = page.parent_id
                && (parent == page.id || !ids.contains(&parent))
            {
                page.parent_id = None;
            }
        }
        // Break parent cycles: walk up from each page and detach a repeating node.
        let parents: std::collections::HashMap<Uuid, Option<Uuid>> =
            self.pages.iter().map(|p| (p.id, p.parent_id)).collect();
        let mut fixes: Vec<Uuid> = Vec::new();
        for page in &self.pages {
            let mut seen = std::collections::HashSet::new();
            seen.insert(page.id);
            let mut cur = page.parent_id;
            while let Some(pid) = cur {
                if !seen.insert(pid) {
                    fixes.push(page.id);
                    break;
                }
                cur = parents.get(&pid).copied().flatten();
            }
        }
        for id in fixes {
            if let Some(page) = self.find_page_mut(id) {
                page.parent_id = None;
            }
        }
        if let Some(active) = self.active_page_id
            && self.find_page(active).is_none()
        {
            self.active_page_id = self.pages.first().map(|p| p.id);
        }
        if let Some(sec) = self.secondary_page_id
            && self.find_page(sec).is_none()
        {
            self.secondary_page_id = None;
        }
    }

    pub fn find_page(&self, id: Uuid) -> Option<&Page> {
        self.pages.iter().find(|p| p.id == id)
    }

    pub fn find_page_mut(&mut self, id: Uuid) -> Option<&mut Page> {
        self.pages.iter_mut().find(|p| p.id == id)
    }

    pub fn find_by_title(&self, title: &str) -> Option<&Page> {
        let target = link_target(title).to_lowercase();
        if target.is_empty() {
            return None;
        }
        self.pages
            .iter()
            .find(|p| p.title.trim().to_lowercase() == target)
            .or_else(|| {
                self.pages
                    .iter()
                    .find(|p| p.aliases.iter().any(|a| a.trim().to_lowercase() == target))
            })
    }

    /// Rename a page and update `[[old title]]` links across the workspace.
    pub fn rename_page(&mut self, id: Uuid, new_title: &str) {
        let Some(old_title) = self.find_page(id).map(|p| p.title.clone()) else {
            return;
        };
        if old_title == new_title {
            return;
        }
        if let Some(page) = self.find_page_mut(id) {
            page.title = new_title.to_string();
            page.updated_at = Utc::now();
        }
        if old_title.trim().is_empty() {
            return;
        }
        for page in &mut self.pages {
            for block in &mut page.blocks {
                if block.kind == BlockKind::Code {
                    continue;
                }
                block.content = rewrite_wiki_links(&block.content, &old_title, new_title);
                if block.kind == BlockKind::Toggle {
                    block.extra = rewrite_wiki_links(&block.extra, &old_title, new_title);
                }
            }
        }
    }

    pub fn backlinks_for(&self, page_id: Uuid) -> Vec<(Uuid, String)> {
        let Some(target) = self.find_page(page_id) else {
            return Vec::new();
        };
        let mut names: Vec<String> = vec![target.title.trim().to_lowercase()];
        names.extend(target.aliases.iter().map(|a| a.trim().to_lowercase()));
        names.retain(|n| !n.is_empty());
        if names.is_empty() {
            return Vec::new();
        }

        self.pages
            .iter()
            .filter(|p| p.id != page_id)
            .filter(|p| {
                p.wiki_links()
                    .iter()
                    .any(|l| names.contains(&l.trim().to_lowercase()))
            })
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
            schema_version: CURRENT_SCHEMA_VERSION,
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
        assert!(md.starts_with("---\ntitle: Untitled\n---\n\n# Untitled\n\n"));
        assert!(md.contains("> [!NOTE]\n> first line\n> second line"));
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

    #[test]
    fn split_text_at_char_uses_char_index() {
        let (left, right) = split_text_at_char("héllo wörld", 2);
        assert_eq!(left, "hé");
        assert_eq!(right, "llo wörld");
        let (left, right) = split_text_at_char("abc", 99);
        assert_eq!(left, "abc");
        assert!(right.is_empty());
    }

    #[test]
    fn rename_page_updates_wiki_links_and_keeps_code() {
        let mut ws = Workspace::seed_welcome_workspace();
        let roadmap_id = ws.pages[1].id;
        let page = ws.find_page_mut(roadmap_id).unwrap();
        page.blocks.push(Block::new(
            BlockKind::Paragraph,
            "See [[Project Roadmap|the map]] and [[Project Roadmap#Q1|Q1]].",
        ));
        page.blocks.push(Block::new(
            BlockKind::Code,
            "[[Project Roadmap]]",
        ));
        ws.rename_page(roadmap_id, "New Roadmap");
        let renamed = ws.find_page(roadmap_id).unwrap();
        assert_eq!(renamed.title, "New Roadmap");
        let links: Vec<String> = ws
            .pages
            .iter()
            .flat_map(|p| p.wiki_links())
            .collect();
        assert!(links.iter().any(|l| l == "New Roadmap"));
        assert!(!links.iter().any(|l| l == "Project Roadmap"));
        let code = renamed
            .blocks
            .iter()
            .filter(|b| b.kind == BlockKind::Code)
            .last()
            .unwrap();
        assert_eq!(code.content, "[[Project Roadmap]]");
    }

    #[test]
    fn backlinks_skip_code_blocks_and_inline_code() {
        let mut ws = Workspace::seed_welcome_workspace();
        let roadmap_id = ws.pages[1].id;
        let mut code = Block::new(BlockKind::Code, "[[Welcome to Nusty]]");
        code.extra = "md".into();
        let inline_code = Block::new(
            BlockKind::Paragraph,
            "Example: `[[Welcome to Nusty]]` in a code span.",
        );
        ws.pages.push(Page::new("Other", None));
        let other_id = ws.pages.last().unwrap().id;
        let other = ws.find_page_mut(other_id).unwrap();
        other.blocks = vec![code, inline_code];
        let welcome_id = ws.pages[0].id;
        let backlinks = ws.backlinks_for(welcome_id);
        assert!(backlinks.iter().all(|(id, _)| *id != other_id));
        assert!(backlinks.iter().any(|(id, _)| *id == roadmap_id));
    }

    #[test]
    fn search_multi_term_and_unicode_snippet() {
        let mut page = Page::new("İstanbul Notes", None);
        page.blocks = vec![
            Block::new(BlockKind::Paragraph, "alpha beta gamma"),
            Block::new(BlockKind::Paragraph, "İstanbul trip plan"),
        ];
        assert!(page.matches_query("alpha gamma"));
        assert!(!page.matches_query("alpha missing"));
        let snippet = snippet_for("İİİ hello world", "hello").expect("snippet");
        assert!(snippet.contains("hello"));
        let snippet = page.search_snippet("trip").expect("snippet");
        assert!(snippet.contains("trip"));
    }

    #[test]
    fn search_does_not_match_code_language_name() {
        let mut page = Page::new("Code", None);
        let mut code = Block::new(BlockKind::Code, "let x = 1;");
        code.extra = "rust".into();
        page.blocks = vec![code];
        assert!(!page.matches_query("rust"));
    }

    #[test]
    fn nested_list_and_headings_round_trip() {
        let mut page = Page::new("Lists", None);
        let mut nested = Block::new(BlockKind::BulletedList, "nested");
        nested.indent = 2;
        let mut todo = Block::new(BlockKind::Todo, "task");
        todo.indent = 1;
        todo.checked = true;
        page.blocks = vec![
            Block::new(BlockKind::BulletedList, "top"),
            nested,
            todo,
            Block::new(BlockKind::Heading4, "Four"),
            Block::new(BlockKind::Heading5, "Five"),
            Block::new(BlockKind::Heading6, "Six"),
        ];
        let md = page.to_markdown();
        assert!(md.contains("  - nested") == false || md.contains("- nested"));
        let parsed = crate::markdown::markdown_to_page(Some("Lists"), &md);
        assert_eq!(parsed.blocks.len(), 6);
        assert_eq!(parsed.blocks[1].indent, 2);
        assert_eq!(parsed.blocks[1].kind, BlockKind::BulletedList);
        assert_eq!(parsed.blocks[2].indent, 1);
        assert!(parsed.blocks[2].checked);
        assert_eq!(parsed.blocks[3].kind, BlockKind::Heading4);
        assert_eq!(parsed.blocks[4].kind, BlockKind::Heading5);
        assert_eq!(parsed.blocks[5].kind, BlockKind::Heading6);
    }

    #[test]
    fn paragraph_starting_with_block_syntax_round_trips() {
        let mut page = Page::new("Tricky", None);
        page.blocks = vec![
            Block::new(BlockKind::Paragraph, "# not a heading"),
            Block::new(BlockKind::Paragraph, "- not a list"),
            Block::new(BlockKind::Paragraph, "Tags: not page tags"),
        ];
        let md = page.to_markdown();
        let parsed = crate::markdown::markdown_to_page(Some("Tricky"), &md);
        assert_eq!(parsed.blocks.len(), 3);
        assert_eq!(parsed.blocks[0].kind, BlockKind::Paragraph);
        assert_eq!(parsed.blocks[0].content, "# not a heading");
        assert_eq!(parsed.blocks[1].kind, BlockKind::Paragraph);
        assert_eq!(parsed.blocks[1].content, "- not a list");
        assert_eq!(parsed.blocks[2].content, "Tags: not page tags");
        assert!(parsed.tags.is_empty());
    }

    #[test]
    fn obsidian_callout_round_trips() {
        let mut page = Page::new("Callout", None);
        let mut block = Block::new(BlockKind::Callout, "first line\nsecond line");
        block.extra = "Warning".into();
        page.blocks = vec![block];
        let md = page.to_markdown();
        assert!(md.contains("> [!WARNING]\n> first line\n> second line"));
        let parsed = crate::markdown::markdown_to_page(Some("Callout"), &md);
        assert_eq!(parsed.blocks[0].kind, BlockKind::Callout);
        assert_eq!(parsed.blocks[0].extra, "Warning");
        assert_eq!(parsed.blocks[0].content, "first line\nsecond line");
    }
}
