//! Note model. Every note is one Markdown file in the vault folder.
//! Extra type data lives in YAML-style front matter, so Obsidian can read
//! the same files.

use std::collections::HashMap;
use std::path::Path;
use std::path::PathBuf;

use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum NoteType {
    #[default]
    Document,
    Todo,
    Roadmap,
    Scratchpad,
    Goal,
    Journal,
    Meeting,
}

impl NoteType {
    pub const ALL: [NoteType; 7] = [
        NoteType::Document,
        NoteType::Todo,
        NoteType::Roadmap,
        NoteType::Scratchpad,
        NoteType::Goal,
        NoteType::Journal,
        NoteType::Meeting,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Document => "Document",
            Self::Todo => "Todo List",
            Self::Roadmap => "Roadmap",
            Self::Scratchpad => "Scratchpad",
            Self::Goal => "Goal",
            Self::Journal => "Journal",
            Self::Meeting => "Meeting",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Document => "📄",
            Self::Todo => "✅",
            Self::Roadmap => "🗺️",
            Self::Scratchpad => "📝",
            Self::Goal => "🎯",
            Self::Journal => "📓",
            Self::Meeting => "👥",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Document => "Markdown note with live preview. Works like Obsidian.",
            Self::Todo => "Checklist with bullets, numbers or letters.",
            Self::Roadmap => "Now, Next and Later board with cards.",
            Self::Scratchpad => "Plain text for quick thoughts. No title, no format.",
            Self::Goal => "Target date, progress and milestones.",
            Self::Journal => "Dated entries, one section per day.",
            Self::Meeting => "Date, attendees, notes and action items.",
        }
    }

    pub fn default_title(self) -> &'static str {
        match self {
            Self::Document => "Untitled",
            Self::Todo => "Untitled Todo",
            Self::Roadmap => "Untitled Roadmap",
            Self::Scratchpad => "Scratchpad",
            Self::Goal => "Untitled Goal",
            Self::Journal => "Journal",
            Self::Meeting => "Untitled Meeting",
        }
    }

    pub fn template(self) -> String {
        match self {
            Self::Document => String::new(),
            Self::Todo => "- [ ] \n".to_string(),
            Self::Roadmap => "## Now\n\n## Next\n\n## Later\n".to_string(),
            Self::Scratchpad => String::new(),
            Self::Goal => "## Milestones\n- [ ] \n\n## Notes\n".to_string(),
            Self::Journal => format!("## {}\n\n", Utc::now().format("%Y-%m-%d")),
            Self::Meeting => "## Notes\n\n## Action items\n- [ ] \n".to_string(),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Todo => "todo",
            Self::Roadmap => "roadmap",
            Self::Scratchpad => "scratchpad",
            Self::Goal => "goal",
            Self::Journal => "journal",
            Self::Meeting => "meeting",
        }
    }

    pub fn from_key(key: &str) -> Option<NoteType> {
        Self::ALL
            .into_iter()
            .find(|k| k.key() == key.trim().to_lowercase())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum TodoStyle {
    #[default]
    Dots,
    Numbers,
    Letters,
}

impl TodoStyle {
    pub const ALL: [TodoStyle; 3] = [TodoStyle::Dots, TodoStyle::Numbers, TodoStyle::Letters];

    pub fn label(self) -> &'static str {
        match self {
            Self::Dots => "Dots",
            Self::Numbers => "Numbers",
            Self::Letters => "Letters",
        }
    }

    pub fn marker(self, index: usize) -> String {
        match self {
            Self::Dots => "•".to_string(),
            Self::Numbers => format!("{}.", index + 1),
            Self::Letters => {
                let c = (b'a' + (index % 26) as u8) as char;
                format!("{c})")
            }
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Dots => "dots",
            Self::Numbers => "numbers",
            Self::Letters => "letters",
        }
    }

    pub fn from_key(key: &str) -> Option<TodoStyle> {
        Self::ALL
            .into_iter()
            .find(|k| k.key() == key.trim().to_lowercase())
    }
}

