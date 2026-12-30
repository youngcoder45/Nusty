//! Markdown support.
//!
//! - `parse_inline` turns inline Markdown into styled segments for the
//!   reading view.
//! - `live_layout` builds the single-text-buffer live preview used by the
//!   Document editor: headings, code, quotes, lists and tasks are styled in
//!   place, and syntax markers of inactive markup are hidden while the
//!   characters stay in the buffer so the cursor never drifts.

use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, TextFormat, text::LayoutJob};
use std::sync::Arc;

use crate::style::MacPalette;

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

        if c == '\\' && i + 1 < chars.len() && chars[i + 1].is_ascii_punctuation() {
            buf.push(chars[i + 1]);
            i += 2;
            continue;
        }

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

/// Find the position of a closing `]` for a link label starting at `start`
/// (which points at `[`). Used to keep raw characters in the live editor.
fn find_label_close(chars: &[char], start: usize) -> Option<usize> {
    let mut j = start + 1;
    while j < chars.len() {
        if chars[j] == '\\' {
            j += 2;
            continue;
        }
        if chars[j] == ']' {
            return Some(j);
        }
        if chars[j] == '\n' {
            return None;
        }
        j += 1;
    }
    None
}

// ---------------------------------------------------------------------------
// Line analysis (shared by live editor overlay and layout)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Normal,
    Heading(u8),
    Quote,
    Code,
    CodeFence,
    Bullet { indent: usize },
    Task { indent: usize, checked: bool },
    Ordered,
    Rule,
    Table,
}

#[derive(Debug, Clone, Copy)]
pub struct LineInfo {
    pub kind: LineKind,
    /// Number of leading characters that the live editor hides (includes indent).
    pub marker_chars: usize,
    /// Number of leading whitespace characters kept visible.
    pub indent_chars: usize,
}

impl LineInfo {
    fn normal() -> Self {
        Self {
            kind: LineKind::Normal,
            marker_chars: 0,
            indent_chars: 0,
        }
    }
}

pub fn analyze_line(line: &str) -> LineInfo {
    let chars: Vec<char> = line.chars().collect();
    let ws = chars
        .iter()
        .take_while(|c| **c == ' ' || **c == '\t')
        .count();
    let rest: String = chars[ws..].iter().collect();
    let rest_trim = rest.trim_end();

    // Horizontal rule.
    if rest_trim.len() >= 3 {
        let first = rest_trim.chars().next().unwrap_or(' ');
        if matches!(first, '-' | '*' | '_') && rest_trim.chars().all(|c| c == first) {
            return LineInfo {
                kind: LineKind::Rule,
                marker_chars: chars.len(),
                indent_chars: ws,
            };
        }
    }

    if let Some(after) = rest.strip_prefix('#') {
        let hashes = 1 + after.chars().take_while(|c| *c == '#').count();
        if hashes <= 6 {
            let after_hashes: String = rest.chars().skip(hashes).collect();
            if after_hashes.is_empty() || after_hashes.starts_with(' ') {
                let extra = if after_hashes.starts_with(' ') { 1 } else { 0 };
                return LineInfo {
                    kind: LineKind::Heading(hashes as u8),
                    marker_chars: ws + hashes + extra,
                    indent_chars: ws,
                };
            }
        }
    }

    if rest.starts_with('>') {
        return LineInfo {
            kind: LineKind::Quote,
            marker_chars: 0,
            indent_chars: ws,
        };
    }

    if rest.starts_with('|') {
        return LineInfo {
            kind: LineKind::Table,
            marker_chars: 0,
            indent_chars: ws,
        };
    }

    // Task: "- [ ] text", "- [x] text"
    if rest.len() >= 5 {
        let mut it = rest.chars();
        let bullet = it.next();
        let space = it.next();
        let open = it.next();
        let mark = it.next();
        let close = it.next();
        if matches!(bullet, Some('-' | '*' | '+'))
            && space == Some(' ')
            && open == Some('[')
            && matches!(mark, Some(' ' | 'x' | 'X'))
            && close == Some(']')
        {
            let mut used = ws + 5;
            if rest.chars().nth(5) == Some(' ') {
                used += 1;
            }
            return LineInfo {
                kind: LineKind::Task {
                    indent: ws,
                    checked: matches!(mark, Some('x' | 'X')),
                },
                marker_chars: used,
                indent_chars: ws,
            };
        }
    }

    if rest.starts_with("- ") || rest.starts_with("* ") || rest.starts_with("+ ") {
        return LineInfo {
            kind: LineKind::Bullet { indent: ws },
            marker_chars: ws + 2,
            indent_chars: ws,
        };
    }

    if rest.chars().next().is_some_and(|c| c.is_ascii_digit())
        && (rest.contains(". ") || rest.contains(") "))
    {
        let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 {
            let after: String = rest.chars().skip(digits).collect();
            if after.starts_with(". ") || after.starts_with(") ") {
                return LineInfo {
                    kind: LineKind::Ordered,
                    marker_chars: 0,
                    indent_chars: ws,
                };
            }
        }
    }

    LineInfo::normal()
}

