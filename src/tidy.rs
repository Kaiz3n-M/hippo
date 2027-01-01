//! `hippo-mem tidy`: find live memories that say the same thing twice, or an old
//! and a new value of one attribute, and propose keeping one of each group.
//!
//! A wrong merge hides a true fact, while a missed one only leaves a line of
//! clutter. Only what is surely the same (`same`: the same words in the same
//! order) is merged without a question. Word overlap cannot know the rest, so
//! what the rules below find is a proposal that somebody takes or leaves:
//!
//! - **May be the same:** one memory's content words are all in the other ("We
//!   deploy to Fly.io" / "The shop deploys to Fly.io from main"). The more
//!   complete one is kept, so nothing is lost.
//! - **May be an older value:** the same sentence with exactly one value swapped ("User's
//!   editor is Helix" / "User's editor is Neovim"). The value must look like
//!   a value (a name, a number, a known tool), sit in the same place in both,
//!   and something besides the subject must be shared (the attribute: "editor",
//!   "lives", "listens"). The newest is kept. Two swaps ("Staging API listens
//!   on 8080" / "Production API listens on 9090") are two different facts.
//! - Never when one side is negated, contrasted or marked as past ("not",
//!   "never", "instead of", "no longer", "dropped") and the other is not.
//! - Never between two different keys. Across a project and global memory,
//!   only duplicates, and the global copy is the one kept.
//!
//! Merging supersedes, as a keyed update does: nothing is deleted, and
//! `hippo-mem tidy --undo` brings the superseded memories back.

use crate::embed::{self, Embedder};
use crate::engine::Engine;
use crate::glossary;
use crate::text;
use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

/// Tag added to memories that a tidy superseded, so `--undo` finds them.
pub const TAG: &str = "tidied";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The same words (`same`): merged without a question.
    Same,
    /// Perhaps the same fact, worded differently.
    Duplicate,
    /// Perhaps an older value of the same attribute.
    Update,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Same => "duplicate",
            Kind::Duplicate => "may be the same",
            Kind::Update => "may be an older value",
        }
    }
}

/// Sentence cosine (static embeddings) a duplicate needs, when vectors exist.
/// Rewordings with the same content words score 0.6 to 0.99 on our pairs;
/// it stops a short memory from being swallowed by a long one about
/// something else. Updates have no such floor: swapping the value moves the
/// vector a lot ("editor is Helix" / "editor is Neovim" is 0.47), so their
/// rules are structural only.
pub const DUP_COS: f32 = 0.5;

/// Negations and words that flip or qualify a statement. Two memories that
/// differ in these are never merged ("We deploy on Fridays" / "We never
/// deploy on Fridays", "uses mise instead of nvm" / "uses nvm").
const MARKERS: &[&str] = &[
    "not", "no", "nor", "never", "without", "cannot", "t", "don", "doesn", "didn", "isn", "aren", "wasn",
    "weren", "won", "shouldn", "haven", "hasn", "none", "nothing", "neither", "avoid", "dislik", "hate",
    "stop", "quit", "longer", "anymor", "former", "previous", "deprec", "remov", "drop", "ban", "forbid",
    "disabl", "instead", "rather", "than", "over", "replac", "switch", "migrat", "move", "except", "unless",
    "before", "after", "until", "onli", "but", "although", "though", "howev", "wherea", "while", "old",
    "legaci", "plan", "maybe", "might", "consid", "tri",
];

/// Verbs after which a value is one of several ("owns Snowflake" and "owns
/// Looker" can both be true), unless a role follows ("uses Stripe for
/// payments").
const MULTI_VERBS: &[&str] = &[
    "own",
    "owns",
    "owned",
    "has",
    "have",
    "had",
    "like",
    "likes",
    "liked",
    "love",
    "loves",
    "enjoy",
    "enjoys",
    "use",
    "uses",
    "using",
    "used",
    "know",
    "knows",
    "speak",
    "speaks",
    "visit",
    "visits",
    "visited",
    "meet",
    "meets",
    "met",
    "play",
    "plays",
    "read",
    "reads",
    "watch",
    "watches",
    "support",
    "supports",
    "include",
    "includes",
    "including",
    "contain",
    "contains",
    "integrate",
    "integrates",
    "and",
    "or",
    "also",
    "both",
    "plus",
    "call",
    "calls",
    "follow",
    "follows",
    "tried",
    "try",
    "bought",
    "buy",
    "learn",
    "learning",
    "studies",
    "study",
    "maintain",
    "maintains",
    "manages",
    "manage",
    "wrote",
    "writes",
];