#[derive(Debug, Clone)]
pub struct Note {
    /// Path relative to the vault, with `/` separators. Always ends with `.md`.
    pub path: String,
    pub title: String,
    pub kind: NoteType,
    pub icon: String,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    pub favorite: bool,
    pub created: String,
    pub updated: String,
    pub body: String,
    pub todo_style: TodoStyle,
    pub goal_date: String,
    pub goal_progress: u8,
    pub meeting_date: String,
    pub attendees: Vec<String>,
}

impl Note {
    pub fn new(kind: NoteType, title: &str, path: String) -> Self {
        let now = Utc::now().to_rfc3339();
        Self {
            path,
            title: title.to_string(),
            kind,
            icon: kind.icon().to_string(),
            tags: Vec::new(),
            aliases: Vec::new(),
            favorite: false,
            created: now.clone(),
            updated: now,
            body: kind.template(),
            todo_style: TodoStyle::Dots,
            goal_date: String::new(),
            goal_progress: 0,
            meeting_date: String::new(),
            attendees: Vec::new(),
        }
    }

    /// Compare everything except the `updated` timestamp.
    pub fn content_eq(&self, other: &Self) -> bool {
        self.path == other.path
            && self.title == other.title
            && self.kind == other.kind
            && self.icon == other.icon
            && self.tags == other.tags
            && self.aliases == other.aliases
            && self.favorite == other.favorite
            && self.body == other.body
            && self.todo_style == other.todo_style
            && self.goal_date == other.goal_date
            && self.goal_progress == other.goal_progress
            && self.meeting_date == other.meeting_date
            && self.attendees == other.attendees
    }

    pub fn file_stem(&self) -> String {
        file_stem_of(&self.path)
    }

    pub fn folder(&self) -> String {
        note_folder(&self.path).to_string()
    }

    pub fn abs_path(&self, vault_dir: &Path) -> PathBuf {
        rel_to_abs(vault_dir, &self.path)
    }

    pub fn display_title(&self) -> &str {
        if self.title.trim().is_empty() {
            "Untitled"
        } else {
            &self.title
        }
    }

    pub fn word_count(&self) -> usize {
        if self.kind == NoteType::Scratchpad {
            self.body.split_whitespace().count()
        } else {
            self.title.split_whitespace().count() + self.body.split_whitespace().count()
        }
    }

    pub fn matches_query(&self, query: &str) -> bool {
        let terms: Vec<String> = query.split_whitespace().map(|t| t.to_lowercase()).collect();
        if terms.is_empty() {
            return true;
        }
        terms.iter().all(|term| {
            if let Some(tag) = term.strip_prefix('#') {
                self.tags.iter().any(|t| t.to_lowercase().contains(tag))
            } else {
                self.title.to_lowercase().contains(term)
                    || self.tags.iter().any(|t| t.to_lowercase().contains(term))
                    || self.aliases.iter().any(|a| a.to_lowercase().contains(term))
                    || self.body.to_lowercase().contains(term)
            }
        })
    }

    pub fn matches_title_or_alias(&self, name: &str) -> bool {
        let name = name.trim().to_lowercase();
        self.title.to_lowercase() == name
            || self.aliases.iter().any(|a| a.trim().to_lowercase() == name)
            || self.file_stem().to_lowercase() == name
    }

    pub fn wiki_links(&self) -> Vec<String> {
        extract_wiki_links(&self.body)
    }