/// Analyze all lines of a document. Fenced code blocks are tracked here.
pub fn analyze_lines(text: &str) -> Vec<LineInfo> {
    let mut out = Vec::new();
    let mut in_fence = false;
    for line in text.split('\n') {
        let trimmed = line.trim_start();
        let is_fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        if in_fence {
            out.push(LineInfo {
                kind: if is_fence {
                    LineKind::CodeFence
                } else {
                    LineKind::Code
                },
                marker_chars: 0,
                indent_chars: 0,
            });
            if is_fence {
                in_fence = false;
            }
            continue;
        }
        if is_fence {
            in_fence = true;
            out.push(LineInfo {
                kind: LineKind::CodeFence,
                marker_chars: 0,
                indent_chars: 0,
            });
            continue;
        }
        out.push(analyze_line(line));
    }
    out
}

/// If a line is a standalone Markdown image, return `(alt, source)`.
pub fn parse_image(line: &str) -> Option<(String, String)> {
    let t = line.trim();
    let rest = t.strip_prefix("![")?;
    let (alt, after) = rest.split_once("](")?;
    let src = after.strip_suffix(')')?;
    if src.trim().is_empty() {
        return None;
    }
    Some((alt.to_string(), src.trim().to_string()))
}

// ---------------------------------------------------------------------------
// Live preview layout
// ---------------------------------------------------------------------------

struct InlineBase {
    size: f32,
    color: Color32,
    bold: bool,
    italic: bool,
    strike: bool,
    code_bg: Color32,
    code_color: Color32,
    link_color: Color32,
    has_bold: bool,
    line_height: Option<f32>,
    hidden: TextFormat,
}

fn inline_fmt(
    b: &InlineBase,
    bold: bool,
    italic: bool,
    strike: bool,
    code: bool,
    link: bool,
) -> TextFormat {
    let family = if code {
        FontFamily::Monospace
    } else if bold && b.has_bold {
        FontFamily::Name("bold".into())
    } else {
        FontFamily::Proportional
    };
    let size = if code { b.size * 0.92 } else { b.size };
    let color = if link {
        b.link_color
    } else if code {
        b.code_color
    } else if strike {
        b.color.gamma_multiply(0.6)
    } else {
        b.color
    };
    TextFormat {
        font_id: FontId::new(size, family),
        color,
        background: if code {
            b.code_bg
        } else {
            Color32::TRANSPARENT
        },
        italics: italic,
        underline: if link {
            Stroke::new(1.0_f32, b.link_color)
        } else {
            Stroke::NONE
        },
        strikethrough: if strike {
            Stroke::new(1.0_f32, color)
        } else {
            Stroke::NONE
        },
        line_height: b.line_height,
        ..Default::default()
    }
}

