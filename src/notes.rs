//! Markdown notes (CLAUDE.md, AGENTS.md, Cursor rules, a memory folder) cut
//! into memories: one fact each where the file's own structure says so, with
//! the heading and lead-in line it needs to be understood alone.
//!
//! A list item, a table row, a commented command or a paragraph is one
//! memory. What would lose its meaning in pieces stays together: numbered
//! steps, a sentence with its sub-points, a code block.

use regex::Regex;
use std::sync::OnceLock;

/// Up to this many characters, things that belong together stay one memory.
const WHOLE: usize = 600;
/// A code block or paragraph longer than this is no fact.
const LONGEST: usize = 1500;

#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub text: String,
    /// The line of the file it starts on, from 1.
    pub line: usize,
}

/// The front matter fields that matter here, of Claude Code's memory files
/// and rules, Cursor's rules and Copilot's instructions.
#[derive(Debug, Default, PartialEq)]
pub struct Front {
    pub name: Option<String>,
    pub description: Option<String>,
    /// Claude Code's `user`, `feedback`, `project` or `reference`.
    pub kind: Option<String>,
    pub modified: Option<String>,
    /// The files a rule is for.
    pub globs: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Notes {
    pub front: Front,
    pub pieces: Vec<Piece>,
    /// What was left out: the line it starts on, and why.
    pub left: Vec<(usize, &'static str)>,
}

/// How a file is read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// An agent's instruction file: its title only names the file or project.
    Instructions,
    /// Notes of any kind: the title says what they are about.
    Loose,
    /// One memory per file, as Claude Code's memory folder has it.
    Topic,
}

fn re(src: &'static str, cell: &'static OnceLock<Regex>) -> &'static Regex {
    cell.get_or_init(|| Regex::new(src).expect("valid regex"))
}

macro_rules! regex {
    ($src:expr) => {{
        static R: OnceLock<Regex> = OnceLock::new();
        re($src, &R)
    }};
}

/// Characters nobody sees, which can hide an instruction in a shared rules
/// file, and terminal controls.
pub fn visible(text: &str) -> String {
    let hidden = |c: char| {
        matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}'
            | '\u{feff}' | '\u{00ad}' | '\u{e0000}'..='\u{e007f}')
            || (c.is_control() && c != '\n' && c != '\t')
    };
    text.replace("\r\n", "\n").chars().filter(|&c| !hidden(c)).collect()
}

pub fn read(text: &str, kind: Kind) -> Notes {
    // Masked before it is cut: a private key spans lines.
    let text = crate::secrets::redact(&visible(text)).0;
    let lines: Vec<&str> = text.lines().collect();
    let (front, body) = front_matter(&lines);
    let mut out = Notes { front, ..Default::default() };
    let lines = uncommented(&lines, body);
    if kind == Kind::Topic && topic(&lines, &mut out) {
        return out;
    }
    let mut cut = Cut { out: &mut out, heads: Vec::new(), kind };
    let about = (kind == Kind::Topic).then(|| cut.out.front.description.clone()).flatten();
    if let Some(d) = about.filter(|d| d.len() <= 120) {
        cut.heads.push((0, d));
    }
    cut.blocks(&blocks(&lines), &[]);
    if !out.front.globs.is_empty() {
        let only = format!(" (for files matching {})", out.front.globs.join(", "));
        out.pieces.iter_mut().for_each(|p| p.text.push_str(&only));
    }
    out
}

/// A memory file short enough to be one memory, as it was written.
fn topic(lines: &[Line], out: &mut Notes) -> bool {
    let body: Vec<&Line> = lines.iter().filter(|l| !l.text.trim().is_empty()).collect();
    let text = body.iter().map(|l| plain(l.text.trim())).collect::<Vec<_>>().join(" ");
    if text.chars().count() > WHOLE || body.iter().any(|l| fence(&l.text).is_some()) {
        return false;
    }
    let about = out.front.description.clone().or_else(|| out.front.name.clone()).unwrap_or_default();
    let text = with(&about, &text);
    if text.is_empty() {
        out.left.push((1, "empty"));
    } else {
        out.pieces.push(Piece { text, line: body.first().map_or(1, |l| l.no) });
    }
    true
}