    /// The full `.md` file text, including front matter when needed.
    pub fn to_markdown(&self) -> String {
        let mut fields: Vec<(String, String)> = Vec::new();
        if self.kind != NoteType::Document {
            fields.push(("nusty-type".into(), self.kind.key().into()));
        }
        let stem = self.file_stem();
        if self.title != stem && !self.title.trim().is_empty() {
            fields.push(("title".into(), yaml_scalar(&self.title)));
        }
        if self.icon != self.kind.icon() && !self.icon.trim().is_empty() {
            fields.push(("nusty-icon".into(), yaml_scalar(&self.icon)));
        }
        if !self.tags.is_empty() {
            fields.push(("tags".into(), yaml_list(&self.tags)));
        }
        if !self.aliases.is_empty() {
            fields.push(("aliases".into(), yaml_list(&self.aliases)));
        }
        if self.favorite {
            fields.push(("favorite".into(), "true".into()));
        }
        if self.kind == NoteType::Todo && self.todo_style != TodoStyle::Dots {
            fields.push(("todo-style".into(), self.todo_style.key().into()));
        }
        if self.kind == NoteType::Goal {
            if !self.goal_date.trim().is_empty() {
                fields.push(("goal-date".into(), yaml_scalar(self.goal_date.trim())));
            }
            if self.goal_progress > 0 {
                fields.push(("goal-progress".into(), self.goal_progress.to_string()));
            }
        }
        if self.kind == NoteType::Meeting {
            if !self.meeting_date.trim().is_empty() {
                fields.push(("meeting-date".into(), yaml_scalar(self.meeting_date.trim())));
            }
            if !self.attendees.is_empty() {
                fields.push(("attendees".into(), yaml_list(&self.attendees)));
            }
        }

        if fields.is_empty() {
            return self.body.clone();
        }
        let mut out = String::from("---\n");
        for (k, v) in fields {
            out.push_str(&k);
            out.push_str(": ");
            out.push_str(&v);
            out.push('\n');
        }
        out.push_str("---\n");
        if !self.body.is_empty() {
            out.push('\n');
            out.push_str(&self.body);
            if !self.body.ends_with('\n') {
                out.push('\n');
            }
        }
        out
    }

    /// Parse a `.md` file into a note. The file stem is used when the file
    /// has no `title` in front matter.
    pub fn from_markdown(path: &str, raw: &str) -> Self {
        let (fm, body) = split_frontmatter(raw);
        let stem = file_stem_of(path);
        let kind = fm
            .get("nusty-type")
            .and_then(|v| NoteType::from_key(&unquote(v)))
            .unwrap_or(NoteType::Document);
        let title = fm
            .get("title")
            .map(|v| unquote(v))
            .filter(|t| !t.trim().is_empty())
            .unwrap_or(stem);
        let icon = fm
            .get("nusty-icon")
            .map(|v| unquote(v))
            .filter(|i| !i.trim().is_empty())
            .unwrap_or_else(|| kind.icon().to_string());
        let now = Utc::now().to_rfc3339();
        let mut note = Self {
            path: path.to_string(),
            title,
            kind,
            icon,
            tags: fm
                .get("tags")
                .map(|v| yaml_list_value(v))
                .unwrap_or_default(),
            aliases: fm
                .get("aliases")
                .map(|v| yaml_list_value(v))
                .unwrap_or_default(),
            favorite: fm
                .get("favorite")
                .is_some_and(|v| matches!(unquote(v).as_str(), "true" | "yes" | "1")),
            created: fm
                .get("created")
                .map(|v| unquote(v))
                .unwrap_or_else(|| now.clone()),
            updated: fm.get("updated").map(|v| unquote(v)).unwrap_or(now),
            body: body.trim_start_matches(['\r', '\n']).to_string(),
            todo_style: fm
                .get("todo-style")
                .and_then(|v| TodoStyle::from_key(&unquote(v)))
                .unwrap_or(TodoStyle::Dots),
            goal_date: fm.get("goal-date").map(|v| unquote(v)).unwrap_or_default(),
            goal_progress: fm
                .get("goal-progress")
                .and_then(|v| unquote(v).parse::<u8>().ok())
                .unwrap_or(0)
                .min(100),
            meeting_date: fm
                .get("meeting-date")
                .map(|v| unquote(v))
                .unwrap_or_default(),
            attendees: fm
                .get("attendees")
                .map(|v| yaml_list_value(v))
                .unwrap_or_default(),
        };
        // Keep a trailing newline out of plain bodies so round-trips stay stable.
        if note.kind != NoteType::Document && note.body.ends_with('\n') {
            note.body = note.body.trim_end_matches('\n').to_string();
        }
        note
    }
}

// ---------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------

pub fn note_folder(path: &str) -> &str {
    match path.rfind('/') {
        Some(i) => &path[..i],
        None => "",
    }
}