struct Writer<'a> {
    job: &'a mut LayoutJob,
    run: String,
    fmt: Option<TextFormat>,
}

impl<'a> Writer<'a> {
    fn new(job: &'a mut LayoutJob) -> Self {
        Self {
            job,
            run: String::new(),
            fmt: None,
        }
    }
    fn push(&mut self, s: &str, fmt: TextFormat) {
        if self.fmt.as_ref() != Some(&fmt) {
            self.flush();
            self.fmt = Some(fmt);
        }
        self.run.push_str(s);
    }
    fn flush(&mut self) {
        if let Some(f) = self.fmt.take()
            && !self.run.is_empty()
        {
            self.job.append(&self.run, 0.0, f);
            self.run.clear();
        }
    }
    fn finish(mut self) {
        self.flush();
    }
}

fn append_inline(job: &mut LayoutJob, chars: &[char], base: &InlineBase) {
    let n = chars.len();
    let mut bold = base.bold;
    let mut italic = base.italic;
    let mut strike = base.strike;
    let mut i = 0;
    let mut w = Writer::new(job);
    let hidden = base.hidden.clone();

    while i < n {
        let c = chars[i];
        let literal = inline_fmt(base, bold, italic, strike, false, false);

        if c == '\\' && i + 1 < n && chars[i + 1].is_ascii_punctuation() {
            w.push(&chars[i + 1].to_string(), literal);
            i += 2;
            continue;
        }

        if c == '`' {
            let run_len = chars[i..].iter().take_while(|ch| **ch == '`').count();
            if let Some(close) = find_backtick_run(chars, i + run_len, run_len) {
                let ticks: String = "`".repeat(run_len);
                w.push(&ticks, hidden.clone());
                let content: String = chars[i + run_len..close].iter().collect();
                w.push(
                    &content,
                    inline_fmt(base, bold, italic, strike, true, false),
                );
                w.push(&ticks, hidden.clone());
                i = close + run_len;
                continue;
            }
        }

        if c == '['
            && i + 1 < n
            && chars[i + 1] == '['
            && let Some(end) = find_seq(chars, i + 2, "]]")
        {
            let inner: String = chars[i + 2..end].iter().collect();
            let link_fmt = inline_fmt(base, bold, false, strike, false, true);
            if let Some(bar_byte) = inner.find('|') {
                let bar_chars = inner[..bar_byte].chars().count();
                let prefix: String = chars[i..i + 2 + bar_chars + 1].iter().collect();
                w.push(&prefix, hidden.clone());
                let alias: String = inner[bar_byte + 1..].to_string();
                w.push(&alias, link_fmt);
            } else {
                w.push("[[", hidden.clone());
                w.push(&inner, link_fmt);
            }
            w.push("]]", hidden.clone());
            i = end + 2;
            continue;
        }

        if c == '['
            && let Some(close_label) = find_label_close(chars, i)
            && chars.get(close_label + 1) == Some(&'(')
            && let Some((_, _, next)) = parse_md_link(chars, i)
        {
            let link_fmt = inline_fmt(base, bold, italic, strike, false, true);
            w.push("[", hidden.clone());
            let raw_label: String = chars[i + 1..close_label].iter().collect();
            w.push(&raw_label, link_fmt);
            let tail: String = chars[close_label..next].iter().collect();
            w.push(&tail, hidden.clone());
            i = next;
            continue;
        }

        if c == '*' && i + 1 < n && chars[i + 1] == '*' {
            let can_open = chars.get(i + 2).is_some_and(|c| !c.is_whitespace())
                && find_seq(chars, i + 2, "**").is_some();
            if bold || can_open {
                w.push("**", hidden.clone());
                bold = !bold;
                i += 2;
                continue;
            }
        }
        if c == '_' && i + 1 < n && chars[i + 1] == '_' {
            let can_open = chars.get(i + 2).is_some_and(|c| !c.is_whitespace())
                && find_seq(chars, i + 2, "__").is_some();
            if bold || can_open {
                w.push("__", hidden.clone());
                bold = !bold;
                i += 2;
                continue;
            }
        }
        if c == '~' && i + 1 < n && chars[i + 1] == '~' {
            let can_open = chars.get(i + 2).is_some_and(|c| !c.is_whitespace())
                && find_seq(chars, i + 2, "~~").is_some();
            if strike || can_open {
                w.push("~~", hidden.clone());
                strike = !strike;
                i += 2;
                continue;
            }
        }
        if c == '*' {
            if i + 1 < n && chars[i + 1] == '*' {
                w.push("*", literal);
                i += 1;
                continue;
            }
            let can_open = i + 1 < n
                && !chars[i + 1].is_whitespace()
                && find_char(chars, i + 1, '*').is_some();
            if italic || can_open {
                w.push("*", hidden.clone());
                italic = !italic;
                i += 1;
                continue;
            }
        }
        if c == '_' {
            if i + 1 < n && chars[i + 1] == '_' {
                w.push("_", literal);
                i += 1;
                continue;
            }
            let prev_alnum = i > 0 && chars[i - 1].is_alphanumeric();
            let next_alnum = i + 1 < n && chars[i + 1].is_alphanumeric();
            let has_close = find_char(chars, i + 1, '_').is_some();
            if (!prev_alnum || !next_alnum)
                && (italic || (i + 1 < n && !chars[i + 1].is_whitespace() && has_close))
            {
                w.push("_", hidden.clone());
                italic = !italic;
                i += 1;
                continue;
            }
        }

        w.push(&c.to_string(), literal);
        i += 1;
    }
    w.finish();
}