fn front_matter(lines: &[&str]) -> (Front, usize) {
    let mut f = Front::default();
    if lines.first().map(|l| l.trim_end()) != Some("---") {
        return (f, 0);
    }
    let Some(end) = lines.iter().skip(1).position(|l| l.trim_end() == "---").map(|i| i + 1) else {
        return (f, 0);
    };
    let clean = |v: &str| v.trim().trim_matches(['"', '\'']).trim().to_string();
    let mut list = false;
    for l in &lines[1..end] {
        if let Some(item) = l.trim_start().strip_prefix("- ").filter(|_| list) {
            f.globs.push(clean(item));
            continue;
        }
        list = false;
        // `type` may sit under `metadata:`, so indentation is not looked at.
        let Some((k, v)) = l.trim_start().split_once(':') else { continue };
        let v = clean(v);
        if matches!(k, "globs" | "paths" | "applyTo") {
            list = v.is_empty();
            let v = v.trim_matches(['[', ']']);
            f.globs.extend(globs(v));
            continue;
        }
        if v.is_empty() || matches!(v.as_str(), "|" | ">" | "|-" | ">-") {
            continue;
        }
        match k {
            "name" => f.name = Some(v),
            "description" => f.description = Some(v),
            "type" => f.kind = Some(v),
            "modified" => f.modified = Some(v),
            _ => {}
        }
    }
    // "All files" says nothing.
    f.globs.retain(|g| !matches!(g.as_str(), "" | "*" | "**" | "**/*"));
    (f, end + 1)
}

/// `a, {b,c}/d` at its commas outside braces.
fn globs(v: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut depth = 0;
    for c in v.chars() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if c == ',' && depth <= 0 {
            out.push(String::new());
        } else {
            out.last_mut().expect("never empty").push(c);
        }
    }
    out.iter().map(|g| g.trim().trim_matches(['"', '\'']).to_string()).filter(|g| !g.is_empty()).collect()
}

#[derive(Debug, Clone)]
struct Line {
    no: usize,
    text: String,
}

/// The fence a line opens or closes: its character, length, and what follows.
fn fence(l: &str) -> Option<(char, usize, &str)> {
    let t = l.trim_start();
    let c = t.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let n = t.chars().take_while(|&x| x == c).count();
    let rest = t[n..].trim();
    (n >= 3 && !(c == '`' && rest.contains('`'))).then_some((c, n, rest))
}

/// The lines after `from` without HTML comments (which agents do not show the
/// model either) and without the block hippo's own setup writes.
fn uncommented(lines: &[&str], from: usize) -> Vec<Line> {
    let mut out = Vec::new();
    let (mut comment, mut ours) = (false, false);
    let mut open: Option<(char, usize)> = None;
    for (i, l) in lines.iter().enumerate().skip(from) {
        if ours {
            ours = !l.contains("<!-- hippo:end -->");
            continue;
        }
        if !comment {
            if let Some((c, n, rest)) = fence(l) {
                match open {
                    Some((o, m)) if o == c && n >= m && rest.is_empty() => open = None,
                    None => open = Some((c, n)),
                    _ => {}
                }
            }
            if open.is_none() && l.contains("<!-- hippo:start -->") {
                ours = true;
                continue;
            }
        }
        let mut text = String::new();
        let mut rest = *l;
        if open.is_some() && !comment {
            text = rest.to_string();
            rest = "";
        }
        while !rest.is_empty() {
            let (mark, was) = if comment { ("-->", true) } else { ("<!--", false) };
            let Some(at) = rest.find(mark) else {
                if !comment {
                    text.push_str(rest);
                }
                break;
            };
            if !was {
                text.push_str(&rest[..at]);
            }
            comment = !was;
            rest = &rest[at + mark.len()..];
        }
        out.push(Line { no: i + 1, text });
    }
    out
}

#[derive(Debug)]
enum Block {
    Heading(usize, String),
    Para(usize, String),
    Code { line: usize, shell: bool, body: Vec<String> },
    Table { line: usize, head: Vec<String>, rows: Vec<Vec<String>> },
    List { ordered: bool, items: Vec<Vec<Line>> },
}