/// Words skipped when looking for the verb before a value.
const DETERMINERS: &[&str] = &[
    "the", "a", "an", "its", "their", "our", "his", "her", "my", "your", "this", "that", "with", "at", "in",
    "on", "to", "by", "from", "through", "via", "into",
];

/// Words that name who a memory is about rather than what it says; sharing
/// only these is not sharing an attribute.
const SUBJECTS: &[&str] =
    &["develop", "team", "project", "repo", "repositori", "codebas", "app", "applic", "compani", "person"];

/// What two texts have to share to be one note without a question: every
/// character, but for white space outside code (backticks, fences, indented
/// lines) and one final full stop. No change of case, no articles, no other
/// punctuation: a list of what is harmless always missed a pair that differed.
pub fn plain(t: &str) -> String {
    let mut out = String::new();
    // The fence that is open, and the length of the backtick run of an open span.
    let (mut fence, mut ticks) = (None, 0);
    // Whether the line before was kept as it is, and may the text end in a stop.
    let (mut verbatim, mut space) = (false, false);
    for line in t.trim_end().lines() {
        let mark = line.trim_start();
        let opens = ["```", "~~~"]
            .into_iter()
            .find(|f| mark.starts_with(f) && (*f == "~~~" || !mark[3..].contains('`')));
        if fence.is_some() || opens.is_some() && ticks == 0 || line.starts_with([' ', '\t']) {
            out.push('\n');
            out.push_str(line);
            fence = match fence {
                Some(f) if mark.starts_with(f) => None,
                Some(f) => Some(f),
                None => opens,
            };
            verbatim = true;
            continue;
        }
        if std::mem::take(&mut verbatim) {
            out.push('\n');
            space = false;
        } else if ticks > 0 {
            out.push('\n');
        } else {
            space = true;
        }
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if ticks == 0 && c.is_whitespace() {
                space = true;
                continue;
            }
            if std::mem::take(&mut space) && !out.is_empty() && !out.ends_with('\n') {
                out.push(' ');
            }
            out.push(c);
            if c == '`' {
                let mut run = 1;
                while chars.next_if_eq(&'`').is_some() {
                    out.push('`');
                    run += 1;
                }
                ticks = match ticks {
                    0 => run,
                    n if n == run => 0,
                    n => n,
                };
            }
        }
    }
    // A full stop after a word: not the "." of `cd .`, nor the dots of `./...`.
    if !verbatim && fence.is_none() && ticks == 0 && out.ends_with('.') {
        let before = out.chars().rev().nth(1);
        if before.is_some_and(|c| c.is_alphanumeric() || ")]}\"'`%\u{2019}\u{201d}\u{bb}".contains(c)) {
            out.pop();
        }
    }
    out
}

/// Whether two texts are one note without a question (`plain`).
pub fn same(a: &str, b: &str) -> bool {
    a == b || plain(a) == plain(b)
}

/// Whether two texts are the same sentence with other numbers in it.
pub fn only_numbers_differ(a: &str, b: &str) -> bool {
    let (a, b) = (plain(a), plain(b));
    let (a, b): (Vec<_>, Vec<_>) = (a.split_whitespace().collect(), b.split_whitespace().collect());
    let number = |w: &str| w.chars().any(|c| c.is_ascii_digit()) && !w.chars().any(char::is_alphabetic);
    a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| x == y || number(x) && number(y))
}

/// One content word of a memory.
#[derive(Clone, Debug)]
struct Word {
    stem: String,
    /// Position among the memory's raw tokens (first occurrence).
    raw: usize,
    /// Looks like a value: a number, a known tool, or a capitalised name
    /// that is not just the first word of the sentence.
    value: bool,
    /// Has a capital or digit anywhere, the first word included.
    proper: bool,
    /// A number, in digits or words ("16", "two").
    number: bool,
}