pub fn file_stem_of(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.strip_suffix(".md").unwrap_or(name);
    if stem.is_empty() {
        "Untitled".to_string()
    } else {
        stem.to_string()
    }
}

pub fn rel_to_abs(vault_dir: &Path, rel: &str) -> PathBuf {
    let mut out = vault_dir.to_path_buf();
    for part in rel.split('/') {
        if !part.is_empty() {
            out.push(part);
        }
    }
    out
}

/// Make a safe file name for a note title. The result has no `.md` suffix.
pub fn sanitize_stem(title: &str) -> String {
    let mut safe: String = title
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    safe = safe.trim().trim_matches('.').trim().to_string();
    let capped: String = safe.chars().take(80).collect();
    let capped = capped.trim_end_matches([' ', '.']).to_string();
    let reserved = matches!(
        capped.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    );
    if capped.is_empty() {
        "Untitled".to_string()
    } else if reserved {
        format!("{capped}_")
    } else {
        capped
    }
}

/// Find a free `.md` path for a new note in `folder`.
pub fn unique_note_path(notes: &[Note], folder: &str, title: &str) -> String {
    unique_note_path_excluding(notes, folder, title, "")
}

/// Find a free `.md` path for a note, ignoring the note at `exclude` (used on rename).
pub fn unique_note_path_excluding(
    notes: &[Note],
    folder: &str,
    title: &str,
    exclude: &str,
) -> String {
    let stem = sanitize_stem(title);
    let folder = folder.trim_matches('/');
    let join = |name: &str| {
        if folder.is_empty() {
            format!("{name}.md")
        } else {
            format!("{folder}/{name}.md")
        }
    };
    let lower: Vec<String> = notes
        .iter()
        .filter(|n| n.path != exclude)
        .map(|n| n.path.to_lowercase())
        .collect();
    let mut candidate = join(&stem);
    let mut counter = 2u32;
    while lower.contains(&candidate.to_lowercase()) {
        candidate = join(&format!("{stem} {counter}"));
        counter += 1;
    }
    candidate
}

// ---------------------------------------------------------------------------
// Front matter
// ---------------------------------------------------------------------------

fn quote_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn yaml_scalar(s: &str) -> String {
    let needs_quote = s.is_empty()
        || s.starts_with([
            ' ', '#', '-', '?', '[', ']', '{', '}', '&', '*', '!', '|', '>', '\'', '"', '%', '@',
        ])
        || s.ends_with(' ')
        || s.contains([':', '#', '\n', '"']);
    if needs_quote {
        format!("\"{}\"", quote_escape(s))
    } else {
        s.to_string()
    }
}

fn yaml_list(items: &[String]) -> String {
    let inner: Vec<String> = items.iter().map(|i| yaml_scalar(i.trim())).collect();
    format!("[{}]", inner.join(", "))
}

fn unquote(v: &str) -> String {
    let t = v.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        return t[1..t.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\\\", "\\");
    }
    if t.len() >= 2 && t.starts_with('\'') && t.ends_with('\'') {
        return t[1..t.len() - 1].to_string();
    }
    t.to_string()
}