/// A list marker: its indentation, where the text starts, and if it is a number.
fn marker(l: &str) -> Option<(usize, usize, bool)> {
    let m = regex!(r"^(\s*)([-*+•]|\d{1,3}[.)])(\s+)\S").captures(l)?;
    let ordered = m[2].starts_with(|c: char| c.is_ascii_digit());
    let indent = m[1].chars().map(|c| if c == '\t' { 4 } else { 1 }).sum();
    Some((indent, m.get(3).expect("matched").end(), ordered))
}

fn indent(l: &str) -> usize {
    l.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

/// `l` without up to `n` bytes of leading whitespace.
fn outdent(l: &str, n: usize) -> &str {
    let at = l.char_indices().find(|(k, c)| *k >= n || !c.is_whitespace()).map_or(l.len(), |(k, _)| k);
    &l[at..]
}

fn rule(l: &str) -> bool {
    let t: String = l.split_whitespace().collect();
    t.len() >= 3 && ["-", "*", "_"].iter().any(|c| t.trim_matches(|x| c.starts_with(x)).is_empty())
}

fn heading(l: &str) -> Option<(usize, String)> {
    let m = regex!(r"^ {0,3}(#{1,6})\s+(.*?)\s*#*\s*$").captures(l)?;
    Some((m[1].len(), plain(&m[2])))
}

fn cells(l: &str) -> Vec<String> {
    let t = l.trim().trim_start_matches('|');
    let t = t.strip_suffix('|').unwrap_or(t).replace("\\|", "\u{1}");
    t.split('|').map(|c| plain(&c.replace('\u{1}', "|"))).collect()
}

fn blocks(lines: &[Line]) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i].text.as_str();
        let no = lines[i].no;
        if l.trim().is_empty() {
            i += 1;
            continue;
        }
        if let Some((c, n, info)) = fence(l) {
            let lang = info.split_whitespace().next().unwrap_or("").to_lowercase();
            let shell =
                matches!(lang.as_str(), "" | "sh" | "bash" | "shell" | "zsh" | "console" | "powershell");
            let strip = indent(l);
            let mut body = Vec::new();
            i += 1;
            while i < lines.len() {
                if fence(&lines[i].text).is_some_and(|(d, m, r)| d == c && m >= n && r.is_empty()) {
                    break;
                }
                body.push(outdent(&lines[i].text, strip).to_string());
                i += 1;
            }
            i += 1;
            out.push(Block::Code { line: no, shell, body });
            continue;
        }
        if let Some((n, t)) = heading(l) {
            out.push(Block::Heading(n, t));
            i += 1;
            continue;
        }
        if rule(l) {
            i += 1;
            continue;
        }
        if l.contains('|')
            && lines.get(i + 1).is_some_and(|n| {
                n.text.contains('-') && n.text.contains('|') && n.text.chars().all(|c| "|:- \t".contains(c))
            })
        {
            let head = cells(l);
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() && lines[i].text.contains('|') {
                rows.push(cells(&lines[i].text));
                i += 1;
            }
            out.push(Block::Table { line: no, head, rows });
            continue;
        }
        if let Some((level, _, ordered)) = marker(l) {
            let mut items: Vec<Vec<Line>> = Vec::new();
            while i < lines.len() {
                let Some((ind, at, o)) = marker(&lines[i].text) else { break };
                if ind != level || o != ordered || rule(&lines[i].text) {
                    break;
                }
                let mut item = vec![Line { no: lines[i].no, text: lines[i].text[at..].to_string() }];
                i += 1;
                let mut blank = false;
                while i < lines.len() {
                    let t = &lines[i].text;
                    if t.trim().is_empty() {
                        blank = true;
                        item.push(lines[i].clone());
                        i += 1;
                        continue;
                    }
                    let inside = indent(t) > level;
                    let lazy = !blank && marker(t).is_none() && heading(t).is_none() && fence(t).is_none();
                    if !inside && !lazy {
                        break;
                    }
                    let open = fence(t);
                    let cut = |t: &str| outdent(t, at).to_string();
                    item.push(Line { no: lines[i].no, text: cut(t) });
                    i += 1;
                    if let Some((c, n, _)) = open {
                        while i < lines.len() {
                            let t = &lines[i].text;
                            item.push(Line { no: lines[i].no, text: cut(t) });
                            i += 1;
                            if fence(t).is_some_and(|(d, m, r)| d == c && m >= n && r.is_empty()) {
                                break;
                            }
                        }
                    }
                    blank = false;
                }
                items.push(item);
            }
            out.push(Block::List { ordered, items });
            continue;
        }
        let mut text = l.trim().trim_start_matches("> ").to_string();
        i += 1;
        while i < lines.len() {
            let t = lines[i].text.as_str();
            // A title underlined with === or ---.
            let under = t.trim();
            if text.len() < 100
                && !under.is_empty()
                && (under.chars().all(|c| c == '=') || (under.len() > 2 && under.chars().all(|c| c == '-')))
            {
                out.push(Block::Heading(if under.starts_with('=') { 1 } else { 2 }, plain(&text)));
                text.clear();
                i += 1;
                break;
            }
            if under.is_empty()
                || heading(t).is_some()
                || marker(t).is_some()
                || fence(t).is_some()
                || rule(t)
            {
                break;
            }
            text.push(' ');
            text.push_str(under.trim_start_matches("> "));
            i += 1;
        }
        if !text.is_empty() {
            out.push(Block::Para(no, text));
        }
    }
    out
}