/// What tidy needs to know about one memory's text.
#[derive(Clone, Debug)]
pub struct Fact {
    /// Unique content words in order of first appearance.
    words: Vec<Word>,
    /// Lowercase raw tokens, stopwords included.
    raw: Vec<String>,
    /// Sorted, deduplicated negation and contrast markers.
    markers: Vec<String>,
    /// See `plain`.
    plain: String,
}

impl Fact {
    pub fn parse(t: &str) -> Fact {
        // Tokens with whether they are glued to the previous one by '.', '/',
        // '-' or '_' ("Fly.io", "Europe/Lisbon"): such parts belong to one name.
        let mut toks: Vec<(&str, bool)> = Vec::new();
        let mut start: Option<usize> = None;
        let mut glue = false;
        for (i, c) in t.char_indices().chain(std::iter::once((t.len(), ' '))) {
            if c.is_alphanumeric() {
                start.get_or_insert(i);
                continue;
            }
            if let Some(s0) = start.take() {
                toks.push((&t[s0..i], glue));
            }
            glue = matches!(c, '.' | '/' | '-' | '_')
                && t[..i].ends_with(char::is_alphanumeric)
                && t[i + c.len_utf8()..].starts_with(char::is_alphanumeric);
        }
        let mut prev_value = false;
        let mut words: Vec<Word> = Vec::new();
        let mut markers = Vec::new();
        let mut raw = Vec::new();
        let mut seen = HashSet::new();
        for (i, &(w, glued)) in toks.iter().enumerate() {
            let lower = w.to_lowercase();
            let stem = text::stem(&lower);
            if MARKERS.contains(&stem.as_str()) || MARKERS.contains(&lower.as_str()) {
                let m = if NEGATIONS.contains(&lower.as_str()) { "not".to_string() } else { stem.clone() };
                markers.push(m);
            }
            raw.push(lower.clone());
            // Negations live in the markers, not among the content words.
            let number_word = NUMBERS.contains(&lower.as_str());
            if !number_word && text::is_stopword(&lower) || NEGATIONS.contains(&lower.as_str()) {
                prev_value = false;
                continue;
            }
            let digit = w.chars().any(|c| c.is_ascii_digit()) || number_word;
            let number = number_word || w.chars().all(|c| c.is_ascii_digit());
            let tool = glossary::is_tool(&lower);
            let upper = w.chars().filter(|c| c.is_uppercase()).count();
            let title_only = upper == 1 && w.chars().next().is_some_and(char::is_uppercase);
            let value = digit || tool || upper > 0 && !(i == 0 && title_only) || glued && prev_value;
            let proper = value || upper > 0;
            prev_value = value;
            if seen.insert(stem.clone()) {
                words.push(Word { stem, raw: i, value, proper, number });
            } else if let Some(x) = words.iter_mut().find(|x| x.stem == stem) {
                x.value |= value;
                x.proper |= proper;
            }
        }
        markers.sort();
        markers.dedup();
        Fact { words, raw, markers, plain: plain(t) }
    }

    fn stems(&self) -> HashSet<&str> {
        self.words.iter().map(|w| w.stem.as_str()).collect()
    }

    fn pos(&self, stem: &str) -> Option<usize> {
        self.words.iter().position(|w| w.stem == stem)
    }

    fn word(&self, stem: &str) -> Option<&Word> {
        self.words.iter().find(|w| w.stem == stem)
    }
}

/// Numbers in words: values, even where they are stopwords ("one").
const NUMBERS: &[&str] = &[
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
    "twenty", "thirty", "fifty", "hundred", "thousand", "once", "twice", "single", "double", "half",
];

const NEGATIONS: &[&str] = &[
    "not", "no", "nor", "never", "without", "cannot", "t", "don", "doesn", "didn", "isn", "aren", "wasn",
    "weren", "won", "shouldn", "haven", "hasn", "none", "nothing", "neither",
];

