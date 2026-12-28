//! Markdown support: parse Markdown text into blocks, parse inline Markdown
//! (bold, italic, code, strike-through, links and wiki-links), and detect
//! Markdown shortcuts typed in the editor.

use crate::model::{Block, BlockKind, Page};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineLink {
    Wiki { target: String },
    Url(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineSegment {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub strike: bool,
    pub link: Option<InlineLink>,
}

impl InlineSegment {
    fn plain(text: String, bold: bool, italic: bool, strike: bool) -> Self {
        Self {
            text,
            bold,
            italic,
            code: false,
            strike,
            link: None,
        }
    }

    fn same_style(&self, other: &Self) -> bool {
        self.bold == other.bold
            && self.italic == other.italic
            && self.code == other.code
            && self.strike == other.strike
            && self.link.is_none()
            && other.link.is_none()
    }
}

/// Parse inline Markdown into styled text segments.
///
/// Supported syntax:
/// - `**bold**` and `__bold__`
/// - `*italic*` and `_italic_`
/// - `~~strike~~`
/// - `` `code` ``
/// - `[label](https://example.com)`
/// - `[[Wiki Page]]`
/// - backslash escapes such as `\*`
pub fn parse_inline(text: &str) -> Vec<InlineSegment> {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<InlineSegment> = Vec::new();
    let mut buf = String::new();
    let mut bold = false;
    let mut italic = false;
    let mut strike = false;
    let mut i = 0;

    let flush =
        |out: &mut Vec<InlineSegment>, buf: &mut String, bold: bool, italic: bool, strike: bool| {
            if buf.is_empty() {
                return;
            }
            let seg = InlineSegment::plain(std::mem::take(buf), bold, italic, strike);
            merge_segment(out, seg);
        };

    while i < chars.len() {
        let c = chars[i];

        // Backslash escapes.
        if c == '\\' && i + 1 < chars.len() && chars[i + 1].is_ascii_punctuation() {
            buf.push(chars[i + 1]);
            i += 2;
            continue;
        }

        // Inline code. A run of N backticks closes only on another run of N.
        if c == '`' {
            let run = chars[i..].iter().take_while(|ch| **ch == '`').count();
            if let Some(close_start) = find_backtick_run(&chars, i + run, run) {
                let raw: String = chars[i + run..close_start].iter().collect();
                let code = if raw.len() >= 2
                    && raw.starts_with(' ')
                    && raw.ends_with(' ')
                    && raw.chars().any(|ch| ch != ' ')
                {
                    raw[1..raw.len() - 1].to_string()
                } else {
                    raw
                };
                flush(&mut out, &mut buf, bold, italic, strike);
                if !code.is_empty() {
                    merge_segment(
                        &mut out,
                        InlineSegment {
                            text: code,
                            bold,
                            italic,
                            code: true,
                            strike,
                            link: None,
                        },
                    );
                }
                i = close_start + run;
                continue;
            }
        }

        // Wiki-links: [[Page Title]], [[Page Title|Alias]], [[Page#Heading]]
        if c == '['
            && i + 1 < chars.len()
            && chars[i + 1] == '['
            && let Some(end) = find_seq(&chars, i + 2, "]]")
        {
            let inner: String = chars[i + 2..end].iter().collect::<String>();
            let (before_alias, alias) = match inner.split_once('|') {
                Some((target, alias)) => (target, Some(alias)),
                None => (inner.as_str(), None),
            };
            let target = before_alias
                .split('#')
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            let display = alias
                .map(str::trim)
                .filter(|a| !a.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| target.clone());
            flush(&mut out, &mut buf, bold, italic, strike);
            if !target.is_empty() {
                merge_segment(
                    &mut out,
                    InlineSegment {
                        text: display,
                        bold,
                        italic: false,
                        code: false,
                        strike,
                        link: Some(InlineLink::Wiki { target }),
                    },
                );
            }
            i = end + 2;
            continue;
        }

        // Markdown links: [label](url)
        if c == '['
            && let Some((label, url, next)) = parse_md_link(&chars, i)
        {
            flush(&mut out, &mut buf, bold, italic, strike);
            merge_segment(
                &mut out,
                InlineSegment {
                    text: label,
                    bold,
                    italic,
                    code: false,
                    strike,
                    link: Some(InlineLink::Url(url)),
                },
            );
            i = next;
            continue;
        }

        // Bold / strike markers. An opening marker must be followed by text,
        // and must have a closing marker.
        let opens_text = |idx: usize| chars.get(idx).is_some_and(|c| !c.is_whitespace());
        if c == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
            let can_open = opens_text(i + 2) && find_seq(&chars, i + 2, "**").is_some();
            if bold || can_open {
                flush(&mut out, &mut buf, bold, italic, strike);
                bold = !bold;
                i += 2;
                continue;
            }
        }
        if c == '_' && i + 1 < chars.len() && chars[i + 1] == '_' {
            let can_open = opens_text(i + 2) && find_seq(&chars, i + 2, "__").is_some();
            if bold || can_open {
                flush(&mut out, &mut buf, bold, italic, strike);
                bold = !bold;
                i += 2;
                continue;
            }
        }
        if c == '~' && i + 1 < chars.len() && chars[i + 1] == '~' {
            let can_open = opens_text(i + 2) && find_seq(&chars, i + 2, "~~").is_some();
            if strike || can_open {
                flush(&mut out, &mut buf, bold, italic, strike);
                strike = !strike;
                i += 2;
                continue;
            }
        }

        // Italic markers. A double marker that was not valid bold stays literal.
        if c == '*' {
            if i + 1 < chars.len() && chars[i + 1] == '*' {
                buf.push('*');
                i += 1;
                continue;
            }
            let can_open = opens_text(i + 1) && find_char(&chars, i + 1, '*').is_some();
            if italic || can_open {
                flush(&mut out, &mut buf, bold, italic, strike);
                italic = !italic;
                i += 1;
                continue;
            }
        }
        if c == '_' {
            if i + 1 < chars.len() && chars[i + 1] == '_' {
                buf.push('_');
                i += 1;
                continue;
            }
            let prev_alnum = i > 0 && chars[i - 1].is_alphanumeric();
            let next_alnum = i + 1 < chars.len() && chars[i + 1].is_alphanumeric();
            let has_close = find_char(&chars, i + 1, '_').is_some();
            if (!prev_alnum || !next_alnum) && (italic || (opens_text(i + 1) && has_close)) {
                flush(&mut out, &mut buf, bold, italic, strike);
                italic = !italic;
                i += 1;
                continue;
            }
        }

        buf.push(c);
        i += 1;
    }

    flush(&mut out, &mut buf, bold, italic, strike);
    out
}

fn merge_segment(out: &mut Vec<InlineSegment>, seg: InlineSegment) {
    if let Some(last) = out.last_mut()
        && last.same_style(&seg)
    {
        last.text.push_str(&seg.text);
    } else {
        out.push(seg);
    }
}

fn find_char(chars: &[char], from: usize, needle: char) -> Option<usize> {
    (from..chars.len()).find(|&i| chars[i] == needle)
}

/// Find the start of a run of exactly `run_len` backticks.
fn find_backtick_run(chars: &[char], from: usize, run_len: usize) -> Option<usize> {
    let mut i = from;
    while i < chars.len() {
        if chars[i] == '`' {
            let len = chars[i..].iter().take_while(|c| **c == '`').count();
            if len == run_len {
                return Some(i);
            }
            i += len;
        } else {
            i += 1;
        }
    }
    None
}

fn find_seq(chars: &[char], from: usize, needle: &str) -> Option<usize> {
    let needle: Vec<char> = needle.chars().collect();
    if needle.is_empty() || chars.len() < needle.len() {
        return None;
    }
    let mut i = from;
    while i + needle.len() <= chars.len() {
        if chars[i..i + needle.len()] == needle[..] {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn parse_md_link(chars: &[char], start: usize) -> Option<(String, String, usize)> {
    // Find the closing bracket, skipping backslash-escaped characters.
    let mut j = start + 1;
    let mut close_label = None;
    while j < chars.len() {
        if chars[j] == '\\' {
            j += 2;
            continue;
        }
        if chars[j] == ']' {
            close_label = Some(j);
            break;
        }
        if chars[j] == '\n' {
            return None;
        }
        j += 1;
    }
    let close_label = close_label?;
    if chars.get(close_label + 1) != Some(&'(') {
        return None;
    }
    // Allow balanced parentheses inside the URL, for example Wikipedia links.
    let mut depth = 1usize;
    let mut k = close_label + 2;
    let mut close_url = None;
    while k < chars.len() {
        match chars[k] {
            '\\' => {
                k += 2;
                continue;
            }
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    close_url = Some(k);
                    break;
                }
            }
            '\n' => return None,
            _ => {}
        }
        k += 1;
    }
    let close_url = close_url?;
    let label: String = chars[start + 1..close_label].iter().collect();
    let url: String = chars[close_label + 2..close_url].iter().collect();
    let label = label.replace("\\[", "[").replace("\\]", "]");
    let url = url.replace("\\)", ")").replace("\\(", "(");
    let label = label.trim().to_string();
    let url = url.trim().to_string();
    if label.is_empty() || url.is_empty() || url.contains('\n') {
        return None;
    }
    Some((label, url, close_url + 1))
}

/// Remove a leading backslash used by the exporter to keep a paragraph line
/// from looking like a block start.
fn unescape_block_line(line: &str) -> String {
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed.strip_prefix('\\')
        && !rest.trim().is_empty()
        && starts_block(rest)
    {
        let indent_len = line.len() - trimmed.len();
        return format!("{}{}", &line[..indent_len], rest);
    }
    line.to_string()
}

/// Detect a Markdown block prefix typed in a paragraph block.
/// Returns the new block kind and the remaining content.
pub fn detect_markdown_shortcut(text: &str) -> Option<(BlockKind, String)> {
    if let Some(rest) = text.strip_prefix("# ") {
        return Some((BlockKind::Heading1, rest.to_string()));
    }
    if let Some(rest) = text.strip_prefix("## ") {
        return Some((BlockKind::Heading2, rest.to_string()));
    }
    if let Some(rest) = text.strip_prefix("### ") {
        return Some((BlockKind::Heading3, rest.to_string()));
    }
    if let Some(rest) = text.strip_prefix("#### ") {
        return Some((BlockKind::Heading4, rest.to_string()));
    }
    if let Some(rest) = text.strip_prefix("##### ") {
        return Some((BlockKind::Heading5, rest.to_string()));
    }
    if let Some(rest) = text.strip_prefix("###### ") {
        return Some((BlockKind::Heading6, rest.to_string()));
    }
    if text == "```" || text == "~~~" {
        return Some((BlockKind::Code, String::new()));
    }
    if text == "---" || text == "***" || text == "___" {
        return Some((BlockKind::Divider, String::new()));
    }
    if let Some((_checked, rest)) = parse_todo(text) {
        return Some((BlockKind::Todo, rest));
    }
    if let Some(rest) = parse_bullet(text) {
        return Some((BlockKind::BulletedList, rest));
    }
    if let Some(rest) = parse_numbered(text) {
        return Some((BlockKind::NumberedList, rest));
    }
    if let Some(rest) = text.strip_prefix("> ") {
        return Some((BlockKind::Quote, rest.to_string()));
    }
    None
}

/// Detect a Markdown shortcut and also return whether a to-do is checked.
pub fn detect_markdown_shortcut_checked(text: &str) -> Option<(BlockKind, String, bool)> {
    if let Some((checked, rest)) = parse_todo(text) {
        return Some((BlockKind::Todo, rest, checked));
    }
    detect_markdown_shortcut(text).map(|(kind, rest)| (kind, rest, false))
}

fn parse_todo(trimmed: &str) -> Option<(bool, String)> {
    let mut rest = trimmed;
    for marker in ["- ", "* ", "+ "] {
        if let Some(r) = rest.strip_prefix(marker) {
            rest = r.trim_start();
            break;
        }
    }
    let after_open = rest.strip_prefix('[')?;
    let close = after_open.find(']')?;
    let mark = &after_open[..close];
    let after = &after_open[close + 1..];
    let valid_mark = mark.is_empty() || mark == " " || mark.eq_ignore_ascii_case("x");
    if !valid_mark || !(after.is_empty() || after.starts_with(' ')) {
        return None;
    }
    Some((
        mark.eq_ignore_ascii_case("x"),
        after.trim_start().to_string(),
    ))
}

fn parse_bullet(trimmed: &str) -> Option<String> {
    for marker in ["- ", "* ", "+ "] {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            return Some(rest.trim_start().to_string());
        }
    }
    None
}

fn parse_numbered(trimmed: &str) -> Option<String> {
    let digits = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    let rest = &trimmed[digits..];
    if let Some(r) = rest.strip_prefix(". ") {
        return Some(r.trim_start().to_string());
    }
    if let Some(r) = rest.strip_prefix(") ") {
        return Some(r.trim_start().to_string());
    }
    None
}

fn parse_heading(trimmed: &str) -> Option<(usize, String)> {
    let hashes = trimmed.chars().take_while(|c| *c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &trimmed[hashes..];
    if !(rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t')) {
        return None;
    }
    let mut content = rest.trim().to_string();
    if content.ends_with('#') {
        let without = content.trim_end_matches('#');
        if without.is_empty() || without.ends_with(' ') {
            content = without.trim().to_string();
        }
    }
    Some((hashes, content))
}

fn is_divider_line(trimmed: &str) -> bool {
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    compact.len() >= 3
        && (compact.chars().all(|c| c == '-')
            || compact.chars().all(|c| c == '*')
            || compact.chars().all(|c| c == '_'))
}

/// Parse an opening code fence: three or more backticks or tildes.
/// Returns the fence character, its length, and the info string (language).
fn parse_fence_open(trimmed: &str) -> Option<(char, usize, String)> {
    let first = trimmed.chars().next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let run = trimmed.chars().take_while(|c| *c == first).count();
    if run < 3 {
        return None;
    }
    let info = trimmed[run..].trim().to_string();
    if first == '`' && info.contains('`') {
        return None;
    }
    Some((first, run, info))
}

fn is_fence_close(line: &str, fence_char: char, fence_len: usize) -> bool {
    let trimmed = line.trim_start();
    let run = trimmed.chars().take_while(|c| *c == fence_char).count();
    run >= fence_len && trimmed[run..].trim().is_empty()
}

fn leading_indent_level(line: &str) -> u8 {
    let mut spaces = 0usize;
    for ch in line.chars() {
        match ch {
            ' ' => spaces += 1,
            '\t' => spaces += 2,
            _ => break,
        }
    }
    ((spaces / 2).min(6)) as u8
}

fn starts_block(trimmed: &str) -> bool {
    if trimmed.is_empty() {
        return true;
    }
    parse_fence_open(trimmed).is_some()
        || trimmed.to_lowercase().starts_with("<details")
        || parse_heading(trimmed).is_some()
        || is_divider_line(trimmed)
        || parse_todo(trimmed).is_some()
        || parse_bullet(trimmed).is_some()
        || parse_numbered(trimmed).is_some()
        || trimmed == ">"
        || trimmed.starts_with("> ")
        || trimmed.starts_with(">\t")
}

fn parse_callout_line(text: &str) -> Option<(String, String)> {
    // Obsidian callout: > [!NOTE] Optional title
    if let Some(rest) = text.strip_prefix("[!") {
        let close = rest.find(']')?;
        let kind = rest[..close].trim();
        if kind.is_empty()
            || !kind
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return None;
        }
        let title = rest[close + 1..].trim();
        let label = if title.is_empty() {
            capitalize_type(kind)
        } else {
            title.to_string()
        };
        return Some((label, String::new()));
    }
    // Legacy Nusty callout: > **Label:** body
    let rest = text.strip_prefix("**")?;
    let idx = rest.find(":**")?;
    let label = rest[..idx].trim();
    if label.is_empty() {
        return None;
    }
    let after = rest[idx + 3..].trim_start();
    Some((label.to_string(), after.to_string()))
}

fn capitalize_type(raw: &str) -> String {
    let raw = raw.trim();
    let mut chars = raw.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str().to_lowercase()),
        None => "Note".to_string(),
    }
}