fn hidden_format(line_height: Option<f32>) -> TextFormat {
    TextFormat {
        font_id: FontId::new(1.0, FontFamily::Proportional),
        color: Color32::TRANSPARENT,
        line_height,
        ..Default::default()
    }
}

#[allow(clippy::too_many_arguments)]
pub fn live_layout(
    ui: &egui::Ui,
    text: &str,
    width: f32,
    base_size: f32,
    line_spacing: f32,
    pal: &MacPalette,
) -> Arc<egui::Galley> {
    let has_bold = ui.fonts(|f| f.families().contains(&FontFamily::Name("bold".into())));
    let infos = analyze_lines(text);
    let mut job = LayoutJob::default();
    job.wrap.max_width = width.max(80.0);

    let lines: Vec<&str> = text.split('\n').collect();
    let base_line_h = base_size * line_spacing.max(1.1);

    for (idx, line) in lines.iter().enumerate() {
        let info = infos.get(idx).copied().unwrap_or_else(LineInfo::normal);
        let chars: Vec<char> = line.chars().collect();
        let prefix_len = info.marker_chars.min(chars.len());

        match info.kind {
            LineKind::Heading(level) => {
                let scale = match level {
                    1 => 1.75,
                    2 => 1.5,
                    3 => 1.3,
                    4 => 1.15,
                    5 => 1.06,
                    _ => 1.0,
                };
                let size = base_size * scale;
                let lh = size * 1.3;
                let hidden = hidden_format(Some(lh));
                let heading_lh = Some(lh);
                let mut w = Writer::new(&mut job);
                let indent = info.indent_chars.min(prefix_len);
                if indent > 0 {
                    let normal_indent = inline_fmt(
                        &base_inline(base_size, pal, has_bold, base_line_h),
                        false,
                        false,
                        false,
                        false,
                        false,
                    );
                    let p: String = chars[..indent].iter().collect();
                    w.push(&p, normal_indent);
                }
                if prefix_len > indent {
                    let p: String = chars[indent..prefix_len].iter().collect();
                    w.push(&p, hidden.clone());
                }
                w.finish();
                if prefix_len < chars.len() {
                    let base = InlineBase {
                        size,
                        color: pal.text_primary,
                        bold: true,
                        italic: false,
                        strike: false,
                        code_bg: pal.code_bg,
                        code_color: pal.accent,
                        link_color: pal.accent,
                        has_bold,
                        line_height: heading_lh,
                        hidden,
                    };
                    append_inline(&mut job, &chars[prefix_len..], &base);
                }
            }
            LineKind::Quote => {
                let ws = chars
                    .iter()
                    .take_while(|c| **c == ' ' || **c == '\t')
                    .count();
                let mut w = Writer::new(&mut job);
                if ws > 0 {
                    let spaces: String = chars[..ws].iter().collect();
                    w.push(
                        &spaces,
                        inline_fmt(
                            &base_inline(base_size, pal, has_bold, base_line_h),
                            false,
                            false,
                            false,
                            false,
                            false,
                        ),
                    );
                }
                let mut rest_start = ws;
                if chars.get(ws) == Some(&'>') {
                    let mut bar = TextFormat {
                        font_id: FontId::new(base_size, FontFamily::Proportional),
                        color: pal.accent,
                        line_height: Some(base_line_h),
                        ..Default::default()
                    };
                    bar.background = Color32::TRANSPARENT;
                    w.push(">", bar);
                    rest_start = ws + 1;
                    if chars.get(rest_start) == Some(&' ') {
                        w.push(" ", hidden_format(Some(base_line_h)));
                        rest_start += 1;
                    }
                }
                w.finish();
                if rest_start < chars.len() {
                    let base = InlineBase {
                        size: base_size,
                        color: pal.text_secondary,
                        bold: false,
                        italic: true,
                        strike: false,
                        code_bg: pal.code_bg,
                        code_color: pal.accent,
                        link_color: pal.accent,
                        has_bold,
                        line_height: Some(base_line_h),
                        hidden: hidden_format(Some(base_line_h)),
                    };
                    append_inline(&mut job, &chars[rest_start..], &base);
                }
            }
            LineKind::Code | LineKind::CodeFence => {
                let color = if info.kind == LineKind::CodeFence {
                    pal.text_secondary
                } else {
                    pal.text_primary
                };
                let fmt = TextFormat {
                    font_id: FontId::new(base_size * 0.9, FontFamily::Monospace),
                    color,
                    background: pal.code_bg,
                    line_height: Some(base_size * line_spacing.max(1.15)),
                    ..Default::default()
                };
                let s: String = chars.iter().collect();
                job.append(&s, 0.0, fmt);
            }
            LineKind::Task { .. } | LineKind::Bullet { .. } | LineKind::Rule => {
                let checked = matches!(info.kind, LineKind::Task { checked: true, .. });
                let hidden = hidden_format(Some(base_line_h));
                // Keep the width of the list marker so the text starts after
                // the space where the checkbox or bullet is drawn.
                let marker_fmt = TextFormat {
                    font_id: FontId::new(base_size, FontFamily::Proportional),
                    color: Color32::TRANSPARENT,
                    line_height: Some(base_line_h),
                    ..Default::default()
                };
                let mut w = Writer::new(&mut job);
                let indent = info.indent_chars.min(prefix_len);
                if indent > 0 {
                    let normal_indent = inline_fmt(
                        &base_inline(base_size, pal, has_bold, base_line_h),
                        false,
                        false,
                        false,
                        false,
                        false,
                    );
                    let p: String = chars[..indent].iter().collect();
                    w.push(&p, normal_indent);
                }
                if prefix_len > indent {
                    let p: String = chars[indent..prefix_len].iter().collect();
                    w.push(&p, marker_fmt);
                }
                w.finish();
                if prefix_len < chars.len() {
                    let base = InlineBase {
                        size: base_size,
                        color: if checked {
                            pal.text_secondary
                        } else {
                            pal.text_primary
                        },
                        bold: false,
                        italic: false,
                        strike: matches!(info.kind, LineKind::Task { checked: true, .. }),
                        code_bg: pal.code_bg,
                        code_color: pal.accent,
                        link_color: pal.accent,
                        has_bold,
                        line_height: Some(base_line_h),
                        hidden,
                    };
                    append_inline(&mut job, &chars[prefix_len..], &base);
                }
            }
            LineKind::Table => {
                let base = InlineBase {
                    size: base_size * 0.95,
                    color: pal.text_primary,
                    bold: false,
                    italic: false,
                    strike: false,
                    code_bg: pal.surface_bg,
                    code_color: pal.accent,
                    link_color: pal.accent,
                    has_bold,
                    line_height: Some(base_line_h),
                    hidden: hidden_format(Some(base_line_h)),
                };
                append_inline(&mut job, &chars, &base);
            }
            LineKind::Ordered | LineKind::Normal => {
                let base = base_inline(base_size, pal, has_bold, base_line_h);
                append_inline(&mut job, &chars, &base);
            }
        }

        if idx + 1 < lines.len() {
            let newline_fmt = TextFormat {
                font_id: FontId::new(base_size * 0.6, FontFamily::Proportional),
                color: Color32::TRANSPARENT,
                line_height: Some(base_line_h * 0.35),
                ..Default::default()
            };
            job.append("\n", 0.0, newline_fmt);
        }
    }

    ui.fonts(|f| f.layout_job(job))
}