/// Stems of words that name the subject in a namespace: its name's parts and
/// the generic ones ("developer", "team").
pub fn subjects(namespace: &str) -> HashSet<String> {
    let mut s: HashSet<String> = SUBJECTS.iter().map(|x| x.to_string()).collect();
    for part in namespace.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()) {
        s.insert(text::stem(&part.to_lowercase()));
    }
    s
}

/// How `newer` relates to `older`, if they should be merged. `cos` is their
/// sentence cosine when embeddings are available.
pub fn classify(older: &Fact, newer: &Fact, cos: Option<f32>, subjects: &HashSet<String>) -> Option<Kind> {
    if older.markers != newer.markers {
        return None;
    }
    let (sa, sb) = (older.stems(), newer.stems());
    let shared: HashSet<&str> = sa.intersection(&sb).copied().collect();
    if shared.is_empty() {
        return None;
    }
    // Names shared by both must come in the same order: "Alice reports to
    // Bob" is not "Bob reports to Alice".
    let names: HashSet<&str> = shared
        .iter()
        .copied()
        .filter(|s| [older, newer].iter().all(|f| f.word(s).is_some_and(|w| w.proper)))
        .collect();
    let order = |f: &Fact| -> Vec<String> {
        f.words.iter().map(|w| w.stem.clone()).filter(|s| names.contains(s.as_str())).collect()
    };
    if order(older) != order(newer) {
        return None;
    }
    let only_a: Vec<&Word> = older.words.iter().filter(|w| !sb.contains(w.stem.as_str())).collect();
    let only_b: Vec<&Word> = newer.words.iter().filter(|w| !sa.contains(w.stem.as_str())).collect();
    let core = |f: &Fact| f.words.iter().filter(|w| !subjects.contains(&w.stem)).count();

    if only_a.is_empty() || only_b.is_empty() {
        // One says everything the other says.
        let (small, big) = if only_a.is_empty() { (older, newer) } else { (newer, older) };
        let covers = shared.len() as f32 / big.words.len() as f32;
        if core(small) < 2 || covers < 0.5 || cos.is_some_and(|c| c < DUP_COS) {
            return None;
        }
        // A number added in front of a shared word changes a quantity ("every
        // week" / "every two weeks"): that is a new value, not more detail.
        let quantity = big.words.windows(2).any(|p| {
            p[0].number && !shared.contains(p[0].stem.as_str()) && shared.contains(p[1].stem.as_str())
        });
        return Some(if quantity { Kind::Update } else { Kind::Duplicate });
    }

    // One value swapped for another.
    if only_a.len() > 2 || only_b.len() > 2 {
        return None;
    }
    let slot = |f: &Fact, only: &[&Word]| -> Option<(usize, usize)> {
        let mut p: Vec<usize> = only.iter().filter_map(|w| f.pos(&w.stem)).collect();
        p.sort_unstable();
        let contiguous = p.windows(2).all(|x| x[1] == x[0] + 1);
        contiguous.then(|| (p[0], p[p.len() - 1]))
    };
    let (Some((a0, a1)), Some((b0, b1))) = (slot(older, &only_a), slot(newer, &only_b)) else {
        return None;
    };
    // The swapped words are values, of the same type, between the same neighbours.
    if !only_a.iter().chain(&only_b).all(|w| w.value) {
        return None;
    }
    let numeric = |only: &[&Word]| only.iter().all(|w| w.number);
    if numeric(&only_a) != numeric(&only_b) {
        return None;
    }
    fn before(f: &Fact, i: usize) -> Option<&str> {
        i.checked_sub(1).map(|j| f.words[j].stem.as_str())
    }
    fn after(f: &Fact, i: usize) -> Option<&str> {
        f.words.get(i + 1).map(|w| w.stem.as_str())
    }
    if before(older, a0) != before(newer, b0) || after(older, a1) != after(newer, b1) {
        return None;
    }
    // Something besides the subject and the names is shared: the attribute.
    let attribute = shared.iter().any(|s| {
        !subjects.contains(*s)
            && [older, newer].iter().all(|f| f.word(s).is_some_and(|w| !w.value && !w.proper && w.raw > 0))
    });
    if !attribute {
        return None;
    }
    // "owns Snowflake" / "owns Looker" can both hold; "uses Stripe for payments"
    // / "uses Adyen for payments" cannot.
    let multi = |f: &Fact, first: usize, last: usize| {
        let start = f.words[first].raw;
        let end = f.words[last].raw;
        let verb = f.raw[..start].iter().rev().find(|w| !DETERMINERS.contains(&w.as_str()));
        let role = f.raw.get(end + 1..).is_some_and(|r| r.iter().take(2).any(|w| w == "for" || w == "as"));
        verb.is_some_and(|v| MULTI_VERBS.contains(&v.as_str())) && !role
    };
    if multi(older, a0, a1) || multi(newer, b0, b1) {
        return None;
    }
    Some(Kind::Update)
}