fn yaml_list_value(v: &str) -> Vec<String> {
    let t = v.trim();
    let inner = t
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(t);
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    for c in inner.chars() {
        if escaped {
            cur.push(c);
            escaped = false;
            continue;
        }
        if c == '\\' && in_quote == Some('"') {
            escaped = true;
            continue;
        }
        if let Some(q) = in_quote {
            if c == q {
                in_quote = None;
            } else {
                cur.push(c);
            }
            continue;
        }
        match c {
            '"' | '\'' => in_quote = Some(c),
            ',' => {
                let item = cur.trim().to_string();
                if !item.is_empty() {
                    out.push(item);
                }
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    let item = cur.trim().to_string();
    if !item.is_empty() {
        out.push(item);
    }
    out
}

fn split_frontmatter(raw: &str) -> (HashMap<String, String>, &str) {
    let s = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let rest = if let Some(r) = s.strip_prefix("---\n") {
        r
    } else if let Some(r) = s.strip_prefix("---\r\n") {
        r
    } else {
        return (HashMap::new(), s);
    };
    let mut offset = s.len() - rest.len();
    let mut map = HashMap::new();
    for line in rest.split_inclusive('\n') {
        offset += line.len();
        let clean = line.trim_end_matches(['\r', '\n']);
        let trimmed = clean.trim();
        if trimmed == "---" || trimmed == "..." {
            let body = &s[offset.min(s.len())..];
            return (map, body);
        }
        if let Some((key, value)) = clean.split_once(':')
            && !key.trim().is_empty()
        {
            map.insert(key.trim().to_lowercase(), value.trim().to_string());
        }
    }
    // No closing marker: not valid front matter, keep the text as the body.
    (HashMap::new(), s)
}

// ---------------------------------------------------------------------------
// Structured note bodies
// ---------------------------------------------------------------------------

fn split_sections(body: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut cur: Option<(String, Vec<String>)> = None;
    for line in body.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            if let Some((h, lines)) = cur.take() {
                out.push((h, lines.join("\n").trim().to_string()));
            }
            cur = Some((heading.trim().to_string(), Vec::new()));
        } else if let Some((_, lines)) = cur.as_mut() {
            lines.push(line.to_string());
        }
    }
    if let Some((h, lines)) = cur {
        out.push((h, lines.join("\n").trim().to_string()));
    }
    out
}

pub fn parse_tasks(text: &str) -> Vec<(String, bool)> {
    text.lines()
        .filter_map(|line| {
            let t = line.trim_start();
            let rest = t
                .strip_prefix("- [")
                .or_else(|| t.strip_prefix("* ["))
                .or_else(|| t.strip_prefix("+ ["))?;
            let mut chars = rest.chars();
            let mark = chars.next()?;
            let checked = matches!(mark, 'x' | 'X');
            let after = chars.as_str().strip_prefix("]")?;
            let text = after.strip_prefix(' ').unwrap_or(after);
            Some((text.to_string(), checked))
        })
        .collect()
}

pub fn serialize_tasks(items: &[(String, bool)]) -> String {
    let mut out = String::new();
    for (text, checked) in items {
        out.push_str(if *checked { "- [x] " } else { "- [ ] " });
        out.push_str(text.trim_end_matches('\n'));
        out.push('\n');
    }
    out
}

pub const ROADMAP_COLUMNS: [&str; 3] = ["Now", "Next", "Later"];

pub fn parse_roadmap(body: &str) -> [Vec<String>; 3] {
    let mut cols: [Vec<String>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let mut cur: Option<usize> = None;
    for line in body.lines() {
        let t = line.trim();
        if let Some(h) = t.strip_prefix("## ") {
            let name = h.trim().to_lowercase();
            cur = ROADMAP_COLUMNS
                .iter()
                .position(|c| c.to_lowercase() == name);
            continue;
        }
        let Some(idx) = cur else { continue };
        if let Some(card) = t
            .strip_prefix("- ")
            .or_else(|| t.strip_prefix("* "))
            .or_else(|| t.strip_prefix("+ "))
        {
            cols[idx].push(card.trim().to_string());
        } else if !t.is_empty() && !cols[idx].is_empty() {
            // Joining a wrapped line to the card above keeps hand-written
            // roadmaps intact.
            if let Some(last) = cols[idx].last_mut() {
                last.push(' ');
                last.push_str(t);
            }
        }
    }
    cols
}

pub fn serialize_roadmap(cols: &[Vec<String>; 3]) -> String {
    let mut out = String::new();
    for (i, name) in ROADMAP_COLUMNS.iter().enumerate() {
        out.push_str("## ");
        out.push_str(name);
        out.push('\n');
        for card in &cols[i] {
            out.push_str("- ");
            out.push_str(card.trim_end_matches('\n'));
            out.push('\n');
        }
        if i + 1 < ROADMAP_COLUMNS.len() {
            out.push('\n');
        }
    }
    out
}

pub fn parse_goal(body: &str) -> (Vec<(String, bool)>, String) {
    let sections = split_sections(body);
    let milestones = sections
        .iter()
        .find(|(h, _)| h.eq_ignore_ascii_case("milestones"))
        .map(|(_, c)| parse_tasks(c))
        .unwrap_or_default();
    let notes = sections
        .iter()
        .find(|(h, _)| h.eq_ignore_ascii_case("notes"))
        .map(|(_, c)| c.clone())
        .unwrap_or_default();
    (milestones, notes)
}

pub fn serialize_goal(milestones: &[(String, bool)], notes: &str) -> String {
    format!(
        "## Milestones\n{}\n## Notes\n{}\n",
        serialize_tasks(milestones),
        notes.trim_end()
    )
}

pub fn parse_journal(body: &str) -> Vec<(String, String)> {
    split_sections(body)
}

pub fn serialize_journal(entries: &[(String, String)]) -> String {
    let mut out = String::new();
    for (date, text) in entries {
        out.push_str("## ");
        out.push_str(date);
        out.push('\n');
        out.push_str(text.trim_end());
        out.push_str("\n\n");
    }
    out.trim_end().to_string() + "\n"
}

pub fn parse_meeting(body: &str) -> (String, Vec<(String, bool)>) {
    let sections = split_sections(body);
    let notes = sections
        .iter()
        .find(|(h, _)| h.eq_ignore_ascii_case("notes"))
        .map(|(_, c)| c.clone())
        .unwrap_or_default();
    let actions = sections
        .iter()
        .find(|(h, _)| h.eq_ignore_ascii_case("action items") || h.eq_ignore_ascii_case("actions"))
        .map(|(_, c)| parse_tasks(c))
        .unwrap_or_default();
    (notes, actions)
}

pub fn serialize_meeting(notes: &str, actions: &[(String, bool)]) -> String {
    format!(
        "## Notes\n{}\n\n## Action items\n{}",
        notes.trim_end(),
        serialize_tasks(actions)
    )
}

/// Convert a body when the user changes the note type.
pub fn convert_body(from: NoteType, to: NoteType, body: &str) -> String {
    if from == to {
        return body.to_string();
    }
    let template = to.template();
    let tasks_from = |text: &str| -> Vec<(String, bool)> {
        let parsed = parse_tasks(text);
        if !parsed.is_empty() {
            return parsed;
        }
        text.lines()
            .map(|l| {
                l.trim()
                    .trim_start_matches(['#', '-', '*', '+', '>'])
                    .trim()
                    .to_string()
            })
            .filter(|l| !l.is_empty())
            .map(|l| (l, false))
            .collect()
    };
    match to {
        NoteType::Document => body.to_string(),
        NoteType::Todo => {
            let items = tasks_from(body);
            if items.is_empty() {
                template
            } else {
                serialize_tasks(&items)
            }
        }
        NoteType::Goal => {
            let (mut milestones, notes) = parse_goal(body);
            if milestones.is_empty() {
                milestones = tasks_from(body);
                serialize_goal(&milestones, "")
            } else {
                serialize_goal(&milestones, &notes)
            }
        }
        NoteType::Roadmap => {
            let cols = parse_roadmap(body);
            if cols.iter().any(|c| !c.is_empty()) {
                serialize_roadmap(&cols)
            } else {
                template
            }
        }
        NoteType::Journal => {
            let entries = parse_journal(body);
            if entries.is_empty() {
                template
            } else {
                serialize_journal(&entries)
            }
        }
        NoteType::Meeting => {
            let (notes, actions) = parse_meeting(body);
            if notes.is_empty() && actions.is_empty() {
                let fallback = body.trim();
                if fallback.is_empty() {
                    template
                } else {
                    serialize_meeting(fallback, &[])
                }
            } else {
                serialize_meeting(&notes, &actions)
            }
        }
        NoteType::Scratchpad => body.to_string(),
    }
}

// ---------------------------------------------------------------------------
// Wiki links
// ---------------------------------------------------------------------------

fn strip_code_for_links(text: &str) -> String {
    let mut out = String::new();
    let mut in_fence = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            out.push('\n');
            continue;
        }
        if in_fence {
            out.push('\n');
            continue;
        }
        // Remove inline code spans.
        let mut in_code = false;
        for c in line.chars() {
            if c == '`' {
                in_code = !in_code;
                out.push(' ');
            } else if in_code {
                out.push(' ');
            } else {
                out.push(c);
            }
        }
        out.push('\n');
    }
    out
}