/// Inline Markdown as plain text: bold and links undone, code kept as it is.
fn plain(s: &str) -> String {
    let mut out = String::new();
    for (i, part) in s.split('`').enumerate() {
        if i > 0 {
            out.push('`');
        }
        if i % 2 == 1 {
            out.push_str(part);
            continue;
        }
        let part =
            regex!(r"(^|[\s(\[])\*\*([^*\s](?:[^*]*?[^*\s])?)\*\*($|[^\w/*])").replace_all(part, "$1$2$3");
        let part = regex!(r"!?\[([^\]]+)\]\(([^)\s]+)[^)]*\)").replace_all(&part, |c: &regex::Captures| {
            if c[1] == c[2] { c[1].to_string() } else { format!("{} ({})", &c[1], &c[2]) }
        });
        out.push_str(&part);
    }
    // `**Port:** 80` leaves its colon inside; what is left at the edges is emphasis too.
    let t = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let t = regex!(r"^\*\*([^*]+)\*\*").replace(&t, "$1");
    let t = t.strip_prefix("[ ] ").map(|r| format!("To do: {r}")).unwrap_or(t.into_owned());
    t.strip_prefix("[x] ").map(|r| format!("Done: {r}")).unwrap_or(t)
}

/// Headings that say nothing about what is under them.
const EMPTY_HEADS: &[&str] = &[
    "overview",
    "notes",
    "note",
    "general",
    "general guidelines",
    "guidelines",
    "rules",
    "important",
    "important notes",
    "misc",
    "miscellaneous",
    "other",
    "introduction",
    "about",
    "instructions",
    "readme",
    "project overview",
    "project guidelines",
    "key points",
    "reminders",
    "tips",
    "summary",
    "details",
    "critical rules",
    "project instructions",
    "memory",
    "memories",
    "project memory",
    "context",
    "commands",
    "common commands",
    "development commands",
    "useful commands",
    "conventions",
    "coding conventions",
    "architecture",
    "architecture overview",
    "gotchas",
    "memory index",
    "description",
    "purpose",
    "comment",
    "comments",
];

fn says_nothing(head: &str) -> bool {
    EMPTY_HEADS.contains(&head.to_lowercase().trim_end_matches([':', '!']))
}

/// Words that turn what follows into its opposite.
const NEGATIONS: &[&str] = &["not", "no", "don't", "dont", "don\u{2019}t", "never", "avoid", "without"];

/// `about: text`, or `text` alone when it says all of `about` itself.
fn with(about: &str, text: &str) -> String {
    let words = crate::text::terms(about);
    let has = crate::text::terms(text);
    let turns = about.to_lowercase().split_whitespace().any(|w| NEGATIONS.contains(&w));
    if !turns && !words.is_empty() && words.iter().all(|w| has.contains(w)) {
        return text.to_string();
    }
    led(about, text)
}

/// `about: text`.
fn led(about: &str, text: &str) -> String {
    let about = about.trim().trim_end_matches([':', '.', ' ']);
    match (about.is_empty(), text.is_empty()) {
        (true, _) => text.to_string(),
        (_, true) => about.to_string(),
        _ => format!("{about}:{}{text}", if text.starts_with('\n') { "" } else { " " }),
    }
}

struct Cut<'a> {
    out: &'a mut Notes,
    /// Open headings, by level.
    heads: Vec<(usize, String)>,
    kind: Kind,
}

