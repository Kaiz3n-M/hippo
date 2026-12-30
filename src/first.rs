//! A trial, off by default (`HIPPO_FIRST=1`, for the hook and for the server;
//! eval/first): which notes a message brings in, chosen by the server that
//! runs already.
//!
//! The prompt hook is a program of its own and has no sentence encoders: it
//! finds a long message's notes by shared words, and most notes a report needs
//! share few. The server has the encoders. A second hook for the same event asks
//! it (`mcp_tool`, as `look`) while the prompt hook chooses as always; what the
//! server leaves in time (`Left`) takes the place of that choice. Without it, or
//! where few of the notes near it have a known conversation, all is as before.

use crate::engine::{Engine, Memory};
use crate::{hook, inject, off_record, origin, playbook, private, secrets, session, stack};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The event the server is asked at.
pub const EVENT: &str = "UserPromptSubmit";
/// How long the prompt hook, itself done, waits for a server that has begun.
const WAIT: Duration = Duration::from_millis(60);
/// Characters of a message that are searched with.
const CLIP: usize = 6000;
/// Looked at: so many of the nearest, and of those that share the most words.
const NEAREST: usize = 60;
const WORDS: usize = 30;
/// The places whose mean nearness is what this store gives this message anyway;
/// the same by shared words.
const USUAL: std::ops::Range<usize> = 5..25;
const USUAL_WORDS: std::ops::Range<usize> = 3..10;
/// Places in its conversation at which a note's neighbours speak for it, and
/// how many of the project's nearest they are counted among.
const APART: usize = 3;
const TOP: usize = 15;
/// Of so many of them the conversation has to be known, or the prompt hook's
/// own choice stands: imported notes have none.
const KNOWN: usize = 5;
/// The best note has to reach this; the others may be so much less sure.
const LINE: f32 = -1.5;
const BEHIND: f32 = 1.5;
/// Most notes, and their characters with some for each line's beginning.
const MOST: usize = 8;
const ROOM: usize = 1500;
const LINE_CHARS: usize = 40;

pub fn on() -> bool {
    std::env::var("HIPPO_FIRST").is_ok_and(|v| v == "1")
}

/// How surely a note is needed. `near`: the encoders' mean cosine. `beside`: how
/// much nearer than the usual its two nearest neighbours in the conversation
/// are. `among`: how many of its neighbours are among the project's nearest.
/// `words`: the shared words beyond the usual, for the message's length.
fn sure(near: f32, beside: f32, among: usize, words: f32, memories: usize) -> f32 {
    30.31 * near
        + 55.23 * beside
        + 1.432 * (1.0 + among as f32).ln()
        + 0.636 * words
        + 0.716 * (memories.max(1) as f32).ln()
        - 21.24
}

/// What the server leaves for the prompt hook: numbers only.
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Left {
    of: u64,
    /// None while it chooses.
    chosen: Option<Choice>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Choice {
    /// The prompt hook's own choice stands.
    Yours,
    /// These instead; none: no note is near enough, and of its own only the best stays.
    These(Vec<i64>),
}

/// By its letters and digits: the two hooks get the message in different ways.
fn mark(prompt: &str) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    prompt.chars().filter(|c| c.is_alphanumeric()).for_each(|c| c.hash(&mut h));
    h.finish()
}

fn file(home: &Path, id: &str) -> Option<PathBuf> {
    session::path(home, id).map(|p| p.with_extension("first"))
}

pub fn leave(home: &Path, id: &str, prompt: &str, chosen: Option<Choice>) {
    let Some(p) = file(home, id) else { return };
    let new = p.with_extension("first-new");
    let _ = p.parent().map(private::create_dir_all);
    let left = Left { of: mark(prompt), chosen };
    if private::write(&new, &serde_json::to_string(&left).unwrap_or_default()).is_ok() {
        let _ = std::fs::rename(&new, &p);
    }
}

/// What the server chose for this message; waits only where it has begun.
pub fn left(home: &Path, id: &str, prompt: &str) -> Choice {
    let Some(p) = file(home, id) else { return Choice::Yours };
    let until = Instant::now() + WAIT;
    loop {
        let l = std::fs::read_to_string(&p).ok().and_then(|s| serde_json::from_str::<Left>(&s).ok());
        match l.filter(|l| l.of == mark(prompt)) {
            Some(Left { chosen: Some(c), .. }) => {
                let _ = std::fs::remove_file(&p);
                return c;
            }
            Some(_) if Instant::now() < until => std::thread::sleep(Duration::from_millis(2)),
            _ => return Choice::Yours,
        }
    }
}