fn base_inline(base_size: f32, pal: &MacPalette, has_bold: bool, line_h: f32) -> InlineBase {
    InlineBase {
        size: base_size,
        color: pal.text_primary,
        bold: false,
        italic: false,
        strike: false,
        code_bg: pal.code_bg,
        code_color: pal.accent,
        link_color: pal.accent,
        has_bold,
        line_height: Some(line_h),
        hidden: hidden_format(Some(line_h)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_parse_basic() {
        let segs = parse_inline("**bold** and *it* and `code` and [[Page|Alias]]");
        assert!(segs.iter().any(|s| s.bold && s.text == "bold"));
        assert!(segs.iter().any(|s| s.italic && s.text == "it"));
        assert!(segs.iter().any(|s| s.code && s.text == "code"));
        assert!(
            segs.iter()
                .any(|s| matches!(&s.link, Some(InlineLink::Wiki { target }) if target == "Page"))
        );
    }

    #[test]
    fn line_analysis() {
        assert!(matches!(analyze_line("# Title").kind, LineKind::Heading(1)));
        assert_eq!(analyze_line("## Title").marker_chars, 3);
        assert!(matches!(
            analyze_line("- [x] done").kind,
            LineKind::Task {
                checked: true,
                indent: 0
            }
        ));
        assert_eq!(analyze_line("- [ ] todo").marker_chars, 6);
        assert!(matches!(
            analyze_line("- item").kind,
            LineKind::Bullet { indent: 0 }
        ));
        assert!(matches!(
            analyze_line("  - item").kind,
            LineKind::Bullet { indent: 2 }
        ));
        assert!(matches!(analyze_line("---").kind, LineKind::Rule));
        assert!(matches!(analyze_line("1. one").kind, LineKind::Ordered));
        assert!(matches!(analyze_line("> quote").kind, LineKind::Quote));
        assert!(matches!(analyze_line("| a | b |").kind, LineKind::Table));
    }

    #[test]
    fn fences_are_tracked() {
        let infos = analyze_lines("```\n# not heading\n```\n# heading");
        assert_eq!(infos[0].kind, LineKind::CodeFence);
        assert_eq!(infos[1].kind, LineKind::Code);
        assert_eq!(infos[2].kind, LineKind::CodeFence);
        assert_eq!(infos[3].kind, LineKind::Heading(1));
    }

    #[test]
    fn images_parse() {
        assert_eq!(
            parse_image("![alt text](pics/a.png)"),
            Some(("alt text".to_string(), "pics/a.png".to_string()))
        );
        assert!(parse_image("text ![a](b.png)").is_none());
    }
}