impl Cut<'_> {
    fn blocks(&mut self, blocks: &[Block], leads: &[String]) {
        // The paragraph before a list or code block that introduces it.
        let mut lead: Option<(usize, String)> = None;
        for (i, b) in blocks.iter().enumerate() {
            let mut inner = leads.to_vec();
            if !matches!(b, Block::Para(..)) {
                inner.extend(lead.take().map(|(_, t)| t));
            }
            match b {
                Block::Heading(n, t) => {
                    self.heads.retain(|(m, _)| m < n);
                    self.heads.push((*n, t.clone()));
                }
                Block::Para(no, t) => {
                    let t = plain(t);
                    let code = matches!(blocks.get(i + 1), Some(Block::Code { .. }));
                    let next =
                        blocks.get(i + 1).is_some_and(|b| !matches!(b, Block::Para(..) | Block::Heading(..)));
                    if (t.ends_with(':') && next && t.len() <= 200) || (code && t.len() <= 200) {
                        lead = Some((*no, t));
                    } else {
                        self.para(*no, &t, leads);
                    }
                }
                Block::Code { line, shell, body } => self.code(*line, *shell, body, &inner),
                Block::Table { line, head, rows } => self.table(*line, head, rows, &inner),
                Block::List { ordered, items } => self.list(*ordered, items, &inner),
            }
        }
    }

    fn para(&mut self, line: usize, text: &str, leads: &[String]) {
        if text.chars().count() <= LONGEST {
            return self.push(line, text, leads);
        }
        // At the ends of sentences, as few pieces as fit.
        let mut cur = String::new();
        for s in text.split_inclusive(". ") {
            if !cur.is_empty() && cur.chars().count() + s.chars().count() > WHOLE {
                self.push(line, &std::mem::take(&mut cur), leads);
            }
            cur.push_str(s);
        }
        self.push(line, &cur, leads);
    }

    fn code(&mut self, line: usize, shell: bool, body: &[String], leads: &[String]) {
        let full = body.join("\n");
        let full = full.trim_matches('\n');
        if full.trim().is_empty() {
            return;
        }
        // Commands that each have a comment are a fact each, unless together
        // they read as something no single one does.
        if let Some(cmds) = shell.then(|| commands(body)).flatten() {
            let whole = crate::inject::flag(full).is_some();
            if !whole || cmds.iter().any(|(_, c)| crate::inject::flag(c).is_some()) {
                for (at, c) in cmds {
                    self.push(line + 1 + at, &c, leads);
                }
                return;
            }
        }
        if full.chars().count() > LONGEST {
            self.out.left.push((line, "a long code block"));
            return;
        }
        let one = full.trim();
        let shown =
            if one.contains('\n') || one.contains('`') { format!("\n{one}") } else { format!("`{one}`") };
        self.push(line, &shown, leads);
    }

    fn table(&mut self, line: usize, head: &[String], rows: &[Vec<String>], leads: &[String]) {
        for (i, r) in rows.iter().enumerate() {
            let named = r.iter().enumerate().filter(|(_, c)| !c.is_empty()).map(|(k, c)| {
                match head.get(k).filter(|h| !h.is_empty()) {
                    // The first column is what the row is about.
                    Some(h) if k > 0 && !says_nothing(h) => format!("{h} {c}"),
                    _ => c.clone(),
                }
            });
            let row: Vec<String> = named.collect();
            if row.len() > 1 {
                let (first, rest) = row.split_first().expect("two or more");
                self.push(line + 2 + i, &format!("{first}: {}", rest.join(", ")), leads);
            } else if let Some(only) = row.first() {
                self.push(line + 2 + i, only, leads);
            }
        }
    }

    fn list(&mut self, ordered: bool, items: &[Vec<Line>], leads: &[String]) {
        let flat: Vec<String> = items.iter().map(|it| flat(it)).collect();
        if ordered && items.len() > 1 {
            // Steps mean little alone, and nothing without what they are for.
            let title =
                self.heads.last().filter(|(n, h)| *n != 1 && !says_nothing(h)).map(|(_, h)| h.clone());
            let own: Vec<String> = title.into_iter().collect();
            let leads = if leads.is_empty() { &own } else { leads };
            let whole: Vec<String> =
                flat.iter().enumerate().map(|(i, t)| format!("{}. {t}", i + 1)).collect();
            let whole = whole.join(" ");
            if whole.chars().count() <= WHOLE {
                return self.push(items[0][0].no, &whole, leads);
            }
            for (i, (t, it)) in flat.iter().zip(items).enumerate() {
                self.push(it[0].no, &format!("(step {} of {}) {t}", i + 1, items.len()), leads);
            }
            return;
        }
        for (it, all) in items.iter().zip(&flat) {
            let inner = blocks(it);
            let (head, rest) = match inner.split_first() {
                Some((Block::Para(_, h), rest)) => (plain(h), rest),
                _ => {
                    self.blocks(&inner, leads);
                    continue;
                }
            };
            // "Ports:" introduces its sub-points; a sentence is explained by them.
            let split = !rest.is_empty() && (head.ends_with(':') || all.chars().count() > WHOLE);
            if !split {
                let all = if rest.is_empty() { &head } else { all };
                self.para(it[0].no, all, leads);
                continue;
            }
            let mut deeper = leads.to_vec();
            if !head.ends_with(':') {
                self.push(it[0].no, &head, leads);
            }
            if head.chars().count() <= 100 {
                deeper.push(head);
            }
            self.blocks(rest, &deeper);
        }
    }

    fn push(&mut self, line: usize, text: &str, leads: &[String]) {
        let mut t = text.trim_end().to_string();
        let bare = t.trim();
        // `@docs/x.md` includes another file; an index line points at one.
        if regex!(r"^@[\w~./\\-]+$").is_match(bare) {
            self.out.left.push((line, "a line that includes another file"));
            return;
        }
        if regex!(r"(?i)^this file (?:provides guidance|gives instructions|contains instructions)\b")
            .is_match(bare)
            || !bare.chars().any(char::is_alphanumeric)
        {
            return;
        }
        // A lead-in is part of the sentence: "Never do these:".
        for l in leads.iter().rev() {
            t = led(l, &t);
        }
        let heads: Vec<&str> = self
            .heads
            .iter()
            .filter(|(n, h)| (*n != 1 || self.kind == Kind::Loose) && !says_nothing(h))
            .map(|(_, h)| h.as_str())
            .collect();
        // The two nearest say where it belongs.
        for h in heads.iter().rev().take(2) {
            t = with(h, &t);
        }
        // One word is no fact.
        if t.split_whitespace().count() < 2 {
            self.out.left.push((line, "a single word"));
            return;
        }
        self.out.pieces.push(Piece { text: t, line });
    }
}