/// The notes for a message, best first.
pub fn choose(e: &mut Engine, nss: &[&str], prompt: &str) -> Result<Choice> {
    let whole = hook::long_query(prompt);
    let said: String = secrets::redact(&off_record::strip(&whole)).0.chars().take(CLIP).collect();
    if crate::lang::word_count(prompt.trim()) < 3 || said.is_empty() {
        return Ok(Choice::Yours);
    }
    let (all, order) = e.nearest_by(nss, &said)?;
    if !all || order.len() <= USUAL.end {
        return Ok(Choice::Yours);
    }
    let near: HashMap<i64, f32> = order.iter().map(|(s, id)| (*id, *s)).collect();
    let top: HashSet<i64> = order.iter().take(TOP).map(|x| x.1).collect();
    let mut words: Vec<(i64, f32)> = e.words(nss, &said)?;
    words.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mean = |v: &mut dyn Iterator<Item = f32>, n: usize| v.sum::<f32>() / n as f32;
    let usual = mean(&mut order[USUAL].iter().map(|x| x.0), USUAL.len());
    let plain = mean(
        &mut words.iter().map(|x| x.1).skip(USUAL_WORDS.start).take(USUAL_WORDS.len()),
        USUAL_WORDS.len(),
    );
    let held: HashMap<i64, f32> = words.iter().copied().collect();
    let length = said.split_whitespace().map(str::to_lowercase).collect::<HashSet<_>>().len().max(1) as f32;

    let mut looked: Vec<i64> = order.iter().take(NEAREST).map(|x| x.1).collect();
    looked.extend(words.iter().take(WORDS).map(|x| x.0).filter(|id| near.contains_key(id)));
    let mut seen = HashSet::new();
    looked.retain(|id| seen.insert(*id));
    let from: HashMap<i64, String> = origin::sessions(e.conn(), &looked).into_iter().collect();
    if order.iter().take(TOP).filter(|x| from.contains_key(&x.1)).count() < KNOWN {
        return Ok(Choice::Yours);
    }
    let mut talks: HashMap<&str, Vec<i64>> = HashMap::new();
    for s in from.values() {
        if !talks.contains_key(s.as_str()) {
            let mut all = origin::from_session(e.conn(), s)?;
            all.sort_unstable();
            talks.insert(s, all);
        }
    }
    let mut out: Vec<(f32, i64)> = vec![];
    for id in &looked {
        let (mut beside, mut among) = (0.0, 0);
        if let Some(talk) = from.get(id).and_then(|s| talks.get(s.as_str())) {
            let at = talk.binary_search(id).unwrap_or(0);
            let by = talk[at.saturating_sub(APART)..talk.len().min(at + APART + 1)].iter();
            let by: Vec<i64> = by.copied().filter(|x| x != id && near.contains_key(x)).collect();
            let mut s: Vec<f32> = by.iter().map(|x| near[x]).collect();
            s.sort_by(|a, b| b.total_cmp(a));
            s.truncate(2);
            if !s.is_empty() {
                beside = s.iter().sum::<f32>() / s.len() as f32 - usual;
            }
            among = by.iter().filter(|x| top.contains(x)).count();
        }
        let w = (held.get(id).copied().unwrap_or(0.0) - plain) / length.sqrt();
        out.push((sure(near[id], beside, among, w, order.len()), *id));
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    if out[0].0 < LINE {
        return Ok(Choice::These(vec![]));
    }
    let (mut ids, mut room) = (vec![], ROOM);
    for (_, id) in out.iter().take(MOST).filter(|x| x.0 >= LINE - BEHIND) {
        let Some(m) = e.get(*id).filter(fits_here) else { continue };
        let n = m.text.chars().count() + LINE_CHARS;
        if n <= room {
            room -= n;
            ids.push(*id);
        }
    }
    Ok(Choice::These(ids))
}

/// Not what has a way of its own to the agent, nor what reads as an instruction.
fn fits_here(m: &Memory) -> bool {
    inject::of(m).is_none() && !playbook::is_memory(m) && !stack::is_fact(m.key.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_choice_for_this_message_is_taken_and_only_once() {
        let home = std::env::temp_dir().join(format!("hippo-first-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        assert_eq!(left(&home, "s", "fix the invoice"), Choice::Yours, "no server");
        leave(&home, "s", "another message", Some(Choice::These(vec![1])));
        assert_eq!(left(&home, "s", "fix the invoice"), Choice::Yours);
        leave(&home, "s", "fix the \"invoice\"", Some(Choice::These(vec![3, 2])));
        assert_eq!(left(&home, "s", "fix the invoice"), Choice::These(vec![3, 2]));
        assert_eq!(left(&home, "s", "fix the invoice"), Choice::Yours);
        leave(&home, "s", "fix the invoice", None);
        let at = Instant::now();
        assert_eq!(left(&home, "s", "fix the invoice"), Choice::Yours, "it never came");
        assert!(at.elapsed() >= WAIT);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn without_the_encoders_the_prompt_hook_chooses() {
        let mut e = Engine::in_memory(None).unwrap();
        for i in 0..40 {
            e.remember("p", &format!("Invoice rule {i}: totals are rounded half up"), None, &[], None)
                .unwrap();
        }
        assert_eq!(choose(&mut e, &["p"], "how are invoice totals rounded?").unwrap(), Choice::Yours);
    }
}