/// One memory as tidy sees it.
pub struct Item<'a> {
    pub id: i64,
    pub ns: &'a str,
    pub created_at: i64,
    pub key: Option<&'a str>,
    /// The files it is for (`paths`).
    pub files: Vec<String>,
    pub emb: &'a [f32],
    pub fact: Fact,
}

/// A memory to keep and the ones it replaces, by index into the items.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub keep: usize,
    pub drop: Vec<(usize, Kind)>,
}

/// Groups of memories to merge. Pairs are compared within a namespace, and
/// between a project namespace and `global` (duplicates only).
pub fn find(items: &[Item], global: &str, within: &HashSet<&str>) -> Vec<Group> {
    let subj: HashMap<&str, HashSet<String>> = items.iter().map(|it| (it.ns, subjects(it.ns))).collect();
    let newer_first =
        |i: usize, j: usize| (items[i].created_at, items[i].id) > (items[j].created_at, items[j].id);
    // What surely says the same first: the global copy is kept, then the newest.
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|&i| (items[i].ns != global, std::cmp::Reverse((items[i].created_at, items[i].id))));
    let mut gone = vec![false; items.len()];
    let mut sure: Vec<Group> = Vec::new();
    for &k in &order {
        if gone[k] {
            continue;
        }
        let kept = &items[k];
        let says_it = |d: usize| {
            let m = &items[d];
            let near = if m.ns == kept.ns { within.contains(m.ns) } else { kept.ns == global };
            d != k
                && !gone[d]
                && near
                && m.key == kept.key
                && m.files == kept.files
                && !m.fact.plain.is_empty()
                && m.fact.plain == kept.fact.plain
        };
        let drop: Vec<(usize, Kind)> =
            order.iter().filter(|&&d| says_it(d)).map(|&d| (d, Kind::Same)).collect();
        if !drop.is_empty() {
            drop.iter().for_each(|&(d, _)| gone[d] = true);
            sure.push(Group { keep: k, drop });
        }
    }
    let mut edges: Vec<(usize, usize, Kind)> = Vec::new();
    for i in (0..items.len()).filter(|&i| !gone[i]) {
        for j in (i + 1..items.len()).filter(|&j| !gone[j]) {
            let (a, b) = (&items[i], &items[j]);
            let same = a.ns == b.ns;
            if same && !within.contains(a.ns) {
                continue;
            }
            let cross = !same && (a.ns == global || b.ns == global);
            if !same && !cross {
                continue;
            }
            if let (Some(x), Some(y)) = (a.key, b.key)
                && x != y
            {
                continue;
            }
            let (old, new) = if newer_first(i, j) { (j, i) } else { (i, j) };
            let cos = (!a.emb.is_empty() && a.emb.len() == b.emb.len()).then(|| embed::dot(a.emb, b.emb));
            // Subject words of both namespaces: a project memory about the
            // project compared with a global one about the developer.
            let mut s = subj[a.ns].clone();
            s.extend(subj[b.ns].iter().cloned());
            match classify(&items[old].fact, &items[new].fact, cos, &s) {
                Some(Kind::Update) if cross => {}
                Some(k) => edges.push((old, new, k)),
                None => {}
            }
        }
    }

    // Connected groups, then one keeper per group.
    let mut parent: Vec<usize> = (0..items.len()).collect();
    fn root(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    for &(a, b, _) in &edges {
        let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
        parent[ra] = rb;
    }
    let mut comps: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(a, b, _) in &edges {
        let r = root(&mut parent, a);
        let c = comps.entry(r).or_default();
        for x in [a, b] {
            if !c.contains(&x) {
                c.push(x);
            }
        }
    }
    let mut groups: Vec<Group> = Vec::new();
    for members in comps.into_values() {
        let mine: Vec<&(usize, usize, Kind)> =
            edges.iter().filter(|(a, b, _)| members.contains(a) || members.contains(b)).collect();
        let any_update = mine.iter().any(|e| e.2 == Kind::Update);
        let has_global = members.iter().any(|&m| items[m].ns == global);
        let mixed = has_global && members.iter().any(|&m| items[m].ns != global);
        // Across namespaces the global copy stays: it is what every project sees.
        let pool: Vec<usize> = members.iter().copied().filter(|&m| !mixed || items[m].ns == global).collect();
        let keep = pool
            .iter()
            .copied()
            .max_by(|&x, &y| {
                let rank = |m: usize| {
                    // Updates: the newest value. Duplicates: the most complete wording.
                    let size = if any_update { 0 } else { items[m].fact.words.len() };
                    (size, items[m].created_at, items[m].id)
                };
                rank(x).cmp(&rank(y))
            })
            .expect("a group has members");
        let mut drop: Vec<(usize, Kind)> = mine
            .iter()
            .filter_map(|&&(a, b, k)| match (a == keep, b == keep) {
                (true, false) => Some((b, k)),
                (false, true) => Some((a, k)),
                _ => None,
            })
            // A newer value is never dropped for an older one.
            .filter(|&(m, k)| k != Kind::Update || !newer_first(m, keep))
            .collect();
        drop.sort_by_key(|&(m, _)| std::cmp::Reverse((items[m].created_at, items[m].id)));
        drop.dedup_by_key(|x| x.0);
        if !drop.is_empty() {
            groups.push(Group { keep, drop });
        }
    }
    groups.sort_by_key(|g| std::cmp::Reverse(items[g.keep].id));
    sure.sort_by_key(|g| std::cmp::Reverse(items[g.keep].id));
    sure.append(&mut groups);
    sure
}