fn parse_front_matter(input: &str) -> (FrontMatter, &str) {
    let mut fm = FrontMatter::default();
    let first_line = input.lines().next().unwrap_or("");
    if first_line.trim() != "---" {
        return (fm, input);
    }
    let mut fm_lines: Vec<&str> = Vec::new();
    let mut body_start: Option<usize> = None;
    let mut byte = 0usize;
    for (idx, line) in input.split_inclusive('\n').enumerate() {
        byte += line.len();
        if idx == 0 {
            continue;
        }
        let trimmed = line.trim();
        if trimmed == "---" || trimmed == "..." {
            body_start = Some(byte);
            break;
        }
        if !trimmed.is_empty() && !trimmed.contains(':') {
            // Not front matter (for example a document that starts with a divider).
            return (FrontMatter::default(), input);
        }
        fm_lines.push(trimmed);
    }
    let Some(body_start) = body_start else {
        return (FrontMatter::default(), input);
    };
    fm.present = true;
    for line in fm_lines {
        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim().to_lowercase();
            let value = value.trim();
            match key.as_str() {
                "title" => fm.title = Some(unquote_yaml(value)),
                "tags" => fm.tags = parse_yaml_list(value),
                "aliases" | "alias" => fm.aliases = parse_yaml_list(value),
                _ => {}
            }
        }
    }
    (fm, &input[body_start..])
}