pub fn extract_wiki_links(text: &str) -> Vec<String> {
    let clean = strip_code_for_links(text);
    let chars: Vec<char> = clean.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < chars.len() {
        if chars[i] == '['
            && chars[i + 1] == '['
            && let Some(rel_end) = (i + 2..chars.len().saturating_sub(1))
                .find(|&j| chars[j] == ']' && chars[j + 1] == ']')
        {
            let inner: String = chars[i + 2..rel_end].iter().collect();
            let target = inner
                .split('|')
                .next()
                .unwrap_or("")
                .split('#')
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            if !target.is_empty() {
                out.push(target);
            }
            i = rel_end + 2;
            continue;
        }
        i += 1;
    }
    out
}

pub fn rewrite_wiki_links(text: &str, old: &str, new: &str) -> String {
    let old_l = old.trim().to_lowercase();
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else { break };
        let inner = &after[..end];
        let (before_alias, alias) = match inner.split_once('|') {
            Some((b, a)) => (b, Some(a)),
            None => (inner, None),
        };
        let (target, anchor) = match before_alias.split_once('#') {
            Some((t, h)) => (t, Some(h)),
            None => (before_alias, None),
        };
        let replaced = if target.trim().to_lowercase() == old_l {
            let mut s = new.to_string();
            if let Some(h) = anchor {
                s.push('#');
                s.push_str(h);
            }
            if let Some(a) = alias {
                s.push('|');
                s.push_str(a);
            }
            s
        } else {
            inner.to_string()
        };
        out.push_str(&rest[..start + 2]);
        out.push_str(&replaced);
        out.push_str("]]");
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------------------
// Vault
// ---------------------------------------------------------------------------

pub struct Vault {
    pub dir: PathBuf,
    pub notes: Vec<Note>,
    pub warnings: Vec<String>,
}

impl Vault {
    pub fn note(&self, path: &str) -> Option<&Note> {
        self.notes.iter().find(|n| n.path == path)
    }

    pub fn note_index(&self, path: &str) -> Option<usize> {
        self.notes.iter().position(|n| n.path == path)
    }

    /// All folders that contain notes, including parent folders, sorted.
    pub fn folders(&self) -> Vec<String> {
        let mut set = std::collections::BTreeSet::new();
        for note in &self.notes {
            let mut folder = note.folder();
            while !folder.is_empty() {
                set.insert(folder.clone());
                folder = note_folder(&folder).to_string();
            }
        }
        set.into_iter().collect()
    }

    pub fn find_by_name(&self, name: &str) -> Option<&Note> {
        self.notes.iter().find(|n| n.matches_title_or_alias(name))
    }

    /// Notes that use `[[title]]` (or an alias) to link to `note`.
    pub fn backlinks_for(&self, path: &str) -> Vec<String> {
        let Some(note) = self.note(path) else {
            return Vec::new();
        };
        let mut names: Vec<String> =
            vec![note.title.to_lowercase(), note.file_stem().to_lowercase()];
        names.extend(note.aliases.iter().map(|a| a.to_lowercase()));
        let mut out = Vec::new();
        for other in &self.notes {
            if other.path == path || other.kind == NoteType::Scratchpad {
                continue;
            }
            let links = other.wiki_links();
            if links.iter().any(|l| names.contains(&l.to_lowercase())) {
                out.push(other.path.clone());
            }
        }
        out
    }

    pub fn all_tags(&self) -> Vec<String> {
        let mut set = std::collections::BTreeSet::new();
        for note in &self.notes {
            for tag in &note.tags {
                let t = tag.trim();
                if !t.is_empty() {
                    set.insert(t.to_string());
                }
            }
        }
        set.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_round_trip() {
        let mut note = Note::new(NoteType::Document, "Hello World", "Hello World.md".into());
        note.body = "# Hi\n\nSome **bold** text.\n".into();
        note.tags = vec!["rust".into(), "notes".into()];
        let raw = note.to_markdown();
        assert!(raw.starts_with("---\n"), "front matter for tags: {raw}");
        let back = Note::from_markdown("Hello World.md", &raw);
        assert_eq!(back.title, "Hello World");
        assert_eq!(back.kind, NoteType::Document);
        assert_eq!(back.tags, vec!["rust".to_string(), "notes".to_string()]);
        assert_eq!(back.body.trim_end(), note.body.trim_end());
    }

    #[test]
    fn plain_document_has_no_front_matter() {
        let mut note = Note::new(NoteType::Document, "Plain", "Plain.md".into());
        note.body = "Just text\n".into();
        assert_eq!(note.to_markdown(), "Just text\n");
    }

    #[test]
    fn todo_round_trip_and_style() {
        let mut note = Note::new(NoteType::Todo, "Jobs", "Jobs.md".into());
        note.body = serialize_tasks(&[("one".into(), true), ("two".into(), false)]);
        note.todo_style = TodoStyle::Letters;
        note.favorite = true;
        let raw = note.to_markdown();
        assert!(raw.contains("nusty-type: todo"));
        assert!(raw.contains("todo-style: letters"));
        let back = Note::from_markdown("Jobs.md", &raw);
        assert_eq!(back.kind, NoteType::Todo);
        assert_eq!(back.todo_style, TodoStyle::Letters);
        assert!(back.favorite);
        assert_eq!(
            parse_tasks(&back.body),
            vec![("one".to_string(), true), ("two".to_string(), false)]
        );
    }

    #[test]
    fn roadmap_round_trip() {
        let cols = [
            vec!["Ship v2".to_string()],
            vec!["Write docs".to_string()],
            vec![],
        ];
        let body = serialize_roadmap(&cols);
        let parsed = parse_roadmap(&body);
        assert_eq!(parsed, cols);
    }

    #[test]
    fn goal_and_meeting_round_trip() {
        let body = serialize_goal(&[("Step 1".into(), true)], "Big notes");
        let (ms, notes) = parse_goal(&body);
        assert_eq!(ms, vec![("Step 1".to_string(), true)]);
        assert_eq!(notes, "Big notes");

        let body = serialize_meeting("Talked", &[("Send mail".into(), false)]);
        let (notes, actions) = parse_meeting(&body);
        assert_eq!(notes, "Talked");
        assert_eq!(actions, vec![("Send mail".to_string(), false)]);
    }

    #[test]
    fn journal_round_trip() {
        let entries = vec![
            ("2026-01-01".to_string(), "New year".to_string()),
            ("2026-01-02".to_string(), "Day two".to_string()),
        ];
        let body = serialize_journal(&entries);
        assert_eq!(parse_journal(&body), entries);
    }

    #[test]
    fn wiki_links_and_rewrite() {
        let text =
            "See [[Alpha|the first]] and [[Alpha#Part 2]].\n```\n[[Ignored]]\n```\n`[[Nope]]`";
        assert_eq!(
            extract_wiki_links(text),
            vec!["Alpha".to_string(), "Alpha".to_string()]
        );
        assert_eq!(
            rewrite_wiki_links("[[Alpha|A]] and [[Alpha]]", "Alpha", "Beta"),
            "[[Beta|A]] and [[Beta]]"
        );
    }

    #[test]
    fn sanitize_and_unique_paths() {
        assert_eq!(sanitize_stem("a/b:c"), "a_b_c");
        assert_eq!(sanitize_stem("  "), "Untitled");
        assert_eq!(sanitize_stem("CON"), "CON_");
        let notes = vec![Note::new(NoteType::Document, "X", "X.md".into())];
        assert_eq!(unique_note_path(&notes, "", "X"), "X 2.md");
        assert_eq!(unique_note_path(&notes, "Projects", "X"), "Projects/X.md");
    }

    #[test]
    fn type_conversion_keeps_text() {
        let todo = convert_body(NoteType::Document, NoteType::Todo, "one\ntwo\n");
        assert_eq!(todo, "- [ ] one\n- [ ] two\n");
        let doc = convert_body(NoteType::Todo, NoteType::Document, &todo);
        assert!(doc.contains("- [ ] one"));
    }
}