/// `hippo-mem tidy-eval`: on a dataset of distinct memories (eval/*_dataset.json),
/// everything proposed is a false positive; on labelled pairs
/// (eval/tidy_pairs.json), how many duplicates and updates are found.
pub fn eval(files: &[PathBuf], embedder: Option<Arc<dyn Embedder>>) -> Result<()> {
    for f in files {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(f)?)
            .with_context(|| format!("reading {}", f.display()))?;
        let mut e = Engine::in_memory(embedder.clone())?;
        if let Some(mems) = v["memories"].as_array() {
            for m in mems {
                let ns = m["namespace"].as_str().unwrap_or("default");
                e.remember(ns, m["text"].as_str().unwrap_or_default(), m["key"].as_str(), &[], None)?;
            }
            let names: Vec<String> = e.stats()?.into_iter().map(|(n, _, _)| n).collect();
            let nss: Vec<&str> = names.iter().map(String::as_str).collect();
            let groups = e.tidy(&nss, "global")?;
            let merged: usize = groups.iter().map(|g| g.drop.len()).sum();
            println!(
                "{}: {} memories, {} groups proposed, {} memories proposed or merged ({:.1}%; all are false positives)",
                f.display(),
                mems.len(),
                groups.len(),
                merged,
                100.0 * merged as f64 / mems.len().max(1) as f64
            );
            for g in &groups {
                println!("  keep #{} {}", g.keep.1.id, g.keep.1.text);
                for (_, m, k) in &g.drop {
                    println!("    {} #{} {}", k.label(), m.id, m.text);
                }
            }
            continue;
        }
        let pairs = v["pairs"].as_array().context("expected \"memories\" or \"pairs\"")?;
        // counts[label][predicted]: 0 duplicate, 1 update, 2 nothing.
        let mut counts = [[0usize; 3]; 3];
        let mut wrong = Vec::new();
        for p in pairs {
            let ns = p["ns"].as_str().unwrap_or("proj");
            let mut e = Engine::in_memory(embedder.clone())?;
            let (old, new) = (p["old"].as_str().unwrap_or_default(), p["new"].as_str().unwrap_or_default());
            e.remember(ns, old, None, &[], None)?;
            let saved = e.remember(ns, new, None, &[], None)?;
            let got = if saved.duplicate_of.is_some() {
                Some(Kind::Same)
            } else {
                e.tidy(&[ns], "global")?.first().and_then(|g| g.drop.first()).map(|d| d.2)
            };
            let label = match p["label"].as_str() {
                Some("duplicate") => 0,
                Some("update") => 1,
                _ => 2,
            };
            let pred = match got {
                Some(Kind::Same | Kind::Duplicate) => 0,
                Some(Kind::Update) => 1,
                None => 2,
            };
            counts[label][pred] += 1;
            if (label == 2) != (pred == 2) {
                wrong.push(format!(
                    "  {:<9} got {:<9} {old}  |  {new}",
                    ["duplicate", "update", "none"][label],
                    ["duplicate", "update", "none"][pred]
                ));
            }
        }
        let found = |l: usize| counts[l][0] + counts[l][1];
        let total = |l: usize| counts[l].iter().sum::<usize>();
        println!("{}: {} pairs", f.display(), pairs.len());
        for (l, name) in ["duplicates", "updates"].iter().enumerate() {
            println!(
                "  {name}: {}/{} proposed for merging ({:.0}%), {} as the right kind",
                found(l),
                total(l),
                100.0 * found(l) as f64 / total(l).max(1) as f64,
                counts[l][l]
            );
        }
        println!(
            "  different facts: {}/{} wrongly proposed ({:.0}%)",
            found(2),
            total(2),
            100.0 * found(2) as f64 / total(2).max(1) as f64
        );
        for w in wrong {
            println!("{w}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_same_is_every_character_but_spacing_and_a_full_stop() {
        use super::same;
        for (a, b) in [
            ("a  b", "a b."),
            ("one\ntwo  three\n", "one two three"),
            ("Call `f( x )` twice.", "Call  `f( x )`  twice"),
        ] {
            assert!(same(a, b), "{a:?} / {b:?}");
        }
        for (a, b) in [
            ("Fridays", "fridays"),
            ("the till", "till"),
            ("Call `f(a  b)`", "Call `f(a b)`"),
            ("``a ` b  c``", "``a ` b c``"),
            ("open `a  b", "open `a b"),
            ("x\n    a  b", "x\n    a b"),
            ("x\n    a", "x a"),
            ("```\na  b\n```", "```\na b\n```"),
            ("```\na\n```\nb", "```\na\n``` b"),
            ("~~~\nls .\n~~~", "~~~\nls \n~~~"),
            ("go test ./...", "go test ./.."),
            ("cd .", "cd"),
            ("Really..", "Really."),
        ] {
            assert!(!same(a, b), "{a:?} / {b:?}");
        }
    }

    use super::*;

    fn kind(old: &str, new: &str) -> Option<Kind> {
        classify(&Fact::parse(old), &Fact::parse(new), None, &subjects("shop"))
    }

    #[test]
    fn duplicates() {
        for (a, b) in [
            ("We deploy to Fly.io", "The shop deploys to Fly.io from main"),
            ("User prefers pnpm over npm", "Developer prefers pnpm over npm for JavaScript projects"),
            ("The staging database runs on port 5433", "Staging database runs on port 5433."),
            ("Production runs on Postgres 16", "We use Postgres 16 in production"),
            ("Errors are reported to Sentry", "All errors from the API are reported to Sentry"),
        ] {
            assert_eq!(kind(a, b), Some(Kind::Duplicate), "{a} / {b}");
            assert_eq!(kind(b, a), Some(Kind::Duplicate), "{b} / {a}");
        }
    }

    #[test]
    fn updates() {
        for (a, b) in [
            ("User's editor is Helix", "User's editor is Neovim"),
            ("User lives in Lisbon", "User lives in Porto"),
            ("The staging API listens on port 8080", "The staging API listens on port 9090"),
            ("Payments go through Stripe", "Payments go through Adyen"),
            ("The shop uses Stripe for payments", "The shop uses Adyen for payments"),
            ("User lives in New York", "User lives in San Francisco"),
            ("Production database is PostgreSQL 15", "Production database is PostgreSQL 16"),
            ("Main branch requires one approval", "Main branch requires two approvals"),
            ("Releases are cut every week", "Releases are cut every two weeks"),
            ("Releases are cut every two weeks", "Releases are cut every week"),
        ] {
            assert_eq!(kind(a, b), Some(Kind::Update), "{a} / {b}");
        }
    }

    #[test]
    fn different_facts_are_left_alone() {
        for (a, b) in [
            ("Staging API listens on 8080", "Production API listens on 9090"),
            ("Staging API listens on 8080", "Production API listens on 8080"),
            ("We deploy on Fridays", "We never deploy on Fridays"),
            ("We don't deploy on Fridays", "We deploy on Fridays"),
            ("Developer uses mise instead of nvm", "Developer uses nvm"),
            ("We dropped the GraphQL gateway", "We use the GraphQL gateway"),
            ("Alice reports to Bob", "Bob reports to Alice"),
            ("The shop uses Stripe", "The shop uses Clerk"),
            ("Developer uses Neovim", "Developer uses Docker"),
            ("User likes Rust", "User likes Go"),
            ("Marcus Chen owns the Snowflake account", "Marcus Chen owns the Looker account"),
            ("Meeting with Alice on Monday", "Meeting with Bob on Monday"),
            ("The staging DB is on port 5433", "The staging DB is on host db1.internal"),
            ("Unit tests use Vitest", "End-to-end tests use Playwright"),
            ("User prefers tabs", "User prefers spaces"),
            ("Node 18 for the frontend", "Node 20 for the backend"),
            ("User was born in 1990", "User graduated in 2012"),
            ("The shop", "The shop deploys to Fly.io"),
            ("Deploys need approval from Dana", "Refunds need approval from Sam"),
            ("User lives in Lisbon", "User works in Lisbon but lives in Cascais"),
        ] {
            assert_eq!(kind(a, b), None, "{a} / {b}");
            assert_eq!(kind(b, a), None, "{b} / {a}");
        }
    }

    fn item<'a>(id: i64, ns: &'a str, text: &str) -> Item<'a> {
        Item { id, ns, created_at: id, key: None, files: vec![], emb: &[], fact: Fact::parse(text) }
    }

    #[test]
    fn keeps_newest_value_and_most_complete_wording() {
        let items = vec![
            item(1, "shop", "The shop deploys to Fly.io from main"),
            item(2, "shop", "We deploy to Fly.io"),
            item(3, "global", "User's editor is Helix"),
            item(4, "global", "User's editor is Neovim"),
            item(5, "shop", "Staging API listens on 8080"),
        ];
        let within: HashSet<&str> = ["shop", "global"].into();
        let g = find(&items, "global", &within);
        assert_eq!(
            g,
            vec![
                Group { keep: 3, drop: vec![(2, Kind::Update)] },
                Group { keep: 0, drop: vec![(1, Kind::Duplicate)] },
            ]
        );
    }

    #[test]
    fn across_namespaces_only_duplicates_and_global_stays() {
        let items = vec![
            item(1, "global", "User prefers pnpm over npm"),
            item(2, "shop", "User prefers pnpm over npm for every project"),
            item(3, "global", "User lives in Lisbon"),
            item(4, "shop", "User lives in Porto"),
        ];
        let within: HashSet<&str> = ["shop"].into();
        let g = find(&items, "global", &within);
        assert_eq!(g, vec![Group { keep: 0, drop: vec![(1, Kind::Duplicate)] }]);
    }

    #[test]
    fn different_keys_never_merge() {
        let mut a = item(1, "d", "User's editor is Helix");
        let mut b = item(2, "d", "User's editor is Neovim");
        a.key = Some("user.editor");
        b.key = Some("user.editor.work");
        let within: HashSet<&str> = ["d"].into();
        assert!(find(&[a, b], "global", &within).is_empty());
    }
}