fn unquote_yaml(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 2
        && ((value.starts_with('"') && value.ends_with('"'))
            || (value.starts_with('\'') && value.ends_with('\'')))
    {
        value[1..value.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\'", "'")
    } else {
        value.to_string()
    }
}

fn parse_yaml_list(value: &str) -> Vec<String> {
    let value = value.trim();
    let inner = value
        .strip_prefix('[')
        .and_then(|v| v.strip_suffix(']'))
        .unwrap_or(value);
    inner
        .split(',')
        .map(|item| unquote_yaml(item.trim()))
        .filter(|item| !item.is_empty())
        .collect()
}

#[derive(Default, Debug)]
struct FrontMatter {
    present: bool,
    title: Option<String>,
    tags: Vec<String>,
    aliases: Vec<String>,
}

fn collect_item_continuation(lines: &[&str], i: &mut usize, mut content: String) -> String {
    while *i < lines.len() {
        let line = lines[*i];
        let trimmed = line.trim_start();
        if trimmed.is_empty() || starts_block(trimmed) {
            break;
        }
        if !content.is_empty() {
            content.push('\n');
        }
        content.push_str(trimmed.trim_end());
        *i += 1;
    }
    content
}

/// Parse a Markdown document into blocks.
pub fn markdown_to_blocks(input: &str) -> Vec<Block> {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.lines().collect();
    let mut blocks: Vec<Block> = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim_start();

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        // Fenced code block (backticks or tildes, 3+ chars, matching length).
        if let Some((fence_char, fence_len, lang)) = parse_fence_open(trimmed) {
            i += 1;
            let mut body: Vec<&str> = Vec::new();
            while i < lines.len() && !is_fence_close(lines[i], fence_char, fence_len) {
                body.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1; // skip closing fence
            }
            let mut block = Block::new(BlockKind::Code, body.join("\n"));
            block.extra = lang;
            blocks.push(block);
            continue;
        }

        // Toggle (details/summary).
        if trimmed.to_lowercase().starts_with("<details") {
            let mut raw: Vec<&str> = Vec::new();
            while i < lines.len() {
                raw.push(lines[i]);
                let lower = lines[i].to_lowercase();
                i += 1;
                if lower.contains("</details>") {
                    break;
                }
            }
            let joined = raw.join("\n");
            let title = extract_tag(&joined, "summary").unwrap_or_default();
            let mut body = joined;
            if let Some(summary) = extract_full_tag(&body, "summary") {
                body = body.replacen(&summary, "", 1);
            }
            body = body
                .replace("<details>", "")
                .replace("</details>", "")
                .trim()
                .to_string();
            let mut block = Block::new(BlockKind::Toggle, title);
            block.extra = body;
            blocks.push(block);
            continue;
        }

        // Heading (H1-H6).
        if let Some((level, content)) = parse_heading(trimmed) {
            let kind = match level {
                1 => BlockKind::Heading1,
                2 => BlockKind::Heading2,
                3 => BlockKind::Heading3,
                4 => BlockKind::Heading4,
                5 => BlockKind::Heading5,
                _ => BlockKind::Heading6,
            };
            blocks.push(Block::new(kind, content));
            i += 1;
            continue;
        }

        // Divider.
        if is_divider_line(trimmed) {
            blocks.push(Block::new(BlockKind::Divider, ""));
            i += 1;
            continue;
        }

        // To-do item.
        if let Some((checked, content)) = parse_todo(trimmed) {
            let indent = leading_indent_level(line);
            i += 1;
            let content = collect_item_continuation(&lines, &mut i, content);
            let mut block = Block::new(BlockKind::Todo, content);
            block.checked = checked;
            block.indent = indent;
            blocks.push(block);
            continue;
        }

        // Bulleted list item.
        if let Some(content) = parse_bullet(trimmed) {
            let indent = leading_indent_level(line);
            i += 1;
            let content = collect_item_continuation(&lines, &mut i, content);
            let mut block = Block::new(BlockKind::BulletedList, content);
            block.indent = indent;
            blocks.push(block);
            continue;
        }

        // Numbered list item.
        if let Some(content) = parse_numbered(trimmed) {
            let indent = leading_indent_level(line);
            i += 1;
            let content = collect_item_continuation(&lines, &mut i, content);
            let mut block = Block::new(BlockKind::NumberedList, content);
            block.indent = indent;
            blocks.push(block);
            continue;
        }

        // Blockquote or callout (collect consecutive `>` lines).
        if trimmed == ">" || trimmed.starts_with("> ") || trimmed.starts_with(">\t") {
            let mut quote_lines: Vec<String> = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim_start();
                if let Some(rest) = t.strip_prefix('>') {
                    let rest = rest.strip_prefix(' ').unwrap_or(rest);
                    quote_lines.push(rest.trim_end().to_string());
                    i += 1;
                } else {
                    break;
                }
            }
            let joined = quote_lines.join("\n");
            let first_line = quote_lines.first().cloned().unwrap_or_default();
            if let Some((label, first_body)) = parse_callout_line(&first_line) {
                let mut body_parts: Vec<String> = Vec::new();
                if !first_body.is_empty() {
                    body_parts.push(first_body);
                }
                body_parts.extend(quote_lines[1..].iter().cloned());
                let content = body_parts.join("\n").trim_end().to_string();
                let mut block = Block::new(BlockKind::Callout, content);
                block.extra = label;
                blocks.push(block);
            } else {
                blocks.push(Block::new(BlockKind::Quote, joined.trim_end().to_string()));
            }
            continue;
        }

        // Paragraph: collect lines until a blank line or a new block starts.
        let mut para: Vec<String> = Vec::new();
        while i < lines.len() {
            let t = lines[i].trim_start();
            if t.is_empty() || (!para.is_empty() && starts_block(t)) {
                break;
            }
            para.push(unescape_block_line(lines[i].trim_end()));
            i += 1;
        }
        if !para.is_empty() {
            blocks.push(Block::new(BlockKind::Paragraph, para.join("\n")));
        }
    }

    if blocks.is_empty() {
        blocks.push(Block::new(BlockKind::Paragraph, ""));
    }
    blocks
}