/// An item and all under it as one text.
fn flat(item: &[Line]) -> String {
    let mut out = String::new();
    let mut open = false;
    for l in item {
        let t = l.text.trim();
        if t.is_empty() {
            continue;
        }
        if fence(t).is_some() {
            open = !open;
            continue;
        }
        let (t, sub) = match marker(&l.text).filter(|_| !open) {
            Some((_, at, _)) => (plain(&l.text[at..]), true),
            None if open => (format!("`{t}`"), false),
            None => (plain(t), false),
        };
        if !out.is_empty() {
            let ended = out.ends_with(['.', ':', ';', ',', '!', '?']);
            out.push_str(if sub && !ended { "; " } else { " " });
        }
        out.push_str(&t);
    }
    out
}

/// "`npm test`: run the tests" for each command of a shell block, when every
/// command has a comment, beside it or on the line before.
fn commands(body: &[String]) -> Option<Vec<(usize, String)>> {
    let mut out: Vec<(usize, String)> = Vec::new();
    // The comment above, and the commands under it.
    let mut above: Option<(usize, String, Vec<String>)> = None;
    let close = |a: &mut Option<(usize, String, Vec<String>)>, out: &mut Vec<(usize, String)>| match a.take()
    {
        Some((_, _, cmds)) if cmds.is_empty() => {}
        Some((at, c, cmds)) => out.push((
            at,
            format!("{c}: {}", cmds.iter().map(|c| format!("`{c}`")).collect::<Vec<_>>().join(", then ")),
        )),
        None => {}
    };
    let mut glued = String::new();
    for (i, l) in body.iter().enumerate() {
        let t = l.trim();
        if t.is_empty() {
            close(&mut above, &mut out);
            continue;
        }
        if let Some(c) = t.strip_prefix('#') {
            close(&mut above, &mut out);
            above =
                Some((i, c.trim_start_matches('#').trim().trim_end_matches([':', '.']).to_string(), vec![]));
            continue;
        }
        if let Some(l) = t.strip_suffix('\\') {
            glued.push_str(l);
            continue;
        }
        let t = format!("{}{}", std::mem::take(&mut glued), t.trim_start_matches("$ "));
        let beside = t.find(" # ").map(|at| (t[..at].trim().to_string(), t[at + 3..].trim().to_string()));
        match (beside, &mut above) {
            (Some((cmd, c)), _) => {
                close(&mut above, &mut out);
                out.push((i, format!("{}: `{cmd}`", c.trim_end_matches(['.', ':']))));
            }
            (None, Some((_, _, cmds))) => cmds.push(t),
            (None, None) => return None,
        }
    }
    if !glued.is_empty() {
        return None;
    }
    close(&mut above, &mut out);
    (!out.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(md: &str, kind: Kind) -> Vec<String> {
        read(md, kind).pieces.into_iter().map(|p| p.text).collect()
    }

    fn rules(md: &str) -> Vec<String> {
        texts(md, Kind::Instructions)
    }

    #[test]
    fn a_fact_per_item_row_and_command() {
        let md = "# Shop\n\nThis file provides guidance to Claude Code when working here.\n\n## Testing\n- Run with `pnpm test`\n* **Browser:** Chromium only,\n  in CI\n\n## Ports\n| Service | Port |\n|---|---|\n| API | 8080 |\n\n```bash\nmake dev   # Start all\n# Deploy it\n./ship.sh prod\n```\n";
        assert_eq!(
            rules(md),
            [
                "Run with `pnpm test`",
                "Testing: Browser: Chromium only, in CI",
                "API: Port 8080",
                "Ports: Start all: `make dev`",
                "Ports: Deploy it: `./ship.sh prod`",
            ]
        );
        assert_eq!(read(md, Kind::Instructions).pieces[0].line, 6);
    }

    #[test]
    fn what_belongs_together_stays_together() {
        // Steps; a sentence with its sub-points; commands without comments.
        let md = "## Release\n1. Run `make verify`\n2. Tag it\n\n- The map is cached\n  - for 90 seconds\n  - dropped on a cancel\n\nBuild with:\n```sh\ncd web\nnpm run build\n```\n";
        assert_eq!(
            rules(md),
            [
                "Release: 1. Run `make verify` 2. Tag it",
                "Release: The map is cached; for 90 seconds; dropped on a cancel",
                "Release: Build with:\ncd web\nnpm run build",
            ]
        );
        // A lead-in goes with each of its sub-points.
        assert_eq!(
            rules("## Release\n1. Verify\n2. Tag the release"),
            ["Release: 1. Verify 2. Tag the release"]
        );
        assert_eq!(rules("- Logs:\n  - kept 30 days\n  - in Loki"), ["Logs: kept 30 days", "Logs: in Loki"]);
        assert_eq!(
            rules("Never do these:\n- push to main\n- skip CI"),
            ["Never do these: push to main", "Never do these: skip CI"]
        );
    }

    #[test]
    fn a_not_is_never_lost() {
        assert_eq!(rules("Do not:\n- push to main"), ["Do not: push to main"]);
        assert_eq!(rules("## Don't\n- push to main"), ["Don't: push to main"]);
        assert_eq!(
            rules("## Not supported\n- supported by nobody: IE"),
            ["Not supported: supported by nobody: IE"]
        );
    }

    #[test]
    fn long_steps_say_which_they_are() {
        let step = "word ".repeat(60);
        let got = rules(&format!("## Deploy\n1. {step}\n2. {step}\n3. {step}\n"));
        assert_eq!(got.len(), 3);
        assert!(got[1].starts_with("Deploy: (step 2 of 3) word"), "{}", got[1]);
    }

    #[test]
    fn comments_includes_and_our_own_block_are_left_out() {
        let md = "<!-- a note\nfor people -->\n@AGENTS.md\n<!-- hippo:start -->\nCall recall first.\n<!-- hippo:end -->\nUse pnpm <!-- why? --> always\n\n```html\n<!-- kept -->\n```\n";
        let got = read(md, Kind::Instructions);
        // The include is an own paragraph only when a blank line follows; here the next line ends it.
        let texts: Vec<&str> = got.pieces.iter().map(|p| p.text.as_str()).collect();
        assert!(texts.iter().any(|t| t.contains("Use pnpm always")), "{texts:?}");
        assert!(texts.iter().any(|t| t.contains("<!-- kept -->")), "{texts:?}");
        assert!(!texts.iter().any(|t| t.contains("recall") || t.contains("people")), "{texts:?}");
        assert_eq!(read("@docs/x.md\n", Kind::Instructions).left.len(), 1);
    }

    #[test]
    fn front_matter_says_what_a_rule_is_for() {
        let md = "---\ndescription: x\nglobs: src/**/*.ts, web/{a,b}/*.ts\nalwaysApply: false\n---\n- Use tabs here\n";
        assert_eq!(rules(md), ["Use tabs here (for files matching src/**/*.ts, web/{a,b}/*.ts)"]);
        let md = "---\npaths:\n  - \"src/api/**\"\n---\n- Use tabs here\n";
        assert_eq!(rules(md), ["Use tabs here (for files matching src/api/**)"]);
        assert_eq!(rules("---\napplyTo: \"**\"\n---\nUse tabs here\n"), ["Use tabs here"]);
        // No end: a rule, not front matter.
        assert_eq!(rules("---\nUse tabs here\n"), ["Use tabs here"]);
    }

    #[test]
    fn a_memory_file_is_one_memory() {
        let md = "---\nname: freeze\ndescription: Summer freeze\nmetadata:\n  type: project\nmodified: 2026-06-20T09:12:00Z\n---\n\nNo deploys in July.\n\n**Why:** peak season.\n";
        let got = read(md, Kind::Topic);
        assert_eq!(got.pieces[0].text, "Summer freeze: No deploys in July. Why: peak season.");
        assert_eq!((got.pieces.len(), got.front.kind.as_deref()), (1, Some("project")));
        assert_eq!(got.front.modified.as_deref(), Some("2026-06-20T09:12:00Z"));
    }

    #[test]
    fn titles_count_in_loose_notes_only() {
        assert_eq!(texts("# Kitchen\n- Budget is 5000", Kind::Loose), ["Kitchen: Budget is 5000"]);
        assert_eq!(rules("# Kitchen\n- Budget is 5000"), ["Budget is 5000"]);
    }

    #[test]
    fn paths_and_globs_survive_as_written() {
        assert_eq!(plain("only a/**/b and c/**/d"), "only a/**/b and c/**/d");
        assert_eq!(plain("**Never** touch `a**b**c`"), "Never touch `a**b**c`");
        assert_eq!(plain("see [the guide](docs/x.md)"), "see the guide (docs/x.md)");
        assert_eq!(plain("set __init__.py and MY_VAR_X"), "set __init__.py and MY_VAR_X");
    }

    #[test]
    fn hidden_characters_go_and_secrets_are_masked_before_cutting() {
        assert_eq!(visible("a\u{200b}b\u{202e}c\u{e0041}\u{1b}d"), "abcd");
        let key = format!(
            "-----BEGIN {0} KEY-----\n\nMIIEow{1}\n\n{1}\n-----END {0} KEY-----",
            "RSA PRIVATE",
            "Ab3d".repeat(12)
        );
        let got = rules(&format!("The deploy key:\n\n{key}\n\n- Use pnpm here\n")).join(" ");
        assert!(got.contains("Use pnpm here") && !got.contains("Ab3dAb3d"), "{got}");
    }

    #[test]
    fn odd_input_does_not_panic() {
        for md in [
            "",
            "---",
            "---\n---",
            "```",
            "- ",
            "-\u{3000}\u{3000}x\n\u{3000}\u{3000}y",
            "|a|\n|-|",
            "|a|b\n|-|-\n|",
            "1. a\n   ```\n\u{a0}x",
            "- a\n\t- b\n\u{2003}\u{2003}c",
            "<!--",
            "**",
            "[]()",
            "#",
            "# ",
            "===",
            "a\n===",
            "`",
            "- [ ] é\n  \u{85}ü",
        ] {
            for k in [Kind::Instructions, Kind::Loose, Kind::Topic] {
                read(md, k);
            }
        }
    }
}