fn extract_full_tag(text: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let lower = text.to_lowercase();
    let start = lower.find(&open)?;
    let end = lower.find(&close)?;
    if end < start {
        return None;
    }
    Some(text[start..end + close.len()].to_string())
}

fn extract_tag(text: &str, tag: &str) -> Option<String> {
    let full = extract_full_tag(text, tag)?;
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let inner = full
        .strip_prefix(&open)?
        .strip_suffix(&close)?
        .trim()
        .to_string();
    Some(inner)
}

/// Build a page from a Markdown document.
///
/// Reads YAML front matter (`title`, `tags`, `aliases`) when present. If the
/// document starts with a `# Heading 1`, that heading becomes the title unless
/// front matter already has a different title. A legacy leading
/// `Tags: a, b` line is still accepted for old exports.
pub fn markdown_to_page(title: Option<&str>, input: &str) -> Page {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
    let (fm, body) = parse_front_matter(&normalized);
    let mut blocks = markdown_to_blocks(body);

    let explicit = title.map(str::trim).filter(|t| !t.is_empty());
    let fm_title = fm
        .title
        .clone()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());
    let mut page_title = fm_title
        .clone()
        .or_else(|| explicit.map(str::to_string))
        .unwrap_or_else(|| "Untitled".to_string());

    if let Some(first) = blocks.first()
        && first.kind == BlockKind::Heading1
    {
        let heading = first.content.trim().to_string();
        if !heading.is_empty() {
            let use_heading = match fm_title.as_deref() {
                Some(t) => heading.eq_ignore_ascii_case(t),
                None => true,
            };
            if use_heading {
                page_title = heading;
                blocks.remove(0);
            }
        }
    }

    let mut tags: Vec<String> = fm.tags;
    if !fm.present
        && tags.is_empty()
        && let Some(first) = blocks.first()
        && first.kind == BlockKind::Paragraph
        && let Some(rest) = first.content.trim().strip_prefix("Tags:")
        && !rest.contains('\n')
    {
        tags = rest
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        blocks.remove(0);
    }

    let aliases = fm.aliases;

    if blocks.is_empty() {
        blocks.push(Block::new(BlockKind::Paragraph, ""));
    }

    let mut page = Page::new(page_title, None);
    page.tags = tags;
    page.aliases = aliases;
    page.blocks = blocks;
    page
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_bold_italic_code_and_strike() {
        let segs = parse_inline("plain **bold** *it* `code` ~~old~~");
        assert!(segs.iter().any(|s| s.text == "bold" && s.bold));
        assert!(segs.iter().any(|s| s.text == "it" && s.italic));
        assert!(segs.iter().any(|s| s.text == "code" && s.code));
        assert!(segs.iter().any(|s| s.text == "old" && s.strike));
    }

    #[test]
    fn inline_wiki_and_url_links() {
        let segs = parse_inline("See [[Daily Notes]] and [Rust](https://rust-lang.org).");
        assert!(segs.iter().any(|s| {
            matches!(&s.link, Some(InlineLink::Wiki { target: t }) if t == "Daily Notes")
                && s.text == "Daily Notes"
        }));
        assert!(segs.iter().any(|s| {
            matches!(&s.link, Some(InlineLink::Url(u)) if u == "https://rust-lang.org")
                && s.text == "Rust"
        }));
    }

    #[test]
    fn inline_keeps_snake_case_and_unclosed_markers() {
        let segs = parse_inline("snake_case_name and 2 * 3 and **open");
        let joined: String = segs.iter().map(|s| s.text.as_str()).collect();
        assert!(joined.contains("snake_case_name"));
        assert!(joined.contains("2 * 3"));
        assert!(!segs.iter().any(|s| s.bold));
    }

    #[test]
    fn inline_escapes_work() {
        let segs = parse_inline(r"\*not italic\*");
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].text, "*not italic*");
        assert!(!segs[0].italic);
    }

    #[test]
    fn markdown_shortcuts_detected() {
        assert_eq!(
            detect_markdown_shortcut("# Title"),
            Some((BlockKind::Heading1, "Title".into()))
        );
        assert_eq!(
            detect_markdown_shortcut("## Sub"),
            Some((BlockKind::Heading2, "Sub".into()))
        );
        assert_eq!(
            detect_markdown_shortcut("### Small"),
            Some((BlockKind::Heading3, "Small".into()))
        );
        assert_eq!(
            detect_markdown_shortcut("- item"),
            Some((BlockKind::BulletedList, "item".into()))
        );
        assert_eq!(
            detect_markdown_shortcut("* item"),
            Some((BlockKind::BulletedList, "item".into()))
        );
        assert_eq!(
            detect_markdown_shortcut("1. first"),
            Some((BlockKind::NumberedList, "first".into()))
        );
        assert_eq!(
            detect_markdown_shortcut("> quote"),
            Some((BlockKind::Quote, "quote".into()))
        );
        assert_eq!(
            detect_markdown_shortcut("---"),
            Some((BlockKind::Divider, String::new()))
        );
        assert_eq!(
            detect_markdown_shortcut("```"),
            Some((BlockKind::Code, String::new()))
        );
        assert_eq!(
            detect_markdown_shortcut("[] task"),
            Some((BlockKind::Todo, "task".into()))
        );
        assert_eq!(
            detect_markdown_shortcut_checked("[x] done"),
            Some((BlockKind::Todo, "done".into(), true))
        );
        assert_eq!(
            detect_markdown_shortcut("- [ ] task"),
            Some((BlockKind::Todo, "task".into()))
        );
        assert_eq!(detect_markdown_shortcut("normal text"), None);
        assert_eq!(detect_markdown_shortcut("2 * 3"), None);
    }

    #[test]
    fn parse_headings_lists_todos_quotes_and_code() {
        let md = "# Title\n\nSome *text*.\n\n## Section\n\n- one\n- two\n\n1. first\n2. second\n\n- [ ] open\n- [x] done\n\n> quoted line\n\n```rust\nfn main() {}\n```\n\n---\n";
        let blocks = markdown_to_blocks(md);
        let kinds: Vec<BlockKind> = blocks.iter().map(|b| b.kind).collect();
        assert_eq!(
            kinds,
            vec![
                BlockKind::Heading1,
                BlockKind::Paragraph,
                BlockKind::Heading2,
                BlockKind::BulletedList,
                BlockKind::BulletedList,
                BlockKind::NumberedList,
                BlockKind::NumberedList,
                BlockKind::Todo,
                BlockKind::Todo,
                BlockKind::Quote,
                BlockKind::Code,
                BlockKind::Divider,
            ]
        );
        assert_eq!(blocks[0].content, "Title");
        assert_eq!(blocks[1].content, "Some *text*.");
        assert_eq!(blocks[5].content, "first");
        assert!(!blocks[7].checked);
        assert!(blocks[8].checked);
        assert_eq!(blocks[10].extra, "rust");
        assert_eq!(blocks[10].content, "fn main() {}");
    }

    #[test]
    fn parse_callout_and_toggle() {
        let md = "> **Warning:** Be careful.\n> Second line.\n\n<details>\n<summary>More info</summary>\n\nHidden body.\n\n</details>\n";
        let blocks = markdown_to_blocks(md);
        assert_eq!(blocks[0].kind, BlockKind::Callout);
        assert_eq!(blocks[0].extra, "Warning");
        assert_eq!(blocks[0].content, "Be careful.\nSecond line.");
        assert_eq!(blocks[1].kind, BlockKind::Toggle);
        assert_eq!(blocks[1].content, "More info");
        assert_eq!(blocks[1].extra, "Hidden body.");
    }

    #[test]
    fn unclosed_code_fence_still_parses() {
        let blocks = markdown_to_blocks("```python\nprint(1)\nprint(2)\n");
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::Code);
        assert_eq!(blocks[0].extra, "python");
        assert_eq!(blocks[0].content, "print(1)\nprint(2)");
    }

    #[test]
    fn markdown_to_page_uses_first_heading_as_title_and_reads_tags() {
        let md = "# My Note\n\nTags: rust, notes\n\nBody text.\n";
        let page = markdown_to_page(None, md);
        assert_eq!(page.title, "My Note");
        assert_eq!(page.tags, vec!["rust".to_string(), "notes".to_string()]);
        assert_eq!(page.blocks.len(), 1);
        assert_eq!(page.blocks[0].content, "Body text.");
    }

    #[test]
    fn markdown_to_page_prefers_first_heading_over_filename_stem() {
        let page = markdown_to_page(Some("File Name"), "# Other Title\n\nBody");
        assert_eq!(page.title, "Other Title");
        assert_eq!(page.blocks.len(), 1);
        assert_eq!(page.blocks[0].kind, BlockKind::Paragraph);
        assert_eq!(page.blocks[0].content, "Body");
    }

    #[test]
    fn front_matter_title_tags_aliases_round_trip() {
        let md = "---\ntitle: My Note\ntags: [rust, notes]\naliases: [alias one, second]\n---\n\n# My Note\n\nBody";
        let page = markdown_to_page(Some("My_Note"), md);
        assert_eq!(page.title, "My Note");
        assert_eq!(page.tags, vec!["rust", "notes"]);
        assert_eq!(page.aliases, vec!["alias one", "second"]);
        assert_eq!(page.blocks.len(), 1);
        assert_eq!(page.blocks[0].content, "Body");
    }

    #[test]
    fn four_backtick_and_tilde_fences_round_trip() {
        let mut page = crate::model::Page::new("Code", None);
        let mut code = crate::model::Block::new(BlockKind::Code, "```\ninner\n```");
        code.extra = "md".into();
        page.blocks = vec![code];
        let md = page.to_markdown();
        let parsed = markdown_to_page(Some("Code"), &md);
        assert_eq!(parsed.blocks.len(), 1);
        assert_eq!(parsed.blocks[0].kind, BlockKind::Code);
        assert_eq!(parsed.blocks[0].content, "```\ninner\n```");
        assert_eq!(parsed.blocks[0].extra, "md");

        let blocks = markdown_to_blocks("~~~python\nprint(1)\n~~~\n");
        assert_eq!(blocks[0].kind, BlockKind::Code);
        assert_eq!(blocks[0].extra, "python");
        assert_eq!(blocks[0].content, "print(1)");
    }

    #[test]
    fn obsidian_callout_and_h4_to_h6_parse() {
        let md = "> [!WARNING]\n> Be careful\n\n#### Four\n##### Five\n###### Six";
        let blocks = markdown_to_blocks(md);
        assert_eq!(blocks[0].kind, BlockKind::Callout);
        assert_eq!(blocks[0].extra, "Warning");
        assert_eq!(blocks[0].content, "Be careful");
        assert_eq!(blocks[1].kind, BlockKind::Heading4);
        assert_eq!(blocks[2].kind, BlockKind::Heading5);
        assert_eq!(blocks[3].kind, BlockKind::Heading6);
    }

    #[test]
    fn nested_lists_keep_indent_and_continuation_lines() {
        let md = "- top\n  - nested\n    - deep\n  continuation line";
        let blocks = markdown_to_blocks(md);
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks[0].indent, 0);
        assert_eq!(blocks[1].indent, 1);
        assert_eq!(blocks[2].indent, 2);
        assert_eq!(blocks[2].content, "deep\ncontinuation line");
        assert_eq!(blocks[2].kind, BlockKind::BulletedList);
    }

    #[test]
    fn wiki_links_support_alias_and_heading_target() {
        let segs = parse_inline("See [[Page|Alias]] and [[Other#Head|Label]].");
        assert!(segs.iter().any(|s| {
            matches!(&s.link, Some(InlineLink::Wiki { target }) if target == "Page")
                && s.text == "Alias"
        }));
        assert!(segs.iter().any(|s| {
            matches!(&s.link, Some(InlineLink::Wiki { target }) if target == "Other")
                && s.text == "Label"
        }));
    }

    #[test]
    fn empty_markdown_gives_one_empty_paragraph() {
        let blocks = markdown_to_blocks("");
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::Paragraph);
        assert!(blocks[0].content.is_empty());
    }

    #[test]
    fn crlf_input_and_nested_lists_parse() {
        let md = "\r\n  - first\r\n    - nested\r\n\r\n1) one\r\n";
        let blocks = markdown_to_blocks(md);
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks[0].kind, BlockKind::BulletedList);
        assert_eq!(blocks[0].content, "first");
        assert_eq!(blocks[1].content, "nested");
        assert_eq!(blocks[2].kind, BlockKind::NumberedList);
        assert_eq!(blocks[2].content, "one");
    }

    #[test]
    fn paragraph_lines_stay_together_until_blank_line() {
        let blocks = markdown_to_blocks("line one\nline two\n\nsecond paragraph");
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].kind, BlockKind::Paragraph);
        assert_eq!(blocks[0].content, "line one\nline two");
        assert_eq!(blocks[1].content, "second paragraph");
    }

    #[test]
    fn inline_link_with_spaces_and_empty_formats() {
        let segs = parse_inline("**not closed and [](empty)");
        assert!(!segs.iter().any(|s| s.bold));
        let joined: String = segs.iter().map(|s| s.text.as_str()).collect();
        assert!(joined.contains("**not closed"));
        assert!(joined.contains("[](empty)"));
        let segs = parse_inline("`code with spaces`");
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].text, "code with spaces");
        assert!(segs[0].code);
    }

    #[test]
    fn round_trip_markdown_document() {
        let md = "# Project\n\nIntro paragraph with **bold**.\n\n- one\n- two\n\n- [x] done\n\n> **Note:** hello\n\n```rust\nlet x = 1;\n```\n\n<details>\n<summary>Toggle</summary>\n\nHidden\n\n</details>\n\n---\n";
        let page = markdown_to_page(Some("Project"), md);
        assert_eq!(page.title, "Project");
        assert_eq!(page.blocks[0].kind, BlockKind::Paragraph);
        assert_eq!(page.blocks[1].kind, BlockKind::BulletedList);
        assert_eq!(page.blocks[2].kind, BlockKind::BulletedList);
        assert_eq!(page.blocks[3].kind, BlockKind::Todo);
        assert!(page.blocks[3].checked);
        assert_eq!(page.blocks[4].kind, BlockKind::Callout);
        assert_eq!(page.blocks[4].extra, "Note");
        assert_eq!(page.blocks[5].kind, BlockKind::Code);
        assert_eq!(page.blocks[6].kind, BlockKind::Toggle);
        assert_eq!(page.blocks[7].kind, BlockKind::Divider);
    }
}
