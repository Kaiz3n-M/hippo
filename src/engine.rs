//! The memory engine: SQLite for durability, an in-memory hybrid index per
//! namespace (BM25 + static embeddings) for recall, and a calibrated
//! threshold so unknown questions come back empty instead of noisy.

use crate::asked;
use crate::busy;
use crate::change;
use crate::cues;
use crate::embed::{self, Embedder};
use crate::glossary;
use crate::last::Why;
use crate::mcp::GLOBAL;
use crate::off_record;
use crate::playbook;
use crate::private;
use crate::project;
use crate::rerank::Reranker;
use crate::rules;
use crate::scrub;
use crate::secrets;
use crate::sentence::{self, Encode, Place, Vectors};
use crate::snapshot;
use crate::stack;
use crate::stale;
use crate::text;
use crate::tidy;
use crate::visible;
use crate::when;
use anyhow::{Context, Result, bail, ensure};
use rayon::prelude::*;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// Ranking and abstention knobs. Defaults come from `hippo-mem bench --sweep`
/// on the dev half of eval/dataset.json; see README for the test-half numbers.
#[derive(Clone, Copy, Debug)]
pub struct Params {
    /// Weight of word alignment (idf-weighted share of query words that have
    /// a close match in the memory) added to sentence cosine similarity.
    pub beta: f32,
    /// Weight of the weakest query word's best match. Low when the question
    /// names something the memory does not mention (dog vs cat).
    pub gamma: f32,
    /// Minimum score to answer at all (hybrid mode).
    pub tau: f32,
    /// How many first-stage candidates the cross-encoder rescores.
    pub rerank_n: usize,
    /// Weight of the first-stage score added to the reranker logit.
    pub lambda: f32,
    /// Minimum reranked score to answer at all.
    pub tau_rr: f32,
    /// Minimum score to answer when no embedding model is loaded.
    pub tau_lex: f32,
    /// Once the best result clears the threshold, runners-up scoring above
    /// `best - margin` are returned too. One value per scorer, since each
    /// scores on its own scale; chosen so `recall` delivers what the
    /// benchmark's hit@3 measures, in as few memories as possible.
    pub margin: f32,
    pub margin_rr: f32,
    pub margin_lex: f32,
    /// In the reply to a counting question (`recall_many`), the best match
    /// still decides whether to answer at all, but a runner-up only comes
    /// along when it is about the question: at least this score. Without it
    /// every candidate came along, however unrelated ("how many tests
    /// fail?" brought the deploy target and the package manager). `recall`
    /// with k, where the agent asked for k, still takes the k best.
    /// One value per scorer: the cross-encoder's own logit (for text it reads
    /// as unrelated, between -11.5 and -10.5), the first-stage score, keyword
    /// coverage. Picked so that the dev half of LongMemEval_S loses no
    /// evidence and about 90% of the memories labelled related in
    /// eval/counting stay (see benchmarks.md).
    pub wide_min_rr: f32,
    pub wide_min: f32,
    pub wide_min_lex: f32,
    /// Score above which a new memory is reported as similar to an old one.
    pub similar: f32,
    /// Read relative time in questions ("last week") as a window on when
    /// memories were saved. Benchmarks without real timestamps turn it off.
    pub time_aware: bool,
    /// For a question about what holds now, put a memory that states a
    /// change before the older memories it makes old (`change`).
    pub current_first: bool,
    /// "Now" for reading relative time; the system clock when None.
    /// Benchmarks set it to each question's date.
    pub clock: Option<i64>,
    /// With a reranker: abstain without running it when the best first-stage
    /// score is below this. Picked on the dev half as the largest cut-off that
    /// loses no answer (see `bench`); benchmarks turn it off to see everything.
    pub skip_rerank_below: f32,
    /// Add hints for well-known developer tools to what is indexed
    /// ("pnpm" -> package manager). See `glossary`.
    pub glossary: bool,
    /// With a reranker: abstain when the question capitalises a name
    /// ("Copilot", "AUR", "Spark") that no candidate memory matches better
    /// than this (verbatim is 1, word vectors below). 0 turns it off.
    pub name_min: f32,
    /// Abstain when the question asks for an attribute ("who is Miso's
    /// vet?") that the best match neither names nor holds a value of (see
    /// `asked`).
    pub asked_check: bool,
    /// Abstain when the best match holds what the question asks for, but for
    /// another qualifier of the same kind ("the payments service" for "the
    /// search service"; see `asked::clashes`).
    pub qualifier_check: bool,
    /// An agent that asks gets what is close as well as what matches (see
    /// `recall_asked`). Off with HIPPO_STRICT: only what matches.
    pub close: bool,
    pub wide: Wide,
    /// Known mistakes are asked about and stopped (HIPPO_STOP_MISTAKES, see
    /// `guard`). Off, everything is as if there were no `avoid`.
    pub stop_mistakes: bool,
    /// Whether the Stop hook has the agent look back for what it did not save (`session::pass`).
    pub pass: bool,
    /// Minimum score to show a playbook whole, by scorer (reranked, hybrid,
    /// keyword only). From the threshold for notes up to these it is only
    /// named. Picked on eval/playbooks/dev.json.
    pub tau_playbook_rr: f32,
    pub tau_playbook: f32,
    pub tau_playbook_lex: f32,
}

impl Default for Params {
    fn default() -> Self {
        // Tuned with `hippo-mem bench --sweep` on the dev half of eval/dataset.json:
        // most answers found while staying silent on ≥90% of off-topic queries.
        Self {
            beta: 1.2,
            gamma: 1.1,
            tau: 1.02,
            rerank_n: 20,
            lambda: 3.0,
            tau_rr: -5.6,
            tau_lex: 0.30,
            margin: 0.5,
            margin_rr: 6.0,
            margin_lex: 0.25,
            wide_min_rr: -10.5,
            wide_min: 0.8,
            wide_min_lex: 0.15,
            similar: 2.0,
            time_aware: true,
            current_first: true,
            clock: None,
            skip_rerank_below: 0.72,
            glossary: true,
            name_min: 0.0,
            asked_check: true,
            qualifier_check: true,
            close: true,
            wide: Wide::default(),
            stop_mistakes: crate::guard::ON_BY_DEFAULT,
            pass: true,
            tau_playbook_rr: 0.0,
            tau_playbook: 1.35,
            tau_playbook_lex: 0.45,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Memory {
    pub id: i64,
    pub text: String,
    pub key: Option<String>,
    pub tags: Vec<String>,
    pub created_at: i64,
}

impl Memory {
    /// One of which only the text counts.
    pub fn of_text(text: &str) -> Memory {
        Memory { id: 0, text: text.into(), key: None, tags: vec![], created_at: 0 }
    }
}

/// A playbook found for a request.
#[derive(Clone, Debug)]
pub struct Procedure {
    pub memory: Memory,
    pub score: f32,
    /// Good enough to show whole; otherwise it is only named.
    pub sure: bool,
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub memory: Memory,
    pub score: f32,
}

/// What `Engine::recall_asked` adds to what matches.
#[derive(Clone, Debug, Default)]
pub struct Close {
    /// The next best memories, best first.
    pub hits: Vec<Hit>,
    /// `hits` is in the encoders' order and holds what matches past the first
    /// `FOLLOWED` too, wherever that order puts it.
    pub mixed: bool,
    /// What the best match leads to (`Engine::leads_to`), wherever it stands
    /// in `hits` or if it is not there: for a reply, not for what is nearest.
    pub next: Vec<Hit>,
    /// Of a wider search in which something matches, with `Params::wide`: the
    /// nearest to the question and to each of its other wordings, each alone.
    pub each: Vec<Vec<i64>>,
    /// And all by the mean over them, nearest first.
    pub order: Vec<i64>,
}

/// What `recall` with more than ten memories does beside today's order (see
/// eval/arrive). Both off by default.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wide {
    /// The other wordings of the question have their places in the reply.
    pub wordings: bool,
    /// More comes from the conversation that most of the reply is from.
    pub conversation: bool,
}

/// How many memories of a wide reply must be from one conversation for more of
/// it to come, and how many more.
const TALK_LEAST: usize = 3;
const TALK_MOST: usize = 3;
/// How far down the memories near one wording count.
const EACH: usize = 400;
/// Older notes looked through for what is about the whole project, at a start.
const OLDER: usize = 20_000;
/// How many of them it may choose from.
const OLDER_SHOWN: usize = 40;

/// Raw scoring components of one candidate, kept separate so the benchmark
/// can re-score under different `Params` without searching again.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub id: i64,
    /// Sentence cosine similarity.
    pub cos: f32,
    /// Idf-weighted share of query terms found verbatim (stemmed).
    pub cov: f32,
    /// `cov` without the matches in words that say little of the subject (see
    /// `general`); as `cov` for an English question.
    pub telling: f32,
    /// Like `cov`, but a query word may also match by word-vector similarity.
    pub soft: f32,
    /// Lowest per-word match among the query's words.
    pub weakest: f32,
    /// Raw BM25 score (0 when no query term matches); used by baselines.
    pub bm25: f32,
    /// Cross-encoder logit, for the candidates that were reranked.
    pub rr: Option<f32>,
    /// The question's language when it is not English (see `lang`).
    pub lang: Option<crate::lang::Lang>,
    /// How well this memory matches each word the question capitalises
    /// (names), in question order; empty when it has none.
    pub named: Vec<f32>,
    /// When the question asks for an attribute (`asked`): whether this
    /// memory has the attribute word, a close word, a synonym or a value of
    /// its kind. None for other questions.
    pub has_asked: Option<bool>,
    /// When the question qualifies what it asks about: whether this memory
    /// holds it for another qualifier and not the one asked (`asked::clashes`).
    pub clash: bool,
    /// When the memory was saved (unix seconds).
    pub at: i64,
}

/// What a question says about time, used to order its candidates.
#[derive(Clone, Debug, Default)]
pub struct TimeHints {
    /// The window a time phrase names ("two weeks ago", "in March").
    pub window: Option<when::Window>,
    /// For each event a comparison question names ("which did I do first, X
    /// or Y?"), the memory that matches it best on its own.
    pub events: Vec<i64>,
}

/// What a candidate saved inside the question's time window gains, as a
/// share of the scorer's margin. Picked on the dev half of LongMemEval.
const WINDOW_BONUS: f32 = 1.0 / 3.0;

/// Candidates best first, with time taken into account: each named event's
/// best memory moves up to just below the top result, so a comparison
/// question gets every side of it, and memories from the question's time
/// window score a little higher. Without hints this is plain `score_as`
/// order.
pub fn ranked_with<'a>(
    p: &Params,
    s: Scorer,
    hints: &TimeHints,
    cands: &'a [Candidate],
) -> Vec<(f32, &'a Candidate)> {
    let mut r: Vec<(f32, &Candidate)> = cands.iter().map(|c| (score_as(p, s, c), c)).collect();
    let top = r.iter().map(|x| x.0).fold(f32::NEG_INFINITY, f32::max);
    if top.is_finite() {
        for (j, id) in hints.events.iter().enumerate() {
            if let Some(x) = r.iter_mut().find(|x| x.1.id == *id) {
                x.0 = x.0.max(top - 0.01 * (j as f32 + 1.0));
            }
        }
    }
    if let Some(w) = hints.window {
        let bonus = WINDOW_BONUS * margin_for(p, s);
        for x in r.iter_mut().filter(|x| w.contains(x.1.at)) {
            x.0 += bonus;
        }
    }
    r.sort_by(|a, b| b.0.total_cmp(&a.0).then(first_stage(p, b.1).total_cmp(&first_stage(p, a.1))));
    r
}

/// How candidates are scored, depending on which models are loaded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scorer {
    /// No models: BM25 coverage only.
    Lexical,
    /// Static embeddings + word alignment.
    Hybrid,
    /// Hybrid first stage, cross-encoder on top.
    Rerank,
}

pub fn first_stage(p: &Params, c: &Candidate) -> f32 {
    c.cos + p.beta * c.soft + p.gamma * c.weakest
}

impl Candidate {
    /// The `cov` from which this answers a question whose words alone decide.
    fn need(&self) -> Option<f32> {
        self.lang.and_then(crate::lang::need)
    }
}

pub fn score_as(p: &Params, s: Scorer, c: &Candidate) -> f32 {
    if let Some(need) = c.need() {
        // On the scale of the scorer: its threshold at `need`, its margin
        // `lang::MARGIN` above that.
        return threshold_for(p, s) + (c.cov - need) * margin_for(p, s) / crate::lang::MARGIN;
    }
    match s {
        Scorer::Lexical => c.cov,
        Scorer::Hybrid => first_stage(p, c),
        Scorer::Rerank => c.rr.map_or(f32::NEG_INFINITY, |r| r + p.lambda * first_stage(p, c)),
    }
}

/// Sentence similarity above which two results count as versions of one fact.
/// Whether a question, once its time phrase is removed, names no topic.
pub fn is_generic(rest: &str) -> bool {
    text::terms(rest).iter().all(|t| GENERIC.iter().any(|g| t.starts_with(g)))
}

/// Stems of words that carry no topic in a question about a time window:
/// "what did we decide / discuss / say ...".
const GENERIC: &[&str] = &[
    "decid", "discuss", "talk", "say", "said", "tell", "told", "do", "did", "done", "work", "learn",
    "rememb", "save", "note", "agre", "chang", "happen", "mention", "ask", "plan", "new", "anyth", "someth",
    "everyth", "stuff", "thing", "store", "kept", "keep",
];

const NEAR_DUPLICATE: f32 = 0.8;

/// `recall_wide` reranks this many first-stage candidates per memory asked
/// for (40 for k = 10), up to `WIDE_RERANK_MAX`. Picked on the dev half of
/// LongMemEval_S (see benchmarks.md).
const WIDE_RERANK: usize = 4;
const WIDE_RERANK_MAX: usize = 60;

/// How many candidates the reranker orders for `recall_asked` when the best
/// first-stage score is too low for any to pass the threshold.
const CLOSE_RERANK: usize = 20;

/// How many personal (`global`) memories `recall_asked` adds as close in a
/// project, when the question is about the user (see eval/ask2).
const CLOSE_PERSONAL: usize = 3;

/// A question that does not speak of the user may be about them all the same:
/// "what should be ready on the 24th for dinner?" asked in a software project,
/// or "coffee order" from an agent that left out whose. So a personal memory
/// also shows when, by the encoders, it is at most this much further from the
/// question than the nearest of the project's (see eval/personal).
const CLOSE_NEARLY: f32 = 0.02;

/// How many of a reply's first memories lead to others by the names in them
/// (`Engine::sharing_a_name`).
pub const FOLLOWED: usize = 3;

/// In more memories than this, a name leads nowhere.
const NAME_RARE: u32 = 15;

/// What a shared name is worth, in the encoders' cosine: about its spread
/// over a large store. More finds more of what several memories answer
/// together, and loses single ones (eval/several).
const FOLLOW_BONUS: f32 = 0.025;

/// For what comes along from the same conversation (eval/together): how near in
/// meaning it has to be to a memory that is shown, how many places from it it may
/// have been saved, and how many two that are shown may be apart.
const BESIDE: f32 = 0.3;
const BESIDE_APART: usize = 3;
const SHOWN_APART: usize = 2;

/// What a memory that shares all its rare words with the best match would
/// gain, in the encoders' cosine (`Engine::leads_to`).
const LINK_WEIGHT: f32 = 0.65;

/// How much more than another word one written as a name counts there.
const LINK_NAME: f32 = 2.0;

/// What speaks for a memory being the other half of the first one the prompt
/// hook shows (`Engine::other_half`), and from which sum on it is shown. Fitted
/// on the questions of twelve invented projects (see eval/pair).
struct Half {
    base: f32,
    /// The share of their rare words that the two have in common.
    alike: f32,
    /// How near it is to the prompt, by the static vectors.
    near: f32,
    /// In how many memories the rarest shared word is (its logarithm).
    held: f32,
    /// How much the shared words weigh together (its logarithm).
    shared: f32,
    /// Its length, in 200 bytes.
    long: f32,
    /// The reranker's score of the first one, in fives.
    first: f32,
    least: f32,
}

const HALF: Half = Half {
    base: -2.37,
    alike: 4.34,
    near: 2.86,
    held: -1.4,
    shared: 0.88,
    long: -5.7,
    first: 0.56,
    least: -2.8,
};

/// How many memories the best match leads to in a reply: when the reranker
/// and the encoders agree on which it is, and when they do not.
const LINKS: usize = 2;
const LINKS_UNSURE: usize = 1;

/// From this many characters on, what is asked is a report, a log or a task
/// with its story: many words, most of them beside the point. The reranker and
/// the encoders read the first 128 tokens of it and of a note, and no more, so
/// for these the words of the whole have a say in the order (`fused`; see
/// eval/find).
pub const LONG_QUESTION: usize = 300;

/// Pieces of a long question that the encoders read, at most, and the
/// characters in one.
const PIECES: usize = 12;
const PIECE: usize = 240;

/// How fast a place further down counts less in `fused`.
const FUSE: f32 = 10.0;

/// Whether `query` is one of those of `LONG_QUESTION`.
pub fn is_long(query: &str) -> bool {
    query.chars().nth(LONG_QUESTION).is_some()
}

/// A long question in pieces of whole sentences, so that the encoders read all
/// of it: of more than `PIECES`, some from everywhere.
fn pieces(query: &str) -> Vec<&str> {
    let all = text::runs(query, PIECE);
    let n = all.len().min(PIECES);
    (0..n).map(|i| &query[all[i * all.len() / n].0..all[i * all.len() / n].1]).collect()
}

/// One order from several, best first: what several put high comes first
/// (reciprocal rank fusion). Each score lies between 0 and the number of orders.
fn fused(orders: &[Vec<i64>]) -> Vec<(f32, i64)> {
    let mut sum: HashMap<i64, f32> = HashMap::new();
    for o in orders {
        for (i, id) in o.iter().enumerate() {
            *sum.entry(*id).or_default() += FUSE / (FUSE + i as f32);
        }
    }
    let mut out: Vec<(f32, i64)> = sum.into_iter().map(|(id, s)| (s, id)).collect();
    out.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1)));
    out
}

/// What a memory must share with a long prompt to be shown by the hook for its
/// words alone (`Engine::shared`), as `.0 + .1 * ln(memories)`: fewer memories
/// make every word look common. Chosen, as the next three, on development
/// prompts in stores of 5 to 500 memories, short and long ones (eval/find).
const ENOUGH: (f32, f32) = (0.3, 0.5);
/// Up to this many bytes a memory is read whole by the reranker beside the
/// beginning of a long prompt, and its judgement counts.
const SHORT: usize = 300;
/// How much the shared words count beside that judgement, for what is above or
/// below `ENOUGH`, and what a memory is given in advance; both for the share of
/// the prompt that the reranker does not see, so that nothing jumps where a
/// prompt begins to be a long one.
const SHARED: f32 = 4.0;
const SHARED_BASE: f32 = 2.9;
/// Lowest score with which one clause of a prompt brings in a rule, and only a
/// short one, when half of the prompt or more is unread: some clause of a
/// report or a log is always near a "never".
const CLAUSE_LONG: f32 = -1.0;
/// Lowest score (`heard`) with which a rule is told beside the notes the running server
/// chose for a long prompt: of 50 reports that needed one 14 had it, 9 without the
/// server, and none of 156 others got a rule it did not need (eval/first).
const RULE_BESIDE: f32 = -2.0;
/// The same where no memory is about the prompt as a whole (`heard`).
const CLAUSE_ALONE: f32 = 3.0;
/// The same for an agent that asked: 97 in 100 have it.
const ENOUGH_ASKED: (f32, f32) = (0.3, 0.38);

/// `read_whole` reads this many memories, those that share the most words.
const HEARD: usize = 8;
/// Beside each so many pieces of the prompt, those closest to it.
const HEARD_PIECES: usize = 2;
/// Of a longer memory the sentences closest to the prompt, of so many bytes.
const HEARD_PART: usize = 250;
/// The places by shared words whose mean is what the store gives a prompt anyway.
const HEARD_BEHIND: std::ops::Range<usize> = 3..10;
/// The reranker's score of a memory that it did not read.
const NOT_READ: f32 = -11.0;
/// Of a longer memory at most so many sentences are looked at.
const HEARD_SENTENCES: usize = 100;

/// Whether one of these memories is about a long prompt (0 or more), fitted on
/// development prompts in stores of 5 to 1,000 (eval/find/QUIET.md). `same`:
/// the plain words they share, for the length of the prompt. `over`: what they
/// share beyond the usual for this prompt in this store. `read`: the reranker's
/// score; the more it is sure, the less shared words count. A long memory
/// shares more by chance, and in a large store the best of many does.
fn heard(same: f32, over: f32, read: f32, long: bool, memories: usize) -> f32 {
    let size = (memories.max(1) as f32).ln();
    let long = if long { 1.55 } else { 0.0 };
    1.13 * same + 0.85 * over + 0.29 * read - 0.19 * read * over - long - 0.335 * size + 0.92
}

/// The candidates that share a word with the question, by BM25.
fn by_words(cands: &[Candidate]) -> Vec<i64> {
    by_score(cands, |c| (c.bm25 > 0.0).then_some(c.bm25))
}

/// The candidates that have a score by `of`, best first.
fn by_score(cands: &[Candidate], of: impl Fn(&Candidate) -> Option<f32>) -> Vec<i64> {
    let mut v: Vec<(f32, i64)> = cands.iter().filter_map(|c| Some((of(c)?, c.id))).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1)));
    v.into_iter().map(|x| x.1).collect()
}

/// `recall_asked` makes the vectors of up to this many memories that have
/// none (saved by a hook, say) itself, in a few milliseconds; more are left
/// to the background, and today's order serves until they are there.
const ENCODE_NOW: usize = 8;

/// Whether the user speaks of themselves ("my editor") or an agent of them
/// ("the user's editor", "which editor the user prefers"), or one of them of
/// somebody as "he" or "she". "We" and "our" are the project's, and "the user
/// table" is its database.
fn about_user(query: &str) -> bool {
    if let Some(l) = crate::lang::of(query) {
        return crate::lang::first_person(l, query);
    }
    // "I/O" and "i18n" are nobody.
    let q = query.to_lowercase().replace("i/o", "io");
    let w: Vec<&str> = q.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    w.iter().enumerate().any(|(i, x)| match *x {
        "i" | "me" | "my" | "mine" | "myself" | "he" | "she" | "him" | "her" | "his" | "hers" => true,
        "user" => w.get(i + 1).map_or(i > 0 && w[i - 1] == "the", |n| {
            matches!(*n, "s" | "is" | "has" | "does" | "said")
                || ["prefer", "like", "want", "use", "live", "work"].iter().any(|v| n.starts_with(v))
        }),
        _ => false,
    })
}

/// The encoders' order for a question that is not English, with the share of
/// its words each memory holds: the encoders read little but English, so words
/// in common say more than closeness does. As it is for an English one, where
/// `words` is empty.
fn lang_order(mut order: Vec<(f32, i64)>, words: &HashMap<i64, f32>) -> Vec<(f32, i64)> {
    if !words.is_empty() {
        for (score, id) in &mut order {
            *score += crate::lang::WORDS * words.get(id).copied().unwrap_or(0.0);
        }
        order.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1)));
    }
    order
}

/// Number of answerability features; see `gate_features`.
pub const GATE_N: usize = 8;

/// Signals about whether the best candidate really answers the query, from
/// candidates already sorted best-first by `score`.
pub fn gate_features(sorted: &[(f32, &Candidate)]) -> [f32; GATE_N] {
    let Some(&(s1, top)) = sorted.first() else { return [0.0; GATE_N] };
    let s2 = sorted.get(1).map_or(s1 - 1.0, |x| x.0);
    let max_cos = sorted.iter().map(|(_, c)| c.cos).fold(f32::MIN, f32::max);
    [s1, top.rr.unwrap_or(0.0), top.cos, top.soft, top.weakest, top.cov, (s1 - s2).min(10.0), max_cos]
}

/// Whether to stay silent, given candidates sorted best-first by score.
pub fn abstains(p: &Params, s: Scorer, ranked: &[(f32, &Candidate)]) -> bool {
    ranked.is_empty()
        || best_score(p, s, ranked) < threshold_for(p, s)
        || names_missing(p, s, ranked)
        || asked_missing(p, ranked)
        || qualifier_clash(p, ranked)
}

/// The best match holds what the question asks for, for another qualifier
/// (see `asked::clashes`): "who is the release owner for the search
/// service?" against "Release owner for the payments service is Priya".
pub fn qualifier_clash(p: &Params, ranked: &[(f32, &Candidate)]) -> bool {
    p.qualifier_check && ranked.first().is_some_and(|(_, c)| c.clash)
}

/// A word vector at least this close to the attribute a question asks for
/// counts as naming it.
pub const ASKED_MIN: f32 = 0.5;

/// The question asks for an attribute the best match does not have (see
/// `asked`): "who is Miso's vet?" against "User has a ginger cat named Miso".
pub fn asked_missing(p: &Params, ranked: &[(f32, &Candidate)]) -> bool {
    p.asked_check && ranked.first().is_some_and(|(_, c)| c.has_asked == Some(false))
}

/// The best candidate's own score, before time hints. Time reorders what is
/// returned but does not decide whether to answer: a bonus for "this week"
/// would otherwise answer near misses with whatever was saved this week.
fn best_score(p: &Params, s: Scorer, ranked: &[(f32, &Candidate)]) -> f32 {
    ranked.iter().map(|(_, c)| score_as(p, s, c)).fold(f32::NEG_INFINITY, f32::max)
}

/// With a reranker: the question names something no candidate mentions,
/// so nothing stored can be about it (see `Params::name_min`). Checking only
/// the best candidate catches more near misses ("which Berlin restaurant?"
/// against a London one) but lost a tenth of LoCoMo's answers, where the
/// best turn is often the other speaker's.
/// `Params::name_min` when the name check is on (`--name-check`); picked on dev data.
pub const NAME_MIN: f32 = 0.5;

pub fn names_missing(p: &Params, s: Scorer, ranked: &[(f32, &Candidate)]) -> bool {
    // Silent when some name of the question appears in no candidate at all:
    // "GitHub Copilot" with only a GitHub memory. Each name may come from a
    // different memory ("Hawaii or Tokyo?").
    let Some(first) = ranked.first() else { return false };
    s == Scorer::Rerank
        && (0..first.1.named.len())
            .any(|j| ranked.iter().all(|(_, c)| c.named.get(j).is_none_or(|v| *v < p.name_min)))
}

pub fn margin_for(p: &Params, s: Scorer) -> f32 {
    match s {
        Scorer::Lexical => p.margin_lex,
        Scorer::Hybrid => p.margin,
        Scorer::Rerank => p.margin_rr,
    }
}

/// Which runners-up of the best match a reply takes.
#[derive(Clone, Copy, PartialEq)]
enum Spread {
    /// Those scoring close to it (`margin_for`): the usual short reply.
    Close,
    /// The k best: an agent asked for k.
    Best,
    /// The k best that are about the question (`related`): a counting question.
    Related,
}

/// Whether a runner-up of a counting question's reply is about the
/// question (see `Params::wide_min_rr`). A candidate the reranker did not
/// read is not.
pub fn related(p: &Params, s: Scorer, c: &Candidate) -> bool {
    if let Some(need) = c.need() {
        return c.cov >= need / 2.0;
    }
    match s {
        Scorer::Lexical => c.cov >= p.wide_min_lex,
        Scorer::Hybrid => first_stage(p, c) >= p.wide_min,
        Scorer::Rerank => c.rr.is_some_and(|r| r >= p.wide_min_rr),
    }
}

pub fn threshold_for(p: &Params, s: Scorer) -> f32 {
    match s {
        Scorer::Lexical => p.tau_lex,
        Scorer::Hybrid => p.tau,
        Scorer::Rerank => p.tau_rr,
    }
}

/// A memory that `tidy` merged into another.
pub struct Merged {
    pub ns: String,
    pub old: i64,
    pub text: String,
    pub new: i64,
    pub into: String,
}

/// A proposed tidy merge: keep one memory, supersede the others.
#[derive(Clone, Debug)]
pub struct TidyGroup {
    pub keep: (String, Memory),
    /// Memories it replaces, newest first, each with why.
    pub drop: Vec<(String, Memory, tidy::Kind)>,
}

/// When a memory stops being recalled. Both unset: never (most memories).
/// A session-scoped memory also gets a time (`SESSION_MAX` after it was
/// saved), so it is cleaned up even when the session is never seen again.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Expiry {
    /// Unix seconds; at and after it the memory is never recalled.
    pub at: Option<i64>,
    /// The agent session it belongs to: only that session recalls it.
    pub session: Option<String>,
}

/// How long a session-scoped memory is kept at most.
pub const SESSION_MAX: i64 = 7 * 86_400;

impl Expiry {
    pub fn never() -> Self {
        Self::default()
    }

    pub fn is_never(&self) -> bool {
        self.at.is_none() && self.session.is_none()
    }

    /// Visible only within `session`, for `SESSION_MAX` at most.
    pub fn session(session: &str, now: i64) -> Self {
        Self { at: Some(now + SESSION_MAX), session: Some(session.to_string()) }
    }

    /// From what a user or agent writes: "session", "7d", "12h", "30m",
    /// "2w", "never", or a date ("2026-12-31", the end of that day here).
    /// "session" needs the session it is said in.
    pub fn parse(s: &str, session: Option<&str>, now: i64) -> Result<Self> {
        let s = s.trim().to_lowercase();
        match s.as_str() {
            "" | "never" | "none" | "permanent" => return Ok(Self::never()),
            "session" => {
                let Some(id) = session.filter(|id| !id.is_empty()) else {
                    bail!("no agent session here to scope the memory to; give a duration such as \"1d\"")
                };
                return Ok(Self::session(id, now));
            }
            _ => {}
        }
        if let Some(day) = crate::when::parse_day(&s) {
            let at = crate::day::start(day + 1);
            if at <= now {
                bail!(
                    "expires: {s:?} has already ended: give today or a later day, or a duration such as \"7d\""
                );
            }
            return Ok(Self { at: Some(at), session: None });
        }
        if s.len() == 10 && s.split('-').map(str::len).eq([4, 2, 2]) {
            bail!("expires: {s:?} is no date in the calendar: give one that exists");
        }
        let (num, unit) = s.split_at(s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len()));
        let n: i64 = num.parse().map_err(|_| anyhow::anyhow!("expires: {s:?} is not a duration"))?;
        let secs = match unit.trim() {
            "m" | "min" | "mins" | "minute" | "minutes" => 60,
            "h" | "hr" | "hrs" | "hour" | "hours" => 3_600,
            "d" | "day" | "days" => 86_400,
            "w" | "wk" | "week" | "weeks" => 7 * 86_400,
            _ => bail!("expires: {s:?} is not a duration (use e.g. 30m, 12h, 7d, 2w, a date, or session)"),
        };
        if n <= 0 {
            bail!("expires: {s:?} must be in the future");
        }
        Ok(Self { at: Some(now.saturating_add(n.saturating_mul(secs))), session: None })
    }

    /// Whether a memory already stored with `self` should take `new` instead
    /// when it is said again: never beats a time, a later time an earlier
    /// one, and every session beats one session.
    fn widened_by(&self, new: &Expiry) -> bool {
        match (self.at, new.at) {
            (None, _) => false,
            (Some(_), None) => true,
            (Some(a), Some(b)) => b > a || (self.session.is_some() && new.session.is_none()),
        }
    }
}

/// (id, namespace, text, live, source, key, tags), as `Engine::all_rows`
/// returns them.
pub type StoredRow = (i64, String, String, bool, Option<String>, Option<String>, Vec<String>);

#[derive(Debug, Default)]
pub struct RememberOutcome {
    /// Of `remember_many`: not saved, for the never-save list; `id` is none.
    pub refused: bool,
    pub id: i64,
    /// Set when the text was already stored: nothing new was written (but
    /// a memory it `replaces` is still retired, and listed in `superseded`).
    pub duplicate_of: Option<i64>,
    pub superseded: Vec<i64>,
    pub similar: Vec<(i64, String, f32)>,
    /// Kinds of secret whose values were replaced by `secrets::MASK` before storing.
    pub redacted: Vec<&'static str>,
    /// Whether its key or a tag was too long and is cut (`limits`).
    pub cut: bool,
}

impl RememberOutcome {
    /// `cues`, given with this memory, that it may have: none when its text,
    /// key or tags held a secret, which a cue could repeat unrecognised.
    pub fn cues(&self, cues: Vec<String>) -> Vec<String> {
        if self.redacted.is_empty() { cues } else { vec![] }
    }
}

struct Doc {
    mem: Memory,
    /// The row's `rev` when it was indexed (see `REV_SCHEMA`).
    rev: i64,
    /// Number of terms, with repeats (BM25 length).
    len: u32,
    /// How many of its indexed words are its own; those only its cues have
    /// come after them.
    own: u32,
    /// Its cues, as stored (see `cues`).
    cues: Option<String>,
    alive: bool,
    /// Whether it reads as an instruction, once somebody asked (`instructs`).
    instructs: OnceLock<bool>,
}

impl Doc {
    /// `inject::of`, looked for once: it reads the whole text by many rules, and a
    /// wide search asks it of hundreds.
    fn instructs(&self) -> bool {
        *self.instructs.get_or_init(|| crate::inject::of(&self.mem).is_some())
    }
}

/// Strings interned once per namespace: stems and surface words share a table.
#[derive(Default)]
struct Vocab {
    ids: HashMap<String, u32>,
    strs: Vec<String>,
}

impl Vocab {
    fn intern(&mut self, s: &str) -> u32 {
        if let Some(&i) = self.ids.get(s) {
            return i;
        }
        let i = self.strs.len() as u32;
        self.strs.push(s.to_string());
        self.ids.insert(s.to_string(), i);
        i
    }

    fn get(&self, s: &str) -> Option<u32> {
        self.ids.get(s).copied()
    }
}

/// A memory to save with `Engine::remember_many`.
pub struct NewMemory<'a> {
    pub ns: &'a str,
    pub text: &'a str,
    pub key: Option<&'a str>,
    pub tags: &'a [String],
    /// A live memory of `ns` this one replaces.
    pub replaces: Option<i64>,
    /// When it was saved, if not now (an import keeps the original time).
    pub created_at: Option<i64>,
    /// Until when it is recalled (see `Engine::remember_until`).
    pub expiry: Expiry,
}

/// What `remember` works out from a text alone (see `Engine::prepare`).
struct Prepared {
    /// Trimmed, with secrets masked; the key and tags that hold none.
    text: String,
    /// What search reads of it (see `searched`).
    search: String,
    key: Option<String>,
    tags: Vec<String>,
    redacted: Vec<&'static str>,
    /// See `RememberOutcome::cut`.
    cut: bool,
    /// `search` with glossary hints, as it is embedded and stored.
    indexed: String,
    q: Query,
    /// The vector stored with the memory (of `indexed`).
    stored_emb: Vec<f32>,
    /// Stems of the content words of `indexed`, in order (for duplicates).
    sig: Vec<String>,
    near: Option<Near>,
}

/// Candidates per side (lexical, semantic) `remember` looks at for similar memories.
const SIMILAR_PER_SIDE: usize = 10;

/// How long `remember_many` holds the write lock before letting others in.
const BULK_HOLD: std::time::Duration = std::time::Duration::from_millis(250);
/// How long emptying the log may keep others from writing while it waits for
/// a process that reads, before it lets go and tries again (see `scrub`).
const SCRUB_HOLD: std::time::Duration = std::time::Duration::from_millis(100);
/// The others' turn then: longer than they wait between two tries (`busy`).
const SCRUB_REST: std::time::Duration = std::time::Duration::from_millis(20);

/// Word vectors by surface word, computed ahead (see `Engine::prepare`).
type WordVecs = HashMap<String, Vec<f32>>;

/// The vectors of words; none (empty) for a pair of Chinese, Japanese or
/// Korean characters, of which the English model knows little but the script.
fn word_vecs(e: &dyn Embedder, words: &[String]) -> Vec<Vec<f32>> {
    if words.is_empty() {
        return Vec::new();
    }
    if !words.iter().any(|w| crate::lang::exact(w)) {
        return e.embed(words);
    }
    let known: Vec<String> = words.iter().filter(|w| !crate::lang::exact(w)).cloned().collect();
    let mut vecs = if known.is_empty() { Vec::new() } else { e.embed(&known) }.into_iter();
    words
        .iter()
        .map(|w| if crate::lang::exact(w) { Vec::new() } else { vecs.next().unwrap_or_default() })
        .collect()
}

/// No word vector for this vocabulary entry.
const NO_VEC: u32 = u32::MAX;

/// The encoders that read a question (see `Engine::readers`).
struct Readers {
    own: Arc<dyn Encode>,
    further: Option<Arc<dyn Encode>>,
}

/// The mean vectors of a question and its other wordings: a memory's product
/// with it is the mean of its products with each.
struct Asked {
    own: Vec<f32>,
    further: Option<Vec<f32>>,
    /// The vectors of each wording, by the first encoder and by the further ones.
    each: [Vec<Vec<f32>>; 2],
}

/// A wording's vector by the first encoder and by the further ones, and how many
/// of the nearest are wanted.
type Ask<'a> = (&'a [f32], Option<&'a [f32]>, usize);

impl Readers {
    fn read(&self, asks: &[&str]) -> Result<Asked> {
        let read = |m: &Arc<dyn Encode>| m.ask_all(asks).map(|v| (sentence::middle(&v), v));
        let (own, further) = rayon::join(|| read(&self.own), || self.further.as_ref().map(read));
        let (own, each) = own?;
        let (further, more) = further.and_then(|q| q.map_err(further_failed).ok()).unzip();
        Ok(Asked { own, further, each: [each, more.unwrap_or_default()] })
    }
}

/// Where the further encoders fail, the order is left to the first.
fn further_failed(e: anyhow::Error) {
    eprintln!("hippo-mem: further sentence encoders: {e:#}");
}

/// One namespace's search index. Per-document data lives in flat arrays
/// (document `i` owns `tf[tf_at[i]..tf_at[i + 1]]`, and likewise for words and
/// the embedding rows), so a large namespace is a few big allocations rather
/// than millions of small ones.
#[derive(Default)]
struct NsIndex {
    docs: Vec<Doc>,
    by_id: HashMap<i64, usize>,
    vocab: Vocab,
    /// (term, count) per document.
    tf: Vec<(u32, u32)>,
    tf_at: Vec<usize>,
    /// Unique content words per document, (surface, stem).
    words: Vec<(u32, u32)>,
    words_at: Vec<usize>,
    /// Documents containing each term, by vocabulary id.
    /// (document, count) per term, by vocabulary id.
    postings: Vec<Vec<(u32, u32)>>,
    /// Per document: whether it is live, and its length (as in `Doc`), kept
    /// apart so that scoring a term's documents stays in cache.
    live: Vec<bool>,
    lens: Vec<u32>,
    df: Vec<u32>,
    alive: u32,
    total_len: u64,
    /// Sentence embeddings, `dim` floats per document (zeros when it has none).
    dim: usize,
    embs: Vec<f32>,
    has_emb: Vec<bool>,
    /// Largest embedding norm (1 for normalised vectors), for `nearest`.
    max_norm: f32,
    /// Word vectors of surface words: row per vocabulary id, or NO_VEC.
    wrow: Vec<u32>,
    wvecs: Vec<f32>,
    wdim: usize,
    /// Another process wrote to the database since this was last in sync.
    stale: bool,
    /// Documents with a key, by key, oldest position first (dead ones too).
    keyed: HashMap<String, Vec<u32>>,
    /// How many documents have been removed, ever (see `Near`).
    removed: u64,
    /// Which index this is: positions mean nothing in another one (see `Near`).
    generation: u64,
    /// `gone_of` its namespace before any of it was read: it may hold only
    /// what was there then. None: nothing counts it, so it is not written.
    gone: Option<i64>,
}

/// The text of a memory that search reads: all of it, or a playbook's name
/// and `When:` line.
fn searched<'a>(text: &'a str, key: Option<&str>) -> std::borrow::Cow<'a, str> {
    if playbook::is(key, text) { playbook::trigger(text).into() } else { text.into() }
}

/// What marks the index of a namespace's playbooks: they are searched apart
/// from its notes (see `playbook`), so neither changes the other's scores.
pub(crate) const PLAYBOOKS: &str = "\u{1}playbooks";

/// How long the writing of a snapshot waits for the write lock.
const SNAPSHOT_WAIT: std::time::Duration = std::time::Duration::from_millis(250);

// What a test does between reading for a snapshot and writing it.
#[cfg(test)]
thread_local! {
    static BEFORE_SNAPSHOT: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = Default::default();
}

// A test stops the process right after a deletion's commit.
#[cfg(test)]
thread_local! {
    pub(crate) static KILL: std::cell::Cell<bool> = Default::default();
}

pub(crate) fn killed() -> Result<()> {
    #[cfg(test)]
    anyhow::ensure!(!KILL.take(), "killed after the commit");
    Ok(())
}

/// The index of `ns` that holds a memory with this key and text.
/// Whether `x` says no more than that another process is writing.
pub fn is_busy(x: &anyhow::Error) -> bool {
    let code = |c: &(dyn std::error::Error + 'static)| {
        c.downcast_ref::<rusqlite::Error>().and_then(rusqlite::Error::sqlite_error_code)
    };
    x.chain().any(|c| code(c) == Some(rusqlite::ErrorCode::DatabaseBusy))
}

/// An engine that waits `busy::BRIEF` at most for the lock, until this is
/// dropped, also by a panic: a server lives on.
struct Brief<E: std::ops::Deref<Target = Engine>>(E, std::time::Duration);

impl<E: std::ops::Deref<Target = Engine>> Brief<E> {
    fn new(e: E) -> Self {
        let asked = e.lock_wait.get();
        let _ = e.wait_for_lock(busy::BRIEF.min(asked));
        Brief(e, asked)
    }
}

impl<E: std::ops::Deref<Target = Engine>> Drop for Brief<E> {
    fn drop(&mut self) {
        let _ = self.0.wait_for_lock(self.1);
    }
}

/// A vector still to be stored.
struct Vector {
    id: i64,
    text: String,
    blob: Vec<u8>,
    model: Option<String>,
}

fn index_of(ns: &str, key: Option<&str>, text: &str) -> String {
    if playbook::is(key, text) { format!("{ns}{PLAYBOOKS}") } else { ns.to_string() }
}

/// Both indexes of a namespace.
pub fn indexes_of(ns: &str) -> [String; 2] {
    [ns.to_string(), format!("{ns}{PLAYBOOKS}")]
}

/// The indexes that saving `items` reads and changes.
fn indexes_for(items: &[NewMemory]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for it in items {
        let books = it.replaces.is_some() || it.key.is_some_and(|k| k.trim().starts_with(playbook::PREFIX));
        for n in std::iter::once(it.ns.to_string()).chain(books.then(|| format!("{}{PLAYBOOKS}", it.ns))) {
            if !names.contains(&n) {
                names.push(n);
            }
        }
    }
    names
}

/// The text a memory is indexed under: its text, the words of its key, then
/// glossary hints. Hints come last, so a memory's own words are the first of
/// its indexed words (see `own_align`).
fn indexed_text(text: &str, key: Option<&str>, glossary: bool) -> String {
    if playbook::is(key, text) {
        // The key only repeats the name.
        return indexed_text(&playbook::trigger(text), None, glossary);
    }
    let mut indexed = text.to_string();
    if let Some(k) = key {
        indexed.push(' ');
        indexed.push_str(&k.replace(['.', '_', '-', ':', '/'], " "));
    }
    if glossary {
        // `expand` returns the text followed by its hints, if any.
        indexed.push_str(&glossary::expand(text)[text.len()..]);
    }
    indexed
}

/// Query word `j`'s match (`align`) among a memory's own words, leaving out
/// glossary hints: "X is a password manager" does not tell who the user's
/// manager is. `words` are the memory's indexed words; its own come first.
fn own_align(
    idx: &NsIndex,
    q: &Query,
    j: usize,
    stem: Option<u32>,
    mem: &Memory,
    words: &[(u32, u32)],
) -> f32 {
    let mut seen = HashSet::new();
    let own = text::tokens(&indexed_text(&mem.text, mem.key.as_deref(), false))
        .into_iter()
        .filter(|(_, s)| seen.insert(s.clone()))
        .count();
    match_in(idx, q, j, stem, &words[..own.min(words.len())])
}

/// Query word `j`'s match among `words`: 1 for the same stem, else the best
/// word-vector similarity.
fn match_in(idx: &NsIndex, q: &Query, j: usize, stem: Option<u32>, words: &[(u32, u32)]) -> f32 {
    if stem.is_some_and(|t| words.iter().any(|(_, s)| *s == t)) {
        return 1.0;
    }
    let Some(qv) = q.wvecs.get(j) else { return 0.0 };
    words
        .iter()
        .filter_map(|&(w, _)| idx.wvec(w))
        .filter(|v| v.len() == qv.len())
        .map(|v| embed::dot(qv, v))
        .fold(0.0, f32::max)
}

impl NsIndex {
    fn fresh() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Self { generation: NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed), ..Self::default() }
    }

    fn add(
        &mut self,
        mem: Memory,
        rev: i64,
        emb: Vec<f32>,
        embedder: Option<&dyn Embedder>,
        glossary: bool,
        known: &WordVecs,
    ) {
        self.insert(mem, rev, emb, glossary, None);
        if let Some(e) = embedder {
            self.embed_words(e, self.docs.len() - 1, known);
        }
    }

    /// Index a memory without word vectors for its new words (`embed_words`
    /// adds them, for many memories at once when an index is built). An id
    /// already indexed is replaced: an id is never in the index twice.
    fn insert(&mut self, mem: Memory, rev: i64, emb: Vec<f32>, glossary: bool, cues: Option<String>) {
        self.remove(mem.id);
        let mut tokens = text::tokens(&indexed_text(&mem.text, mem.key.as_deref(), glossary));
        let own_tokens = tokens.len();
        if let Some(c) = &cues {
            tokens.extend(text::tokens(c));
        }
        let len = tokens.len() as u32;
        // Term counts, and the unique words (first occurrence of each stem).
        let mut tf: Vec<(u32, u32)> = Vec::new();
        let mut words: Vec<(u32, u32)> = Vec::new();
        let mut own = 0;
        for (n, (w, stem)) in tokens.iter().enumerate() {
            let t = self.vocab.intern(stem);
            match tf.iter_mut().find(|(x, _)| *x == t) {
                Some((_, c)) => *c += 1,
                None => {
                    tf.push((t, 1));
                    words.push((self.vocab.intern(w), t));
                    own += u32::from(n < own_tokens);
                }
            }
        }
        self.grow();
        let i = self.docs.len();
        for &(t, c) in &tf {
            self.postings[t as usize].push((i as u32, c));
            self.df[t as usize] += 1;
        }
        self.live.push(true);
        self.lens.push(len);
        if self.tf_at.is_empty() {
            self.tf_at.push(0);
            self.words_at.push(0);
        }
        // By term, so a term is found by binary search.
        tf.sort_unstable_by_key(|p| p.0);
        self.tf.extend_from_slice(&tf);
        self.tf_at.push(self.tf.len());
        self.words.extend_from_slice(&words);
        self.words_at.push(self.words.len());
        if self.dim == 0 && !emb.is_empty() {
            self.dim = emb.len();
            self.embs = vec![0.0; self.docs.len() * self.dim];
        }
        let has = !emb.is_empty() && emb.len() == self.dim;
        if has {
            self.max_norm = self.max_norm.max(embed::dot(&emb, &emb).sqrt());
        }
        match has {
            true => self.embs.extend_from_slice(&emb),
            false => self.embs.resize(self.embs.len() + self.dim, 0.0),
        }
        self.has_emb.push(has);
        self.alive += 1;
        self.total_len += u64::from(len);
        self.by_id.insert(mem.id, i);
        if let Some(k) = &mem.key {
            self.keyed.entry(k.clone()).or_default().push(i as u32);
        }
        self.docs.push(Doc { mem, rev, len, own, cues, alive: true, instructs: OnceLock::new() });
    }

    /// Word vectors for the words of documents `from..` that have none yet,
    /// taken from `known` when it has them (vectors of the same model).
    fn embed_words(&mut self, e: &dyn Embedder, from: usize, known: &WordVecs) {
        let mut new: Vec<u32> = Vec::new();
        for &(w, _) in &self.words[self.words_at[from]..] {
            if self.wrow[w as usize] == NO_VEC {
                self.wrow[w as usize] = NO_VEC - 1;
                new.push(w);
            }
        }
        for chunk in new.chunks(4096) {
            let missing: Vec<String> = chunk
                .iter()
                .map(|&w| &self.vocab.strs[w as usize])
                .filter(|s| !known.contains_key(*s))
                .cloned()
                .collect();
            let mut fresh = word_vecs(e, &missing).into_iter();
            let vecs: Vec<Vec<f32>> = chunk
                .iter()
                .map(|&w| match known.get(&self.vocab.strs[w as usize]) {
                    Some(v) => v.clone(),
                    None => fresh.next().unwrap_or_default(),
                })
                .collect();
            for (&w, v) in chunk.iter().zip(vecs) {
                if self.wdim == 0 {
                    self.wdim = v.len();
                }
                self.wrow[w as usize] = if v.len() == self.wdim && self.wdim > 0 {
                    self.wvecs.extend_from_slice(&v);
                    (self.wvecs.len() / self.wdim - 1) as u32
                } else {
                    NO_VEC
                };
            }
        }
    }

    /// Room for every vocabulary entry in the per-entry arrays.
    fn grow(&mut self) {
        let n = self.vocab.strs.len();
        self.postings.resize_with(n, Vec::new);
        self.df.resize(n, 0);
        self.wrow.resize(n, NO_VEC);
    }

    fn remove(&mut self, id: i64) -> bool {
        let Some(i) = self.by_id.remove(&id) else {
            return false;
        };
        let doc = &mut self.docs[i];
        if !doc.alive {
            return false;
        }
        doc.alive = false;
        self.live[i] = false;
        self.removed += 1;
        let len = doc.len;
        for &(t, _) in &self.tf[self.tf_at[i]..self.tf_at[i + 1]] {
            self.df[t as usize] = self.df[t as usize].saturating_sub(1);
        }
        self.alive -= 1;
        self.total_len -= u64::from(len);
        true
    }

    fn idf(&self, term: Option<u32>) -> f32 {
        let n = self.alive as f32;
        let df = term.map_or(0, |t| self.df[t as usize]) as f32;
        (1.0 + (n - df + 0.5) / (df + 0.5)).ln()
    }

    /// (term, count) of document `i`, by term.
    fn tf_of(&self, i: usize) -> &[(u32, u32)] {
        &self.tf[self.tf_at[i]..self.tf_at[i + 1]]
    }

    /// A document's indexed words without those only its cues have.
    fn own_words_of(&self, i: usize) -> &[(u32, u32)] {
        let w = self.words_of(i);
        &w[..(self.docs[i].own as usize).min(w.len())]
    }

    fn words_of(&self, i: usize) -> &[(u32, u32)] {
        &self.words[self.words_at[i]..self.words_at[i + 1]]
    }

    /// Document `i`'s sentence embedding; empty when it has none.
    fn emb(&self, i: usize) -> &[f32] {
        if self.has_emb[i] { &self.embs[i * self.dim..(i + 1) * self.dim] } else { &[] }
    }

    fn wvec(&self, w: u32) -> Option<&[f32]> {
        let r = self.wrow[w as usize];
        (r != NO_VEC).then(|| &self.wvecs[r as usize * self.wdim..(r as usize + 1) * self.wdim])
    }

    fn pos(&self, id: i64) -> Option<usize> {
        self.by_id.get(&id).copied().filter(|&i| self.docs[i].alive)
    }

    fn get(&self, id: i64) -> Option<&Doc> {
        self.pos(id).map(|i| &self.docs[i])
    }

    /// Live documents under `key`, oldest position first.
    fn live_keyed<'a>(&'a self, key: &str) -> impl Iterator<Item = usize> + 'a {
        let at = self.keyed.get(key).map_or(&[][..], Vec::as_slice);
        at.iter().map(|&i| i as usize).filter(|&i| self.docs[i].alive)
    }

    /// The first live document (by position), not `hidden`, that a new memory restates:
    /// the same key and text, or, unkeyed, a text that is the same without a
    /// question (`tidy::same`). Such a document holds every stem of `sig` (the
    /// stems by vocabulary id; None when one is not in the vocabulary) in the
    /// same order, so only the documents of its rarest stem are looked at.
    fn duplicate(
        &self,
        key: Option<&str>,
        text: &str,
        sig: Option<&[u32]>,
        hidden: &HashSet<i64>,
    ) -> Option<usize> {
        match key {
            Some(k) => self.live_keyed(k).find(|&i| {
                let d = &self.docs[i].mem;
                !hidden.contains(&d.id) && d.key.as_deref() == key && d.text == text
            }),
            None => self.same_words(sig?, hidden).find(|&i| tidy::same(&self.docs[i].mem.text, text)),
        }
    }

    /// The live unkeyed documents, not `hidden`, with the content words of `sig`
    /// in the same order. They may still say something else: the words leave
    /// out "before", "off" and "us".
    fn same_words<'a>(
        &'a self,
        sig: &'a [u32],
        hidden: &'a HashSet<i64>,
    ) -> impl Iterator<Item = usize> + 'a {
        let rarest = sig.iter().min_by_key(|&&t| self.postings[t as usize].len());
        let all = 0..if rarest.is_none() { self.docs.len() } else { 0 };
        let with = rarest.map_or(&[][..], |&t| self.postings[t as usize].as_slice());
        with.iter().map(|&(i, _)| i as usize).chain(all).filter(move |&i| {
            let d = &self.docs[i];
            d.alive
                && !hidden.contains(&d.mem.id)
                && d.mem.key.is_none()
                && self.own_words_of(i).iter().map(|(_, s)| s).eq(sig)
        })
    }

    /// Write the live documents as a snapshot (see `snapshot`), headed by
    /// what it is only valid for: the models, glossary and hippo-mem version, and
    /// the database's epoch. Each document carries its row's `rev`, so a
    /// later load re-reads every row that changed since.
    fn encode<W: std::io::Write>(
        &self,
        e: &mut snapshot::Enc<W>,
        tag: &str,
        epoch: i64,
    ) -> std::io::Result<()> {
        e.raw(snapshot::MAGIC)?;
        e.str(tag)?;
        e.i64(epoch)?;
        e.i64(self.gone.unwrap_or(-1))?;
        let live: Vec<usize> = (0..self.docs.len()).filter(|&i| self.docs[i].alive).collect();
        e.u64(self.vocab.strs.len() as u64)?;
        for w in &self.vocab.strs {
            e.str(w)?;
        }
        e.u64(live.len() as u64)?;
        for &i in &live {
            let m = &self.docs[i].mem;
            e.i64(m.id)?;
            e.i64(self.docs[i].rev)?;
            e.i64(m.created_at)?;
            e.u32(self.docs[i].len)?;
            e.str(&m.text)?;
            match &m.key {
                Some(k) => {
                    e.u8(1)?;
                    e.str(k)?;
                }
                None => e.u8(0)?,
            }
            e.str(&m.tags.join(","))?;
            e.u8(u8::from(self.has_emb[i]))?;
            e.u32(self.docs[i].own)?;
            e.str(self.docs[i].cues.as_deref().unwrap_or(""))?;
        }
        for (data, at) in [(&self.tf, &self.tf_at), (&self.words, &self.words_at)] {
            e.u32s(live.iter().map(|&i| (at[i + 1] - at[i]) as u32))?;
            let total: usize = live.iter().map(|&i| at[i + 1] - at[i]).sum();
            let all = || live.iter().flat_map(|&i| data[at[i]..at[i + 1]].iter());
            e.u32s(ExactLen(all().map(|p| p.0), total))?;
            e.u32s(ExactLen(all().map(|p| p.1), total))?;
        }
        e.u64(self.dim as u64)?;
        e.f32(self.max_norm)?;
        let embs = live.iter().flat_map(|&i| self.embs[i * self.dim..(i + 1) * self.dim].iter().copied());
        e.f32s(ExactLen(embs, live.len() * self.dim))?;
        e.u64(self.wdim as u64)?;
        e.u32s(self.wrow.iter().copied())?;
        e.f32s(self.wvecs.iter().copied())?;
        e.raw(snapshot::MAGIC)
    }

    /// A snapshot written by `encode`, if it is whole and was taken with
    /// `tag` from a database with `epoch`.
    fn decode(
        d: &mut snapshot::Dec<impl std::io::Read>,
        tag: &str,
        epoch: i64,
        gone: Option<i64>,
    ) -> Option<NsIndex> {
        if &d.bytes::<8>()? != snapshot::MAGIC || d.string()? != tag || d.i64()? != epoch || d.i64()? != gone?
        {
            return None;
        }
        let mut idx = NsIndex::fresh();
        idx.gone = gone;
        let nv = d.len()?;
        for _ in 0..nv {
            let w = d.string()?;
            idx.vocab.ids.insert(w.clone(), idx.vocab.strs.len() as u32);
            idx.vocab.strs.push(w);
        }
        let n = d.len()?;
        for _ in 0..n {
            let id = d.i64()?;
            let rev = d.i64()?;
            let created_at = d.i64()?;
            let len = d.u32()?;
            let text = d.string()?;
            let key = if d.u8()? == 1 { Some(d.string()?) } else { None };
            let tags = split_tags(&d.string()?);
            idx.has_emb.push(d.u8()? == 1);
            let own = d.u32()?;
            let cues = Some(d.string()?).filter(|c| !c.is_empty());
            if idx.by_id.insert(id, idx.docs.len()).is_some() {
                return None;
            }
            idx.total_len += u64::from(len);
            if let Some(k) = &key {
                idx.keyed.entry(k.clone()).or_default().push(idx.docs.len() as u32);
            }
            let mem = Memory { id, text, key, tags, created_at };
            idx.docs.push(Doc { mem, rev, len, own, cues, alive: true, instructs: OnceLock::new() });
        }
        idx.alive = u32::try_from(n).ok()?;
        let flat = |d: &mut snapshot::Dec<_>| -> Option<Csr> {
            let lens = d.u32s()?;
            let (a, b) = (d.u32s()?, d.u32s()?);
            if lens.len() != n || a.len() != b.len() || a.iter().chain(&b).any(|&x| x as usize >= nv) {
                return None;
            }
            let mut at = vec![0usize];
            for l in lens {
                at.push(at.last()? + l as usize);
            }
            (*at.last()? == a.len()).then(|| (a.into_iter().zip(b).collect(), at))
        };
        (idx.tf, idx.tf_at) = flat(d)?;
        for i in 0..n {
            idx.tf[idx.tf_at[i]..idx.tf_at[i + 1]].sort_unstable_by_key(|p| p.0);
        }
        (idx.words, idx.words_at) = flat(d)?;
        idx.dim = d.len()?;
        idx.max_norm = d.f32()?;
        idx.embs = d.f32s()?;
        idx.wdim = d.len()?;
        idx.wrow = d.u32s()?;
        idx.wvecs = d.f32s()?;
        let rows = idx.wvecs.len().checked_div(idx.wdim).unwrap_or(0);
        if idx.embs.len() != n * idx.dim
            || idx.wrow.len() != nv
            || idx.wrow.iter().any(|&r| r != NO_VEC && r as usize >= rows)
            || &d.bytes::<8>()? != snapshot::MAGIC
            || !d.finish()
        {
            return None;
        }
        idx.postings = vec![Vec::new(); nv];
        idx.df = vec![0; nv];
        for i in 0..n {
            for &(t, c) in &idx.tf[idx.tf_at[i]..idx.tf_at[i + 1]] {
                idx.postings[t as usize].push((i as u32, c));
                idx.df[t as usize] += 1;
            }
        }
        idx.live = vec![true; n];
        idx.lens = idx.docs.iter().map(|d| d.len).collect();
        Some(idx)
    }
}

/// Pairs per document, and where each document's run starts.
type Csr = (Vec<(u32, u32)>, Vec<usize>);

/// An iterator whose length is known up front, for `snapshot::Enc`.
struct ExactLen<I>(I, usize);

impl<I: Iterator> Iterator for ExactLen<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> {
        self.0.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.1, Some(self.1))
    }
}

impl<I: Iterator> ExactSizeIterator for ExactLen<I> {}

/// Memories by how close they are, best first.
type ByMeaning = Vec<(f32, i64)>;

pub struct Engine {
    conn: Connection,
    embedder: Option<Arc<dyn Embedder>>,
    reranker: Option<Arc<Reranker>>,
    /// Read every question as an English one, as the prompt hook does for a
    /// language it has no cut of its own for (`lang::hook`).
    pub as_english: bool,
    /// Orders what `recall_asked` adds as close, once every memory in scope
    /// has its vector (see `sentence`). Only the MCP server has one.
    encoder: Option<Arc<dyn Encode>>,
    /// Other wordings of the question in hand, from whoever asks it.
    pub also: Vec<String>,
    /// The further encoders, which have a say in that order once every memory
    /// in scope has their vector too.
    further: Option<Arc<dyn Encode>>,
    /// The models that search by meaning are still to come (a first start, or
    /// no network): what shares no word with a question is not found.
    pub words_only: bool,
    /// The sentence encoders were to be loaded, and not all of them could be.
    pub encoders_failed: bool,
    /// Told when memories without a vector were found: `sentence::fill`.
    encode: Option<std::sync::mpsc::Sender<()>>,
    /// The encoders' vectors, by namespace.
    vectors: HashMap<(Place, String), Vectors>,
    indexes: HashMap<String, NsIndex>,
    /// This is a copy in memory that stands for the database (`copy`): what a
    /// sync would write outside it is left alone.
    pub dry: bool,
    /// The database file, for index snapshots beside it (None in memory).
    db: Option<std::path::PathBuf>,
    /// Which file it was when it was opened (`file_id`).
    file: Option<(u64, u64)>,
    /// Smallest namespace that gets a snapshot (`SNAPSHOT_MIN`; tests lower it).
    snapshot_min: usize,
    /// Smallest namespace whose new memories `remember_many` looks up
    /// together (`NEAR_BATCH_MIN`; tests lower it).
    near_min: usize,
    /// SQLite's data_version when the indexes were last valid: it changes when
    /// another process (a hook, the CLI) writes to the same database.
    data_version: i64,
    /// `last::mark` then, and the rows this connection had written itself,
    /// without those of notes (`noted`).
    mark: (Option<i64>, u64),
    pub noted: std::cell::Cell<u64>,
    /// See `wait_for_lock`.
    lock_wait: std::cell::Cell<std::time::Duration>,
    /// Vectors computed and not yet stored, as another process held the
    /// database (`save_vectors`).
    unsaved: Vec<Vector>,
    /// The same of a sentence encoder, with the model's tag.
    unsaved_sentences: Vec<(Place, String, sentence::Made)>,
    /// See `left` and `settle`.
    left: std::cell::Cell<bool>,
    /// Where something was deleted inside a write transaction: scrubbed after it.
    to_scrub: std::cell::RefCell<HashSet<String>>,
    /// Deleted texts to look for in the rule files, and what to say of them.
    gone: std::cell::RefCell<Vec<String>>,
    filed: std::cell::RefCell<Option<String>>,
    settled: std::cell::Cell<Option<std::time::Instant>>,
    /// Times an index was looked through again.
    synced: usize,
    /// The database's epoch (see `REV_SCHEMA`) the indexes were built against.
    epoch: i64,
    /// The project hippo runs in: its never-save list holds for what is saved
    /// from here to another namespace too (see `never`).
    pub project: Option<String>,
    /// Where new memories come from (see `source`), stored with each one.
    pub source: &'static str,
    /// The agent session recall runs in, for session-scoped memories (see
    /// `Expiry`): None sees every session's (the user, from the CLI or the
    /// UI); `Some("")` sees none (a hook that got no session id).
    pub session: Option<String>,
    /// Notes of other sessions that this call may replace or forget (`name_by_number`).
    pub by_number: HashSet<i64>,
    /// What was just saved of the message that is searched with: it says that
    /// message again, and would be its best match before all others.
    pub just_said: HashSet<i64>,
    /// The user paused saving (see `pause`): no new memory, whatever its
    /// namespace.
    pub paused: bool,
    /// The notes this session was given at its start (`whole`).
    pub given: Vec<crate::whole::Given>,
    /// What the running server chose for this message, with scores (`first`).
    pub first: Option<crate::first::Choice>,
    /// The server that was asked and has not answered yet.
    pub asked: Option<crate::first::Asked>,
    /// Whether the server's choice was taken for this prompt.
    pub theirs: bool,
    /// The namespaces of memories that `these` read without an index.
    fetched: HashMap<i64, String>,
    /// Memories past their date are found too (`mcp::reply` sets them apart).
    pub ended: bool,
    pub params: Params,
    /// `params` as they were before a recall that widens them for itself.
    steady: Option<Params>,
    /// The reranker leaves out memories longer than `SHORT` (`recall_long`).
    short_only: bool,
    /// The prompt has other notes already (`recall_long_of`).
    beside: bool,
    /// `view` while it is off (see `set_view_aside`).
    aside: Option<crate::project::View>,
    /// The repository hippo runs in: memories saved to its namespace record
    /// where in the code they come from (see `stale`).
    pub code: Option<stale::Repo>,
    /// What this project sees of a name that is, or was, not only its own;
    /// None in the usual case (see `project`).
    pub view: Option<project::View>,
    /// `View::apart` of a view, as of (data_version, total_changes).
    apart: std::cell::RefCell<Option<Apart>>,
    /// What became of the memories that matched, for `hippo-mem last`.
    pub trace: crate::last::Tracer,
}

type Apart = ((project::View, i64, u64), HashSet<i64>);

/// Provenance of a memory, in the `source` column (NULL: saved before 0.5).
pub mod source {
    /// The `remember` tool of the MCP server: an agent decided to save it.
    pub const AGENT: &str = "agent";
    /// Picked out of what the user typed, by the prompt hook.
    pub const CAPTURE: &str = "capture";
    /// Read out of a session by the model the user chose (`model::capture`).
    pub const SESSION: &str = "session";
    /// Saved by an agent right after the user sent its edit back (see `slip`).
    pub const CORRECTED: &str = "corrected";
    pub const CLI: &str = "cli";
    pub const IMPORT: &str = "import";
    /// Edited in `hippo-mem ui`.
    pub const UI: &str = "ui";

    /// One of these, as it was written down.
    pub fn known(s: &str) -> &'static str {
        [AGENT, CAPTURE, SESSION, CORRECTED, CLI, IMPORT, UI].into_iter().find(|k| *k == s).unwrap_or(AGENT)
    }
}

pub(crate) fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

const SCHEMA: &str = "
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
CREATE TABLE IF NOT EXISTS memories (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    namespace     TEXT    NOT NULL,
    text          TEXT    NOT NULL,
    key           TEXT,
    tags          TEXT    NOT NULL DEFAULT '',
    created_at    INTEGER NOT NULL,
    superseded_by INTEGER,
    embedding     BLOB,
    model         TEXT
);
CREATE INDEX IF NOT EXISTS memories_ns  ON memories(namespace, superseded_by);
CREATE INDEX IF NOT EXISTS memories_key ON memories(namespace, key);
CREATE INDEX IF NOT EXISTS memories_replaced ON memories(superseded_by) WHERE superseded_by IS NOT NULL;
";

/// SQL condition: a listing shows the memory (see `Engine::hidden`), with
/// the time as parameter `t` and the session as parameter `s`.
fn visible(t: u8, s: u8) -> String {
    format!(
        "(expires_at IS NULL OR (expires_at > ?{t} AND (session IS NULL OR ?{s} IS NULL OR session = ?{s})))"
    )
}

/// Change tracking for the indexes, added to databases of hippo 0.4.1 and
/// earlier on first open (older versions keep working with it: they never
/// name `rev`, and the triggers live in the database).
///
/// Every insert, and every update of a column the index reads, gives the row
/// a new random `rev`. An index remembers the `rev` of each row it holds, so
/// bringing it up to date is exact: a row whose (id, rev) is not live in
/// SQLite any more is dropped, and a live row the index lacks at that rev is
/// read again. That covers in-place edits (an import backdating a memory),
/// and ids that come back with other content after a restore from a backup:
/// revs are random, so two histories of a database don't share them.
/// Rows from before the migration all have rev 0, so `epoch` is drawn when
/// the migration runs and an index is only trusted for the epoch it was
/// built against (a backup from before it gets its own epoch when opened).
/// The vector columns are left out on purpose: a vector is a function of the
/// text and model, and processes with different models rewrite them.
const REV_SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS hippo_meta (k TEXT PRIMARY KEY, v INTEGER NOT NULL);
INSERT OR IGNORE INTO hippo_meta (k, v) VALUES ('epoch', random());
CREATE TRIGGER IF NOT EXISTS memories_rev_insert AFTER INSERT ON memories BEGIN
    UPDATE memories SET rev = random() WHERE id = NEW.id;
END;
CREATE TRIGGER IF NOT EXISTS memories_rev_update
AFTER UPDATE OF namespace, text, key, tags, created_at, superseded_by ON memories BEGIN
    UPDATE memories SET rev = random() WHERE id = NEW.id;
END;
CREATE INDEX IF NOT EXISTS memories_live ON memories(namespace, superseded_by, rev);
";

/// A number per namespace that changes when text leaves it: a memory deleted,
/// masked or moved elsewhere. In triggers, so that whoever does it counts,
/// older versions too. A snapshot is of one value of it. Facts that hippo-mem
/// read from manifests (`stack::MADE`) are not counted: they say nothing
/// private, and change often. What the user saved under such a key is.
const GONE_SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS hippo_gone (ns TEXT PRIMARY KEY, v INTEGER NOT NULL);
CREATE TRIGGER IF NOT EXISTS hippo_gone_delete AFTER DELETE ON memories
WHEN NOT coalesce(OLD.source = 'manifest' OR OLD.source = 'import' AND OLD.source_there = 'manifest', 0) BEGIN
    DELETE FROM hippo_gone WHERE ns = OLD.namespace;
    INSERT INTO hippo_gone VALUES (OLD.namespace, random());
END;
CREATE TRIGGER IF NOT EXISTS hippo_gone_update AFTER UPDATE OF namespace, text ON memories
WHEN OLD.namespace IS NOT NEW.namespace OR OLD.text IS NOT NEW.text BEGIN
    DELETE FROM hippo_gone WHERE ns = OLD.namespace;
    INSERT INTO hippo_gone VALUES (OLD.namespace, random());
END;
";

/// Best effort: where the database can't be written, or somebody else keeps
/// writing, it is read as before, and no snapshot is written (`gone_of`).
fn add_gone_triggers(conn: &Connection) -> Result<()> {
    if gone_of(conn, "").is_some() {
        return Ok(());
    }
    busy::wait(conn, SNAPSHOT_WAIT)?;
    let made = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate)
        .and_then(|tx| tx.execute_batch(GONE_SCHEMA).and_then(|()| tx.commit()));
    busy::wait(conn, busy::WAIT)?;
    use rusqlite::ErrorCode::{DatabaseBusy, ReadOnly};
    match made {
        Err(e) if !matches!(e.sqlite_error_code(), Some(DatabaseBusy | ReadOnly)) => Err(e.into()),
        _ => Ok(()),
    }
}

/// Where `ns` is in `hippo_gone`. None: there is no such table yet, nor the
/// triggers, which are made with it.
fn gone_of(conn: &Connection, ns: &str) -> Option<i64> {
    use rusqlite::OptionalExtension;
    let mut s = conn.prepare_cached("SELECT v FROM hippo_gone WHERE ns = ?1").ok()?;
    Some(s.query_row([ns], |r| r.get(0)).optional().ok()?.unwrap_or(0))
}

/// Ids of the live playbooks of `ns`.
fn playbook_ids(conn: &Connection, ns: &str) -> Result<HashSet<i64>> {
    let mut s = conn.prepare_cached(&format!(
        "SELECT id FROM memories INDEXED BY memories_key
         WHERE namespace = ?1 AND key >= 'playbook.' AND key < 'playbook/' AND superseded_by IS NULL AND {}",
        playbook::SQL
    ))?;
    let ids = s.query_map([ns], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(ids)
}

/// The database's epoch, adding change tracking (`REV_SCHEMA`) first if it
/// has none yet.
fn epoch(conn: &Connection) -> Result<i64> {
    let read = |c: &Connection| -> rusqlite::Result<Option<i64>> {
        let has_meta = c
            .prepare_cached("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'hippo_meta'")?
            .exists([])?;
        if !has_meta {
            return Ok(None);
        }
        c.query_row("SELECT v FROM hippo_meta WHERE k = 'epoch'", [], |r| r.get(0)).optional()
    };
    if let Some(e) = read(conn)? {
        return Ok(e);
    }
    let tx = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate)?;
    let has_rev = tx.prepare("SELECT 1 FROM pragma_table_info('memories') WHERE name = 'rev'")?.exists([])?;
    if !has_rev {
        tx.execute_batch("ALTER TABLE memories ADD COLUMN rev INTEGER NOT NULL DEFAULT 0")?;
    }
    tx.execute_batch(REV_SCHEMA)?;
    let e = read(&tx)?.expect("just written");
    tx.commit()?;
    Ok(e)
}

/// Add a nullable column (and what goes with it) to databases made before
/// it existed. Older versions keep working: they never name it, and their
/// rows get NULL.
fn add_column(conn: &Connection, name: &str, sql: &str) -> Result<()> {
    let has = |c: &Connection| -> rusqlite::Result<bool> {
        c.prepare_cached("SELECT 1 FROM pragma_table_info('memories') WHERE name = ?1")?.exists([name])
    };
    if has(conn)? {
        return Ok(());
    }
    let tx = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate)?;
    if !has(&tx)? {
        tx.execute_batch(sql)?;
    }
    tx.commit()?;
    Ok(())
}

/// The `source` column, for databases of hippo 0.4 and earlier.
fn add_source_column(conn: &Connection) -> Result<()> {
    add_column(conn, "source", "ALTER TABLE memories ADD COLUMN source TEXT")?;
    // Of an imported one: its source in the store that it is from.
    add_column(conn, "source_there", "ALTER TABLE memories ADD COLUMN source_there TEXT")?;
    // Few are, and the brief looks for them however old they are.
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS memories_corrected ON memories(namespace, id) WHERE source = 'corrected'",
    )?;
    Ok(())
}

/// Expiry (`Expiry`), for databases of hippo 0.5.1 and earlier. Hippo 0.5.1
/// and earlier recall expiring memories as if they were permanent. Every
/// expiring memory has `expires_at` (session-scoped ones too), so the small
/// partial index finds them all.
const EXPIRY_SCHEMA: &str = "
ALTER TABLE memories ADD COLUMN expires_at INTEGER;
ALTER TABLE memories ADD COLUMN session TEXT;
CREATE INDEX IF NOT EXISTS memories_expiring ON memories(expires_at) WHERE expires_at IS NOT NULL;
";

/// Cues (`cues`), for databases of hippo 0.11 and earlier.
fn add_cues_column(conn: &Connection) -> Result<()> {
    add_column(conn, "cues", "ALTER TABLE memories ADD COLUMN cues TEXT")
}

/// The vectors of memories with their cues, for databases of hippo 0.16 and
/// earlier.
fn add_cue_vectors(conn: &Connection) -> Result<()> {
    let sql = "SELECT 1 FROM sqlite_master WHERE type = 'trigger' AND name = 'cue_vectors_delete'";
    if !conn.prepare_cached(sql)?.exists([])? {
        let tx = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate)?;
        tx.execute_batch(sentence::CUE_SCHEMA)?;
        tx.commit()?;
    }
    Ok(())
}

fn add_expiry_columns(conn: &Connection) -> Result<()> {
    add_column(conn, "expires_at", EXPIRY_SCHEMA)
}

/// Smallest namespace that gets a snapshot: `SNAPSHOT_MIN`, or the hidden
/// `HIPPO_SNAPSHOT_MIN` (for tests of snapshots on small databases).
fn snapshot_min() -> usize {
    std::env::var("HIPPO_SNAPSHOT_MIN").ok().and_then(|v| v.parse().ok()).unwrap_or(SNAPSHOT_MIN)
}

/// `e`, with the file it is about and, for a damaged one, a way out. Nothing
/// here touches the file: what can still be read of it is the user's.
fn cannot_open(path: &Path, e: anyhow::Error) -> anyhow::Error {
    use rusqlite::ErrorCode::{DatabaseCorrupt, NotADatabase};
    let code = e.downcast_ref::<rusqlite::Error>().and_then(|e| e.sqlite_error_code());
    let p = path.display();
    if is_read_only(&e) {
        return e.context(read_only(path));
    }
    // A sandbox that forbids writing gives this one, and so do other things.
    if code == Some(rusqlite::ErrorCode::CannotOpen) {
        let dir = path.parent().unwrap_or(Path::new("."));
        return e.context(format!(
            "{p} could not be opened. hippo-mem has to write it, the -wal and -shm files beside it and the folder \
             {}: if permissions or a sandbox forbid that, allow it",
            dir.display()
        ));
    }
    if !matches!(code, Some(DatabaseCorrupt | NotADatabase)) {
        return e.context(format!("opening {p}"));
    }
    e.context(format!(
        "{p} is damaged: hippo can neither read nor save memories. Quit your agents and move it, with the \
         -wal and -shm files beside it, to another folder. To get back what can be read, run there: sqlite3 \
         memory.db .recover | sqlite3 repaired.db, and put repaired.db in its place as memory.db; or restore \
         a `hippo-mem export`; or start empty"
    ))
}

/// The database this process opened, for `said_read_only`.
static OPENED: OnceLock<PathBuf> = OnceLock::new();

fn is_read_only(e: &anyhow::Error) -> bool {
    let code = |x: &(dyn std::error::Error + 'static)| {
        x.downcast_ref::<rusqlite::Error>().and_then(|e| e.sqlite_error_code())
    };
    e.chain().any(|x| code(x) == Some(rusqlite::ErrorCode::ReadOnly))
}

/// Whether `e` is that the store at `path` is there and can't be written to.
pub fn not_writable(path: &Path, e: &anyhow::Error) -> bool {
    let code = e.chain().find_map(|c| c.downcast_ref::<rusqlite::Error>()?.sqlite_error_code());
    path.is_file() && (is_read_only(e) || code == Some(rusqlite::ErrorCode::CannotOpen))
}

pub fn read_only(path: &Path) -> String {
    let dir = path.parent().unwrap_or(Path::new("."));
    format!(
        "{} can't be written to, so nothing is saved: make it, the -wal and -shm files beside it and the folder {} \
         writable, or allow that in the sandbox this runs in",
        path.display(),
        dir.display()
    )
}

/// `e`, with which file it is and what to do where the database is read-only.
pub fn said_read_only(e: anyhow::Error) -> anyhow::Error {
    match OPENED.get().filter(|_| is_read_only(&e)) {
        // Said by `cannot_open` already.
        Some(p) if !e.to_string().contains("can't be written to") => e.context(read_only(p)),
        _ => e,
    }
}

/// `said_read_only` where only the words of the error are left.
pub fn said_read_only_too(said: String) -> String {
    match OPENED.get().filter(|_| said.contains("readonly database")) {
        // A file that was read-only when it was opened stays so for that process.
        Some(p) => format!("{}. If it still fails then, start the agent again: {said}", read_only(p)),
        None => said,
    }
}

/// `path` as SQLite reads a `file:` name.
fn uri(path: &Path) -> String {
    let p = path.to_string_lossy().replace('\\', "/");
    let mut uri = String::from(if p.starts_with('/') {
        "file:"
    } else if p.contains(':') {
        "file:/"
    } else {
        "file:"
    });
    for b in p.bytes() {
        match b {
            b'%' | b'?' | b'#' | 0x80.. => uri.push_str(&format!("%{b:02X}")),
            _ => uri.push(b as char),
        }
    }
    uri
}

/// Which file is at `path`: a number of it where the system has one, and 0
/// where it only says that there is a file. None without one.
fn file_id(path: &Path) -> Option<(u64, u64)> {
    let m = std::fs::metadata(path).ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some((m.dev(), m.ino()))
    }
    #[cfg(not(unix))]
    Some((0, u64::from(!m.is_file())))
}

/// The engine servers share. One call that panicked must not take the memory
/// away from the rest of the session: what it may have left half done is
/// dropped, and read again from the database.
pub fn lock(engine: &std::sync::Mutex<Engine>) -> std::sync::MutexGuard<'_, Engine> {
    engine.lock().unwrap_or_else(|poisoned| {
        let mut e = poisoned.into_inner();
        e.recover();
        engine.clear_poison();
        e
    })
}

impl Engine {
    /// Start over from the database after a panic (see `lock`).
    fn recover(&mut self) {
        if !self.conn.is_autocommit() {
            let _ = self.conn.execute_batch("ROLLBACK");
        }
        self.indexes.clear();
        self.vectors.clear();
        if let Some(p) = self.steady.take() {
            self.params = p;
        }
        self.view_again();
    }

    /// For one call that shows another project whole: `view` off, until
    /// `view_again`. Whether there was one.
    pub fn set_view_aside(&mut self) -> bool {
        match self.view.take() {
            Some(v) => self.aside = Some(v),
            None => return false,
        }
        true
    }

    pub fn view_again(&mut self) {
        if let Some(v) = self.aside.take() {
            self.view = Some(v);
        }
    }

    pub fn open(path: &Path, embedder: Option<Arc<dyn Embedder>>) -> Result<Self> {
        if let Some(dir) = path.parent() {
            private::create_dir_all(dir).with_context(|| {
                format!(
                    "can't make the folder {} for the database {}: give --db (or HIPPO_DB, HIPPO_HOME) a place \
                     you may write to",
                    dir.display(),
                    path.display()
                )
            })?;
        }
        let _ = OPENED.set(path.to_path_buf());
        // SQLite's own names (":memory:", "file:...") are no files to make.
        let named = path.to_str().is_some_and(|p| p.starts_with(':') || p.starts_with("file:"));
        if !named && !path.exists() {
            // SQLite gives its log the permissions of the database.
            private::create_new(path)
                .with_context(|| format!("can't make the database {}", path.display()))?;
        }
        let mut e = Connection::open(path)
            .map_err(anyhow::Error::from)
            .and_then(|c| Self::with_conn(c, embedder))
            .map_err(|e| cannot_open(path, e))?;
        e.db = Some(path.to_path_buf());
        e.file = file_id(path);
        e.sweep_snapshots();
        e.settle();
        Ok(e)
    }

    /// For what only reads, where the store can't be written to: what is there,
    /// copied into memory. Nothing of it is saved.
    pub fn open_read_only(path: &Path, embedder: Option<Arc<dyn Embedder>>) -> Result<Self> {
        // `immutable` reads the file alone, so only where the log has nothing:
        // what is in it is not left out. It is beside the file, not beside a link to it.
        let path = &dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let mut log = path.as_os_str().to_owned();
        log.push("-wal");
        let logged = std::fs::metadata(&log).is_ok_and(|m| m.len() > 0);
        let copy = || -> Result<Connection> {
            let how = if logged { "mode=ro" } else { "immutable=1" };
            let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI;
            let from = Connection::open_with_flags(format!("{}?{how}", uri(path)), flags)?;
            busy::wait(&from, busy::ASKED)?;
            let mut to = Connection::open_in_memory()?;
            let done = rusqlite::backup::Backup::new(&from, &mut to)?.step(-1)?;
            if done != rusqlite::backup::StepResult::Done {
                bail!("the database could not be copied ({done:?})");
            }
            Ok(to)
        };
        let conn = copy().with_context(|| match logged {
            true => format!(
                "the latest changes are in {}-wal, which can't be read without writing beside it: nothing was \
                 read. Make the folder writable, or allow that in the sandbox this runs in",
                path.display()
            ),
            false => format!("{} could not be read", path.display()),
        })?;
        let mut e = Self::with_conn(conn, embedder)?;
        e.dry = true;
        Ok(e)
    }

    /// What to say when the database file was deleted, or another one put in
    /// its place, since it was opened: what is saved now would be in no file
    /// that anybody reads, and what is found would be of the old one.
    pub fn lost(&self) -> Option<String> {
        let path = self.db.as_ref().filter(|_| self.file.is_some())?;
        (file_id(path) != self.file).then(|| {
            format!(
                "hippo-mem's memories ({}) were deleted or replaced while this session was open. Nothing was read \
                 or saved. Tell the user, and that a new session of the agent uses what is there now",
                path.display()
            )
        })
    }

    /// From the `n`th commit on nothing is written, as if the process was killed there.
    /// None: a new process, which has nothing in memory.
    #[cfg(test)]
    pub fn stop_at(&mut self, n: Option<usize>) {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let done = AtomicUsize::new(1);
        let hook = n.map(|n| move || done.fetch_add(1, Ordering::Relaxed) >= n);
        self.conn.commit_hook(hook).unwrap();
        self.indexes.clear();
    }

    pub fn in_memory(embedder: Option<Arc<dyn Embedder>>) -> Result<Self> {
        Self::with_conn(Connection::open_in_memory()?, embedder)
    }

    fn with_conn(conn: Connection, embedder: Option<Arc<dyn Embedder>>) -> Result<Self> {
        // The server, hooks and CLI can write at the same moment: wait for
        // the lock instead of failing.
        busy::wait(&conn, busy::WAIT)?;
        // Overwrite what is deleted or replaced: a forgotten memory must not
        // stay readable in the file.
        conn.execute_batch("PRAGMA secure_delete = ON")?;
        // Switching a new file to WAL ignores the busy timeout, so several
        // processes opening it at once need a retry.
        let mut tries = 0;
        while let Err(e) = conn.execute_batch(SCHEMA) {
            tries += 1;
            let busy = e.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy);
            if !busy || tries > 100 {
                return Err(e.into());
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let epoch = epoch(&conn)?;
        add_source_column(&conn)?;
        add_expiry_columns(&conn)?;
        add_cues_column(&conn)?;
        add_column(&conn, "enc_model", sentence::SCHEMA)?;
        add_column(&conn, "enc2_model", sentence::FURTHER_SCHEMA)?;
        add_cue_vectors(&conn)?;
        stale::migrate(&conn)?;
        add_gone_triggers(&conn)?;
        Ok(Self {
            conn,
            embedder,
            reranker: None,
            as_english: false,
            encoder: None,
            also: Vec::new(),
            further: None,
            words_only: false,
            encoders_failed: false,
            encode: None,
            vectors: HashMap::new(),
            indexes: HashMap::new(),
            dry: false,
            db: None,
            file: None,
            snapshot_min: snapshot_min(),
            near_min: NEAR_BATCH_MIN,
            data_version: 0,
            mark: (None, 0),
            noted: Default::default(),
            lock_wait: std::cell::Cell::new(busy::WAIT),
            unsaved: Vec::new(),
            unsaved_sentences: Vec::new(),
            left: Default::default(),
            to_scrub: Default::default(),
            gone: Default::default(),
            filed: Default::default(),
            settled: Default::default(),
            synced: 0,
            epoch,
            project: None,
            source: source::CLI,
            session: None,
            paused: false,
            given: vec![],
            first: None,
            asked: None,
            theirs: false,
            fetched: HashMap::new(),
            ended: false,
            params: Params::default(),
            steady: None,
            short_only: false,
            beside: false,
            aside: None,
            code: None,
            view: None,
            by_number: HashSet::new(),
            just_said: HashSet::new(),
            apart: Default::default(),
            trace: Default::default(),
        })
    }

    /// An empty engine in memory that searches as this one does.
    pub fn twin(&self) -> Result<Engine> {
        let mut e = Engine::in_memory(self.embedder.clone())?;
        e.reranker = self.reranker.clone();
        e.params = self.params;
        e.view = self.view.clone();
        e.session = self.session.clone();
        Ok(e)
    }

    /// The database as it is now, copied into memory: reading it does not wait
    /// for a process that is writing, and what is written to the copy stays
    /// there. It saves as this one does, and has no models (`search_as`).
    pub fn copy(&self) -> Result<Engine> {
        let mut conn = Connection::open_in_memory()?;
        let done = rusqlite::backup::Backup::new(&self.conn, &mut conn)?.step(-1)?;
        if done != rusqlite::backup::StepResult::Done {
            bail!("the database could not be copied ({done:?})");
        }
        let mut e = Engine::with_conn(conn, None)?;
        e.dry = true;
        e.project = self.project.clone();
        e.source = self.source;
        e.paused = self.paused;
        e.view = self.view.clone();
        Ok(e)
    }

    /// Search as `of` does: with its models and settings.
    pub fn search_as(&mut self, of: &Engine) {
        self.embedder = of.embedder.clone();
        self.reranker = of.reranker.clone();
        self.encoder = of.encoder.clone();
        self.further = of.further.clone();
        self.as_english = of.as_english;
        self.words_only = of.words_only;
        self.encoders_failed = of.encoders_failed;
        self.params = of.params;
        self.code = of.code.clone();
        self.session = of.session.clone();
        self.indexes.clear();
        self.vectors.clear();
    }

    /// Whether `session` is another session's, of which nothing is said here.
    pub fn hides_session(&self, session: &Option<String>) -> bool {
        session.is_some() && self.session.is_some() && *session != self.session
    }

    /// Whether memory `id` is a note of another session. Here it is as if it were
    /// not there: by its number, its key or `replaces`, and in every reply.
    pub fn anothers(&self, id: i64) -> bool {
        if self.session.is_none() || self.by_number.contains(&id) {
            return false;
        }
        let q = "SELECT session FROM memories WHERE id = ?1";
        let of = self.conn.prepare_cached(q).and_then(|mut s| s.query_row([id], |r| r.get(0)).optional());
        // Not known whose: not to be touched.
        of.map_or(true, |s: Option<Option<String>>| s.is_some_and(|s| self.hides_session(&s)))
    }

    /// The agent names note `id` of project `ns` by its number to a server that is
    /// not sure which session it serves: it can only have the number from what
    /// it was shown, so if the note is for a session only, it and what stands
    /// behind it can be replaced and forgotten until `by_number` is cleared.
    /// The session it is for, if that is not this engine's.
    pub fn name_by_number(&mut self, ns: &str, id: i64) -> Result<Option<String>> {
        if !self.anothers(id) {
            return Ok(None);
        }
        let q = "SELECT namespace, session FROM memories WHERE id = ?1 AND superseded_by IS NULL";
        let row = |r: &rusqlite::Row| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?));
        let found = self.conn.query_row(q, [id], row).optional()?;
        let Some((of, Some(session))) = found.filter(|f| self.own_names(ns).contains(&f.0)) else {
            return Ok(None);
        };
        let q = "WITH RECURSIVE b(id) AS (SELECT ?1 UNION SELECT m.id FROM memories m JOIN b ON m.superseded_by = b.id
                     WHERE m.namespace = ?2) SELECT id FROM b";
        let mut s = self.conn.prepare(q)?;
        let chain = s.query_map(params![id, of], |r| r.get(0))?.collect::<rusqlite::Result<Vec<i64>>>()?;
        self.by_number.extend(chain);
        Ok(Some(session))
    }

    /// Take in the embedding model after start-up. Indexes are rebuilt on next
    /// use, which also embeds any memory saved while it was loading.
    pub fn set_embedder(&mut self, embedder: Arc<dyn Embedder>) {
        self.embedder = Some(embedder);
        self.indexes.clear();
    }

    /// Leave the indexes to the operating system at exit instead of freeing
    /// them one allocation at a time (a hook's last step; it exits right after).
    pub fn leak_indexes(&mut self) {
        std::mem::forget(std::mem::take(&mut self.indexes));
    }

    /// The reranker, if one is loaded: to stop it from another thread.
    pub(crate) fn reads_with(&self) -> Option<Arc<Reranker>> {
        self.reranker.clone()
    }

    #[cfg(all(test, unix))]
    pub(crate) fn encoder(&self) -> Option<Arc<dyn Encode>> {
        self.encoder.clone()
    }

    #[cfg(all(test, unix))]
    pub(crate) fn further(&self) -> Option<Arc<dyn Encode>> {
        self.further.clone()
    }

    /// Add a reranker after the indexes are built (no rebuild needed).
    pub fn set_reranker(&mut self, reranker: Option<Arc<Reranker>>) {
        self.reranker = reranker;
    }

    /// Add the encoder that orders close memories, and whom to tell when some
    /// have no vector yet.
    pub fn set_encoder(&mut self, encoder: Arc<dyn Encode>, encode: Option<std::sync::mpsc::Sender<()>>) {
        self.encoder = Some(encoder);
        self.further = None;
        self.encode = encode;
        self.vectors.clear();
    }

    /// Add the further encoders beside the one of `set_encoder`.
    pub fn set_further(&mut self, further: Arc<dyn Encode>) {
        self.further = Some(further);
        self.vectors.retain(|(place, _), _| *place != Place::Further);
    }

    /// Whether a query could get past the threshold with the reranker, i.e.
    /// whether loading it is worth it. Uses the first stage only.
    pub fn worth_reranking(&mut self, nss: &[&str], query: &str) -> Result<bool> {
        if self.lang_of(query).and_then(crate::lang::need).is_some() {
            return Ok(false);
        }
        let saved = self.reranker.take();
        let top = self
            .candidates(nss, query)?
            .iter()
            .map(|c| first_stage(&self.params, c))
            .fold(f32::NEG_INFINITY, f32::max);
        self.reranker = saved;
        Ok(top >= self.params.skip_rerank_below)
    }

    /// The language of a question, `None` for English and while questions are
    /// read as English ones (`as_english`).
    fn lang_of(&self, query: &str) -> Option<crate::lang::Lang> {
        crate::lang::of(query).filter(|_| !self.as_english)
    }

    /// Of `hits`, what the prompt hook may show for a prompt that is not
    /// English: those that share enough telling words with it (`lang::hook`).
    /// Where the reranker orders them, all, if one of them does.
    pub fn telling(&mut self, nss: &[&str], prompt: &str, hits: Vec<Hit>) -> Result<Vec<Hit>> {
        let Some(lang) = self.lang_of(prompt).filter(|_| !hits.is_empty()) else { return Ok(hits) };
        let reranker = self.reranker.take();
        let found = self.candidates(nss, prompt);
        self.reranker = reranker;
        let memories = nss.iter().filter_map(|ns| self.indexes.get(*ns)).map(|i| i.alive as usize).sum();
        let Some(cut) = crate::lang::hook(lang, memories) else { return Ok(hits) };
        let enough: HashSet<i64> = found?.iter().filter(|c| c.telling >= cut).map(|c| c.id).collect();
        let holds = |h: &Hit| enough.contains(&h.memory.id);
        Ok(match crate::lang::need(lang) {
            Some(_) => hits.into_iter().filter(holds).collect(),
            None if hits.iter().any(holds) => hits,
            None => Vec::new(),
        })
    }

    /// Add a cross-encoder; it only takes effect with an embedding model.
    pub fn with_reranker(mut self, r: Option<Arc<Reranker>>) -> Self {
        self.reranker = r;
        self
    }

    /// The user's own abstention threshold, on the scale of the scorer it is
    /// for: the one their settings ask for, whether its models are loaded yet
    /// or not. A number for the reranker means something else to the others,
    /// which stand in while it is loading or cannot be had, by their own.
    pub fn set_threshold(&mut self, of: Scorer, t: f32) {
        match of {
            Scorer::Lexical => self.params.tau_lex = t,
            Scorer::Hybrid => self.params.tau = t,
            Scorer::Rerank => self.params.tau_rr = t,
        }
    }

    pub fn scorer(&self) -> Scorer {
        match (&self.embedder, &self.reranker) {
            (None, _) => Scorer::Lexical,
            (Some(_), None) => Scorer::Hybrid,
            (Some(_), Some(_)) => Scorer::Rerank,
        }
    }

    /// The text that is indexed, embedded and reranked for a memory.
    fn index_text(&self, text: &str) -> String {
        if self.params.glossary { glossary::expand(text) } else { text.to_string() }
    }

    /// The text the reranker reads for a memory: glossary hints without
    /// peers, and value hints. A question asking for an attribute (`asked`)
    /// is answered by a value in the memory's own words, so for it the
    /// reranker reads those and the value hints only: "1Password is a
    /// password manager" does not tell who the user's manager is, while
    /// "eu-west-1 is an AWS region" is what "which region?" asks about.
    pub(crate) fn rerank_text(&self, text: &str, asks: bool) -> String {
        match (self.params.glossary, asks) {
            (false, _) => text.to_string(),
            (true, false) => glossary::expand_brief(text),
            (true, true) => {
                let v = crate::values::hints(text);
                if v.is_empty() { text.to_string() } else { format!("{text} {v}") }
            }
        }
    }

    /// Model id stored with each embedding; includes the glossary version, so
    /// changing either rebuilds stale vectors on load.
    fn embed_tag(&self) -> Option<String> {
        let id = self.model_id()?;
        Some(if self.params.glossary { format!("{id}+g{}", glossary::VERSION) } else { id.to_string() })
    }

    /// `embed_tag` for one memory: a playbook's vector is of its trigger, and
    /// one an older hippo made of the whole text is computed again.
    fn embed_tag_for(&self, key: Option<&str>, text: &str) -> Option<String> {
        let tag = self.embed_tag()?;
        Some(if playbook::is(key, text) { format!("{tag}+p1") } else { tag })
    }

    pub fn reranker_id(&self) -> Option<&str> {
        self.reranker.as_deref().map(Reranker::id)
    }

    pub fn model_id(&self) -> Option<&str> {
        self.embedder.as_deref().map(|e| e.id())
    }

    /// The namespace's index: built on first touch (from a snapshot when there
    /// is one, else from SQLite), and brought up to date when another process
    /// has written to the database since.
    fn index(&mut self, ns: &str) -> Result<&mut NsIndex> {
        let version: i64 = self.conn.query_row("PRAGMA data_version", [], |r| r.get(0))?;
        if version != self.data_version {
            self.data_version = version;
            // Only notes for `hippo-mem last` were written: the memories are as
            // they were. Not when this connection wrote more than notes since
            // it read the mark: a copy from before then, restored over it,
            // brings the old mark back.
            // No race: read after the version, so what is written between the
            // two shows in the mark, or else in the next version.
            let own = self.conn.total_changes() - self.noted.get();
            let mark = crate::last::mark(&self.conn);
            if mark.is_none() || (mark, own) != self.mark {
                self.mark = (mark, own);
                for idx in self.indexes.values_mut() {
                    idx.stale = true;
                }
            }
            // Another database under the same path (restored with SQLite's
            // backup API from a copy older than the change tracking): revs
            // from before then mean nothing, start over.
            let epoch = epoch(&self.conn)?;
            if epoch != self.epoch {
                self.epoch = epoch;
                self.indexes.clear();
            }
        }
        match self.indexes.remove(ns) {
            Some(mut idx) => {
                if idx.stale {
                    self.synced += 1;
                    self.sync(ns, &mut idx)?;
                }
                self.indexes.insert(ns.to_string(), idx);
            }
            None => {
                let idx = self.open_index(ns)?;
                self.indexes.insert(ns.to_string(), idx);
            }
        }
        Ok(self.indexes.get_mut(ns).expect("just inserted"))
    }

    #[cfg(test)]
    pub fn looks_again(&mut self, ns: &str) -> Result<bool> {
        let before = self.synced;
        self.index(ns)?;
        Ok(self.synced != before)
    }

    fn open_index(&mut self, ns: &str) -> Result<NsIndex> {
        if ns.ends_with(PLAYBOOKS) {
            // A handful of short texts: no snapshot.
            let mut idx = NsIndex::fresh();
            let rows = self.rows(ns, None)?;
            self.add_rows(&mut idx, rows)?;
            return Ok(idx);
        }
        if let Some(mut idx) = self.read_snapshot(ns) {
            let changed = self.sync(ns, &mut idx)?;
            if (idx.alive as usize) < self.snapshot_min {
                // Shrank below the size worth a snapshot.
                self.remove_snapshot(ns);
            } else if changed > (idx.alive as usize / 20).max(self.snapshot_min / 20) {
                // Catching up is cheap per memory, but not free: save again
                // once a good share of the namespace has changed since.
                self.write_snapshot(ns, &idx);
            }
            return Ok(idx);
        }
        let mut idx = NsIndex::fresh();
        // Before the rows: what is deleted from here on must not be written.
        idx.gone = gone_of(&self.conn, ns);
        let rows = self.rows(ns, None)?;
        self.add_rows(&mut idx, rows)?;
        if idx.alive as usize >= self.snapshot_min {
            self.write_snapshot(ns, &idx);
        }
        Ok(idx)
    }

    /// Bring `idx` in line with SQLite by (id, rev) (see `REV_SCHEMA`): drop
    /// what is no longer live as indexed (forgotten, superseded, moved,
    /// edited in place), then read every live row the index lacks. Returns
    /// how many memories changed.
    fn sync(&mut self, ns: &str, idx: &mut NsIndex) -> Result<usize> {
        // One read transaction, so the live list and the rows read for it
        // are the same state of the database.
        // Inside a write transaction (see `save`) that holds already.
        let tx = if self.conn.is_autocommit() { Some(self.conn.unchecked_transaction()?) } else { None };
        let real = ns.strip_suffix(PLAYBOOKS).unwrap_or(ns);
        let mut live: HashMap<i64, i64> = {
            let mut s = self.conn.prepare_cached(
                "SELECT id, rev FROM memories INDEXED BY memories_live
                 WHERE namespace = ?1 AND superseded_by IS NULL",
            )?;
            s.query_map([real], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?
        };
        let books = playbook_ids(&self.conn, real)?;
        live.retain(|id, _| books.contains(id) == ns.ends_with(PLAYBOOKS));
        let gone: Vec<i64> = idx
            .by_id
            .iter()
            .filter(|&(id, &i)| live.get(id) != Some(&idx.docs[i].rev))
            .map(|(&id, _)| id)
            .collect();
        for id in &gone {
            idx.remove(*id);
        }
        let mut new: Vec<i64> = live.into_keys().filter(|id| !idx.by_id.contains_key(id)).collect();
        new.sort_unstable();
        let rows = if new.is_empty() { Vec::new() } else { self.rows(ns, Some(&new))? };
        tx.map_or(Ok(()), |tx| tx.commit())?;
        self.add_rows(idx, rows)?;
        idx.stale = false;
        Ok(gone.len() + new.len())
    }

    /// Live rows of `ns` (only `ids`, if given), oldest first.
    fn rows(&self, ns: &str, ids: Option<&[i64]>) -> Result<Vec<Row>> {
        let read = |r: &rusqlite::Row| -> rusqlite::Result<Row> {
            Ok((
                Memory {
                    id: r.get(0)?,
                    text: r.get(1)?,
                    key: r.get(2)?,
                    tags: split_tags(&r.get::<_, String>(3)?),
                    created_at: r.get(4)?,
                },
                r.get(7)?,
                r.get::<_, Option<Vec<u8>>>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, Option<String>>(8)?.filter(|c| !c.is_empty()),
            ))
        };
        const COLS: &str =
            "SELECT id, text, key, tags, created_at, embedding, model, rev, cues FROM memories";
        let (ns, which) = match ns.strip_suffix(PLAYBOOKS) {
            // By key, so that a large namespace is not read for its playbooks.
            Some(ns) => (ns, format!("key >= 'playbook.' AND key < 'playbook/' AND {}", playbook::SQL)),
            None => (ns, format!("NOT {}", playbook::SQL)),
        };
        let Some(ids) = ids else {
            let mut stmt = self.conn.prepare(&format!(
                "{COLS} WHERE namespace = ?1 AND superseded_by IS NULL AND {which} ORDER BY id"
            ))?;
            return Ok(stmt.query_map([ns], read)?.collect::<rusqlite::Result<Vec<_>>>()?);
        };
        let mut stmt = self
            .conn
            .prepare_cached(&format!("{COLS} WHERE id = ?1 AND namespace = ?2 AND superseded_by IS NULL"))?;
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            out.extend(stmt.query_map(params![id, ns], read)?.collect::<rusqlite::Result<Vec<_>>>()?);
        }
        Ok(out)
    }

    /// Index rows, embedding (and saving the vectors of) any whose stored
    /// vector came from a different model.
    fn add_rows(&mut self, idx: &mut NsIndex, rows: Vec<Row>) -> Result<()> {
        let model = self.embed_tag();
        let stale: Vec<usize> = rows
            .iter()
            .enumerate()
            .filter(|(_, (mem, _, blob, m, _))| {
                model.is_some() && (blob.is_none() || *m != self.embed_tag_for(mem.key.as_deref(), &mem.text))
            })
            .map(|(i, _)| i)
            .collect();
        let mut fresh: HashMap<usize, Vec<f32>> = HashMap::new();
        if let (Some(e), false) = (&self.embedder, stale.is_empty()) {
            let texts: Vec<String> = stale
                .iter()
                .map(|&i| self.index_text(&searched(&rows[i].0.text, rows[i].0.key.as_deref())))
                .collect();
            let vecs = e.embed(&texts);
            // Behind others that wait, no second wait for the same lock.
            let first = self.unsaved.is_empty();
            for (&i, v) in stale.iter().zip(vecs) {
                let (mem, ..) = &rows[i];
                self.unsaved.push(Vector {
                    id: mem.id,
                    text: mem.text.clone(),
                    blob: embed::to_blob(&v),
                    model: self.embed_tag_for(mem.key.as_deref(), &mem.text),
                });
                fresh.insert(i, v);
            }
            if first {
                self.save_vectors()?;
            }
        }
        let from = idx.docs.len();
        for (i, (mem, rev, blob, _, cues)) in rows.into_iter().enumerate() {
            let emb = match fresh.remove(&i) {
                Some(v) => v,
                None if model.is_some() => blob.map(|b| embed::from_blob(&b)).unwrap_or_default(),
                None => Vec::new(),
            };
            idx.insert(mem, rev, emb, self.params.glossary, cues);
        }
        if let (Some(e), true) = (&self.embedder, idx.docs.len() > from) {
            idx.embed_words(e.as_ref(), from, &WordVecs::new());
        }
        Ok(())
    }

    /// What a snapshot must have been taken with to be usable here: the
    /// models and glossary, and this version of hippo (tokenising may change).
    fn snapshot_tag(&self) -> Option<String> {
        Some(format!(
            "{}|glossary={}|hippo {}|words {}",
            self.embed_tag()?,
            self.params.glossary,
            env!("CARGO_PKG_VERSION"),
            crate::lang::VERSION
        ))
    }

    fn read_snapshot(&self, ns: &str) -> Option<NsIndex> {
        let (db, tag) = (self.db.as_ref()?, self.snapshot_tag()?);
        let mut d = snapshot::open(&snapshot::path(db, ns)).ok()?;
        NsIndex::decode(&mut d, &tag, self.epoch, gone_of(&self.conn, ns))
    }

    /// Save `idx` for later processes. Best effort: on failure (a read-only
    /// disk) they rebuild from SQLite, as without a snapshot.
    fn write_snapshot(&self, ns: &str, idx: &NsIndex) {
        let (Some(db), Some(tag), Some(_)) = (self.db.as_ref(), self.snapshot_tag(), idx.gone) else {
            return;
        };
        #[cfg(test)]
        if let Some(pause) = BEFORE_SNAPSHOT.with(std::cell::RefCell::take) {
            pause();
        }
        let path = snapshot::path(db, ns);
        // Under the write lock, nothing can be deleted between the question
        // and the rename; what is deleted after it takes the file with it.
        let gate = || {
            // A snapshot is not worth a long wait: the next process writes it.
            busy::wait(&self.conn, SNAPSHOT_WAIT.min(self.lock_wait.get())).ok()?;
            let tx = self.begin();
            let _ = busy::wait(&self.conn, self.lock_wait.get());
            let tx = tx.ok()?;
            (self.lost().is_none() && gone_of(&self.conn, ns) == idx.gone).then_some(tx)
        };
        if let Ok(true) = snapshot::write_atomic(&path, |e| idx.encode(e, &tag, self.epoch), gate) {
            let _ = std::fs::remove_file(snapshot::legacy(&path));
            // `uninstall --data` asks for no lock.
            if self.lost().is_some() {
                snapshot::remove(&path);
                let _ = std::fs::remove_dir(snapshot::dir(db));
            }
        }
    }

    /// Delete the snapshots that no process of this version will read again:
    /// another version's, another database's, or one from before a deletion
    /// that did not get to delete it.
    fn sweep_snapshots(&self) {
        let Some(db) = &self.db else { return };
        let version = format!("|hippo {}|", env!("CARGO_PKG_VERSION"));
        snapshot::sweep(db, |ns, d| {
            d.bytes::<8>().is_some_and(|m| &m == snapshot::MAGIC)
                && d.string().is_some_and(|t| t.contains(&version))
                && d.i64() == Some(self.epoch)
                && d.i64().is_some_and(|g| Some(g) == gone_of(&self.conn, ns))
        });
    }

    fn remove_snapshot(&self, ns: &str) {
        if let Some(db) = &self.db {
            let _ = std::fs::remove_file(snapshot::path(db, ns));
        }
    }

    fn query(&self, text: &str) -> Query {
        let words = text::words(text);
        let (emb, wvecs) = match &self.embedder {
            Some(e) => {
                let surf: Vec<String> = words.iter().map(|(w, _)| w.clone()).collect();
                (e.embed_one(text), word_vecs(e.as_ref(), &surf))
            }
            None => (vec![], vec![]),
        };
        let named = names(text);
        let named = words.iter().map(|(w, _)| named.contains(w)).collect();
        let asked = asked::asked(text).and_then(|a| {
            let stem = text::stem(&a.word);
            words.iter().position(|(_, s)| *s == stem).map(|j| (j, a))
        });
        let qualified = asked::qualified(text);
        Query { words, emb, wvecs, named, asked, qualified, cues: true, lang: self.lang_of(text) }
    }

    /// Load the indexes of `nss` now; returns how many live memories they hold.
    pub fn load(&mut self, nss: &[&str]) -> Result<usize> {
        let mut n = 0;
        for ns in nss {
            n += self.index(ns)?.alive as usize;
        }
        Ok(n)
    }

    /// Every plausible match with its raw score components, unordered.
    pub fn candidates(&mut self, nss: &[&str], query: &str) -> Result<Vec<Candidate>> {
        self.candidates_in(nss, query, None)
    }

    /// Candidates restricted to memories that pass `keep`, filtered before
    /// reranking so the cross-encoder spends its budget on eligible ones.
    pub fn candidates_where(
        &mut self,
        nss: &[&str],
        query: &str,
        keep: impl Fn(&Memory) -> bool + Sync,
    ) -> Result<Vec<Candidate>> {
        self.candidates_in(nss, query, Some(&keep))
    }

    fn candidates_in(
        &mut self,
        nss: &[&str],
        query: &str,
        keep: Option<&(dyn Fn(&Memory) -> bool + Sync)>,
    ) -> Result<Vec<Candidate>> {
        let q = self.query(query);
        let p = self.params;
        let reranker = if self.embedder.is_some() { self.reranker.clone() } else { None };
        let reranker = reranker.filter(|_| q.lang.and_then(crate::lang::need).is_none());
        for ns in nss {
            self.index(ns)?;
        }
        let hidden = self.hidden()?;
        let visible = |m: &Memory| !hidden.contains(&m.id) && keep.is_none_or(|k| k(m));
        // Without a filter or hidden memories, scoring skips the check.
        let keep: Option<&(dyn Fn(&Memory) -> bool + Sync)> =
            if keep.is_none() && hidden.is_empty() { None } else { Some(&visible) };
        let mut cands: Vec<Candidate> = Vec::new();
        for ns in nss {
            if let Some(idx) = self.indexes.get(*ns) {
                cands.extend(score_with(idx, &q, 50, keep, None));
            }
        }
        let top = cands.iter().map(|c| first_stage(&p, c)).fold(f32::NEG_INFINITY, f32::max);
        // Below this the reranker never lifts a candidate over the threshold
        // on the dev half: skip it, and the candidates stay unscored (silence).
        if let Some(r) = reranker.filter(|_| top >= p.skip_rerank_below) {
            cands.sort_by(|a, b| first_stage(&p, b).total_cmp(&first_stage(&p, a)));
            let n = p.rerank_n.min(cands.len());
            // Those to be read, by their place among the best.
            let short = |c: &Candidate| self.doc(c.id).is_some_and(|d| d.mem.text.len() <= SHORT);
            let read: Vec<usize> = (0..n).filter(|&i| !self.short_only || short(&cands[i])).collect();
            let owned: Vec<String> = read
                .iter()
                .filter_map(|&i| self.doc(cands[i].id))
                .map(|d| self.rerank_text(&searched(&d.mem.text, d.mem.key.as_deref()), q.asked.is_some()))
                .collect();
            let by_cues: Vec<(usize, String)> = (0..read.len())
                .filter_map(|i| Some((i, self.cue_text(cands[read[i]].id, q.asked.is_some())?)))
                .collect();
            let texts: Vec<&str> =
                owned.iter().chain(by_cues.iter().map(|c| &c.1)).map(String::as_str).collect();
            if !texts.is_empty() {
                let mut logits = r.score(query, &texts)?;
                for ((i, _), l) in by_cues.iter().zip(logits.split_off(owned.len())) {
                    logits[*i] = logits[*i].max(l);
                }
                for (i, l) in read.into_iter().zip(logits) {
                    cands[i].rr = Some(l);
                }
            }
        }
        Ok(cands)
    }

    /// What the reranker reads for a memory's cues: all of them, without the
    /// memory. The better of this score and the memory's own counts. A
    /// question asking for an attribute is answered by the memory's own words
    /// only (see `rerank_text`): for it there is nothing to read.
    fn cue_text(&self, id: i64, asks: bool) -> Option<String> {
        self.doc(id)?.cues.as_deref().filter(|_| !asks).map(cues::read)
    }

    /// A live memory from any loaded namespace.
    fn doc(&self, id: i64) -> Option<&Doc> {
        self.indexes.values().find_map(|idx| idx.get(id))
    }

    /// What `change` reads of a memory, with the namespace it is in.
    pub fn facts(&self, m: &Memory) -> change::Facts {
        let ns = self.indexes.iter().find(|(_, idx)| idx.get(m.id).is_some()).map(|(ns, _)| ns);
        change::Facts::of(m, ns.or(self.fetched.get(&m.id)).map_or("", String::as_str))
    }

    /// A memory as the store has it, live or not.
    pub fn stored(&self, id: i64) -> Result<Option<Memory>> {
        if self.anothers(id) {
            return Ok(None);
        }
        let q = "SELECT id, text, key, tags, created_at FROM memories WHERE id = ?1";
        Ok(self.select_memories(q, [id])?.pop())
    }

    /// A live memory from a loaded namespace.
    pub fn get(&self, id: i64) -> Option<Memory> {
        self.doc(id).map(|d| d.mem.clone())
    }

    /// Sentence similarity of two live memories (0 when either has no vector).
    pub fn similarity(&self, a: i64, b: i64) -> f32 {
        let (x, y) = (self.emb(a), self.emb(b));
        if x.is_empty() || x.len() != y.len() { 0.0 } else { embed::dot(x, y) }
    }

    /// A live memory's sentence embedding (empty when it has none).
    fn emb(&self, id: i64) -> &[f32] {
        self.indexes.values().find_map(|idx| idx.pos(id).map(|i| idx.emb(i))).unwrap_or(&[])
    }

    pub fn threshold(&self) -> f32 {
        threshold_for(&self.params, self.scorer())
    }

    /// Store the vectors computed for memories that had none of this model. They
    /// are at hand without it, so a search does not wait for another process
    /// to be done writing: they are stored at a later call. Whether none is left.
    pub fn save_vectors(&mut self) -> Result<bool> {
        if self.unsaved.is_empty() && self.unsaved_sentences.is_empty() {
            return Ok(true);
        }
        let save = || -> Result<()> {
            let tx = self.begin()?;
            // Not for a text that has been edited since.
            let q = "UPDATE memories SET embedding = ?1, model = ?2 WHERE id = ?3 AND text = ?4";
            for v in &self.unsaved {
                self.conn.prepare_cached(q)?.execute(params![v.blob, v.model, v.id, v.text])?;
            }
            for (place, tag, made) in &self.unsaved_sentences {
                sentence::write(&self.conn, *place, tag, std::slice::from_ref(made))?;
            }
            tx.map_or(Ok(()), |tx| tx.commit())?;
            Ok(())
        };
        match self.briefly(save) {
            Ok(()) => {
                self.unsaved.clear();
                self.unsaved_sentences.clear();
            }
            Err(e) if is_busy(&e) => return Ok(false),
            Err(e) => return Err(e),
        }
        Ok(true)
    }

    /// Candidates for `query` and what it says about time: the window a time
    /// phrase names, and for a comparison ("how many days between X and Y?")
    /// the best memory for each side, searched on its own. Without
    /// `Params::time_aware` this is `candidates` with no hints.
    pub fn search(&mut self, nss: &[&str], query: &str) -> Result<(Vec<Candidate>, TimeHints)> {
        let mut cands = self.candidates(nss, query)?;
        let mut hints = TimeHints::default();
        if !self.params.time_aware {
            return Ok((cands, hints));
        }
        let clock = self.params.clock.unwrap_or_else(now);
        hints.window = when::parse(query, clock).map(|(w, _)| w);
        let (p, s) = (self.params, self.scorer());
        for part in when::parts(query) {
            let best = self
                .candidates(nss, &part)?
                .into_iter()
                .map(|c| (score_as(&p, s, &c), c))
                .filter(|(score, _)| score.is_finite())
                .max_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, best)) = best else { continue };
            hints.events.push(best.id);
            if !cands.iter().any(|c| c.id == best.id) {
                // Scored for the part, not the question: it ranks only through
                // the hint, and never decides whether to answer.
                let none = f32::NEG_INFINITY;
                cands.push(Candidate {
                    rr: None,
                    cos: none,
                    cov: none,
                    telling: none,
                    named: vec![],
                    has_asked: None,
                    clash: false,
                    ..best
                });
            }
        }
        Ok((cands, hints))
    }

    /// `recall` for a caller that asked for `k` memories: the `k` best, not only
    /// those close to the best match. Whether to answer at all is decided as in
    /// `recall`.
    pub fn recall_wide(&mut self, nss: &[&str], query: &str, k: usize) -> Result<Vec<Hit>> {
        self.recall_deep(nss, query, k, Spread::Best)
    }

    /// The reply to a question several memories answer together (a count, a
    /// total, a list; see `many`): up to `k` memories, as `recall_wide`, but
    /// past the best match only those about the question (`related`), not
    /// whatever else the store holds. Whether to answer at all is decided as
    /// in `recall`.
    pub fn recall_many(&mut self, nss: &[&str], query: &str, k: usize) -> Result<Vec<Hit>> {
        self.recall_deep(nss, query, k, Spread::Related)
    }

    fn recall_deep(&mut self, nss: &[&str], query: &str, k: usize, spread: Spread) -> Result<Vec<Hit>> {
        let saved = self.params.rerank_n;
        // The cross-encoder must see well past the k-th first-stage place:
        // evidence the first stage ranks 20th to 40th is common, and a
        // candidate it does not score can only follow all those it does.
        self.params.rerank_n = saved.max((WIDE_RERANK * k).min(WIDE_RERANK_MAX));
        let r = self.recall_as(nss, query, k, spread);
        self.params.rerank_n = saved;
        r
    }

    /// For an agent that asked: what `recall_wide` (`wide`) or `recall_many`
    /// returns, byte for byte, and after it the next best memories by rank,
    /// up to `k` in all, whatever their score and whatever a check found. The
    /// threshold tells the two apart; the agent, which reads them, decides
    /// (see eval/ask). Nothing close to a question only about a time window,
    /// nor of a memory that reads as an instruction.
    pub fn recall_asked(
        &mut self,
        nss: &[&str],
        query: &str,
        k: usize,
        wide: bool,
    ) -> Result<(Vec<Hit>, Close)> {
        let clock = self.params.clock.unwrap_or_else(now);
        let spread = if wide { Spread::Best } else { Spread::Related };
        if self.params.time_aware && when::parse(query, clock).is_some_and(|(_, rest)| is_generic(&rest)) {
            return Ok((self.recall_deep(nss, query, k, spread)?, Close::default()));
        }
        if self.params.close && Self::reads_long(query) {
            return self.asked_long(nss, query, k);
        }
        let saved = self.params;
        self.params.rerank_n = saved.rerank_n.max((WIDE_RERANK * k).min(WIDE_RERANK_MAX));
        self.steady = Some(saved);
        let found = self.asked_with(nss, query, k, spread);
        self.params = saved;
        self.steady = None;
        found
    }

    /// `recall_asked` for a long question: in the order of its words and of
    /// what the encoders make of all its pieces, together. As matches, with
    /// the room of such, where the words are enough; as close ones otherwise.
    fn asked_long(&mut self, nss: &[&str], query: &str, k: usize) -> Result<(Vec<Hit>, Close)> {
        let readers = self.readers(nss).unwrap_or_else(|e| {
            eprintln!("hippo-mem: sentence encoder: {e:#}");
            None
        });
        let also = self.also.clone();
        let (cands, read) = std::thread::scope(|s| {
            let reading = readers.as_ref().map(|r| {
                let asks: Vec<&str> =
                    pieces(query).into_iter().chain(also.iter().map(String::as_str)).collect();
                s.spawn(move || r.read(&asks))
            });
            let cands = self.first_stage_of(nss, query);
            (cands, reading.map(|r| r.join().unwrap_or_else(|p| std::panic::resume_unwind(p))))
        });
        let (cands, p) = (cands?, self.params);
        let second = match read {
            Some(Ok(asked)) => self.by_meaning(nss, &asked)?.into_iter().map(|x| x.1).collect(),
            other => {
                if let Some(Err(e)) = other {
                    eprintln!("hippo-mem: sentence encoder: {e:#}");
                }
                by_score(&cands, |c| Some(first_stage(&p, c)))
            }
        };
        let order = fused(&[by_words(&cands), second]);
        let best = cands.iter().map(|c| c.bm25).fold(0.0, f32::max);
        let enough = Self::shared(query)(best) >= self.enough(nss, ENOUGH_ASKED);
        // Of the user's own, as few as beside any question about a project.
        let in_project = nss.iter().any(|ns| *ns != GLOBAL && *ns != "default");
        let mut room = match (in_project, about_user(query)) {
            (false, _) => usize::MAX,
            (true, about) => usize::from(about) * CLOSE_PERSONAL,
        };
        let hits = order.into_iter().filter_map(|(score, id)| {
            let h = Hit { memory: self.doc(id)?.mem.clone(), score };
            let personal = self.is_personal(id);
            let fits = crate::stack::asks::fits(query, &h.memory)
                && (enough || crate::inject::of(&h.memory).is_none())
                && (!personal || room > 0);
            room -= usize::from(fits && personal);
            fits.then_some(h)
        });
        let hits: Vec<Hit> = hits.take(k).collect();
        Ok(if enough { (hits, Close::default()) } else { (vec![], Close { hits, ..Default::default() }) })
    }

    /// `candidates` as the first stage scores them, without the reranker.
    fn first_stage_of(&mut self, nss: &[&str], query: &str) -> Result<Vec<Candidate>> {
        let saved = self.reranker.take();
        let cands = self.candidates(nss, query);
        self.reranker = saved;
        cands
    }

    fn asked_with(
        &mut self,
        nss: &[&str],
        query: &str,
        k: usize,
        spread: Spread,
    ) -> Result<(Vec<Hit>, Close)> {
        if !self.params.close {
            let (cands, hints) = self.search(nss, query)?;
            return Ok((self.matches(nss, query, cands, &hints, k, spread)?, Close::default()));
        }
        // The encoders read the question while the reranker reads the
        // candidates: neither waits for the other.
        let readers = self.readers(nss);
        let also = self.also.clone();
        let (found, read) = std::thread::scope(|s| {
            let reading = readers.as_ref().ok().and_then(Option::as_ref).map(|r| {
                // The question and its other wordings weigh the same: a memory's
                // score is the mean over them all (see eval/also).
                let asks: Vec<&str> = std::iter::once(query).chain(also.iter().map(String::as_str)).collect();
                s.spawn(move || r.read(&asks))
            });
            let found = self.search(nss, query);
            (found, reading.map(|r| r.join().unwrap_or_else(|p| std::panic::resume_unwind(p))))
        });
        let (cands, hints) = found?;
        let hits = self.matches(nss, query, cands.clone(), &hints, k, spread)?;
        let timed = !hints.events.is_empty() || hints.window.is_some();
        let wide =
            spread == Spread::Best && self.params.wide != Wide::default() && !hits.is_empty() && !timed;
        let mut each = Vec::new();
        let order = match (readers, read) {
            (Err(e), _) | (_, Some(Err(e))) => Err(e),
            (Ok(_), Some(Ok(asked))) => {
                if wide && self.params.wide.wordings {
                    let all;
                    (each, all) = self.by_each(nss, &asked)?;
                    Ok(Some(all))
                } else {
                    self.by_meaning(nss, &asked).map(Some)
                }
            }
            (Ok(_), None) => Ok(None),
        };
        let words: HashMap<i64, f32> =
            cands.iter().filter(|c| c.lang.is_some()).map(|c| (c.id, c.cov)).collect();
        let (mut order, by_meaning) = match order {
            Ok(Some(o)) => (lang_order(o, &words), true),
            Ok(None) => (self.by_rank_of_all(nss, query, cands, &hints)?, false),
            Err(e) => {
                eprintln!("hippo-mem: sentence encoder: {e:#}");
                (self.by_rank_of_all(nss, query, cands, &hints)?, false)
            }
        };
        // Beside a question about a project's code, what is personal stays out
        // unless the question is about the user, and then only the nearest.
        let personal = |id: i64| self.is_personal(id);
        let in_project = nss.iter().any(|ns| *ns != GLOBAL && *ns != "default");
        let of_project = order.iter().find(|(_, id)| !personal(*id)).map(|x| x.0).filter(|_| by_meaning);
        let (mut room, least) = match (in_project, about_user(query)) {
            (false, _) => (usize::MAX, f32::NEG_INFINITY),
            (true, true) => (CLOSE_PERSONAL, f32::NEG_INFINITY),
            (true, false) => (CLOSE_PERSONAL, of_project.map_or(f32::INFINITY, |x| x - CLOSE_NEARLY)),
        };
        // Past the first few, the encoders order what matches better than the
        // reranker does, so `mcp::reply` takes the rest of `hits` from there.
        let mixed =
            by_meaning && hints.events.is_empty() && hints.window.is_none() && spread == Spread::Related;
        let kept = if mixed { FOLLOWED } else { usize::MAX };
        // What has ended leads nowhere, and nothing leads to it.
        let ended: HashSet<i64> = match self.ended {
            true => self.expired(Some(nss))?.into_iter().map(|(_, m)| m.id).collect(),
            false => HashSet::new(),
        };
        let top = order.iter().map(|o| o.1).find(|id| !ended.contains(id));
        let all: Vec<i64> = if wide && by_meaning { order.iter().map(|o| o.1).collect() } else { vec![] };
        order.retain(|(_, id)| hits.iter().take(kept).all(|h| h.memory.id != *id));
        let fits = |(score, id): (f32, i64)| {
            let d = self.doc(id)?;
            let fits = crate::stack::asks::fits(query, &d.mem)
                && !d.instructs()
                && (!personal(id) || score >= least);
            fits.then(|| Hit { memory: d.mem.clone(), score })
        };
        let mut next = Vec::new();
        if by_meaning {
            let more = order.iter().copied().filter_map(fits);
            let first: Vec<Hit> = hits.iter().cloned().chain(more).take(FOLLOWED).collect();
            // German writes every noun as a name.
            let linked = match crate::lang::of(query) {
                Some(crate::lang::Lang::De) => HashSet::new(),
                _ => self.sharing_a_name(nss, query, &first),
            };
            if let Some(best) = first.iter().find(|h| !ended.contains(&h.memory.id)) {
                let n = if top == Some(best.memory.id) { LINKS } else { LINKS_UNSURE };
                let found = self.leads_to(nss, query, &best.memory, &order).into_iter().filter_map(fits);
                next = found
                    .filter(|h| !ended.contains(&h.memory.id))
                    .filter(|h| first.iter().all(|f| f.memory.id != h.memory.id))
                    .take(n)
                    .collect();
            }
            let place = |&(score, id): &(f32, i64)| match first.iter().any(|h| h.memory.id == id) {
                true => f32::INFINITY,
                false => score + if linked.contains(&id) { FOLLOW_BONUS } else { 0.0 },
            };
            order.sort_by(|a, b| place(b).total_cmp(&place(a)));
        }
        let nearest: Vec<Hit> = order
            .into_iter()
            .filter_map(fits)
            .filter(|h| {
                let p = personal(h.memory.id);
                let ok = !p || room > 0;
                room -= usize::from(p && ok);
                ok
            })
            .take(k)
            .collect();
        // What the reply may hold of the user's own is what it may today.
        let known: HashSet<i64> = hits.iter().chain(&nearest).map(|h| h.memory.id).collect();
        let mut ids: Vec<i64> = each.iter().flatten().copied().filter(|id| !known.contains(id)).collect();
        ids.sort_unstable();
        ids.dedup();
        let docs: Vec<&Doc> =
            ids.into_iter().filter(|id| !personal(*id)).filter_map(|id| self.doc(id)).collect();
        let more = docs.par_iter().filter(|d| crate::stack::asks::fits(query, &d.mem) && !d.instructs());
        let more: HashSet<i64> = more.map(|d| d.mem.id).collect();
        each.iter_mut().for_each(|ids| ids.retain(|id| known.contains(id) || more.contains(id)));
        Ok((hits, Close { hits: nearest, mixed, next, each, order: all }))
    }

    /// A second step: "who reviews changes to the service Petra owns?" is
    /// answered by a memory of that service, which only the memory about Petra
    /// names. So behind the `first` memories of a reply, those that share a
    /// rare name with one of them, one the question does not hold itself, move
    /// up by `FOLLOW_BONUS` (see eval/several).
    pub(crate) fn sharing_a_name(&self, nss: &[&str], query: &str, first: &[Hit]) -> HashSet<i64> {
        let asked: HashSet<String> = name_words(query, false).map(str::to_lowercase).collect();
        let mut names: Vec<&str> = Vec::new();
        for n in first.iter().flat_map(|h| name_words(&h.memory.text, true)) {
            if !names.contains(&n) && !asked.contains(&n.to_lowercase()) {
                names.push(n);
            }
        }
        let mut linked = HashSet::new();
        for idx in nss.iter().filter_map(|ns| self.indexes.get(*ns)) {
            for n in &names {
                // A name in many memories tells little: nearly all of a
                // project's hold the project's own.
                let term = text::tokens(n).pop().and_then(|(_, stem)| idx.vocab.get(&stem));
                let Some(t) = term.filter(|&t| idx.df[t as usize] <= NAME_RARE) else { continue };
                let docs = idx.postings[t as usize].iter().map(|p| &idx.docs[p.0 as usize]);
                let holds =
                    |d: &&Doc| d.alive && name_words(&d.mem.text, true).any(|w| w.eq_ignore_ascii_case(n));
                linked.extend(docs.filter(holds).map(|d| d.mem.id));
            }
        }
        linked
    }

    /// The close memories in the order a reply that already shows `shown`
    /// others gives them: what the best match leads to behind the first few.
    pub(crate) fn in_reply(&self, nss: &[&str], close: Close, shown: usize) -> Vec<Hit> {
        let Close { hits: mut first, next, .. } = close;
        if next.is_empty() {
            return first;
        }
        let rest = first.split_off(FOLLOWED.saturating_sub(shown).min(first.len()));
        let led: HashSet<i64> = next.iter().map(|h| h.memory.id).collect();
        let rest = rest.into_iter().filter(|h| !led.contains(&h.memory.id));
        let mut out: Vec<Hit> = first.into_iter().chain(next).chain(rest).collect();
        if nss.iter().any(|ns| *ns != GLOBAL && *ns != "default") {
            let mut room = CLOSE_PERSONAL;
            out.retain(|h| {
                let personal = self.is_personal(h.memory.id);
                let ok = !personal || room > 0;
                room -= usize::from(personal && ok);
                ok
            });
        }
        out
    }

    /// The second half of an answer: "the alarm pages only Tobias" and "Tobias
    /// is away in May" have to be read together, and the question names
    /// neither Tobias nor his leave, so neither its words nor the encoders
    /// find the second. The best match does: of the memories in `order`, those
    /// that share its rare words, without the ones asked with, the likeliest
    /// first, each with its score in `order` (see eval/hops).
    pub(crate) fn leads_to(
        &self,
        nss: &[&str],
        query: &str,
        best: &Memory,
        order: &[(f32, i64)],
    ) -> Vec<(f32, i64)> {
        let asks = std::iter::once(query).chain(self.also.iter().map(String::as_str));
        let asked: HashSet<String> = asks.flat_map(text::terms).collect();
        let mut words = text::terms(&best.text);
        words.sort_unstable();
        words.dedup();
        let names: HashSet<String> = name_words(&best.text, true).flat_map(text::terms).collect();
        let near: HashMap<i64, f32> = order.iter().map(|&(s, id)| (id, s)).collect();
        let mut found: Vec<(f32, f32, i64)> = Vec::new();
        for idx in nss.iter().filter_map(|ns| self.indexes.get(*ns)) {
            let weight = |t: Option<u32>| idx.idf(t).powi(2);
            let own: f32 = words.iter().map(|w| weight(idx.vocab.get(w))).sum();
            let mut shared: HashMap<u32, f32> = HashMap::new();
            for t in words.iter().filter(|w| !asked.contains(*w)).filter_map(|w| idx.vocab.get(w)) {
                let w = weight(Some(t))
                    * if names.contains(&idx.vocab.strs[t as usize]) { LINK_NAME } else { 1.0 };
                for p in &idx.postings[t as usize] {
                    *shared.entry(p.0).or_default() += w;
                }
            }
            for (i, w) in shared {
                let d = &idx.docs[i as usize];
                let Some(&score) = near.get(&d.mem.id).filter(|_| d.alive && d.mem.id != best.id) else {
                    continue;
                };
                let its: f32 = idx.own_words_of(i as usize).iter().map(|x| weight(Some(x.1))).sum();
                let alike = w / (own * its).sqrt().max(f32::MIN_POSITIVE);
                found.push((score + LINK_WEIGHT * alike, score, d.mem.id));
            }
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.2.cmp(&a.2)));
        found.into_iter().map(|(_, score, id)| (score, id)).collect()
    }

    /// For the prompt hook: what else was noted from the conversation that two
    /// or more of `shown` came from, the nearest in meaning first; and those of
    /// `shown`. What was decided in one conversation becomes several memories,
    /// and only those that share words with the prompt are found. One of them is
    /// no sign that the conversation is about the prompt, and of a conversation
    /// with several subjects only what was noted close by is about the same one
    /// (eval/together).
    pub fn companions(&self, nss: &[&str], prompt: &str, shown: &[i64]) -> Result<(Vec<i64>, Vec<Memory>)> {
        let from = crate::origin::sessions(&self.conn, shown);
        let of = |s: &str| from.iter().filter(|(_, x)| x == s).map(|(id, _)| *id).collect::<Vec<i64>>();
        let mut best: Vec<i64> = vec![];
        let mut session = "";
        // Not the one that goes on: the agent has it before it.
        for (_, s) in from.iter().filter(|(_, s)| self.session.as_deref() != Some(s)) {
            let ids = of(s);
            if ids.len() > best.len().max(1) {
                (best, session) = (ids, s);
            }
        }
        if best.is_empty() {
            return Ok((best, vec![]));
        }
        // They were saved in the order in which they were said.
        let mut all = crate::origin::from_session(&self.conn, session)?;
        all.sort_unstable();
        let place: HashMap<i64, usize> = all.iter().enumerate().map(|(n, id)| (*id, n)).collect();
        let apart = |a: &i64, b: &i64| place[a].abs_diff(place[b]);
        let close = |a: &&i64| best.iter().any(|b| b != *a && apart(a, b) <= SHOWN_APART);
        let best: Vec<i64> = best.iter().filter(close).copied().collect();
        let by = |id: &i64| place.contains_key(id) && best.iter().any(|b| apart(id, b) <= BESIDE_APART);
        let hidden = self.hidden()?;
        let mut found: Vec<(f32, &Memory)> = vec![];
        for idx in nss.iter().filter(|ns| **ns != GLOBAL).filter_map(|ns| self.indexes.get(*ns)) {
            let live = || idx.docs.iter().enumerate().filter(|(_, d)| d.alive);
            let anchors: Vec<&[f32]> =
                live().filter(|(_, d)| best.contains(&d.mem.id)).map(|(i, _)| idx.emb(i)).collect();
            for (i, d) in live().filter(|(_, d)| by(&d.mem.id)) {
                let v = idx.emb(i);
                let near = |a: &&[f32]| (a.len() == v.len()).then(|| crate::embed::dot(a, v));
                let near = anchors.iter().filter_map(near).fold(0.0, f32::max);
                if near >= BESIDE
                    && !shown.contains(&d.mem.id)
                    && !hidden.contains(&d.mem.id)
                    && !crate::playbook::is_memory(&d.mem)
                    && crate::inject::of(&d.mem).is_none()
                    && crate::stack::asks::fits(prompt, &d.mem)
                {
                    found.push((near, &d.mem));
                }
            }
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.id.cmp(&b.1.id)));
        Ok((best, found.into_iter().map(|(_, m)| m.clone()).collect()))
    }

    /// For the prompt hook: the memory that holds the other half of what
    /// `first`, the best it shows, says. `leads_to` without the encoders, which
    /// the hook does not wait for, and without a second pass of the reranker,
    /// which would take it longer: what is known already has to do (see
    /// eval/pair). Never one of `shown`; none for a prompt that is not English.
    /// `first` has the reranker's score, on which the sum was fitted.
    pub fn other_half(
        &mut self,
        nss: &[&str],
        prompt: &str,
        first: &Hit,
        shown: &[i64],
    ) -> Result<Option<Hit>> {
        if crate::lang::of(prompt).is_some() {
            return Ok(None);
        }
        let emb = self.embedder.as_ref().map(|e| e.embed_one(prompt)).unwrap_or_default();
        let hidden = self.hidden()?;
        let asked: HashSet<String> = text::terms(prompt).into_iter().collect();
        let mut words = text::terms(&first.memory.text);
        words.sort_unstable();
        words.dedup();
        let names: HashSet<String> = name_words(&first.memory.text, true).flat_map(text::terms).collect();
        let mut best: Option<(f32, &Memory)> = None;
        for idx in nss.iter().filter(|ns| **ns != GLOBAL).filter_map(|ns| self.indexes.get(*ns)) {
            let weight = |t: Option<u32>| idx.idf(t).powi(2);
            let own: f32 = words.iter().map(|w| weight(idx.vocab.get(w))).sum();
            // What it shares, and in how many memories the rarest of it is.
            let mut shared: HashMap<u32, (f32, u32)> = HashMap::new();
            let unasked = words.iter().filter(|w| !asked.contains(*w)).filter_map(|w| idx.vocab.get(w));
            for t in unasked.filter(|&t| idx.df[t as usize] <= NAME_RARE) {
                let name = names.contains(&idx.vocab.strs[t as usize]);
                let w = weight(Some(t)) * if name { LINK_NAME } else { 1.0 };
                for p in &idx.postings[t as usize] {
                    let e = shared.entry(p.0).or_insert((0.0, u32::MAX));
                    *e = (e.0 + w, e.1.min(idx.df[t as usize]));
                }
            }
            for (i, (w, held)) in shared {
                let d = &idx.docs[i as usize];
                if !d.alive || shown.contains(&d.mem.id) || hidden.contains(&d.mem.id) {
                    continue;
                }
                let its: f32 = idx.own_words_of(i as usize).iter().map(|x| weight(Some(x.1))).sum();
                let v = idx.emb(i as usize);
                let near = if v.len() == emb.len() { crate::embed::dot(&emb, v) } else { 0.0 };
                let sum = HALF.base
                    + HALF.alike * w / (own * its).sqrt().max(f32::MIN_POSITIVE)
                    + HALF.near * near
                    + HALF.held * (held.max(1) as f32).ln()
                    + HALF.shared * w.ln_1p()
                    + HALF.long * d.mem.text.len() as f32 / 200.0
                    + HALF.first * first.score / 5.0;
                let better = best.is_none_or(|b| b.0.total_cmp(&sum).then(b.1.id.cmp(&d.mem.id)).is_lt());
                if sum >= HALF.least
                    && better
                    && crate::stack::asks::fits(prompt, &d.mem)
                    && crate::inject::of(&d.mem).is_none()
                {
                    best = Some((sum, &d.mem));
                }
            }
        }
        // Not among the sure ones, whatever this sum says.
        Ok(best.map(|(_, m)| Hit { memory: m.clone(), score: f32::NEG_INFINITY }))
    }

    /// Whether memory `id` is the user's own (`global`), if its index is loaded.
    pub fn is_personal(&self, id: i64) -> bool {
        self.indexes.get(GLOBAL).is_some_and(|i| i.get(id).is_some())
    }

    /// The encoders that can order the memories of `nss`: the further ones too
    /// once their vectors are there. None without an encoder, or while more
    /// than a few memories still lack a vector.
    fn readers(&mut self, nss: &[&str]) -> Result<Option<Readers>> {
        let Some(own) = self.encoder.clone() else { return Ok(None) };
        if !self.all_ready(nss, Place::Own, own.as_ref())? {
            return Ok(None);
        }
        let mut further = self.further.clone();
        if let Some(m) = &further {
            let ready = self.all_ready(nss, Place::Further, m.as_ref());
            further = further.filter(|_| ready.map_err(further_failed).unwrap_or(false));
        }
        Ok(Some(Readers { own, further }))
    }

    /// Every live memory of `nss` by how close the encoders find it to what
    /// was asked, best first.
    fn by_meaning(&self, nss: &[&str], asked: &Asked) -> Result<Vec<(f32, i64)>> {
        let asks = [(asked.own.as_slice(), asked.further.as_deref(), usize::MAX)];
        Ok(Self::near(&self.read_in(nss), &self.hidden()?, &asks).pop().unwrap_or_default())
    }

    /// The memories of `nss` with their vectors.
    fn read_in(&self, nss: &[&str]) -> Vec<(&NsIndex, &Vectors, Option<&Vectors>)> {
        let of = |ns: &&str| {
            let vectors = |place| self.vectors.get(&(place, ns.to_string()));
            Some((self.indexes.get(*ns)?, vectors(Place::Own)?, vectors(Place::Further)))
        };
        nss.iter().filter_map(of).collect()
    }

    /// For each of `asks` the nearest of `stores`, nearest first. All in one pass, side by side: most
    /// of the work is to get at a memory's vector.
    fn near(
        stores: &[(&NsIndex, &Vectors, Option<&Vectors>)],
        hidden: &HashSet<i64>,
        asks: &[Ask],
    ) -> Vec<Vec<(f32, i64)>> {
        const BLOCK: usize = 1024;
        let read = |docs: &[Doc], v: &Vectors, more: Option<&Vectors>| {
            let mut out: Vec<Vec<(f32, i64)>> = vec![Vec::with_capacity(docs.len()); asks.len()];
            let (mut a, mut b) = (Vec::new(), Vec::new());
            for id in docs.iter().filter(|d| d.alive).map(|d| d.mem.id).filter(|id| !hidden.contains(id)) {
                let Some((scale, cued)) = v.floats(id, &mut a) else { continue };
                let further = more.map(|v| v.floats(id, &mut b));
                let cued = if cued { sentence::CUED } else { 0.0 };
                for (out, (own, more, _)) in out.iter_mut().zip(asks) {
                    let Some(own) = sentence::cosine(&a, scale, own) else { continue };
                    let score = match more.zip(further) {
                        Some((q, x)) => match x.and_then(|(scale, _)| sentence::cosine(&b, scale, q)) {
                            Some(further) => sentence::mean(own, further),
                            None => continue,
                        },
                        None => own,
                    };
                    out.push((score - cued, id));
                }
            }
            out
        };
        let blocks =
            stores.iter().flat_map(|(idx, v, more)| idx.docs.chunks(BLOCK).map(move |d| (d, *v, *more)));
        let blocks: Vec<_> = blocks.collect();
        let blocks: Vec<_> = blocks.into_par_iter().map(|(docs, v, more)| read(docs, v, more)).collect();
        // No two are equal, so the first of a partial sort are those of a whole one.
        let first = |a: &(f32, i64), b: &(f32, i64)| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1));
        let sorted = |(i, &(_, _, most)): (usize, &Ask)| {
            let mut out: Vec<(f32, i64)> = blocks.iter().flat_map(|b| b[i].iter().copied()).collect();
            if most < out.len() {
                out.select_nth_unstable_by(most, first);
                out.truncate(most);
            }
            out.sort_unstable_by(first);
            out
        };
        asks.par_iter().enumerate().map(sorted).collect()
    }

    /// The memories of `nss` nearest to each wording by itself, the question
    /// alone being one, and all of them as `by_meaning`.
    #[allow(clippy::type_complexity)]
    fn by_each(&self, nss: &[&str], asked: &Asked) -> Result<(Vec<Vec<i64>>, Vec<(f32, i64)>)> {
        let [own, further] = &asked.each;
        let mut asks: Vec<Ask> = Vec::new();
        for (i, v) in own.iter().enumerate() {
            asks.push((v, further.get(i).map(Vec::as_slice), EACH));
        }
        asks.push((&asked.own, asked.further.as_deref(), usize::MAX));
        let mut found = Self::near(&self.read_in(nss), &self.hidden()?, &asks);
        let all = found.pop().unwrap_or_default();
        Ok((found.into_iter().map(|x| x.into_iter().map(|x| x.1).collect()).collect(), all))
    }

    /// Memory `id`, if it is live here and hidden by nothing.
    pub fn shows(&self, id: i64) -> Result<Option<Hit>> {
        let d = self.doc(id).map(|d| Hit { memory: d.mem.clone(), score: 0.0 });
        Ok(d.filter(|_| !self.hides(id).unwrap_or(true)))
    }

    /// For a wide reply that shows `shown`: which of these come from the
    /// conversation that most of them do, if at least `TALK_LEAST`, and up to
    /// `TALK_MOST` others that were noted in it, the first in `order` first.
    /// Nothing the session has `seen`, nor what a reply leaves out elsewhere;
    /// not the conversation that goes on, which the agent has before it.
    pub fn of_conversation(
        &self,
        nss: &[&str],
        query: &str,
        shown: &[i64],
        seen: &HashSet<i64>,
        order: &[i64],
    ) -> Result<(Vec<i64>, Vec<Hit>)> {
        let from = crate::origin::sessions(&self.conn, shown);
        let mut best: (&str, Vec<i64>) = ("", vec![]);
        for (_, s) in from.iter().filter(|(_, s)| self.session.as_deref() != Some(s)) {
            let ids: Vec<i64> = from.iter().filter(|(_, x)| x == s).map(|x| x.0).collect();
            if ids.len() > best.1.len() {
                best = (s, ids);
            }
        }
        let (session, of) = best;
        if of.len() < TALK_LEAST {
            return Ok((vec![], vec![]));
        }
        let hidden = self.hidden()?;
        let all: HashSet<i64> = crate::origin::from_session(&self.conn, session)?.into_iter().collect();
        let of_it = order.iter().enumerate().filter(|(_, id)| all.contains(id));
        let place: HashMap<i64, usize> = of_it.map(|(n, id)| (*id, n)).collect();
        let fits = |id: &i64| {
            let idx = nss.iter().filter(|ns| **ns != GLOBAL).filter_map(|ns| self.indexes.get(*ns));
            let d = idx.filter_map(|i| i.get(*id)).find(|d| d.alive)?;
            let ok = !shown.contains(id)
                && !seen.contains(id)
                && !hidden.contains(id)
                && !crate::playbook::is_memory(&d.mem)
                && !d.instructs()
                && crate::stack::asks::fits(query, &d.mem)
                && d.mem.text.chars().count() <= crate::named::WHOLE;
            ok.then(|| Some((*place.get(id)?, Hit { memory: d.mem.clone(), score: 0.0 })))?
        };
        let mut found: Vec<(usize, Hit)> = all.iter().filter_map(fits).collect();
        found.sort_by_key(|x| x.0);
        Ok((of, found.into_iter().take(TALK_MOST).map(|x| x.1).collect()))
    }

    /// Every live memory of `nss` by how close the encoders find it to `text`;
    /// empty without the encoders or before they have read the memories.
    pub fn nearest(&mut self, nss: &[&str], text: &str) -> Result<Vec<(f32, i64)>> {
        Ok(self.nearest_by(nss, text)?.1)
    }

    /// `nearest`, and whether the further encoders were asked too: closeness
    /// by them all is far lower than by the first alone.
    pub fn nearest_by(&mut self, nss: &[&str], text: &str) -> Result<(bool, Vec<(f32, i64)>)> {
        match self.readers(nss)? {
            Some(r) => Ok((r.further.is_some(), self.by_meaning(nss, &r.read(&[text])?)?)),
            None => Ok((false, vec![])),
        }
    }

    /// The live memories of `nss` that hold any of `terms`, each with how many
    /// memories hold each of the terms in it; and how many memories there are.
    pub fn sharing(
        &mut self,
        nss: &[&str],
        terms: &std::collections::HashSet<String>,
    ) -> Result<(usize, HashMap<i64, Vec<usize>>)> {
        let (mut n, mut out) = (0, HashMap::<i64, Vec<usize>>::new());
        for ns in nss {
            n += self.index(ns)?.alive as usize;
        }
        for t in terms {
            let held = self.held_by(nss, t);
            for idx in nss.iter().filter_map(|ns| self.indexes.get(*ns)) {
                let Some(v) = idx.vocab.get(t) else { continue };
                for &(d, _) in idx.postings[v as usize].iter().filter(|p| idx.live[p.0 as usize]) {
                    out.entry(idx.docs[d as usize].mem.id).or_default().push(held);
                }
            }
        }
        Ok((n, out))
    }

    /// How many live memories `ns` has, once it is loaded.
    pub fn live(&self, ns: &str) -> usize {
        self.indexes.get(ns).map_or(0, |i| i.alive as usize)
    }

    /// How many live memories of `nss` hold the term `stem`.
    pub fn held_by(&self, nss: &[&str], stem: &str) -> usize {
        let of = |idx: &NsIndex| idx.vocab.get(stem).map_or(0, |t| idx.df[t as usize] as usize);
        nss.iter().filter_map(|ns| self.indexes.get(*ns)).map(of).sum()
    }

    fn all_ready(&mut self, nss: &[&str], place: Place, model: &dyn Encode) -> Result<bool> {
        for ns in nss {
            if !self.vectors_ready(ns, place, model)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Bring the vectors of `ns` in line with its index; false when too many
    /// are still to be made.
    fn vectors_ready(&mut self, ns: &str, place: Place, model: &dyn Encode) -> Result<bool> {
        self.index(ns)?;
        let idx = self.indexes.get(ns).expect("loaded above");
        let mut v = self.vectors.remove(&(place, ns.to_string())).unwrap_or_default();
        if v.len() > 2 * idx.alive as usize + 64 {
            // Mostly of memories that are gone.
            v = Vectors::default();
        }
        let lacking = |v: &Vectors| -> Vec<(i64, i64)> {
            let live = idx.docs.iter().filter(|d| d.alive && !v.has(d.mem.id, d.rev));
            live.map(|d| (d.mem.id, d.rev)).collect()
        };
        let mut todo = lacking(&v);
        if !todo.is_empty() {
            v.read(&self.conn, place, ns, model.tag(), &todo)?;
            todo = lacking(&v);
        }
        let now: Vec<i64> = match (1..=ENCODE_NOW).contains(&todo.len()) {
            true => todo.iter().map(|t| t.0).collect(),
            false => Vec::new(),
        };
        if !now.is_empty() {
            let made = self.encode(model, &now)?;
            // Not waited for: the search has them either way (`save_vectors`).
            let stored = self.briefly(|| sentence::write(&self.conn, place, model.tag(), &made));
            match stored {
                Ok(()) => v.read(&self.conn, place, ns, model.tag(), &todo)?,
                Err(x) if is_busy(&x) => {
                    for m in made {
                        if let Some((_, rev)) = todo.iter().find(|t| t.0 == m.id()) {
                            v.hold(&m, *rev);
                        }
                        self.unsaved_sentences.push((place, model.tag().to_string(), m));
                    }
                }
                Err(x) => return Err(x),
            }
        }
        let idx = self.indexes.get(ns).expect("loaded above");
        let lacking = |v: &Vectors| -> Vec<(i64, i64)> {
            let live = idx.docs.iter().filter(|d| d.alive && !v.has(d.mem.id, d.rev));
            live.map(|d| (d.mem.id, d.rev)).collect()
        };
        let todo = lacking(&v);
        // Those of old memories with cues are made in the background; until
        // then the vector of the text alone serves.
        let has_cues = |d: &&Doc| d.alive && d.cues.is_some() && v.has(d.mem.id, d.rev) && !v.cued(d.mem.id);
        let plain: Vec<_> = idx.docs.iter().filter(has_cues).map(|d| (d.mem.id, d.rev)).collect();
        let plain = v.late(&self.conn, place, ns, model.tag(), &plain)?;
        self.vectors.insert((place, ns.to_string()), v);
        // One or two that could not be stored (just edited elsewhere) are not
        // worth another order; they have their turn next time.
        let ready = todo.len() <= ENCODE_NOW;
        if let (true, Some(tx)) = (!ready || plain > 0, &self.encode) {
            let _ = tx.send(());
        }
        Ok(ready)
    }

    /// The vectors of `model` of memories `ids`.
    fn encode(&self, model: &dyn Encode, ids: &[i64]) -> Result<Vec<sentence::Made>> {
        let mut s =
            self.conn.prepare_cached("SELECT id, text, key, tags, cues FROM memories WHERE id = ?1")?;
        let mut rows: Vec<sentence::Bare> = Vec::new();
        for id in ids {
            rows.extend(s.query_row([id], sentence::bare_of).optional()?);
        }
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        sentence::make(model, rows)
    }

    /// `by_rank`, where before the reranker is there the other wordings of the
    /// question count too: a memory by the one it is closest to.
    fn by_rank_of_all(
        &mut self,
        nss: &[&str],
        query: &str,
        cands: Vec<Candidate>,
        hints: &TimeHints,
    ) -> Result<Vec<(f32, i64)>> {
        let mut order = self.by_rank(nss, query, cands, hints)?;
        if self.scorer() == Scorer::Rerank || self.also.is_empty() {
            return Ok(order);
        }
        for also in self.also.clone() {
            let cands = self.candidates(nss, &also)?;
            for (score, id) in self.by_rank(nss, &also, cands, hints)? {
                match order.iter_mut().find(|(_, i)| *i == id) {
                    Some(o) => o.0 = o.0.max(score),
                    None => order.push((score, id)),
                }
            }
        }
        order.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1)));
        Ok(order)
    }

    /// The order of what is close without an encoder: the candidates by rank.
    fn by_rank(
        &mut self,
        nss: &[&str],
        query: &str,
        mut cands: Vec<Candidate>,
        hints: &TimeHints,
    ) -> Result<Vec<(f32, i64)>> {
        // The search skipped the reranker where nothing could pass the
        // threshold; the order of what is close still needs it.
        let foreign = cands.iter().any(|c| c.need().is_some());
        if self.scorer() == Scorer::Rerank && !foreign && cands.iter().all(|c| c.rr.is_none()) {
            self.params.skip_rerank_below = f32::NEG_INFINITY;
            self.params.rerank_n = CLOSE_RERANK;
            cands = self.candidates(nss, query)?;
        }
        let (p, s) = (self.params, self.scorer());
        let mut order = ranked_with(&p, s, hints, &cands);
        if s == Scorer::Rerank && !foreign {
            // By meaning rather than by shared words, which a large store has
            // many of: better on every development set, if only by a little.
            for (score, c) in order.iter_mut() {
                *score += p.lambda * (c.cos - first_stage(&p, c));
            }
            order.sort_by(|a, b| b.0.total_cmp(&a.0));
        }
        // Without a model a score of 0 is a memory sharing no word.
        let shown = |score: f32| score.is_finite() && (s != Scorer::Lexical || score > 0.0);
        Ok(order.into_iter().filter(|(score, _)| shown(*score)).map(|(score, c)| (score, c.id)).collect())
    }

    /// The best memory for each of several extra queries (the clauses of a
    /// long prompt), for a fraction of what `recall` on each would cost: the
    /// first stage for every query, then the best `per` candidates of each
    /// query that could clear the threshold are reranked against their own
    /// query, all in one batch. A query answers with its best memory only
    /// when that clears the threshold `recall` uses. Best first, one hit per
    /// memory; no reading of time. Only memories that pass `keep` count.
    pub fn recall_clauses(
        &mut self,
        nss: &[&str],
        queries: &[String],
        per: usize,
        keep: impl Fn(&Memory) -> bool,
    ) -> Result<Vec<Hit>> {
        let saved = self.reranker.take();
        // First stage only: the reranker runs once, below, for every query.
        let found: Result<Vec<Vec<Candidate>>> = queries.iter().map(|q| self.candidates(nss, q)).collect();
        self.reranker = saved;
        let mut found = found?;
        for cands in found.iter_mut() {
            cands.retain(|c| self.doc(c.id).is_some_and(|d| keep(&d.mem)));
        }
        let (p, s) = (self.params, self.scorer());
        if s == Scorer::Rerank {
            let mut pairs: Vec<(usize, usize, String)> = Vec::new();
            for (qi, cands) in found.iter_mut().enumerate() {
                let asks = asked::asked(&queries[qi]).is_some();
                cands.sort_by(|a, b| first_stage(&p, b).total_cmp(&first_stage(&p, a)));
                for (ci, c) in cands.iter().enumerate().take(per).filter(|(_, c)| c.need().is_none()) {
                    if first_stage(&p, c) < p.skip_rerank_below {
                        break;
                    }
                    if let Some(d) = self.doc(c.id) {
                        pairs.push((qi, ci, self.rerank_text(&d.mem.text, asks)));
                        pairs.extend(self.cue_text(c.id, asks).map(|t| (qi, ci, t)));
                    }
                }
            }
            if let (Some(r), false) = (self.reranker.clone(), pairs.is_empty()) {
                let batch: Vec<(&str, &str)> =
                    pairs.iter().map(|(qi, _, t)| (queries[*qi].as_str(), t.as_str())).collect();
                for ((qi, ci, _), l) in pairs.iter().zip(r.score_pairs(&batch)?) {
                    let rr = &mut found[*qi][*ci].rr;
                    *rr = Some(rr.map_or(l, |x| x.max(l)));
                }
            }
        }
        let mut hits: Vec<Hit> = Vec::new();
        for cands in &found {
            let mut ranked: Vec<(f32, &Candidate)> = cands.iter().map(|c| (score_as(&p, s, c), c)).collect();
            ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
            let silent = abstains(&p, s, &ranked);
            for (_, c) in ranked.iter().filter(|(x, _)| self.trace.on() && *x >= self.threshold()) {
                self.trace.put(c.id, if silent { Why::Check } else { Why::Outranked });
            }
            if silent {
                continue;
            }
            let (score, c) = ranked[0];
            match hits.iter_mut().find(|h| h.memory.id == c.id) {
                Some(h) => h.score = h.score.max(score),
                None => hits.extend(self.doc(c.id).map(|d| Hit { memory: d.mem.clone(), score })),
            }
        }
        hits.sort_by(|a, b| b.score.total_cmp(&a.score));
        Ok(hits)
    }

    /// Whether `query` is a long question to be read whole (`recall_long`,
    /// `asked_long`), which is done in English.
    pub fn reads_long(query: &str) -> bool {
        is_long(query) && crate::lang::of(query).is_none()
    }

    /// How many words a memory with this BM25 score shares with a long question,
    /// for how many different ones there were to share.
    fn shared(query: &str) -> impl Fn(f32) -> f32 {
        // All words, also those that say nothing: a log has few of them, and
        // most of its own words are numbers that no memory could share.
        let words = query.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty());
        let n = words.map(str::to_lowercase).collect::<HashSet<_>>().len().max(1) as f32;
        move |bm25| bm25 / n.sqrt()
    }

    /// How much is enough of it among the memories of `nss`.
    fn enough(&self, nss: &[&str], line: (f32, f32)) -> f32 {
        line.0 + line.1 * (nss.iter().map(|ns| self.live(ns)).sum::<usize>().max(1) as f32).ln()
    }

    /// The live memories of `nss` by closeness to `text`, best first, and what
    /// `also` finds while the encoders read; None without all encoders.
    pub(crate) fn nearest_beside<T>(
        &mut self,
        nss: &[&str],
        text: &str,
        also: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<Option<(ByMeaning, T)>> {
        let Some(r) = self.readers(nss)?.filter(|r| r.further.is_some()) else { return Ok(None) };
        let (asked, also) = std::thread::scope(|s| {
            let asked = s.spawn(|| r.read(&[text]));
            let also = also(self);
            (asked.join().unwrap_or_else(|_| Err(anyhow::anyhow!("an encoder failed"))), also)
        });
        let asked = asked?;
        if asked.further.is_none() {
            return Ok(None);
        }
        Ok(Some((self.by_meaning(nss, &asked)?, also?)))
    }

    /// These live memories of `nss`, in this order and with these scores; one that
    /// is gone, or not to be seen here, is left out.
    pub(crate) fn these(&mut self, nss: &[&str], of: &[(i64, f32)]) -> Result<Vec<Hit>> {
        // With the index loaded only where something else needs it: that takes the
        // hook longer than all the rest.
        let ids: HashSet<i64> = of.iter().map(|x| x.0).collect();
        let mut found: HashMap<i64, Memory> = HashMap::new();
        for ns in nss {
            if !self.given.is_empty() {
                self.index(ns)?;
            }
            for m in self.by_ids(ns, &ids)? {
                self.fetched.insert(m.id, ns.to_string());
                found.insert(m.id, m);
            }
        }
        let hidden = self.hidden()?;
        let of = of.iter().filter(|(id, _)| !hidden.contains(id));
        Ok(of.filter_map(|(id, score)| Some(Hit { memory: found.remove(id)?, score: *score })).collect())
    }

    /// How many live memories the store has for `scope`, counted up to `most`; from
    /// the database, without an index.
    pub(crate) fn saved(&self, scope: &[String], most: usize) -> usize {
        let of = |ns: &String| {
            let sql = "SELECT count(*) FROM (SELECT 1 FROM memories WHERE namespace = ?1 AND superseded_by IS NULL LIMIT ?2)";
            let n = self
                .conn
                .prepare_cached(sql)
                .and_then(|mut q| q.query_row(params![ns, most as i64], |r| r.get(0)));
            n.unwrap_or(0_i64) as usize
        };
        scope.iter().map(of).sum()
    }

    /// Whether all the encoders are there and have read every memory of `nss`.
    pub(crate) fn reads_all(&mut self, nss: &[&str]) -> Result<bool> {
        Ok(self.readers(nss)?.is_some_and(|r| r.further.is_some()))
    }

    /// Whether the memory `id`, as the best match for `query`, would keep `recall`
    /// silent: it lacks what is asked for, or has it for something else.
    pub(crate) fn not_asked(&mut self, nss: &[&str], query: &str, id: i64) -> Result<bool> {
        let p = self.params;
        let asks = p.asked_check && asked::asked(query).is_some()
            || p.qualifier_check && asked::qualified(query).is_some();
        if !asks {
            return Ok(false);
        }
        let reranker = self.reranker.take();
        let found = self.candidates_where(nss, query, |m| m.id == id);
        self.reranker = reranker;
        let found = found?;
        let ranked: Vec<(f32, &Candidate)> = found.iter().map(|c| (0.0, c)).collect();
        Ok(asked_missing(&p, &ranked) || qualifier_clash(&p, &ranked))
    }

    /// Whether these scopes hold a playbook for a prompt that asks for one.
    pub fn playbooks_for(&mut self, nss: &[&str], query: &str) -> Result<bool> {
        Ok(playbook::asks(query) && !self.playbook_indexes(nss)?.is_empty())
    }

    /// The live memories that share words with `query`, for `first`.
    pub(crate) fn words(&mut self, nss: &[&str], query: &str) -> Result<Vec<(i64, f32)>> {
        self.bm25(nss, query)
    }

    /// The memories that share a word with `query`, with their BM25, best first.
    fn bm25(&mut self, nss: &[&str], query: &str) -> Result<Vec<(i64, f32)>> {
        for ns in nss {
            self.index(ns)?;
        }
        let hidden = self.hidden()?;
        let keep = |m: &Memory| !hidden.contains(&m.id);
        let words = text::words(query);
        let mut out = Vec::new();
        for idx in nss.iter().filter_map(|ns| self.indexes.get(*ns)) {
            let terms: Vec<Option<u32>> = words.iter().map(|(_, s)| idx.vocab.get(s)).collect();
            let idfs: Vec<f32> = terms.iter().map(|&t| idx.idf(t)).collect();
            let found = bm25_of(idx, &terms, &idfs, if hidden.is_empty() { None } else { Some(&keep) });
            out.extend(
                found.scored().into_iter().map(|(i, s)| (idx.docs[i].mem.id, s)).filter(|x| x.1 > 0.0),
            );
        }
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.0.cmp(&a.0)));
        Ok(out)
    }

    /// `recall` for a long prompt (`reads_long`), for the hook. The reranker
    /// reads the prompt's `beginning` and about as much of a memory: a short one
    /// it can judge, together with the words it shares with the whole prompt; a
    /// long one is judged by these alone. If any of them will do, or there is a
    /// rule for one of the prompt's clauses (`rules` finds these), what is left of `k` goes to
    /// those that share the most words.
    pub fn recall_long(
        &mut self,
        nss: &[&str],
        beginning: &str,
        whole: &str,
        rules: impl FnOnce(&mut Self) -> Result<Vec<Hit>>,
        k: usize,
    ) -> Result<Vec<Hit>> {
        if let (Some(e), Some(r)) = (self.embedder.clone(), self.reranker.clone()) {
            // It speaks up less often, and then has room for one more.
            return self.read_whole(nss, whole, |_: &Memory| true, rules, k + 1, (&*e, &r));
        }
        let words = self.bm25(nss, whole)?;
        let (shared, enough) = (Self::shared(whole), self.enough(nss, ENOUGH));
        let bm25: HashMap<i64, f32> = words.iter().copied().collect();
        // Its judgement stands by itself as far as it saw the prompt.
        let unread = 1.0 - beginning.chars().count() as f32 / whole.chars().count().max(1) as f32;
        let unread = unread.max(0.0);
        self.short_only = true;
        let found = self.search(nss, beginning);
        self.short_only = false;
        let (mut cands, hints) = found?;
        cands.retain(|c| self.doc(c.id).is_some_and(|d| d.mem.text.len() <= SHORT));
        for c in cands.iter_mut() {
            let more = shared(bm25.get(&c.id).copied().unwrap_or(0.0)) - enough;
            c.rr = c.rr.map(|rr| rr + unread * (SHARED * more + SHARED_BASE));
        }
        let mut hits = self.matches(nss, beginning, cands, &hints, k, Spread::Close)?;
        let add = |hits: &mut Vec<Hit>, h: Hit| {
            if hits.len() < k && hits.iter().all(|x| x.memory.id != h.memory.id) {
                hits.push(h);
            }
        };
        let t = self.threshold();
        let t = t + (CLAUSE_LONG - t).max(0.0) * (2.0 * unread).min(1.0);
        // Not looked for when there is no place left: they take a rerank.
        let rules = if hits.len() < k { rules(self)? } else { vec![] };
        let rules = rules.into_iter().filter(|h| h.score >= t && h.memory.text.len() <= SHORT);
        rules.for_each(|h| add(&mut hits, h));
        let best = words.first().map_or(0.0, |w| shared(w.1));
        let rest =
            words.iter().filter_map(|(id, _)| Some(Hit { memory: self.doc(*id)?.mem.clone(), score: 0.0 }));
        let rest = rest.filter(|h| crate::stack::asks::fits(whole, &h.memory)).take(k);
        if hits.is_empty() && best < enough {
            rest.for_each(|h| self.trace.put(h.memory.id, Why::Check));
        } else {
            rest.for_each(|h| add(&mut hits, h));
        }
        Ok(hits)
    }

    /// The sentences of `text` that share the most with `query`, as many as fit
    /// into `room`: for the reranker to judge the memory by. Never to be shown.
    fn gist(&self, nss: &[&str], query: &str, text: &str, room: usize) -> String {
        let asked: HashSet<String> = text::terms(query).into_iter().collect();
        let n = nss.iter().map(|ns| self.live(ns)).sum::<usize>().max(2) as f32;
        let own: Vec<&str> =
            text::runs(text, 0).into_iter().take(HEARD_SENTENCES).map(|(a, b)| &text[a..b]).collect();
        let mut by: Vec<(f32, usize)> = Vec::new();
        for (i, s) in own.iter().enumerate() {
            let shared: HashSet<String> = text::terms(s).into_iter().filter(|t| asked.contains(t)).collect();
            let rare = |t: &String| (n / self.held_by(nss, t).max(1) as f32).max(1.0).ln();
            let rule = crate::rules::like(s, None).clamp(-3.0, 4.0);
            by.push((shared.iter().map(rare).sum::<f32>() + rule, i));
        }
        by.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let (mut keep, mut left) = (vec![false; own.len()], room);
        for (_, i) in by {
            if own[i].len() < left {
                keep[i] = true;
                left -= own[i].len() + 1;
            }
        }
        own.iter().zip(&keep).filter(|(_, k)| **k).map(|(s, _)| *s).collect::<Vec<_>>().join(" ")
    }

    /// Of `recall_long`'s memories only those that `keep` takes, for a prompt that
    /// other notes are told with already.
    pub(crate) fn recall_long_of(
        &mut self,
        nss: &[&str],
        whole: &str,
        keep: impl Fn(&Memory) -> bool,
        rules: impl FnOnce(&mut Self) -> Result<Vec<Hit>>,
        k: usize,
    ) -> Result<Vec<Hit>> {
        let (Some(e), Some(r)) = (self.embedder.clone(), self.reranker.clone()) else { return Ok(vec![]) };
        self.beside = true;
        let hits = self.read_whole(nss, whole, keep, rules, k, (&*e, &r));
        self.beside = false;
        hits
    }

    /// `recall_long` with both models: the memories that share the most words
    /// with the prompt, each read by the reranker beside the pieces of the
    /// prompt closest to it, and judged by all of it together (`HEARD`).
    fn read_whole(
        &mut self,
        nss: &[&str],
        whole: &str,
        keep: impl Fn(&Memory) -> bool,
        rules: impl FnOnce(&mut Self) -> Result<Vec<Hit>>,
        k: usize,
        (embedder, reranker): (&dyn Embedder, &Reranker),
    ) -> Result<Vec<Hit>> {
        let words = self.bm25(nss, whole)?;
        let shared = Self::shared(whole);
        // What the store gives this prompt anyway: the memories after the best.
        let behind = if words.len() > HEARD_BEHIND.start { HEARD_BEHIND } else { 1..HEARD_BEHIND.end };
        let behind: Vec<f32> = words.iter().take(behind.end).skip(behind.start).map(|w| w.1).collect();
        let usual = behind.iter().sum::<f32>() / behind.len().max(1) as f32;
        let plain: Vec<String> = text::words(whole)
            .into_iter()
            .filter(|(w, _)| !w.contains('_') && !w.chars().any(|c| c.is_ascii_digit()))
            .map(|(_, stem)| stem)
            .collect();
        let of = (text::words(whole).len().max(1) as f32).sqrt();
        let near: Vec<(Memory, f32)> = words
            .iter()
            .filter_map(|(id, b)| Some((self.doc(*id)?.mem.clone(), *b)))
            .filter(|(m, _)| crate::stack::asks::fits(whole, m))
            .take(HEARD)
            .filter(|(m, _)| keep(m))
            .collect();
        let texts: Vec<String> = near
            .iter()
            .map(|(m, _)| {
                if m.text.len() <= HEARD_PART {
                    return m.text.clone();
                }
                let gist = self.gist(nss, whole, &m.text, HEARD_PART);
                if gist.is_empty() { m.text.chars().take(HEARD_PART).collect() } else { gist }
            })
            .collect();
        let pieces = pieces(whole);
        let asked = embedder.embed(&pieces.iter().map(|p| p.to_string()).collect::<Vec<_>>());
        let (mut pairs, mut from) = (Vec::new(), Vec::new());
        for (n, v) in embedder.embed(&texts).iter().enumerate() {
            let mut by: Vec<(f32, usize)> =
                asked.iter().enumerate().map(|(i, a)| (embed::dot(a, v), i)).collect();
            by.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            for (_, i) in by.into_iter().take(HEARD_PIECES) {
                pairs.push((pieces[i], texts[n].as_str()));
                from.push(n);
            }
        }
        let mut read = vec![NOT_READ; near.len()];
        for (n, rr) in from.into_iter().zip(reranker.score_pairs(&pairs)?) {
            read[n] = read[n].max(rr);
        }
        let memories = nss.iter().map(|ns| self.live(ns)).sum::<usize>();
        let mut found: Vec<Hit> = Vec::new();
        for ((m, bm25), read) in near.into_iter().zip(read) {
            let own: HashSet<String> = text::terms(&m.text).into_iter().collect();
            let same = plain.iter().filter(|w| own.contains(*w)).count() as f32 / of;
            let score = heard(same, shared(bm25 - usual), read, m.text.len() > SHORT, memories);
            found.push(Hit { memory: m, score });
        }
        found.sort_by(|a, b| b.score.total_cmp(&a.score));
        if self.beside {
            found.retain(|h| h.score >= RULE_BESIDE);
        }
        let speaks = self.beside || found.first().is_some_and(|h| h.score >= 0.0);
        let mut hits: Vec<Hit> = Vec::new();
        if speaks {
            hits.extend(found.into_iter().take(k));
        } else {
            found.iter().take(k).for_each(|h| self.trace.put(h.memory.id, Why::Check));
        }
        let t = if speaks { CLAUSE_LONG } else { CLAUSE_ALONE }.max(self.threshold());
        let more = if hits.len() < k { rules(self)? } else { vec![] };
        for h in more.into_iter().filter(|h| h.score >= t && h.memory.text.len() <= SHORT) {
            if hits.len() < k && hits.iter().all(|x| x.memory.id != h.memory.id) {
                hits.push(h);
            }
        }
        Ok(hits)
    }

    /// Up to `k` memories that answer `query`, or none when nothing clears
    /// the abstention threshold.
    pub fn recall(&mut self, nss: &[&str], query: &str, k: usize) -> Result<Vec<Hit>> {
        self.recall_as(nss, query, k, Spread::Close)
    }

    fn recall_as(&mut self, nss: &[&str], query: &str, k: usize, spread: Spread) -> Result<Vec<Hit>> {
        let clock = self.params.clock.unwrap_or_else(now);
        if let Some((window, rest)) = when::parse(query, clock).filter(|_| self.params.time_aware)
            && is_generic(&rest)
        {
            return self.recall_window(nss, &rest, window, k);
        }
        // A topic plus a time: the topic decides whether to answer (a hard
        // window loses answers that were said earlier than the question
        // implies; see benchmarks.md), and the window and events reorder.
        let (cands, hints) = self.search(nss, query)?;
        self.matches(nss, query, cands, &hints, k, spread)
    }

    /// What of `cands` answers `query`: the rest of `recall_as`, after its
    /// search.
    fn matches(
        &self,
        nss: &[&str],
        query: &str,
        cands: Vec<Candidate>,
        hints: &TimeHints,
        k: usize,
        spread: Spread,
    ) -> Result<Vec<Hit>> {
        // A question about what holds now puts the memory that says so first.
        let now = self.params.current_first
            && hints.window.is_none()
            && hints.events.is_empty()
            && !change::asks_past(query);
        let q = if now { change::query_stems(query, nss) } else { HashSet::new() };
        let mut hits = self.select(cands, hints, k, spread, now.then_some(&q))?;
        if let Some(w) = hints.window {
            hits.sort_by_key(|h| !w.contains(h.memory.created_at));
        }
        // "Which came first?": oldest first, so the order reads off the dates.
        if !hints.events.is_empty() {
            hits.sort_by_key(|h| h.memory.created_at);
        }
        // Facts read from manifests answer only what asks about them; what
        // came along behind one that goes must clear the threshold itself.
        let n = hits.len();
        hits.retain(|h| {
            let fits = crate::stack::asks::fits(query, &h.memory);
            if !fits {
                self.trace.put(h.memory.id, Why::Fact);
            }
            fits
        });
        if hits.len() < n {
            let t = self.threshold();
            hits.iter().filter(|h| h.score < t).for_each(|h| self.trace.unmatched(h.memory.id));
            hits.retain(|h| h.score >= t);
        }
        Ok(hits)
    }

    /// A question only about time ("what did we decide last week?"): what was
    /// saved in `window`, best matches first.
    fn recall_window(
        &mut self,
        nss: &[&str],
        rest: &str,
        window: when::Window,
        k: usize,
    ) -> Result<Vec<Hit>> {
        for ns in nss {
            self.index(ns)?;
        }
        let hidden = self.hidden()?;
        let in_window: Vec<i64> = nss
            .iter()
            .filter_map(|ns| self.indexes.get(*ns))
            .flat_map(|idx| idx.docs.iter())
            .filter(|d| d.alive && window.contains(d.mem.created_at) && !hidden.contains(&d.mem.id))
            .map(|d| d.mem.id)
            .collect();
        self.trace.window();
        in_window.iter().for_each(|&id| self.trace.put(id, Why::Outranked));
        if in_window.is_empty() {
            return Ok(vec![]);
        }
        let mut cands: Vec<Candidate> = if rest.trim().is_empty() {
            vec![]
        } else {
            self.candidates_where(nss, rest, |m| window.contains(m.created_at))?
        };
        // Memories in the window that the search did not rank come last, newest first.
        let ranked: Vec<i64> = cands.iter().map(|c| c.id).collect();
        let mut rest_ids: Vec<i64> = in_window.into_iter().filter(|id| !ranked.contains(id)).collect();
        rest_ids.sort_unstable_by(|a, b| b.cmp(a));
        let p = self.params;
        let scorer = self.scorer();
        cands.sort_by(|a, b| score_as(&p, scorer, b).total_cmp(&score_as(&p, scorer, a)));
        let hits = cands
            .iter()
            .map(|c| (score_as(&p, scorer, c), c.id))
            .chain(rest_ids.into_iter().map(|id| (f32::NEG_INFINITY, id)))
            .take(k)
            .filter_map(|(score, id)| self.doc(id).map(|d| Hit { memory: d.mem.clone(), score }))
            .collect();
        Ok(hits)
    }

    /// Threshold, `spread` and k over scored candidates; newer near-duplicates
    /// first.
    fn select(
        &self,
        cands: Vec<Candidate>,
        hints: &TimeHints,
        k: usize,
        spread: Spread,
        now: Option<&HashSet<String>>,
    ) -> Result<Vec<Hit>> {
        let p = self.params;
        let scorer = self.scorer();
        let ranked = ranked_with(&p, scorer, hints, &cands);
        // Candidates a newer statement of the reply's facts may come from:
        // those the scorer read in full, best first.
        let pool: Vec<i64> = ranked
            .iter()
            .filter(|_| now.is_some())
            .filter(|(s, c)| {
                s.is_finite() && (scorer != Scorer::Rerank || c.rr.is_some() || c.need().is_some())
            })
            .filter(|(_, c)| related(&p, scorer, c))
            .map(|(_, c)| c.id)
            .collect();
        let Some(&(top, _)) = ranked.first() else {
            return Ok(vec![]);
        };
        let silent = abstains(&p, scorer, &ranked);
        let floor = if spread == Spread::Close { top - margin_for(&p, scorer) } else { f32::NEG_INFINITY };
        if self.trace.on() {
            // Those that are returned are noted as shown later, over this.
            let (t, why) = (self.threshold(), if silent { Why::Check } else { Why::Outranked });
            for (_, c) in ranked.iter().filter(|(s, c)| {
                score_as(&p, scorer, c) >= t || !silent && spread == Spread::Close && *s >= floor
            }) {
                self.trace.put(c.id, why);
            }
        }
        if silent {
            return Ok(vec![]);
        }
        let about = |c: &Candidate| {
            spread != Spread::Related || related(&p, scorer, c) || hints.events.contains(&c.id)
        };
        let mut docs: Vec<(f32, &Doc)> = ranked
            .into_iter()
            .enumerate()
            // The threshold decides whether to answer at all; once it is met,
            // runners-up come along as `spread` says.
            .take_while(|(_, (s, _))| *s >= floor)
            .filter(|(i, (_, c))| *i == 0 || about(c))
            .take(k)
            .filter_map(|(_, (score, c))| self.doc(c.id).map(|d| (score, d)))
            .collect();
        // Two results saying nearly the same thing are most likely an old and
        // a new version of one fact: put the newer first.
        for i in 0..docs.len() {
            let newer = (i + 1..docs.len())
                .filter(|&j| {
                    let (a, b) = (self.emb(docs[i].1.mem.id), self.emb(docs[j].1.mem.id));
                    !a.is_empty() && a.len() == b.len() && embed::dot(a, b) >= NEAR_DUPLICATE
                })
                .max_by_key(|&j| docs[j].1.mem.id);
            if let Some(j) = newer.filter(|&j| docs[j].1.mem.id > docs[i].1.mem.id) {
                let d = docs.remove(j);
                docs.insert(i, d);
            }
        }
        if let Some(q) = now {
            self.current_first(&mut docs, &pool, k, q);
        }
        Ok(docs.into_iter().map(|(score, d)| Hit { memory: d.mem.clone(), score }).collect())
    }

    /// For a question about what holds now: a memory the reply shows that a
    /// change has made old ("staging used to run on Heroku", or "staging runs
    /// on Heroku" beside "we moved staging from Heroku to Fly.io") gives its
    /// place to the change, brought in from `pool` if the reply lacked it;
    /// one that speaks only of the past goes below a memory on its subject
    /// that doesn't, if it is the next one. A memory brought up takes the
    /// place and the score of the one it goes before, so a reply that
    /// chooses by score (`mcp::pick`) keeps it. Failing those, a later note
    /// naming another tool of the kind the question asks about, in the same
    /// words (`change::restates`: "CI runs on GitHub Actions since June"
    /// after "CI runs on Jenkins"), goes before it if the reply shows it
    /// within `k`, keeping its own score, so the reply shows the same
    /// memories. Nothing else moves. `query` is the question's stems for
    /// `restates`.
    fn current_first<'a>(
        &'a self,
        docs: &mut Vec<(f32, &'a Doc)>,
        pool: &[i64],
        k: usize,
        query: &HashSet<String>,
    ) {
        let mut facts: HashMap<i64, change::Facts> = HashMap::new();
        for d in docs.iter().map(|d| d.1).chain(pool.iter().filter_map(|id| self.doc(*id))) {
            facts.entry(d.mem.id).or_insert_with(|| self.facts(&d.mem));
        }
        // Only a memory that states a change can make one in the pool old.
        let changes: Vec<i64> = pool.iter().copied().filter(|id| facts[id].is_change()).collect();
        let mut moved: HashSet<i64> = HashSet::new();
        let mut i = 0;
        while i < docs.len() {
            let old = &facts[&docs[i].1.mem.id];
            let free = |id: i64| !moved.contains(&id) && !docs[..i].iter().any(|d| d.1.mem.id == id);
            // A change away from a value the memory holds comes from anywhere
            // in the pool; anything weaker only swaps with the next memory.
            let strong = changes.iter().copied().find(|id| free(*id) && change::replaces(old, &facts[id]));
            let weak = || {
                docs.get(i + 1)
                    .map(|d| d.1.mem.id)
                    .filter(|id| !moved.contains(id) && change::past_beside(old, &facts[id]))
            };
            // A later note giving another tool of the kind, with no change
            // words: only one the reply already shows.
            let restated = || {
                docs[i + 1..]
                    .iter()
                    .map(|d| d.1.mem.id)
                    .find(|id| free(*id) && change::restates(old, &facts[id], query))
            };
            if let Some(id) = strong.or_else(weak) {
                let score = docs[i].0;
                match docs.iter().position(|x| x.1.mem.id == id) {
                    // Scores move with the places, so a reply choosing by
                    // score keeps the memory brought up.
                    Some(j) => {
                        let scores: Vec<f32> = docs[i..=j].iter().map(|d| d.0).collect();
                        let d = docs.remove(j);
                        docs.insert(i, d);
                        for (x, s) in docs[i..=j].iter_mut().zip(scores) {
                            x.0 = s;
                        }
                    }
                    None => match self.doc(id) {
                        Some(d) => docs.insert(i, (score, d)),
                        None => break,
                    },
                }
                moved.insert(id);
            } else if let Some(id) = restated() {
                // Only the restatement moves, and every memory keeps its own
                // score: a reply choosing by score (`mcp::pick`) shows the
                // same memories as before, in this order, and one cut at `k`
                // too (it comes from within the first `k`).
                if let Some(j) = docs.iter().position(|x| x.1.mem.id == id).filter(|&j| j < k) {
                    let d = docs.remove(j);
                    docs.insert(i, d);
                    moved.insert(id);
                }
            }
            i += 1;
        }
        docs.truncate(k);
    }

    pub fn remember(
        &mut self,
        ns: &str,
        text_in: &str,
        key: Option<&str>,
        tags: &[String],
        replaces: Option<i64>,
    ) -> Result<RememberOutcome> {
        self.remember_until(ns, text_in, key, tags, replaces, &Expiry::never())
    }

    /// `remember`, recalled only until `expiry`. Saying again what is stored
    /// keeps one copy, with the wider of the two expiries. An expiring
    /// memory never replaces a permanent one, by key or by `replaces`.
    pub fn remember_until(
        &mut self,
        ns: &str,
        text_in: &str,
        key: Option<&str>,
        tags: &[String],
        replaces: Option<i64>,
        expiry: &Expiry,
    ) -> Result<RememberOutcome> {
        // What takes a note's place takes its key, unless it brings one.
        let had = match (key, replaces) {
            (None, Some(r)) => self.key_to_keep(ns, r, text_in)?,
            _ => None,
        };
        let key = key.or(had.as_deref());
        let item =
            NewMemory { ns, text: text_in, key, tags, replaces, created_at: None, expiry: expiry.clone() };
        if off_record::strip_closed(&visible::text(text_in)).trim().is_empty() {
            bail!("memory text is empty");
        }
        let (mut prepared, known) = self.prepare(std::slice::from_ref(&item));
        let p = prepared.pop().expect("one per item");
        let o = self.write(&indexes_for(std::slice::from_ref(&item)), |e| e.save(&item, p, &known))?;
        if o.duplicate_of.is_none() {
            self.record_code(ns, o.id);
            // A save does not wait for its vector: the server's own thread
            // makes it, or the next recall if that comes first.
            if let Some(tx) = &self.encode {
                let _ = tx.send(());
            }
        }
        Ok(o)
    }

    /// Which of `nss` holds live note `id` (not a playbook).
    pub fn note_in(&self, nss: &[String], id: i64) -> Option<String> {
        let q = "SELECT namespace, key, text FROM memories WHERE id = ?1 AND superseded_by IS NULL";
        let row = |r: &rusqlite::Row| Ok((r.get(0)?, r.get(1)?, r.get(2)?));
        let (ns, key, text): (String, Option<String>, String) = self.conn.query_row(q, [id], row).ok()?;
        (nss.contains(&ns) && !playbook::is(key.as_deref(), &text) && !self.anothers(id)).then_some(ns)
    }

    /// The text of memory `id`, live or not.
    pub fn stored_text(&self, id: i64) -> Option<String> {
        if self.anothers(id) {
            return None;
        }
        self.conn.query_row("SELECT text FROM memories WHERE id = ?1", [id], |r| r.get(0)).ok()
    }

    /// The key of live note `id` of `ns`, for `text` that replaces it. Not a
    /// playbook's, which goes with its steps, nor a stack fact's, which is the
    /// manifests' to write.
    fn key_to_keep(&self, ns: &str, id: i64, text: &str) -> Result<Option<String>> {
        let q = "SELECT key FROM memories WHERE id = ?1 AND namespace = ?2 AND superseded_by IS NULL";
        let key: Option<String> =
            self.conn.prepare_cached(q)?.query_row(params![id, ns], |r| r.get(0)).optional()?.flatten();
        Ok(key.filter(|k| !stack::is_fact(Some(k)) && !playbook::is(Some(k), text)))
    }

    /// `supersede` of `old` by the note just saved to take its place, which
    /// takes the key too, as one saved by `remember` in its place does.
    pub(crate) fn supersede_keyed(&mut self, ns: &str, old: i64, new: i64) -> Result<bool> {
        let q = "SELECT text FROM memories WHERE id = ?1 AND namespace = ?2 AND key IS NULL";
        let text: Option<String> =
            self.conn.prepare_cached(q)?.query_row(params![new, ns], |r| r.get(0)).optional()?;
        let key = match text {
            Some(t) => self.key_to_keep(ns, old, &t)?,
            None => None,
        };
        if !self.supersede(ns, old, new)? {
            return Ok(false);
        }
        let Some(key) = key else { return Ok(true) };
        self.conn.execute("UPDATE memories SET key = ?1 WHERE id = ?2", params![key, new])?;
        // One value per key: what stood under one that only held for a while.
        let q = "SELECT id FROM memories WHERE namespace = ?1 AND key = ?2 AND +superseded_by IS NULL AND id != ?3";
        let others: Vec<i64> = (self.conn.prepare_cached(q)?)
            .query_map(params![ns, key, new], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        for other in others {
            self.supersede(ns, other, new)?;
        }
        self.indexes.clear();
        Ok(true)
    }

    /// `remember_until`, in place of a note of another namespace.
    pub fn remember_over(
        &mut self,
        ns: &str,
        text: &str,
        key: Option<&str>,
        tags: &[String],
        (of, old): (&str, i64),
        expiry: &Expiry,
    ) -> Result<RememberOutcome> {
        if !expiry.is_never() && self.expiry_of(old)?.is_never() {
            bail!("memory #{old} is permanent; an expiring memory cannot replace it");
        }
        let mut o = self.remember_until(ns, text, key, tags, None, expiry)?;
        if self.supersede(of, old, o.id)? {
            o.superseded.push(old);
            if o.duplicate_of.is_none() && of == ns {
                crate::team::born(&self.conn, o.id, &[old])?;
            }
        }
        o.similar.retain(|s| s.0 != old);
        Ok(o)
    }

    /// The older note nearest to what memory `id` says and to its cues, the
    /// questions it answers: it may say what `id` makes out of date. Not one
    /// saved within the hour, whose id the agent has just been given.
    pub fn nearest_before(
        &mut self,
        nss: &[&str],
        text: &str,
        cues: Vec<String>,
        id: i64,
        fits: impl Fn(&str) -> bool,
    ) -> Result<Option<(i64, String, f32)>> {
        let was = std::mem::replace(&mut self.also, cues);
        let found = self.recall_asked(nss, text, 10, false);
        self.also = was;
        let (hits, close) = found?;
        let since = self.clock() - 3600;
        Ok(hits
            .into_iter()
            .chain(close.hits)
            .find(|h| {
                let m = &h.memory;
                m.id < id && m.created_at < since && !crate::stack::is_fact(m.key.as_deref()) && fits(&m.text)
            })
            .map(|h| (h.memory.id, h.memory.text, h.score)))
    }

    /// The best match for `text`, which memory `id` says already, among those saved
    /// after that one and worded like it: the user may have gone back to the older.
    /// Not one that ends: it holds beside a lasting one, not in its place.
    pub fn saved_since(&mut self, ns: &str, text: &str, id: i64) -> Result<Option<Memory>> {
        let (hits, close) = self.recall_asked(&[ns], text, 10, false)?;
        let ending = self.expiring_ids()?;
        Ok(hits.into_iter().chain(close.hits).map(|h| h.memory).find(|m| {
            m.id > id
                && !ending.contains(&m.id)
                && !crate::stack::is_fact(m.key.as_deref())
                && crate::past::worded_alike(&m.text, text)
        }))
    }

    /// `f` in one write transaction (the one that is open, if any), so that
    /// no other process writes between what it reads and what it saves; on
    /// an error, nothing it wrote stays. `names`: the indexes it needs.
    pub fn write<T>(&mut self, names: &[String], f: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        if !self.conn.is_autocommit() {
            return f(self);
        }
        // Loading or catching up can take long: done before taking the write
        // lock, so that little is left to catch up with under it.
        self.catch_up(names)?;
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        let before = self.conn.total_changes();
        // Not even a panic may leave the lock taken: a server lives on.
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(self)));
        let keep = matches!(r, Ok(Ok(_)));
        if !keep && self.conn.total_changes() != before {
            // The indexes may have what is undone here.
            self.indexes.clear();
        }
        self.end_write(keep)?;
        let gone = self.to_scrub.take();
        if keep && !gone.is_empty() {
            self.scrub(gone.iter().map(String::as_str))?;
        }
        self.settle();
        r.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    }

    /// A write transaction, unless one is open.
    fn begin(&self) -> Result<Option<rusqlite::Transaction<'_>>> {
        let kind = rusqlite::TransactionBehavior::Immediate;
        let free = self.conn.is_autocommit();
        Ok(free.then(|| rusqlite::Transaction::new_unchecked(&self.conn, kind)).transpose()?)
    }

    fn catch_up(&mut self, names: &[String]) -> Result<()> {
        names.iter().try_for_each(|n| self.index(n).map(|_| ()))
    }

    fn run(&self, sql: &str) -> Result<()> {
        self.conn.prepare_cached(sql)?.execute([])?;
        Ok(())
    }

    /// Commit the open write transaction, or undo it.
    fn end_write(&mut self, keep: bool) -> Result<()> {
        let r = self.conn.execute_batch(if keep { "COMMIT" } else { "ROLLBACK" });
        if keep && r.is_err() {
            // The indexes have what is undone here.
            self.indexes.clear();
            let _ = self.conn.execute_batch("ROLLBACK");
        }
        // SQLite may have rolled back by itself after a failed write.
        if keep { Ok(r?) } else { Ok(()) }
    }

    /// Record what memory `id` of `ns` says about the code (see `stale`).
    /// Best effort: a memory is saved even if this can't be.
    fn record_code(&self, ns: &str, id: i64) {
        if let Some(repo) = self.code.as_ref().filter(|r| r.ns == ns)
            && let Some(d) = [ns, &format!("{ns}{PLAYBOOKS}")]
                .iter()
                .find_map(|n| self.indexes.get(*n).and_then(|idx| idx.get(id)))
        {
            let _ = stale::record(&self.conn, id, &d.mem.text, repo);
        }
    }

    /// `remember` each of `items` in turn, with the same outcome as one call
    /// each, but faster: texts are embedded together, the semantic neighbours
    /// of a namespace's new memories are found in one pass over its vectors,
    /// and rows are written in a few transactions (each held for a fraction
    /// of a second, so other processes still get to write) instead of one
    /// per memory. On an error, what was saved before it stays saved.
    pub fn remember_many(&mut self, items: &[NewMemory]) -> Result<Vec<RememberOutcome>> {
        let (prepared, known) = self.prepare(items);
        let mut prepared: Vec<Prepared> = prepared;
        if self.embedder.is_some() {
            let mut nss: Vec<&str> = items.iter().map(|i| i.ns).collect();
            nss.sort_unstable();
            nss.dedup();
            let min = self.near_min;
            for ns in nss {
                let idx = self.index(ns)?;
                if (idx.alive as usize) < min {
                    continue;
                }
                let which: Vec<usize> = (0..items.len())
                    .filter(|&i| {
                        items[i].ns == ns
                            && prepared[i].q.emb.len() == idx.dim
                            && !playbook::is(items[i].key.map(str::trim), &prepared[i].text)
                    })
                    .collect();
                let qs: Vec<&[f32]> = which.iter().map(|&i| prepared[i].q.emb.as_slice()).collect();
                let near = nearest_batch(idx, &qs, SIMILAR_PER_SIDE);
                for (i, n) in which.into_iter().zip(near) {
                    prepared[i].near = Some(n);
                }
            }
        }
        let mut out = Vec::with_capacity(items.len());
        let names = indexes_for(items);
        let mut open: Option<std::time::Instant> = None;
        let mut failed = None;
        for (item, p) in items.iter().zip(prepared) {
            if p.text.is_empty() {
                failed = Some(anyhow::anyhow!("memory text is empty"));
                break;
            }
            if open.is_none() {
                let begin = self.catch_up(&names);
                if let Err(e) = begin.and_then(|()| Ok(self.conn.execute_batch("BEGIN IMMEDIATE")?)) {
                    failed = Some(e);
                    break;
                }
                open = Some(std::time::Instant::now());
            }
            // A failed save leaves nothing of itself in what is committed.
            let saved = self
                .run("SAVEPOINT item")
                .and_then(|()| self.save(item, p, &known))
                .and_then(|o| self.run("RELEASE item").map(|()| o));
            match saved {
                Ok(o) => {
                    if o.duplicate_of.is_none() {
                        self.record_code(item.ns, o.id);
                    }
                    out.push(o);
                }
                // Left out, and said so in its outcome: the others are saved.
                Err(e) if e.is::<crate::never::Refused>() => {
                    let _ = self.conn.execute_batch("ROLLBACK TO item; RELEASE item");
                    out.push(RememberOutcome { refused: true, ..Default::default() });
                }
                Err(e) => {
                    let _ = self.conn.execute_batch("ROLLBACK TO item; RELEASE item");
                    failed = Some(e);
                    break;
                }
            }
            if open.is_some_and(|t| t.elapsed() >= BULK_HOLD) {
                self.end_write(true)?;
                open = None;
            }
        }
        let ended = if open.is_some() { self.end_write(true) } else { Ok(()) };
        self.settle();
        match failed {
            Some(e) => Err(e),
            None => ended.map(|()| out),
        }
    }

    /// Write the index snapshot of `ns` now if it is large enough to have
    /// one, so that the next process loads it instead of catching up with a
    /// bulk import (or rebuilding).
    pub fn save_snapshot(&mut self, ns: &str) -> Result<()> {
        // Loaded before a deletion, it may not be written: read it again.
        if self.indexes.get(ns).is_some_and(|i| i.gone != gone_of(&self.conn, ns)) {
            self.indexes.remove(ns);
        }
        let idx = self.index(ns)?;
        if (idx.alive as usize) >= self.snapshot_min {
            let idx = self.indexes.remove(ns).expect("loaded above");
            self.write_snapshot(ns, &idx);
            self.indexes.insert(ns.to_string(), idx);
        }
        Ok(())
    }

    /// What `remember` works out from each text alone: the masked text, its
    /// vectors and words. Vectors are computed in one batch per kind, and a
    /// word that a loaded index already has a vector for keeps that one (the
    /// same model computed it from the same word).
    fn prepare(&self, items: &[NewMemory]) -> (Vec<Prepared>, WordVecs) {
        let glossary = self.params.glossary;
        let mut out: Vec<Prepared> = items
            .iter()
            .map(|it| {
                // Never store a credential, in any field.
                // Nor what the user marked private.
                let it_text = visible::text(it.text);
                let said = off_record::strip_closed(&it_text);
                let key = it.key.map(visible::text);
                let key = key.as_deref().map(off_record::strip_closed);
                let key = key.as_deref().map(str::trim).filter(|k| !k.is_empty());
                let mut tags: Vec<String> = it.tags.iter().map(|t| visible::text(t).into_owned()).collect();
                for t in &mut tags {
                    off_record::scrub_closed(t);
                }
                tags.retain(|t| !t.is_empty());
                let secrets::Clean { text, key, mut tags, kinds: redacted } =
                    secrets::redact_memory(said.trim(), key, &tags);
                // Whoever saves by hand was told before (`limits::refuse`).
                let short = key.as_deref().map(|k| self.key_kept(it.ns, k));
                let cut = crate::limits::tags(&mut tags) | (short != key);
                let key = short;
                let search = searched(&text, key.as_deref()).into_owned();
                let indexed = self.index_text(&search);
                let sig = text::words(&indexed).into_iter().map(|(_, stem)| stem).collect();
                let words = text::words(&search);
                let named = names(&search);
                let named = words.iter().map(|(w, _)| named.contains(w)).collect();
                Prepared {
                    q: Query {
                        words,
                        emb: vec![],
                        wvecs: vec![],
                        named,
                        asked: None,
                        qualified: None,
                        cues: false,
                        lang: None,
                    },
                    text,
                    search,
                    key,
                    tags,
                    redacted,
                    cut,
                    indexed,
                    stored_emb: vec![],
                    sig,
                    near: None,
                }
            })
            .collect();
        let mut known = WordVecs::new();
        let Some(e) = &self.embedder else { return (out, known) };
        // Sentences: each text, and its indexed text where that differs.
        let mut sentences: Vec<String> = Vec::new();
        for p in &out {
            sentences.push(p.search.clone());
            if p.indexed != p.search {
                sentences.push(p.indexed.clone());
            }
        }
        let mut vecs = e.embed(&sentences).into_iter();
        for p in &mut out {
            p.q.emb = vecs.next().unwrap_or_default();
            p.stored_emb =
                if p.indexed != p.search { vecs.next().unwrap_or_default() } else { p.q.emb.clone() };
        }
        // Words: those of each text (the query side) and those the index
        // will hold for it (the indexed text and key).
        let mut words: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for p in &out {
            let held = text::tokens(&indexed_text(&p.text, p.key.as_deref(), glossary));
            for w in p.q.words.iter().map(|(w, _)| w).chain(held.iter().map(|(w, _)| w)) {
                if seen.insert(w.clone()) {
                    words.push(w.clone());
                }
            }
        }
        let mut missing: Vec<String> = Vec::new();
        for w in words {
            let have = self.indexes.values().find_map(|idx| idx.vocab.get(&w).and_then(|t| idx.wvec(t)));
            match have {
                Some(v) => {
                    known.insert(w, v.to_vec());
                }
                None => missing.push(w),
            }
        }
        if !missing.is_empty() {
            let vecs = word_vecs(e.as_ref(), &missing);
            known.extend(missing.into_iter().zip(vecs));
        }
        (out, known)
    }

    /// Save one prepared memory (see `remember`), inside a write transaction
    /// the caller holds: what it replaces is read from the index, which
    /// catches up here, and no other process writes before the row is in.
    fn save(&mut self, item: &NewMemory, p: Prepared, known: &WordVecs) -> Result<RememberOutcome> {
        if self.paused {
            bail!("the user paused saving; only they turn it on again, with hippo-mem resume");
        }
        let ns = item.ns;
        // The never-save list, for every way of saving.
        let names: Vec<&str> = std::iter::once(ns).chain(self.project.as_deref()).collect();
        let said = [p.text.as_str(), p.key.as_deref().unwrap_or(""), &p.tags.join(" ")];
        if crate::never::hit(&self.conn, &names, &said)? {
            return Err(crate::never::Refused.into());
        }
        let text_in = p.text.as_str();
        let (redacted, cut) = (p.redacted, p.cut);
        let key = p.key.as_deref();
        let model = self.embed_tag_for(key, text_in);
        // Its notes and its playbooks are separate indexes; a memory may
        // replace one of the other kind.
        let books = format!("{ns}{PLAYBOOKS}");
        let home = index_of(ns, key, text_in);
        let home = home.as_str();
        let other = if home == ns { books.as_str() } else { ns };
        let both = item.replaces.is_some() || key.is_some_and(|k| k.starts_with(playbook::PREFIX));
        if both {
            self.index(other)?;
        }
        let glossary_on = self.params.glossary;
        let stored_emb = p.stored_emb;
        let mut q = p.q;
        if self.embedder.is_some() {
            q.wvecs = q.words.iter().map(|(w, _)| known.get(w).cloned().unwrap_or_default()).collect();
        }
        let params = self.params;
        let scorer = if self.embedder.is_some() { Scorer::Hybrid } else { Scorer::Lexical };
        let expiry = &item.expiry;
        let hidden = self.hidden()?;
        let scoped = if expiry.is_never() { HashSet::new() } else { self.expiring_ids()? };
        let idx = self.index(home)?;

        // Exact restatement of a live memory (same key, same content words in
        // the same order, so "Alice reports to Bob" is not "Bob reports to
        // Alice"): keep one copy.
        let sig: Option<Vec<u32>> = p.sig.iter().map(|s| idx.vocab.get(s)).collect();
        // What replaces a note was written to change it: only the very same text
        // is "already known" then, not one that differs in spacing or a stop.
        let dup = idx
            .duplicate(key, text_in, sig.as_deref(), &hidden)
            .map(|i| &idx.docs[i].mem)
            .filter(|m| item.replaces.is_none() || m.text == text_in)
            .map(|m| m.id);
        if let Some(d) = dup {
            if self.source != source::IMPORT {
                crate::reread::said_here(&self.conn, d);
            }
            if self.expiry_of(d)?.widened_by(expiry) {
                self.set_expiry(d, expiry)?;
            }
            // Saying it again to retire an older note (`replaces`, as the
            // reply to the first save suggests) still retires that note.
            let mut superseded = Vec::new();
            if let Some(r) = item.replaces.filter(|&r| r != d) {
                let live =
                    [home, other].iter().any(|n| self.indexes.get(*n).is_some_and(|x| x.get(r).is_some()));
                if !live || self.anothers(r) {
                    return Err(self.not_live(ns, r));
                }
                if !expiry.is_never() && !scoped.contains(&r) {
                    bail!("memory #{r} is permanent; an expiring memory cannot replace it");
                }
                self.conn.execute("UPDATE memories SET superseded_by = ?1 WHERE id = ?2", params![d, r])?;
                self.unindex(ns, r);
                superseded.push(r);
            }
            return Ok(RememberOutcome {
                refused: false,
                id: d,
                duplicate_of: Some(d),
                superseded,
                redacted,
                cut,
                ..Default::default()
            });
        }
        let idx = self.indexes.get(home).expect("loaded above");
        let across = self.indexes.get(other).filter(|_| both);

        // An expiring memory only replaces other expiring ones.
        let replaceable = |id: i64| expiry.is_never() || scoped.contains(&id);
        let mut to_supersede: Vec<i64> = Vec::new();
        if let Some(k) = key {
            for idx in std::iter::once(idx).chain(across) {
                to_supersede
                    .extend(idx.live_keyed(k).map(|i| idx.docs[i].mem.id).filter(|&id| replaceable(id)));
            }
        }
        // A key under which another session has a note is free.
        to_supersede.retain(|&id| !self.anothers(id));
        if let Some(r) = item.replaces {
            if idx.get(r).is_none() && across.is_none_or(|x| x.get(r).is_none()) || self.anothers(r) {
                return Err(self.not_live(ns, r));
            }
            if !replaceable(r) {
                bail!("memory #{r} is permanent; an expiring memory cannot replace it");
            }
            if !to_supersede.contains(&r) {
                to_supersede.push(r);
            }
            // Saved without a key a moment ago, as the reply to that save
            // suggests: the keyed one takes its place too.
            if key.is_some()
                && let Some(twin) = idx.duplicate(None, text_in, sig.as_deref(), &hidden)
                && let id = idx.docs[twin].mem.id
                && idx.docs[twin].mem.text == text_in
                && replaceable(id)
                && !to_supersede.contains(&id)
            {
                to_supersede.push(id);
            }
        }

        let mut similar: Vec<(i64, String, f32)> =
            score_candidates(idx, &q, SIMILAR_PER_SIDE, p.near.as_ref())
                .into_iter()
                .filter(|c| !to_supersede.contains(&c.id) && !hidden.contains(&c.id))
                .map(|c| (c.id, score_as(&params, scorer, &c)))
                .filter(|(_, s)| *s >= params.similar)
                .take(2)
                .filter_map(|(id, s)| idx.get(id).map(|d| (id, d.mem.text.clone(), s)))
                .collect();
        // One with the same words is named, however it scores: both are stored.
        if key.is_none()
            && let Some(sig) = sig.as_deref()
            && let Some(m) =
                idx.same_words(sig, &hidden).map(|i| &idx.docs[i].mem).find(|m| !to_supersede.contains(&m.id))
        {
            similar.retain(|s| s.0 != m.id);
            similar.insert(0, (m.id, m.text.clone(), 1.0));
            similar.truncate(2);
        }

        let created_at = item.created_at.unwrap_or_else(now);
        let tags = self.rule_mark(p.tags, &to_supersede)?;
        let tags_s = tags.join(",");
        self.conn
            .prepare_cached(
                "INSERT INTO memories
                     (namespace, text, key, tags, created_at, embedding, model, source, expires_at, session)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )?
            .execute(params![
                ns,
                text_in,
                key,
                tags_s,
                created_at,
                model.as_ref().map(|_| embed::to_blob(&stored_emb)),
                model,
                self.source,
                expiry.at,
                expiry.session
            ])?;
        let id = self.conn.last_insert_rowid();
        let rev: i64 = self
            .conn
            .prepare_cached("SELECT rev FROM memories WHERE id = ?1")?
            .query_row([id], |r| r.get(0))?;
        let mut sup = self.conn.prepare_cached("UPDATE memories SET superseded_by = ?1 WHERE id = ?2")?;
        for old in &to_supersede {
            sup.execute(params![id, old])?;
        }
        drop(sup);
        if expiry.is_never() && ![source::IMPORT, crate::stack::SOURCE].contains(&self.source) {
            crate::team::born(&self.conn, id, &to_supersede)?;
        }

        let embedder = self.embedder.clone();
        for old in &to_supersede {
            self.unindex(ns, *old);
        }
        let idx = self.indexes.get_mut(home).expect("loaded above");
        let mem = Memory { id, text: text_in.to_string(), key: key.map(str::to_string), tags, created_at };
        idx.add(mem, rev, stored_emb, embedder.as_deref(), glossary_on, known);
        if !to_supersede.is_empty() {
            crate::confirmed::sync_quietly(self);
        }
        Ok(RememberOutcome {
            refused: false,
            id,
            duplicate_of: None,
            superseded: to_supersede,
            similar,
            redacted,
            cut,
        })
    }

    /// `tags` for a memory that replaces `old`: what takes the place of a rule
    /// the user confirmed, or said is none, is likely the same. It is proposed,
    /// not confirmed.
    fn rule_mark(&self, mut tags: Vec<String>, old: &[i64]) -> Result<Vec<String>> {
        if old.is_empty() || tags.iter().any(|t| rules::marks(t).is_some()) {
            return Ok(tags);
        }
        let mine = crate::confirmed::ids(&self.conn)?;
        for id in old {
            let q = "SELECT tags FROM memories WHERE id = ?1";
            let was: String = self.conn.prepare_cached(q)?.query_row([id], |r| r.get(0))?;
            let none = split_tags(&was).iter().any(|t| rules::marks(t) == Some(false));
            if none || mine.contains(id) {
                tags.push(if none { rules::NOT } else { rules::TAG }.into());
                break;
            }
        }
        Ok(tags)
    }

    /// Mark live memories as rules, or as none (`rules`); with `over` also
    /// those marked otherwise. How many there were.
    pub fn mark_rules(&mut self, ids: &[i64], yes: bool, over: bool) -> Result<usize> {
        if self.paused {
            bail!("the user paused saving; only they turn it on again, with hippo-mem resume");
        }
        let mut n = 0;
        for id in ids {
            let q = "SELECT tags FROM memories WHERE id = ?1 AND superseded_by IS NULL";
            let was: Option<String> =
                self.conn.prepare_cached(q)?.query_row([id], |r| r.get(0)).optional()?;
            let Some(tags) = was.map(|t| split_tags(&t)) else { continue };
            n += 1;
            if over || !tags.iter().any(|t| rules::marks(t).is_some()) {
                let tags = rules::marked(&tags, yes).join(",");
                self.conn
                    .prepare_cached("UPDATE memories SET tags = ?1 WHERE id = ?2")?
                    .execute(params![tags, id])?;
            }
        }
        Ok(n)
    }

    /// The live memories of `ns` that may be rules, newest first: the `recent`
    /// newest, and any older one that is marked or that the user put right.
    pub fn rule_rows(&self, ns: &str, recent: usize) -> Result<Vec<rules::Row>> {
        let read = |more: &str, below: i64, limit: usize| -> Result<Vec<rules::Row>> {
            let sql = format!(
                "SELECT id, text, key, tags, created_at, source, model, embedding FROM memories
                 WHERE namespace = ?1 AND superseded_by IS NULL AND id < ?4 AND {} {more}
                 ORDER BY id DESC LIMIT ?5",
                self.visible(2, 3)?
            );
            let mut s = self.conn.prepare_cached(&sql)?;
            let v = s.query_map(params![ns, self.clock(), self.session, below, limit as i64], |r| {
                let m = Memory {
                    id: r.get(0)?,
                    text: r.get(1)?,
                    key: r.get(2)?,
                    tags: split_tags(&r.get::<_, String>(3)?),
                    created_at: r.get(4)?,
                };
                let (model, blob): (Option<String>, Option<Vec<u8>>) = (r.get(6)?, r.get(7)?);
                let vector = model.zip(blob.map(|b| embed::from_blob(&b)));
                Ok(rules::Row { m, source: r.get(5)?, vector })
            })?;
            Ok(v.collect::<rusqlite::Result<_>>()?)
        };
        let mut v = read("", i64::MAX, recent)?;
        if v.len() == recent {
            let last = v.last().map_or(0, |r| r.m.id);
            let read_so = if crate::review::has(&self.conn)? {
                "OR id IN (SELECT id FROM rule_reviews WHERE rule)"
            } else {
                ""
            };
            v.extend(read(
                &format!("AND (source = 'corrected' OR tags LIKE '%rule%' {read_so})"),
                last,
                recent,
            )?);
        }
        Ok(v)
    }

    /// The live memories of `ns` among `ids`, as this session may see them.
    pub fn by_ids(&self, ns: &str, ids: &HashSet<i64>) -> Result<Vec<Memory>> {
        let list = ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
        let sql = format!(
            "SELECT id, text, key, tags, created_at FROM memories
             WHERE namespace = ?1 AND superseded_by IS NULL AND {} AND id IN ({list})",
            self.visible(2, 3)?
        );
        self.select_memories(&sql, params![ns, self.clock(), self.session])
    }

    /// Give memories (by id) their cues, `cues::clean`ed, in place of those
    /// they had. An empty list changes nothing, so saving a memory again
    /// without cues keeps them. A memory with a masked secret gets none: a
    /// cue could repeat the value with nothing around it that gives it away
    /// (`RememberOutcome::cues` for one in its key or tags).
    pub fn set_cues(&mut self, rows: &[(i64, Vec<String>)]) -> Result<()> {
        let rows: Vec<(i64, String)> = rows
            .iter()
            .filter_map(|(id, c)| {
                let mut c = cues::clean(c);
                c.retain(|cue| !crate::never::on_memory(self, *id, cue).unwrap_or(true));
                Some((*id, cues::store(&c)?))
            })
            .collect();
        if rows.is_empty() {
            return Ok(());
        }
        let mut done: Vec<(i64, String, i64, String)> = Vec::new();
        let tx = self.begin()?;
        for (id, c) in rows {
            // `text = text` runs the change-tracking trigger, which does not
            // watch this column (see `REV_SCHEMA`).
            let n = self
                .conn
                .prepare_cached(
                    "UPDATE memories SET cues = ?1, text = text
                     WHERE id = ?2 AND cues IS NOT ?1 AND instr(text, ?3) = 0",
                )?
                .execute(params![c, id, secrets::MASK])?;
            if n > 0 {
                let (ns, rev) = self
                    .conn
                    .prepare_cached("SELECT namespace, rev FROM memories WHERE id = ?1")?
                    .query_row([id], |r| Ok((r.get(0)?, r.get(1)?)))?;
                done.push((id, ns, rev, c));
            }
        }
        tx.map_or(Ok(()), |tx| tx.commit())?;
        // They change what the encoders read.
        if let (false, Some(tx)) = (done.is_empty(), &self.encode) {
            let _ = tx.send(());
        }
        let (embedder, glossary) = (self.embedder.clone(), self.params.glossary);
        for (id, ns, rev, c) in done {
            // A playbook is in an index of its own.
            let books = format!("{ns}{PLAYBOOKS}");
            let home = if self.indexes.get(&ns).is_some_and(|x| x.pos(id).is_some()) { &ns } else { &books };
            let Some(idx) = self.indexes.get_mut(home) else { continue };
            let Some(i) = idx.pos(id) else { continue };
            let (mem, emb) = (idx.docs[i].mem.clone(), idx.emb(i).to_vec());
            let from = idx.docs.len();
            idx.insert(mem, rev, emb, glossary, Some(c));
            if let Some(e) = &embedder {
                idx.embed_words(e.as_ref(), from, &WordVecs::new());
            }
        }
        Ok(())
    }

    /// A memory's cues.
    pub fn cues_of(&self, id: i64) -> Result<Vec<String>> {
        let c: Option<Option<String>> = self
            .conn
            .prepare_cached("SELECT cues FROM memories WHERE id = ?1")?
            .query_row([id], |r| r.get(0))
            .optional()?;
        Ok(cues::load(c.flatten().as_deref()))
    }

    /// How long a write waits for another process to release the database
    /// before it fails (5 s when opened).
    pub fn wait_for_lock(&self, wait: std::time::Duration) -> Result<()> {
        busy::wait(&self.conn, wait)?;
        self.lock_wait.set(wait);
        Ok(())
    }

    /// `f`, which waits `busy::BRIEF` at most for another process that is
    /// writing: for what a search only writes down besides.
    pub fn briefly<T>(&self, f: impl FnOnce() -> T) -> T {
        let _restore = Brief::new(self);
        f()
    }

    /// Whether another process is writing, after waiting as long as a write
    /// would now.
    pub fn locked_still(&self) -> bool {
        self.conn.execute_batch("BEGIN IMMEDIATE; ROLLBACK").is_err()
    }

    /// `briefly`, for what changes the engine. Also what sets the wait again on
    /// the way (`scrub`) keeps to it.
    pub fn briefly_mut<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let e = Brief::new(self);
        f(&mut *e.0)
    }

    /// The database, for provenance checks (`stale`).
    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    /// Why memory `id` of `ns` can't be replaced: another agent may have
    /// just done so.
    pub fn not_live(&self, ns: &str, id: i64) -> anyhow::Error {
        match self.replaced_by(ns, id) {
            Some(n) => {
                anyhow::anyhow!("memory #{id} was replaced by #{n}: look at that one first, then use its id")
            }
            None => anyhow::anyhow!("memory #{id} not found in namespace '{ns}'"),
        }
    }

    /// The memory of `ns` that stands now for the replaced `id`.
    pub fn replaced_by(&self, ns: &str, id: i64) -> Option<i64> {
        if self.anothers(id) {
            return None;
        }
        let mut now = None;
        let next = "SELECT superseded_by FROM memories WHERE id = ?1 AND namespace = ?2";
        let by = |id: i64| -> Option<i64> { self.conn.query_row(next, params![id, ns], |r| r.get(0)).ok()? };
        for _ in 0..1000 {
            match by(now.unwrap_or(id)) {
                Some(n) if !self.anothers(n) => now = Some(n),
                _ => break,
            }
        }
        now
    }

    /// Take a memory of `ns` out of its loaded indexes.
    fn unindex(&mut self, ns: &str, id: i64) {
        for name in [ns, &format!("{ns}{PLAYBOOKS}")] {
            if let Some(idx) = self.indexes.get_mut(name) {
                idx.remove(id);
            }
        }
    }

    /// Delete one memory for good, with everything it replaced. Returns
    /// false if it does not exist.
    pub fn forget(&mut self, id: i64) -> Result<bool> {
        let mut gone = false;
        self.forget_each(&[id], |_, g| gone = g)?;
        Ok(gone)
    }

    /// `forget` each of `ids`, and tell `each` whether it was there. The files
    /// are cleaned once, for all of them.
    pub fn forget_each(&mut self, ids: &[i64], mut each: impl FnMut(i64, bool)) -> Result<()> {
        let mut touched: HashSet<String> = HashSet::new();
        let done = ids.iter().try_for_each(|&id| {
            let ns = self.delete(id)?;
            each(id, ns.is_some());
            touched.extend(ns);
            Ok(())
        });
        self.left.set(false);
        self.unfile();
        if !touched.is_empty() {
            self.scrub(touched.iter().map(String::as_str))?;
        }
        done
    }

    /// Delete one memory with its history, and say from which namespace. What
    /// it leaves in the files is up to the caller.
    fn delete(&mut self, id: i64) -> Result<Option<String>> {
        if self.anothers(id) {
            return Ok(None);
        }
        let ns: Option<String> = self
            .conn
            .query_row("SELECT namespace FROM memories WHERE id = ?1", [id], |r| r.get(0))
            .optional()?;
        let Some(ns) = ns else { return Ok(None) };
        self.delete_with_history(&ns, &[id])?;
        Ok(Some(ns))
    }

    /// Delete the live memory under `key` and its history. Returns how many rows went.
    pub fn forget_key(&mut self, ns: &str, key: &str) -> Result<usize> {
        let mut ids: Vec<i64> = {
            let mut s = self.conn.prepare("SELECT id FROM memories WHERE namespace = ?1 AND key = ?2")?;
            s.query_map(params![ns, key], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
        };
        ids.retain(|&id| !self.anothers(id));
        let n = self.delete_with_history(ns, &ids)?;
        self.left.set(false);
        self.unfile();
        if n > 0 {
            self.scrub([ns])?;
        }
        Ok(n)
    }

    /// Delete `ids` of `ns`, the memories they replaced, the ones those
    /// replaced and so on, and what was recorded about them.
    fn delete_with_history(&mut self, ns: &str, ids: &[i64]) -> Result<usize> {
        let files = crate::confirmed::any_file(&self.conn)?;
        let tx = rusqlite::Transaction::new_unchecked(&self.conn, rusqlite::TransactionBehavior::Immediate)?;
        let mut n = 0;
        for id in ids {
            let mut gone: Vec<i64> = tx
                .prepare_cached(
                    "WITH RECURSIVE gone(id) AS (
                         SELECT id FROM memories WHERE id = ?1
                         UNION SELECT m.id FROM memories m JOIN gone g ON m.superseded_by = g.id)
                     SELECT id FROM gone",
                )?
                .query_map([id], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?;
            // One replaced by another of `ids` goes as its history.
            let by = "SELECT superseded_by FROM memories WHERE id = ?1";
            let by: Option<i64> = tx.query_row(by, [id], |r| r.get(0)).optional()?.flatten();
            crate::team::along(&tx, &gone, by.is_none_or(|b| !ids.contains(&b)).then_some(*id))?;
            for g in std::mem::take(&mut gone) {
                if files {
                    let q = "SELECT text FROM memories WHERE id = ?1";
                    self.gone.borrow_mut().push(tx.prepare_cached(q)?.query_row([g], |r| r.get(0))?);
                }
                n += tx.prepare_cached("DELETE FROM memories WHERE id = ?1")?.execute([g])?;
                tx.prepare_cached("DELETE FROM memory_code WHERE id = ?1")?.execute([g])?;
            }
        }
        self.owe();
        tx.commit()?;
        killed()?;
        for id in ids {
            self.unindex(ns, *id);
        }
        Ok(n)
    }

    /// Delete `ids` for good, but nothing that stands behind them: for all
    /// that deletes without being told to by the user. What one replaced, or
    /// `tidy` merged into it, takes its place: behind what replaced it in
    /// turn, else live again, or behind the live value of its key; never a
    /// lasting one behind one that has an end. `with` says which of those go
    /// too, as the same thing deletes them, and with them what a teammate
    /// wrote and took back since (`team::over`). How many went.
    pub fn forget_alone(&mut self, ids: &[i64], with: impl Fn(&Behind) -> bool) -> Result<usize> {
        self.take_out(ids, with, false)
    }

    /// The same where that undoes what `ids` did: what they had replaced has
    /// its place in the team's file again too, whoever wrote it, unless
    /// somebody has replaced it or taken it back since.
    pub fn undo_alone(&mut self, ids: &[i64], with: impl Fn(&Behind) -> bool) -> Result<usize> {
        self.take_out(ids, with, true)
    }

    fn take_out(&mut self, ids: &[i64], with: impl Fn(&Behind) -> bool, undo: bool) -> Result<usize> {
        let (mut n, mut nss) = (0, HashSet::new());
        let done = ids.iter().try_for_each(|&id| {
            let Some(c) = self.cut_out(id, &with, undo)? else { return Ok(()) };
            n += c.went;
            if c.stayed {
                self.indexes.clear();
                crate::confirmed::sync_quietly(self);
            } else {
                self.unindex(&c.ns, id);
            }
            // Facts read from manifests say nothing private: no reason to
            // lose a large namespace's snapshot at a session start.
            if !c.fact {
                nss.insert(c.ns);
            }
            anyhow::Ok(())
        });
        self.left.set(false);
        self.unfile();
        if !self.conn.is_autocommit() {
            self.to_scrub.borrow_mut().extend(nss);
        } else if !nss.is_empty() {
            self.scrub(nss.iter().map(String::as_str))?;
        }
        done?;
        Ok(n)
    }

    fn cut_out(&mut self, id: i64, with: &impl Fn(&Behind) -> bool, undo: bool) -> Result<Option<Cut>> {
        let files = crate::confirmed::any_file(&self.conn)?;
        let (own, tx) = (self.begin()?, &self.conn);
        let count = || tx.query_row("SELECT count(*) FROM memories", [], |r| r.get::<_, i64>(0));
        let before = count()?;
        let row = "SELECT namespace, superseded_by, tags FROM memories WHERE id = ?1";
        let row: Option<(String, Option<i64>, String)> =
            tx.query_row(row, [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).optional()?;
        let Some((ns, by, tags)) = row else { return Ok(None) };
        let (mut go, mut stay, mut from, mut i) = (vec![id], Vec::new(), Vec::new(), 0);
        let mut in_front = vec![0];
        // Whether each goes as undone, or only as the team has it as replaced.
        let mut undone = vec![true];
        while i < go.len() {
            let mut q = tx.prepare_cached(
                "SELECT id, namespace, key, tags, CASE source_there WHEN 'manifest' THEN source_there ELSE source END,
                        expires_at FROM memories WHERE superseded_by = ?1",
            )?;
            let row = |r: &rusqlite::Row| {
                Ok(Behind {
                    id: r.get(0)?,
                    ns: r.get(1)?,
                    key: r.get(2)?,
                    tags: split_tags(&r.get::<_, String>(3)?),
                    source: r.get(4)?,
                    expires_at: r.get(5)?,
                })
            };
            for b in q.query_map([go[i]], row)?.collect::<rusqlite::Result<Vec<_>>>()? {
                if go.contains(&b.id) {
                    continue;
                }
                let over = by.is_none()
                    && crate::team::over(tx, b.id)?
                    && !(undo
                        && crate::team::undone_by(tx, b.id, &[if undone[i] { go[i] } else { id }], true)?
                            .is_some());
                if over || with(&b) {
                    go.push(b.id);
                    in_front.push(i);
                    undone.push(undone[i] && !over);
                } else {
                    // All that it stood behind, one behind the other.
                    let mut at = i;
                    loop {
                        from.push((b.id, go[at], b.tidied()));
                        if at == 0 {
                            break;
                        }
                        at = in_front[at];
                    }
                    stay.push(b);
                }
            }
            i += 1;
        }
        // What goes only as the team has it as replaced may come back.
        let back = |g: &i64| !undo || go.iter().position(|x| x == g).is_some_and(|i| !undone[i]);
        for (id, g, tidied) in from.iter().filter(|f| by.is_none() && back(&f.1)) {
            crate::team::freed(tx, *id, *g, *tidied)?;
        }
        // By who wrote them, not by the key: a user may save under a
        // `manifest.` key too.
        let theirs = format!("SELECT NOT coalesce({}, 0) FROM memories WHERE id = ?1", crate::stack::MADE);
        let mut fact = true;
        for g in &go {
            fact &= !tx.prepare_cached(&theirs)?.query_row([g], |r| r.get::<_, bool>(0))?;
            if files {
                let q = "SELECT text FROM memories WHERE id = ?1";
                self.gone.borrow_mut().push(tx.prepare_cached(q)?.query_row([g], |r| r.get(0))?);
            }
            tx.prepare_cached("DELETE FROM memories WHERE id = ?1")?.execute([g])?;
            tx.prepare_cached("DELETE FROM memory_code WHERE id = ?1")?.execute([g])?;
        }
        stay.sort_by_key(|b| std::cmp::Reverse(b.id));
        let mut again = Vec::new();
        let tidied = by.is_some() && split_tags(&tags).iter().any(|t| t == tidy::TAG);
        for b in &stay {
            // Saved again under its key since: that value holds.
            let now = "SELECT id FROM memories WHERE namespace = ?1 AND key = ?2 AND +superseded_by IS NULL
                       AND id != ?3 AND (expires_at IS NULL OR ?4) ORDER BY id DESC LIMIT 1";
            let lasts = "SELECT 1 FROM memories WHERE id = ?1 AND (expires_at IS NULL OR ?2)";
            let ends = b.expires_at.is_some();
            let by = match by {
                Some(by) if tx.prepare_cached(lasts)?.exists(params![by, ends])? => Some(by),
                _ => {
                    let holds: Option<i64> =
                        tx.query_row(now, params![b.ns, b.key, b.id, ends], |r| r.get(0)).optional()?;
                    match holds {
                        // Nor does what a teammate had deleted, and what was undone
                        // only covered, hold the key against what it covered too.
                        Some(now)
                            if undo
                                && !ends
                                && (crate::team::yields(tx, now, b.id)?
                                    || crate::team::is_under(tx, now, id)?) =>
                        {
                            tx.execute("UPDATE memories SET superseded_by = ?1 WHERE id = ?2", [b.id, now])?;
                            None
                        }
                        h => h,
                    }
                }
            };
            // Live, it is as before a tidy. Else `untidy` still knows it, also
            // if it was the deleted one that a tidy put there.
            let mut tags = b.tags.clone();
            tags.retain(|t| by.is_some() || t != tidy::TAG);
            if by.is_some() && tidied && !b.tidied() {
                tags.push(tidy::TAG.into());
            }
            let tags = tags.join(",");
            let q = "UPDATE memories SET superseded_by = ?1, tags = ?2 WHERE id = ?3";
            tx.prepare_cached(q)?.execute(params![by, tags, b.id])?;
            if undo && by.is_none() {
                again.push(b.id);
            }
        }
        if undo {
            crate::team::under(tx, &mut again, id)?;
            crate::team::hold_behind(tx, &stay.iter().map(|b| b.id).collect::<Vec<_>>(), &[id])?;
            crate::team::again(tx, &again)?;
            crate::team::mark_undone(tx, id)?;
        }
        ensure!(
            count()? + go.len() as i64 == before,
            "#{id} was not deleted: more would have gone than was to go. Nothing was changed"
        );
        // A fact read from a manifest is nothing private: see `take_out`.
        if !fact {
            self.owe();
        }
        own.map_or(Ok(()), rusqlite::Transaction::commit)?;
        killed()?;
        Ok(Some(Cut { went: go.len(), stayed: !stay.is_empty(), fact, ns }))
    }

    /// Text is about to be deleted or masked: note that the log is still to be
    /// emptied, so that the next process does it if this one is stopped right
    /// after the commit. With the write lock held: nobody empties the log, and
    /// takes the note away, before the commit that it is for.
    pub(crate) fn owe(&self) {
        if let Some(db) = &self.db {
            scrub::owe(db);
        }
    }

    /// After text was deleted or masked, leave no copy of it on disk: empty
    /// the write-ahead log and delete the index snapshots of `nss`, which
    /// are built again on next use (SQLite itself overwrites what it frees,
    /// see `with_conn`). False when another process was reading, so that the
    /// log could not be emptied now.
    fn scrub<'a>(&self, nss: impl IntoIterator<Item = &'a str>) -> Result<bool> {
        for ns in nss {
            if let Some(db) = &self.db {
                snapshot::remove(&snapshot::path(db, ns));
            }
        }
        // And of a namespace that a deleted memory had been moved out of.
        self.sweep_snapshots();
        // From here on, so that it is done even if this process is stopped.
        if let Some(db) = &self.db {
            scrub::owe(db);
        }
        let until = std::time::Instant::now() + busy::WAIT;
        busy::wait(&self.conn, SCRUB_HOLD)?;
        let emptied = loop {
            // What is deleted is deleted: not even an error undoes that.
            let r = scrub::empty(&self.conn).unwrap_or(false);
            if r || std::time::Instant::now() >= until {
                break r;
            }
            std::thread::sleep(SCRUB_REST);
        };
        busy::wait(&self.conn, self.lock_wait.get())?;
        self.left.set(!emptied);
        if let Some(db) = &self.db {
            if emptied { scrub::pay(&self.conn, db) } else { scrub::owe(db) }
        }
        Ok(emptied)
    }

    /// Take what was just deleted out of the rule files too.
    fn unfile(&self) {
        let gone = self.gone.take();
        let left = if gone.is_empty() { None } else { crate::confirmed::deleted(self, &gone) };
        self.filed.replace(left);
    }

    /// What to say after a deletion whose text could not be removed from the
    /// files yet (see `scrub`); nothing after any other.
    pub fn left(&self) -> Option<String> {
        let log = self.left.get().then(|| scrub::LEFT.to_string());
        let said: Vec<String> = log.into_iter().chain(self.filed.borrow().clone()).collect();
        (!said.is_empty()).then(|| said.join("; "))
    }

    /// Empty the log if a deletion could not. Not at every save: it costs a
    /// moment, in vain while somebody still reads.
    fn settle(&self) {
        let Some(db) = self.db.as_ref().filter(|db| scrub::owed(db)) else { return };
        let now = std::time::Instant::now();
        if self.settled.get().is_some_and(|t| now - t < scrub::EVERY) {
            return;
        }
        self.settled.set(Some(now));
        scrub::settle(&self.conn, db);
        let _ = busy::wait(&self.conn, self.lock_wait.get());
    }

    /// Most recent live memories, optionally under a key prefix.
    /// Read from SQLite, not the search index: listing a large namespace
    /// (the session-start brief, `hippo-mem list`) must not tokenise all of it.
    pub fn list(&mut self, ns: &str, limit: usize, key_prefix: Option<&str>) -> Result<Vec<Memory>> {
        self.select_memories(
            &format!(
                "SELECT id, text, key, tags, created_at FROM memories
                 WHERE namespace = ?1 AND superseded_by IS NULL
                   AND (?2 IS NULL OR substr(key, 1, length(?2)) = ?2) AND {}
                 ORDER BY id DESC LIMIT ?3",
                self.visible(4, 5)?
            ),
            params![ns, key_prefix, i64::try_from(limit).unwrap_or(-1), self.clock(), self.session],
        )
    }

    /// Every live keyed memory, then the `recent` newest unkeyed ones, each
    /// newest first, then the older ones that the user put right: what the
    /// session-start brief chooses from, besides `older_on_work`.
    pub fn keyed_and_recent(&mut self, ns: &str, recent: usize) -> Result<Vec<Memory>> {
        let mut v = self.select_memories(
            // The key index, or SQLite reads every row of the namespace.
            &format!(
                "SELECT id, text, key, tags, created_at FROM memories INDEXED BY memories_key
                 WHERE namespace = ?1 AND key IS NOT NULL AND superseded_by IS NULL AND {}
                 ORDER BY id DESC",
                self.visible(2, 3)?
            ),
            params![ns, self.clock(), self.session],
        )?;
        v.extend(self.select_memories(
            &format!(
                "SELECT id, text, key, tags, created_at FROM memories
                 WHERE namespace = ?1 AND superseded_by IS NULL AND key IS NULL AND {}
                 ORDER BY id DESC LIMIT ?2",
                self.visible(3, 4)?
            ),
            params![ns, i64::try_from(recent).unwrap_or(-1), self.clock(), self.session],
        )?);
        // What the user put right, however long ago; from its index.
        let last = v.last().map_or(i64::MAX, |m| m.id);
        v.extend(self.select_memories(
            &format!(
                "SELECT id, text, key, tags, created_at FROM memories
                 WHERE namespace = ?1 AND source = 'corrected' AND superseded_by IS NULL AND key IS NULL
                   AND id < ?2 AND {}
                 ORDER BY id DESC LIMIT 40",
                self.visible(3, 4)?
            ),
            params![ns, last, self.clock(), self.session],
        )?);
        Ok(v)
    }

    /// Of the notes without a key and older than the `recent` newest of them, those most about how
    /// work is done in the whole project. It is said in the first weeks, and
    /// holds. Not those that wait for their files, nor what a start never shows.
    pub fn older_on_work(&self, ns: &str, recent: usize) -> Result<Vec<Memory>> {
        let tied = crate::paths::ids(&self.conn)?;
        let mut older: Vec<(f32, i64)> = {
            let mut q = self.conn.prepare_cached(&format!(
                "SELECT id, text FROM memories
                 WHERE namespace = ?1 AND superseded_by IS NULL AND key IS NULL AND {}
                 ORDER BY id DESC LIMIT {OLDER} OFFSET ?2",
                self.visible(3, 4)?
            ))?;
            let mut rows = q.query(params![ns, recent as i64, self.clock(), self.session])?;
            let mut out = Vec::new();
            while let Some(r) = rows.next()? {
                let text = r.get_ref(1)?.as_str()?;
                let worth = crate::brief::on_work(text);
                let id = r.get(0)?;
                if worth > 0.0 && !tied.contains(&id) {
                    out.push((worth, id));
                }
            }
            out
        };
        older.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut v: Vec<Memory> = Vec::new();
        // From the file: a start has not loaded the notes (`get`).
        for (_, id) in older {
            if v.len() == OLDER_SHOWN {
                break;
            }
            let found = self.select_memories(
                "SELECT id, text, key, tags, created_at FROM memories WHERE id = ?1",
                params![id],
            )?;
            v.extend(
                found
                    .into_iter()
                    .filter(|m| crate::inject::of(m).is_none() && !crate::playbook::is_memory(m)),
            );
        }
        Ok(v)
    }

    /// The playbooks of `nss` that may be the procedure `queries` ask for,
    /// best first; none when nothing clears their threshold. The queries are
    /// a prompt and its clauses: a playbook counts with its best. Notes are
    /// neither searched nor affected (see `playbook`).
    pub fn playbooks(&mut self, nss: &[&str], queries: &[String]) -> Result<Vec<Procedure>> {
        let queries: Vec<&String> = queries.iter().filter(|q| playbook::asks(q)).collect();
        if queries.is_empty() {
            return Ok(vec![]);
        }
        let names = self.playbook_indexes(nss)?;
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        if names.is_empty() {
            return Ok(vec![]);
        }
        let (p, s) = (self.params, self.scorer());
        let (floor, sure) = match s {
            Scorer::Lexical => (p.tau_lex, p.tau_playbook_lex),
            Scorer::Hybrid => (p.tau, p.tau_playbook),
            Scorer::Rerank => (p.tau_rr, p.tau_playbook_rr),
        };
        let mut best: HashMap<i64, (f32, &str)> = HashMap::new();
        for q in &queries {
            for c in self.candidates(&names, q)? {
                let score = score_as(&p, s, &c);
                let b = best.entry(c.id).or_insert((f32::NEG_INFINITY, q));
                if score > b.0 {
                    *b = (score, q);
                }
            }
        }
        let mut hits: Vec<Procedure> = best
            .into_iter()
            .filter(|(_, (score, _))| *score >= floor)
            .filter_map(|(id, (score, q))| {
                let memory = self.get(id)?;
                let sure = score >= sure && playbook::same_action(q, &playbook::trigger(&memory.text));
                Some(Procedure { memory, score, sure })
            })
            .collect();
        // Keyword scores tie often ("deploy the API" and "roll back the API
        // after a deploy"): the one named in the request first.
        let asked: HashSet<String> = queries.iter().flat_map(|q| text::terms(q)).collect();
        let named = |m: &Memory| {
            let name = text::terms(&playbook::name(&m.text));
            name.iter().filter(|t| asked.contains(*t)).count() as f32 / name.len().max(1) as f32
        };
        hits.sort_by(|a, b| {
            let same = || named(&b.memory).total_cmp(&named(&a.memory)).then(b.memory.id.cmp(&a.memory.id));
            b.score.total_cmp(&a.score).then_with(same)
        });
        Ok(hits)
    }

    /// The names of the playbook indexes of `nss` that hold any, loaded.
    fn playbook_indexes(&mut self, nss: &[&str]) -> Result<Vec<String>> {
        let mut out = Vec::new();
        for ns in nss {
            let name = format!("{ns}{PLAYBOOKS}");
            if self.index(&name)?.alive > 0 {
                out.push(name);
            }
        }
        Ok(out)
    }

    /// Whether the reranker is worth loading for `playbooks` (see
    /// `worth_reranking`).
    pub fn playbooks_worth_reranking(&mut self, nss: &[&str], query: &str) -> Result<bool> {
        if !playbook::asks(query) {
            return Ok(false);
        }
        let names = self.playbook_indexes(nss)?;
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        Ok(!names.is_empty() && self.worth_reranking(&names, query)?)
    }

    /// Playbook `m` and the versions it replaced, newest first, while they
    /// have its key.
    pub fn versions(&self, m: &Memory) -> Result<Vec<Memory>> {
        let mut out = vec![m.clone()];
        while let Some(last) = out.last().filter(|_| out.len() < 100) {
            let before = self.select_memories(
                "SELECT id, text, key, tags, created_at FROM memories INDEXED BY memories_key
                 WHERE namespace = (SELECT namespace FROM memories WHERE id = ?1) AND key = ?2
                   AND superseded_by = ?1 ORDER BY id DESC LIMIT 1",
                params![last.id, m.key],
            )?;
            match before.into_iter().next() {
                Some(b) => out.push(b),
                None => break,
            }
        }
        Ok(out)
    }

    /// Notes of memory `id`'s namespace saved after it, newest first.
    pub fn later_notes(&self, id: i64, limit: usize) -> Result<Vec<Memory>> {
        self.select_memories(
            &format!(
                "SELECT id, text, key, tags, created_at FROM memories
                 WHERE namespace = (SELECT namespace FROM memories WHERE id = ?1) AND id > ?1
                   AND superseded_by IS NULL AND NOT {} AND {} ORDER BY id DESC LIMIT ?4",
                playbook::SQL,
                self.visible(2, 3)?
            ),
            params![id, self.clock(), self.session, limit as i64],
        )
    }

    /// The live playbooks of `ns` that this session may see, newest first.
    pub fn live_playbooks(&self, ns: &str) -> Result<Vec<Memory>> {
        self.select_memories(
            &format!(
                "SELECT id, text, key, tags, created_at FROM memories INDEXED BY memories_key
                 WHERE namespace = ?1 AND key >= 'playbook.' AND key < 'playbook/' AND superseded_by IS NULL
                   AND {} AND {} ORDER BY id DESC",
                playbook::SQL,
                self.visible(2, 3)?
            ),
            params![ns, self.clock(), self.session],
        )
    }

    /// `visible`, and without what is another project's (`apart`).
    fn visible(&self, t: u8, s: u8) -> Result<String> {
        let sql = visible(t, s);
        let apart = self.apart()?;
        if apart.is_empty() {
            return Ok(sql);
        }
        let mut ids: Vec<String> = apart.iter().map(i64::to_string).collect();
        ids.sort_unstable();
        Ok(format!("{sql} AND id NOT IN ({})", ids.join(",")))
    }

    /// The time expiry is judged at: the test clock, if set.
    pub fn clock(&self) -> i64 {
        self.params.clock.unwrap_or_else(now)
    }

    /// Live memories recall must not return here: expired, another session's
    /// (see `Engine::session`), or `just_said`. Usually none: one indexed lookup.
    fn hidden(&self) -> Result<HashSet<i64>> {
        let mut s = self.conn.prepare_cached(
            "SELECT id FROM memories INDEXED BY memories_expiring
             WHERE expires_at IS NOT NULL AND superseded_by IS NULL
               AND ((expires_at <= ?1 AND (session IS NOT NULL OR NOT ?3))
                    OR (session IS NOT NULL AND ?2 IS NOT NULL AND session IS NOT ?2))",
        )?;
        let mut v: HashSet<i64> = s
            .query_map(params![self.clock(), self.session, self.ended], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        if self.view.is_some() {
            v.extend(self.apart()?);
        }
        v.extend(&self.just_said);
        Ok(v)
    }

    /// Whether recall must not return live memory `id` here (`hidden`).
    pub fn hides(&self, id: i64) -> Result<bool> {
        Ok(self.hidden()?.contains(&id))
    }

    /// Live memories another project saved under a name this one uses or
    /// used (see `project::View`).
    fn apart(&self) -> Result<HashSet<i64>> {
        let Some(view) = &self.view else { return Ok(HashSet::new()) };
        let version = self.conn.query_row("PRAGMA data_version", [], |r| r.get(0))?;
        let at = (view.clone(), version, self.conn.total_changes());
        if let Some((then, ids)) = &*self.apart.borrow()
            && *then == at
        {
            return Ok(ids.clone());
        }
        let ids = view.apart(&self.conn)?;
        *self.apart.borrow_mut() = Some((at, ids.clone()));
        Ok(ids)
    }

    /// The memories under this project's names that are another project's.
    pub fn kept_apart(&self) -> Result<HashSet<i64>> {
        self.apart()
    }

    /// The cosine of `query` to each text; empty without a model.
    pub fn closeness(&self, query: &str, texts: &[String]) -> Vec<f32> {
        let Some(m) = &self.embedder else { return vec![] };
        let q = m.embed_one(query);
        m.embed(texts).iter().map(|v| embed::dot(&q, v)).collect()
    }

    /// The reranker's score of `query` with each text; None without one.
    pub fn read_pairs(&self, query: &str, texts: &[&str]) -> Result<Option<Vec<f32>>> {
        let Some(r) = &self.reranker else { return Ok(None) };
        let docs: Vec<String> = texts.iter().map(|t| self.rerank_text(t, false)).collect();
        r.score(query, &docs.iter().map(String::as_str).collect::<Vec<_>>()).map(Some)
    }

    /// The namespaces that are project `ns`: its own, and the names it had
    /// before, which are only read.
    pub fn own_names(&self, ns: &str) -> Vec<String> {
        let before = self.view.as_ref().filter(|v| v.ns == ns).map_or(&[][..], |v| &v.before);
        std::iter::once(ns).chain(before.iter().map(String::as_str)).map(str::to_string).collect()
    }

    /// Where project `ns` looks: `own_names`, and the user's own memories.
    pub fn scope(&self, ns: &str) -> Vec<String> {
        let mut v = self.own_names(ns);
        if ns != GLOBAL {
            v.push(GLOBAL.to_string());
        }
        v
    }

    /// `list` for a whole project (`own_names`).
    pub fn list_project(&mut self, ns: &str, limit: usize, key_prefix: Option<&str>) -> Result<Vec<Memory>> {
        let mut out = Vec::new();
        for n in self.own_names(ns) {
            out.extend(self.list(&n, limit, key_prefix)?);
        }
        out.sort_by_key(|m| std::cmp::Reverse(m.id));
        out.truncate(limit);
        Ok(out)
    }

    /// Make `ids`, saved under a name project `ns` had before, its own:
    /// what is replaced or changed from here is about this project. Others
    /// are left alone.
    pub fn adopt(&mut self, ns: &str, ids: &[i64]) -> Result<usize> {
        let before = self.own_names(ns).split_off(1);
        if before.is_empty() {
            return Ok(0);
        }
        let hidden = self.hidden()?;
        let mut take = Vec::new();
        for id in ids.iter().filter(|id| !hidden.contains(id) || self.by_number.contains(id)) {
            let at: Option<String> = self
                .conn
                .query_row(
                    "SELECT namespace FROM memories WHERE id = ?1 AND superseded_by IS NULL",
                    [id],
                    |r| r.get(0),
                )
                .optional()?;
            if at.is_some_and(|n| before.contains(&n)) {
                take.push(*id);
            }
        }
        self.move_to(&take, ns)
    }

    /// Put memories, with the ones they replaced, under namespace `ns`.
    pub fn move_to(&mut self, ids: &[i64], ns: &str) -> Result<usize> {
        if ids.is_empty() {
            return Ok(0);
        }
        let root = self.code.as_ref().filter(|r| r.ns == ns).map(|r| r.root.to_string_lossy().into_owned());
        let tx = rusqlite::Transaction::new_unchecked(&self.conn, rusqlite::TransactionBehavior::Immediate)?;
        let mut n = 0;
        for id in ids {
            let chain: Vec<i64> = tx
                .prepare_cached(
                    "WITH RECURSIVE chain(id) AS (
                         SELECT id FROM memories WHERE id = ?1
                         UNION SELECT m.id FROM memories m JOIN chain c ON m.superseded_by = c.id)
                     SELECT id FROM chain",
                )?
                .query_map([id], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?;
            for c in &chain {
                tx.execute("UPDATE memories SET namespace = ?1 WHERE id = ?2", params![ns, c])?;
                // Where it was saved would still say whose it was.
                match &root {
                    Some(r) => tx.execute("UPDATE memory_code SET root = ?1 WHERE id = ?2", params![r, c])?,
                    None => tx.execute("DELETE FROM memory_code WHERE id = ?1", [c])?,
                };
            }
            n += usize::from(!chain.is_empty());
        }
        tx.commit()?;
        self.indexes.clear();
        Ok(n)
    }

    /// Every live memory that expires, expired or not.
    fn expiring_ids(&self) -> Result<HashSet<i64>> {
        let mut s = self.conn.prepare_cached(
            "SELECT id FROM memories INDEXED BY memories_expiring
             WHERE expires_at IS NOT NULL AND superseded_by IS NULL",
        )?;
        let v = s.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        Ok(v)
    }

    /// When a memory expires (never, for an unknown id).
    pub fn expiry_of(&self, id: i64) -> Result<Expiry> {
        let e = self
            .conn
            .prepare_cached("SELECT expires_at, session FROM memories WHERE id = ?1")?
            .query_row([id], |r| Ok(Expiry { at: r.get(0)?, session: r.get(1)? }))
            .optional()?;
        Ok(e.unwrap_or_default())
    }

    /// The expiry of each of `ids` that has one.
    pub fn expiries(&self, ids: &[i64]) -> Result<HashMap<i64, Expiry>> {
        let mut out = HashMap::new();
        if self.expiring_ids()?.is_empty() {
            return Ok(out);
        }
        for &id in ids {
            let e = self.expiry_of(id)?;
            if !e.is_never() {
                out.insert(id, e);
            }
        }
        Ok(out)
    }

    /// Change when a memory expires; `Expiry::never()` makes it permanent.
    pub fn set_expiry(&mut self, id: i64, e: &Expiry) -> Result<bool> {
        let n = self.conn.execute(
            "UPDATE memories SET expires_at = ?1, session = ?2 WHERE id = ?3",
            params![e.at, e.session, id],
        )?;
        Ok(n > 0)
    }

    /// Live memories of `nss` (every namespace if None) that have expired.
    pub fn expired(&self, nss: Option<&[&str]>) -> Result<Vec<(String, Memory)>> {
        let mut s = self.conn.prepare_cached(
            "SELECT namespace, id, text, key, tags, created_at FROM memories INDEXED BY memories_expiring
             WHERE expires_at IS NOT NULL AND expires_at <= ?1 AND superseded_by IS NULL ORDER BY id",
        )?;
        let v = s
            .query_map([self.clock()], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    Memory {
                        id: r.get(1)?,
                        text: r.get(2)?,
                        key: r.get(3)?,
                        tags: split_tags(&r.get::<_, String>(4)?),
                        created_at: r.get(5)?,
                    },
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(v.into_iter().filter(|(n, _)| nss.is_none_or(|nss| nss.contains(&n.as_str()))).collect())
    }

    /// Delete expired memories for good (`hippo-mem tidy --apply`); returns how
    /// many, and those that hold again as what had replaced them is gone.
    pub fn purge_expired(&mut self, nss: Option<&[&str]>) -> Result<(usize, Vec<(String, Memory)>)> {
        let expired = self.expired(nss)?;
        let behind: Vec<i64> = {
            let q = "WITH RECURSIVE b(id) AS (
                         SELECT id FROM memories WHERE superseded_by = ?1
                         UNION SELECT m.id FROM memories m JOIN b ON m.superseded_by = b.id) SELECT id FROM b";
            let mut q = self.conn.prepare_cached(q)?;
            let mut all = Vec::new();
            for (_, m) in &expired {
                all.extend(
                    q.query_map([m.id], |r| r.get::<_, i64>(0))?.collect::<rusqlite::Result<Vec<_>>>()?,
                );
            }
            all
        };
        let ids: Vec<i64> = expired.iter().map(|(_, m)| m.id).collect();
        let now = self.clock();
        self.forget_alone(&ids, |b| b.expires_at.is_some_and(|t| t <= now))?;
        let mut back = Vec::new();
        for id in behind {
            let q = "SELECT namespace FROM memories WHERE id = ?1 AND superseded_by IS NULL";
            let ns: Option<String> = self.conn.query_row(q, [id], |r| r.get(0)).optional()?;
            // From the store: the loaded memories were just let go.
            if let (Some(ns), Some(m)) = (ns, self.stored(id)?) {
                back.push((ns, m));
            }
        }
        Ok((expired.len(), back))
    }

    fn select_memories(&self, sql: &str, args: impl rusqlite::Params) -> Result<Vec<Memory>> {
        let mut stmt = self.conn.prepare_cached(sql)?;
        let v = stmt
            .query_map(args, |r| {
                Ok(Memory {
                    id: r.get(0)?,
                    text: r.get(1)?,
                    key: r.get(2)?,
                    tags: split_tags(&r.get::<_, String>(3)?),
                    created_at: r.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(v)
    }

    /// Where an imported memory came from in the store that it is from.
    pub fn source_there(&self, id: i64) -> Result<Option<String>> {
        let q = "SELECT source_there FROM memories WHERE id = ?1";
        Ok(self.conn.prepare_cached(q)?.query_row([id], |r| r.get(0)).optional()?.flatten())
    }

    /// Where a memory came from (`source`), if recorded.
    pub fn source_of(&self, id: i64) -> Result<Option<String>> {
        let s = self
            .conn
            .prepare_cached("SELECT source FROM memories WHERE id = ?1")?
            .query_row([id], |r| r.get::<_, Option<String>>(0))
            .optional()?;
        Ok(s.flatten())
    }

    /// Where each of `ids` came from (see `source`); rows saved before 0.5
    /// have none and are left out.
    /// Mark memory `id` as saved after the user sent an edit back.
    pub fn set_corrected(&self, id: i64) -> Result<()> {
        self.conn.execute("UPDATE memories SET source = ?1 WHERE id = ?2", params![source::CORRECTED, id])?;
        Ok(())
    }

    pub fn sources(&self, ids: &[i64]) -> Result<HashMap<i64, String>> {
        let mut stmt = self.conn.prepare_cached("SELECT source FROM memories WHERE id = ?1")?;
        let mut out = HashMap::new();
        for &id in ids {
            if let Some(s) = stmt.query_row([id], |r| r.get::<_, Option<String>>(0)).optional()?.flatten() {
                out.insert(id, s);
            }
        }
        Ok(out)
    }

    /// Every stored row, superseded ones included: what `hippo-mem scan` reads.
    pub fn all_rows(&self) -> Result<Vec<StoredRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, namespace, text, superseded_by IS NULL, source, key, tags FROM memories ORDER BY id",
        )?;
        let v = stmt
            .query_map([], |r| {
                let tags = split_tags(&r.get::<_, String>(6)?);
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, tags))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(v)
    }

    /// Replace the text, key and tags of stored rows in place (`hippo-mem scan
    /// --apply`). Vectors are dropped and recomputed on next load.
    pub fn rewrite(&mut self, rows: &[(i64, secrets::Clean)]) -> Result<usize> {
        let tx = rusqlite::Transaction::new_unchecked(&self.conn, rusqlite::TransactionBehavior::Immediate)?;
        let mut nss: HashSet<String> = HashSet::new();
        let mut n = 0;
        for (id, c) in rows {
            let was: Option<(String, Option<String>, String)> = tx
                .query_row("SELECT namespace, key, tags FROM memories WHERE id = ?1", [id], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                })
                .optional()?;
            let Some((ns, key, tags)) = was else { continue };
            // A key or tag was left out for the secret in it.
            let held = key != c.key || split_tags(&tags) != c.tags;
            n += tx.execute(
                "UPDATE memories SET text = ?1, key = ?2, tags = ?3, embedding = NULL, model = NULL
                 WHERE id = ?4",
                params![c.text, c.key, c.tags.join(","), id],
            )?;
            stale::retain_named(&tx, *id, &c.text)?;
            // Its cues: those with a secret go, and all of them if the text,
            // key or tags had one (they may repeat it).
            let was: Option<String> =
                tx.query_row("SELECT cues FROM memories WHERE id = ?1", [id], |r| r.get(0))?;
            let kept = if held || c.text.contains(secrets::MASK) {
                vec![]
            } else {
                cues::clean(&cues::load(was.as_deref()))
            };
            tx.execute("UPDATE memories SET cues = ?1 WHERE id = ?2", params![cues::store(&kept), id])?;
            playbook::mask_went_on(&tx, *id)?;
            crate::origin::mask(&tx, *id)?;
            // A key or tag alone was masked: the trigger counts the text.
            tx.execute_batch(GONE_SCHEMA)?;
            tx.execute("DELETE FROM hippo_gone WHERE ns = ?1", [&ns])?;
            tx.execute("INSERT INTO hippo_gone VALUES (?1, random())", [&ns])?;
            nss.insert(ns);
        }
        self.owe();
        tx.commit()?;
        killed()?;
        crate::confirmed::sync_quietly(self);
        for ns in &nss {
            self.indexes.remove(ns);
            self.indexes.remove(&format!("{ns}{PLAYBOOKS}"));
        }
        self.scrub(nss.iter().map(String::as_str))?;
        Ok(n)
    }

    /// Take what was just deleted beside the memories out of hippo's files.
    pub fn wipe(&self) -> Result<bool> {
        self.scrub([])
    }

    /// Rewrite the database file without its free space, where memories
    /// deleted by hippo 0.11.1 and earlier can still be read, and empty the
    /// write-ahead log. False when another process kept that from finishing.
    pub fn compact(&mut self) -> Result<bool> {
        self.owe();
        if self.conn.execute_batch("VACUUM").is_err() {
            return Ok(false);
        }
        self.scrub([])
    }

    /// As another process that opens the store.
    #[cfg(test)]
    pub fn indexes_clear(&mut self) {
        self.indexes.clear();
    }

    /// `key` as it is stored in `ns`: one that is too long is cut (`limits::key`),
    /// unless an older version has a memory under it, which this is then about.
    pub fn key_kept(&self, ns: &str, key: &str) -> String {
        let short = crate::limits::key(key);
        let q = "SELECT 1 FROM memories WHERE namespace = ?1 AND key = ?2 AND +superseded_by IS NULL";
        let there = || (self.conn.prepare_cached(q)).and_then(|mut q| q.exists(params![ns, key]));
        if short != key && there().unwrap_or(false) { key.to_string() } else { short.into_owned() }
    }

    /// The live memory that saving `text` would find already stored (the
    /// check `save` makes), without saving or embedding anything.
    pub fn known(&mut self, ns: &str, text: &str, key: Option<&str>) -> Result<Option<i64>> {
        let (text, key) = (visible::text(text), key.map(visible::text));
        let text = off_record::strip_closed(&text);
        let secrets::Clean { text, key, .. } = secrets::redact_memory(text.trim(), key.as_deref(), &[]);
        let key = key.map(|k| self.key_kept(ns, &k));
        let key = key.as_deref();
        let words = text::words(&self.index_text(&searched(&text, key)));
        let hidden = self.hidden()?;
        let idx = self.index(&index_of(ns, key, &text))?;
        let sig: Option<Vec<u32>> = words.iter().map(|(_, stem)| idx.vocab.get(stem)).collect();
        Ok(idx.duplicate(key, &text, sig.as_deref(), &hidden).map(|i| idx.docs[i].mem.id))
    }

    /// Backdate a memory, for imports that carry their original time.
    pub fn set_created_at(&mut self, ns: &str, id: i64, at: i64) -> Result<()> {
        self.conn.execute("UPDATE memories SET created_at = ?1 WHERE id = ?2", params![at, id])?;
        // The row's rev changed with it, and the index keeps the old one:
        // other processes re-read the row when they next catch up, and so
        // does this one if another process writes in the meantime.
        for name in [ns, &format!("{ns}{PLAYBOOKS}")] {
            if let Some(d) = self
                .indexes
                .get_mut(name)
                .and_then(|idx| idx.by_id.get(&id).copied().map(|i| &mut idx.docs[i]))
            {
                d.mem.created_at = at;
            }
        }
        Ok(())
    }

    /// Mark live memory `id` as replaced by `by`, as a keyed update would. Not
    /// if `by` has an end and `id` has none: it would go with it.
    pub(crate) fn supersede(&mut self, ns: &str, id: i64, by: i64) -> Result<bool> {
        if self.anothers(id) {
            return Ok(false);
        }
        let n = self.conn.execute(
            "UPDATE memories SET superseded_by = ?1 WHERE id = ?2 AND superseded_by IS NULL
               AND (expires_at IS NOT NULL OR EXISTS (SELECT 1 FROM memories WHERE id = ?1 AND expires_at IS NULL))",
            params![by, id],
        )?;
        if n == 0 {
            return Ok(false);
        }
        self.unindex(ns, id);
        crate::confirmed::sync_quietly(self);
        Ok(n > 0)
    }

    /// Proposed merges among the live memories of `nss`, and between each
    /// project namespace in it and `global` (see `tidy`). Changes nothing.
    pub fn tidy(&mut self, nss: &[&str], global: &str) -> Result<Vec<TidyGroup>> {
        let mut load: Vec<&str> = nss.to_vec();
        if nss.iter().any(|n| *n != global) && !load.contains(&global) {
            load.push(global);
        }
        for ns in &load {
            self.index(ns)?;
        }
        // Expiring memories go on their own (`expired`); merging one with a
        // permanent memory could leave either in the other's place.
        let mut expiring = self.expiring_ids()?;
        // Nor is another project's memory merged into this one's.
        expiring.extend(self.apart()?);
        let mut items: Vec<tidy::Item> = Vec::new();
        let mut mems: Vec<&Memory> = Vec::new();
        for ns in &load {
            let Some(idx) = self.indexes.get(*ns) else { continue };
            // Oldest first, as a fresh build orders them (a synced index may
            // have appended an older memory brought back by another process).
            let mut live: Vec<usize> = (0..idx.docs.len())
                .filter(|&i| idx.docs[i].alive && !expiring.contains(&idx.docs[i].mem.id))
                .collect();
            live.sort_by_key(|&i| idx.docs[i].mem.id);
            for i in live {
                let d = &idx.docs[i];
                items.push(tidy::Item {
                    id: d.mem.id,
                    ns,
                    created_at: d.mem.created_at,
                    key: d.mem.key.as_deref(),
                    files: crate::paths::of(&self.conn, d.mem.id)?,
                    emb: idx.emb(i),
                    fact: tidy::Fact::parse(&d.mem.text),
                });
                mems.push(&d.mem);
            }
        }
        let within: HashSet<&str> = nss.iter().copied().collect();
        let mut groups: Vec<TidyGroup> = tidy::find(&items, global, &within)
            .into_iter()
            .map(|g| TidyGroup {
                keep: (items[g.keep].ns.to_string(), mems[g.keep].clone()),
                drop: g.drop.iter().map(|&(i, k)| (items[i].ns.to_string(), mems[i].clone(), k)).collect(),
            })
            .collect();
        for g in &mut groups {
            self.keep_shared(g)?;
        }
        Ok(groups)
    }

    /// Of two notes in the same words the one that the team has is kept.
    fn keep_shared(&self, g: &mut TidyGroup) -> Result<()> {
        let (ns, keep) = &g.keep;
        let shared = crate::team::shared_ids(self, ns)?;
        if shared.contains(&keep.id) {
            return Ok(());
        }
        let terms = |m: &Memory| text::terms(&m.text).into_iter().collect::<HashSet<String>>();
        let files = |m: &Memory| crate::paths::of(&self.conn, m.id);
        let newest = g.drop.iter().filter(|d| d.2 == tidy::Kind::Update).map(|d| d.1.created_at).max();
        for i in 0..g.drop.len() {
            let (of, m, kind) = &g.drop[i];
            if *kind != tidy::Kind::Update
                && of == ns
                && shared.contains(&m.id)
                && (keep.key.is_none() || m.key.is_some())
                && newest.is_none_or(|at| at <= m.created_at)
                && terms(m) == terms(keep)
                && files(m)? == files(keep)?
            {
                let old = std::mem::replace(&mut g.keep, (g.drop[i].0.clone(), g.drop[i].1.clone()));
                g.drop[i] = (old.0, old.1, g.drop[i].2);
                break;
            }
        }
        Ok(())
    }

    /// Supersede `drop` with `keep`, as a keyed update would, and tag them
    /// so `untidy` can bring them back. Returns how many were merged.
    pub fn merge(&mut self, keep: i64, drop: &[i64]) -> Result<usize> {
        let tx = rusqlite::Transaction::new_unchecked(&self.conn, rusqlite::TransactionBehavior::Immediate)?;
        let live: bool = tx
            .query_row("SELECT superseded_by IS NULL FROM memories WHERE id = ?1", [keep], |r| r.get(0))
            .optional()?
            .unwrap_or(false);
        if !live {
            bail!("memory #{keep} is not live");
        }
        // What has an end takes nothing that has none with it.
        let ends = |id: i64| -> rusqlite::Result<bool> {
            tx.query_row("SELECT expires_at IS NOT NULL FROM memories WHERE id = ?1", [id], |r| r.get(0))
        };
        let mut n = 0;
        for &d in drop.iter().filter(|&&d| d != keep) {
            if ends(keep)? && !ends(d).optional()?.unwrap_or(true) {
                bail!("memory #{d} is permanent; an expiring memory cannot replace it");
            }
            n += tx.execute(
                "UPDATE memories SET superseded_by = ?1,
                     tags = CASE WHEN tags = '' THEN ?3 ELSE tags || ',' || ?3 END
                 WHERE id = ?2 AND superseded_by IS NULL",
                params![keep, d, tidy::TAG],
            )?;
        }
        tx.commit()?;
        self.indexes.clear();
        crate::confirmed::sync_quietly(self);
        Ok(n)
    }

    /// Memory `id` holds again, or goes behind what holds under its key.
    pub fn release(&mut self, id: i64) -> Result<()> {
        let q = "UPDATE memories SET superseded_by = (SELECT n.id FROM memories n WHERE n.namespace = memories.namespace
                     AND n.key = memories.key AND n.superseded_by IS NULL AND n.expires_at IS NULL AND n.id != ?1)
                 WHERE id = ?1";
        self.conn.execute(q, [id])?;
        self.indexes.clear();
        crate::confirmed::sync_quietly(self);
        Ok(())
    }

    /// Memory `older`, which stands behind `newer`, holds again, or what holds under
    /// its key does; `newer` goes behind it.
    pub fn swap(&mut self, older: i64, newer: i64) -> Result<()> {
        let (own, tx) = (self.begin()?, &self.conn);
        let now = "SELECT n.id FROM memories n JOIN memories o ON o.id = ?1 AND n.namespace = o.namespace AND n.key = o.key
                   WHERE n.superseded_by IS NULL AND n.expires_at IS NULL AND n.id NOT IN (?1, ?2) LIMIT 1";
        let by: Option<i64> = tx.query_row(now, [older, newer], |r| r.get(0)).optional()?;
        tx.execute("UPDATE memories SET superseded_by = ?2 WHERE id = ?1", params![older, by])?;
        tx.execute("UPDATE memories SET superseded_by = ?2 WHERE id = ?1", [newer, older])?;
        own.map_or(Ok(()), rusqlite::Transaction::commit)?;
        self.indexes.clear();
        crate::confirmed::sync_quietly(self);
        Ok(())
    }

    /// Memory `id`, just put behind `by`, stays live beside it.
    pub fn beside(&mut self, id: i64, by: i64) -> Result<()> {
        let q = "UPDATE memories SET superseded_by = NULL WHERE id = ?1 AND superseded_by = ?2";
        if self.conn.execute(q, [id, by])? > 0 {
            self.indexes.clear();
        }
        Ok(())
    }

    /// Memory `id` stands where it does as a tidy put it there.
    pub fn tag_tidied(&self, id: i64) -> Result<()> {
        let q = "UPDATE memories SET tags = trim(tags || ',' || ?2, ',') WHERE id = ?1";
        self.conn.execute(q, params![id, tidy::TAG])?;
        Ok(())
    }

    /// The project and text of memory `id`, live or not.
    pub fn whose(&self, id: i64) -> Result<Option<(String, String)>> {
        let q = "SELECT namespace, text FROM memories WHERE id = ?1";
        Ok(self.conn.prepare_cached(q)?.query_row([id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?)
    }

    /// Record the code that imported notes of this project name, where none is:
    /// those of hippo 0.41.0 and earlier had nothing recorded. Only what is
    /// there now is recorded, so nothing is reported gone that never was there.
    pub fn record_imported(&self) -> Result<usize> {
        let Some(repo) = self.code.as_ref().filter(|_| !self.paused) else { return Ok(0) };
        let q = "SELECT m.id, m.text FROM imported i JOIN memories m ON m.id = i.memory AND m.namespace = i.namespace
                 WHERE i.namespace = ?1 AND m.superseded_by IS NULL
                   AND NOT EXISTS (SELECT 1 FROM memory_code c WHERE c.id = m.id)";
        stale::migrate(&self.conn)?;
        let rows: Vec<(i64, String)> = self
            .conn
            .prepare(q)?
            .query_map([&repo.ns], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (id, text) in &rows {
            stale::record(&self.conn, *id, text, repo)?;
        }
        Ok(rows.len())
    }

    /// Whether memory `id`, live or not, is of one of the projects `names`.
    pub fn within(&self, names: &[String], id: i64) -> Result<bool> {
        let q = "SELECT namespace FROM memories WHERE id = ?1";
        let ns: Option<String> = self.conn.prepare_cached(q)?.query_row([id], |r| r.get(0)).optional()?;
        Ok(ns.is_some_and(|n| names.contains(&n)) && !self.anothers(id))
    }

    /// Whether memory `id` is there and nothing has replaced it, as the store has it.
    pub fn holds_now(&self, id: i64) -> Result<bool> {
        let q = "SELECT 1 FROM memories WHERE id = ?1 AND superseded_by IS NULL";
        Ok(self.conn.prepare_cached(q)?.exists([id])?)
    }

    /// What tidy merged away in `nss` (everywhere when None) and still stands
    /// behind.
    pub fn merged_by_tidy(&self, nss: Option<&[&str]>) -> Result<Vec<Merged>> {
        let q = "SELECT o.namespace, o.id, o.text, n.id, n.text, o.tags FROM memories o
                 JOIN memories n ON n.id = o.superseded_by ORDER BY o.id";
        let mut s = self.conn.prepare(q)?;
        let mut rows = s.query([])?;
        let mut out = Vec::new();
        while let Some(r) = rows.next()? {
            let ns: String = r.get(0)?;
            let tidied = split_tags(&r.get::<_, String>(5)?).iter().any(|t| t == tidy::TAG);
            if tidied && nss.is_none_or(|n| n.contains(&ns.as_str())) {
                out.push(Merged { ns, old: r.get(1)?, text: r.get(2)?, new: r.get(3)?, into: r.get(4)? });
            }
        }
        Ok(out)
    }

    /// Bring back every memory a tidy merged away. Returns their ids. Not one
    /// that was saved again since, or merged twice: it would be there twice.
    /// Under a key only one lasting memory holds: an older value goes behind it.
    pub fn untidy(&mut self) -> Result<Vec<i64>> {
        type Row = (i64, String, Option<String>, String, String, bool, i64, bool);
        let tx = rusqlite::Transaction::new_unchecked(&self.conn, rusqlite::TransactionBehavior::Immediate)?;
        let rows: Vec<Row> = {
            let mut s = tx.prepare(
                "SELECT id, namespace, key, text, tags, superseded_by IS NULL, created_at, expires_at IS NULL
                 FROM memories ORDER BY id",
            )?;
            let row = |r: &rusqlite::Row| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?))
            };
            s.query_map([], row)?.collect::<rusqlite::Result<_>>()?
        };
        // One that ends does not stand for one that lasts.
        let says = |r: &Row| (r.1.clone(), r.2.clone(), crate::team::normalise(&r.3), r.7);
        let mut there: HashSet<_> = rows.iter().filter(|r| r.5).map(says).collect();
        for r in rows.iter().filter(|r| r.5 && r.7) {
            let s = says(r);
            there.insert((s.0, s.1, s.2, false));
        }
        let mut ids = Vec::new();
        // The lasting memory that holds under each key.
        let mut holds: HashMap<(&str, &str), i64> = HashMap::new();
        for r in rows.iter().filter(|r| r.5 && r.7) {
            if let Some(k) = &r.2 {
                holds.insert((&r.1, k), r.0);
            }
        }
        // What each stands behind, and whether a tidy put it there.
        let into: HashMap<i64, (i64, bool)> = {
            let mut s = tx.prepare("SELECT id, superseded_by, tags FROM memories WHERE superseded_by > 0")?;
            let row = |r: &rusqlite::Row| {
                let tidied = split_tags(&r.get::<_, String>(2)?).iter().any(|t| t == tidy::TAG);
                Ok((r.get(0)?, (r.get(1)?, tidied)))
            };
            s.query_map([], row)?.collect::<rusqlite::Result<_>>()?
        };
        let mut merged: Vec<&Row> = rows.iter().filter(|r| !r.5).collect();
        merged.sort_by_key(|r| std::cmp::Reverse((r.6, r.0)));
        for r in merged {
            let tags = split_tags(&r.4);
            if !tags.iter().any(|t| t == tidy::TAG) {
                continue;
            }
            let rest: Vec<&str> = tags.iter().map(String::as_str).filter(|t| *t != tidy::TAG).collect();
            // Nor what a teammate wrote and took back since.
            // All that a tidy put it behind, one after the other.
            let (mut over, mut at) = (Vec::new(), r.0);
            while let Some((by, true)) = into.get(&at).filter(|_| over.len() < 64) {
                over.push(*by);
                at = *by;
            }
            let undone = crate::team::unmerged(&tx, r.0, &over)?;
            let back = (undone || !crate::team::over(&tx, r.0)?) && there.insert(says(r));
            tx.execute(
                "UPDATE memories SET superseded_by = iif(?3, NULL, superseded_by), tags = ?1 WHERE id = ?2",
                params![rest.join(","), r.0, back],
            )?;
            let key = r.2.as_deref().filter(|_| r.7 && back).map(|k| (r.1.as_str(), k));
            let by = key.and_then(|k| holds.get(&k)).copied();
            if let Some(by) = by
                && crate::team::yields(&tx, by, r.0)?
            {
                tx.execute("UPDATE memories SET superseded_by = ?1 WHERE id = ?2", [r.0, by])?;
            } else if let Some(by) = by {
                tx.execute("UPDATE memories SET superseded_by = ?1 WHERE id = ?2", [by, r.0])?;
                continue;
            }
            if let Some(k) = key {
                holds.insert(k, r.0);
            }
            if back {
                ids.push(r.0);
                crate::team::hold_behind(&tx, &[r.0], &over)?;
            }
        }
        ids.sort_unstable();
        crate::team::again(&tx, &ids)?;
        tx.commit()?;
        self.indexes.clear();
        crate::confirmed::sync_quietly(self);
        Ok(ids)
    }

    /// Whether `ns` holds any live memory.
    pub fn holds(&self, ns: &str) -> Result<bool> {
        let q = "SELECT EXISTS (SELECT 1 FROM memories WHERE namespace = ?1 AND superseded_by IS NULL
                   AND (session IS NULL OR ?2 IS NULL OR session = ?2))";
        Ok(self.conn.query_row(q, params![ns, self.session], |r| r.get(0))?)
    }

    /// (namespace, live, superseded) for every namespace.
    pub fn stats(&self) -> Result<Vec<(String, i64, i64)>> {
        let mut s = self.conn.prepare(
            "SELECT namespace, SUM(superseded_by IS NULL), SUM(superseded_by IS NOT NULL)
             FROM memories GROUP BY namespace ORDER BY namespace",
        )?;
        let v =
            s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?;
        Ok(v)
    }
}

/// What `Engine::cut_out` did: how many went, and whether others stood behind.
struct Cut {
    ns: String,
    went: usize,
    stayed: bool,
    fact: bool,
}

/// A memory that stands behind one that is deleted (`Engine::forget_alone`).
pub struct Behind {
    pub id: i64,
    pub ns: String,
    pub key: Option<String>,
    pub tags: Vec<String>,
    pub source: Option<String>,
    pub expires_at: Option<i64>,
}

impl Behind {
    /// `tidy` put it there.
    pub fn tidied(&self) -> bool {
        self.tags.iter().any(|t| t == tidy::TAG)
    }
}

/// A query prepared once: content words, sentence vector, word vectors.
struct Query {
    words: Vec<(String, String)>,
    emb: Vec<f32>,
    wvecs: Vec<Vec<f32>>,
    /// Per word: whether the question capitalises it (see `names`).
    named: Vec<bool>,
    /// The attribute the question asks for and its place in `words`.
    asked: Option<(usize, asked::Asked)>,
    /// What the question restricts its attribute to (see `asked::qualified`).
    qualified: Option<asked::Qualified>,
    /// Whether the words of cues count (a question), or only a memory's own
    /// (a new memory looking for similar ones).
    cues: bool,
    /// The question's language, when it is not English.
    lang: Option<crate::lang::Lang>,
}

/// Month and day names: capitalised, but a time, not a thing a memory names.
#[rustfmt::skip]
const CALENDAR: &[&str] = &[
    "january", "february", "march", "april", "may", "june", "july", "august", "september",
    "october", "november", "december", "jan", "feb", "mar", "apr", "jun", "jul", "aug", "sep",
    "sept", "oct", "nov", "dec", "monday", "tuesday", "wednesday", "thursday", "friday",
    "saturday", "sunday",
];

/// Lowercased parts of the words a question capitalises other than at the
/// start of a sentence or line: names of people, places, products
/// ("Miso's" -> "miso"). Months and days are left out.
/// Acronyms too generic to count as names in `names`.
#[rustfmt::skip]
const GENERIC_ACRONYMS: &[&str] = &[
    "api", "pr", "mr", "url", "uri", "ci", "cd", "db", "ui", "ux", "cli", "sdk", "http", "https", "ssh", "ssl",
    "tls", "dns", "ip", "tcp", "udp", "cpu", "gpu", "ram", "os", "id", "ids", "json", "yaml", "toml", "xml",
    "csv", "sql", "orm", "env", "ide", "repo", "qa", "prod", "dev", "pm", "eod", "eta", "faq", "todo", "llm",
    "ai", "ml", "vm", "vpn", "cdn", "jwt", "oauth", "sso", "rest", "rpc", "html", "css", "js", "ts", "npm",
    "io", "pdf", "png", "svg", "utc", "pr", "prs", "ok", "asap", "fyi", "tl", "dr", "tldr", "mvp", "poc",
    "sla", "slo", "kpi", "okr", "crud", "e2e", "ssr", "spa", "cors", "csrf", "xss", "ttl", "regex", "gui",
];

/// The words of `text`, without a possessive's end; with `capital`, those
/// written as a name, at the start of a sentence too, where a name and a
/// common word look alike.
fn name_words(text: &str, capital: bool) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && !matches!(c, '\'' | '’' | '-' | '_'))
        .map(|w| {
            w.strip_suffix("'s").or(w.strip_suffix("’s")).unwrap_or(w).trim_matches(['\'', '’', '-', '_'])
        })
        .filter(move |w| {
            !capital
                || w.chars().next().is_some_and(char::is_uppercase)
                    && w.chars().count() > 2
                    && !CALENDAR.contains(&w.to_lowercase().as_str())
                    && !w.to_lowercase().starts_with("user")
        })
}

fn names(text: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for line in text.lines() {
        let mut start = true;
        for t in line.split_whitespace() {
            let capital = t.chars().find(|c| c.is_alphabetic()).is_some_and(char::is_uppercase);
            // Generic computing acronyms ("API", "PR", "URL") are things a
            // memory implies or spells out, not names.
            let bare: String = t.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
            let generic = GENERIC_ACRONYMS.contains(&bare.trim_end_matches('s'));
            if capital && !start && !generic {
                out.extend(
                    t.split(|c: char| !c.is_alphanumeric())
                        .map(str::to_lowercase)
                        // Single letters are possessive or initial fragments ("Bachelor's").
                        .filter(|p| p.len() > 1 && !CALENDAR.contains(&p.as_str())),
                );
            }
            start = t.ends_with(['.', '!', '?', ':']);
        }
    }
    out
}

/// First stage over every live memory; `near`, when it still applies,
/// stands in for the cosine scan (see `Near`).
fn score_candidates(idx: &NsIndex, q: &Query, per_side: usize, near: Option<&Near>) -> Vec<Candidate> {
    score_with(idx, q, per_side, None, near)
}

/// The lexical side: BM25 over the inverted index, summed term by term in
/// query order. A long query over a large index touches much of it: then
/// the sums go in an array instead of a map (the same sums either way).
fn bm25_of(
    idx: &NsIndex,
    qterms: &[Option<u32>],
    idfs: &[f32],
    keep: Option<&(dyn Fn(&Memory) -> bool + Sync)>,
) -> Bm25 {
    let avg_len = (idx.total_len as f32 / idx.alive.max(1) as f32).max(1.0);
    let touches: usize = qterms.iter().flatten().map(|&t| idx.postings[t as usize].len()).sum();
    let mut bm25 = Bm25::new(idx.docs.len(), touches);
    for (&t, &idf) in qterms.iter().zip(idfs) {
        let Some(t) = t else { continue };
        for &(d, c) in &idx.postings[t as usize] {
            let d = d as usize;
            if !idx.live[d] || keep.is_some_and(|k| !k(&idx.docs[d].mem)) {
                continue;
            }
            let tf = c as f32;
            let norm = tf * 2.2 / (tf + 1.2 * (0.25 + 0.75 * idx.lens[d] as f32 / avg_len));
            bm25.add(d, idf * norm);
        }
    }
    bm25
}

/// First stage over the memories that pass `keep`, if given (applied
/// before the per-side cut, so a filter never empties a list the others
/// would fill).
fn score_with(
    idx: &NsIndex,
    q: &Query,
    per_side: usize,
    keep: Option<&(dyn Fn(&Memory) -> bool + Sync)>,
    near: Option<&Near>,
) -> Vec<Candidate> {
    // Query terms by vocabulary id; a term no memory has matches nothing.
    let qterms: Vec<Option<u32>> = q.words.iter().map(|(_, s)| idx.vocab.get(s)).collect();
    let qemb = &q.emb[..];
    let idfs: Vec<f32> = qterms.iter().map(|&t| idx.idf(t)).collect();
    let idf_total: f32 = idfs.iter().sum();
    let id_of = |i: usize| idx.docs[i].mem.id;

    let bm25 = bm25_of(idx, &qterms, &idfs, keep);
    let lex = best(bm25.scored(), per_side, id_of);

    // Semantic side: cosine against every live vector (they are normalised).
    let mut sem: Vec<(usize, f32)> = Vec::new();
    if !qemb.is_empty() && qemb.len() == idx.dim {
        sem = match near.and_then(|n| n.nearest(idx, qemb, per_side)) {
            Some(v) => v,
            None => nearest(idx, qemb, per_side, keep.unwrap_or(&|_| true)),
        };
    }

    let mut seen = HashSet::new();
    let picked: Vec<usize> =
        lex.iter().chain(sem.iter()).map(|&(i, _)| i).filter(|i| seen.insert(*i)).collect();
    let soft_match = WordMatch::new(idx, q, &picked);
    picked
        .iter()
        .enumerate()
        .map(|(c, &i)| {
            let doc = &idx.docs[i];
            let tf = idx.tf_of(i);
            let own = idx.own_words_of(i);
            let words = if q.cues { idx.words_of(i) } else { own };
            let has = |t: Option<u32>| {
                t.is_some_and(|t| tf.binary_search_by_key(&t, |p| p.0).is_ok())
                    && (q.cues || own.iter().any(|(_, s)| Some(*s) == t))
            };
            let matched: f32 = qterms.iter().zip(&idfs).filter(|(t, _)| has(**t)).map(|(_, idf)| idf).sum();
            let cov = if idf_total > 0.0 { matched / idf_total } else { 0.0 };
            let telling = match q.lang {
                Some(l) if matched > 0.0 => {
                    let of = |((t, idf), w): ((&Option<u32>, &f32), &(String, String))| {
                        (has(*t) && !crate::general::is(l, &w.1)).then_some(*idf)
                    };
                    qterms.iter().zip(&idfs).zip(&q.words).filter_map(of).sum::<f32>() / idf_total
                }
                _ => cov,
            };
            let emb = idx.emb(i);
            let cos = if qemb.is_empty() || emb.len() != qemb.len() { 0.0 } else { embed::dot(qemb, emb) };
            // Per query word: 1 if the memory has it (stemmed), else the best
            // word-vector similarity to any of the memory's words.
            let align: Vec<f32> = qterms
                .iter()
                .enumerate()
                .map(|(j, stem)| {
                    if stem.is_some_and(|stem| words.iter().any(|(_, s)| *s == stem)) {
                        return 1.0;
                    }
                    soft_match.best(idx, q, j, c, words)
                })
                .collect();
            let soft = if idf_total > 0.0 {
                align.iter().zip(&idfs).map(|(a, i)| a * i).sum::<f32>() / idf_total
            } else {
                0.0
            };
            let weakest = align.iter().copied().reduce(f32::min).unwrap_or(0.0);
            // A name must be in the memory itself: a cue does not say it is.
            let named = (0..align.len())
                .filter(|&j| q.named[j])
                .map(
                    |j| if own.len() == words.len() { align[j] } else { match_in(idx, q, j, qterms[j], own) },
                )
                .collect();
            // Only the memory's own words count, not its glossary hints.
            let has_asked = q.asked.as_ref().map(|(j, a)| {
                asked::holds(a, &doc.mem.text)
                    || align[*j] >= ASKED_MIN
                        && own_align(idx, q, *j, qterms[*j], &doc.mem, words) >= ASKED_MIN
            });
            let clash = q.qualified.as_ref().is_some_and(|ql| asked::clashes(ql, &doc.mem.text));
            let bm25 = bm25.get(i);
            Candidate {
                id: doc.mem.id,
                cos,
                cov,
                telling,
                soft,
                weakest,
                bm25,
                rr: None,
                lang: q.lang,
                named,
                has_asked,
                clash,
                at: doc.mem.created_at,
            }
        })
        .collect()
}

/// A memory as read from SQLite: with its rev, stored vector, that vector's
/// model, and cues.
type Row = (Memory, i64, Option<Vec<u8>>, Option<String>, Option<String>);

/// Namespaces with at least this many memories get an index snapshot beside
/// the database. Below it, building the index from SQLite is quick anyway;
/// above, a new process (every hook) spends most of the build embedding the
/// namespace's words (25 ms at 300 short facts, 0.9 s at 10k chat turns),
/// where reading a snapshot takes a few milliseconds.
const SNAPSHOT_MIN: usize = 200;

/// Above this many memories the cosine scan is split across threads.
const PARALLEL_SCAN: usize = 32_768;

/// The `k` memories with the highest cosine to `qemb`, exactly as `best`
/// over `embed::dot` would pick them, but scanned with a vectorised dot
/// product (on several threads for a large namespace). The fast dot can
/// differ from `embed::dot` in the last bits, by at most `err` (a bound on
/// float rounding over `dim` products), so every document within `2·err`
/// of the k-th fast score is rescored with `embed::dot` before the final
/// pick: the result is identical, ties included.
fn nearest(
    idx: &NsIndex,
    qemb: &[f32],
    k: usize,
    keep: &(dyn Fn(&Memory) -> bool + Sync),
) -> Vec<(usize, f32)> {
    let n = idx.docs.len();
    let dim = idx.dim;
    let ok = |i: usize| idx.has_emb[i] && idx.docs[i].alive && keep(&idx.docs[i].mem);
    let mut fast = vec![f32::NEG_INFINITY; n];
    let threads = if n >= PARALLEL_SCAN {
        std::thread::available_parallelism().map_or(1, |t| t.get()).min(8)
    } else {
        1
    };
    let per = n.div_ceil(threads).max(1);
    // Each part's own k best fast scores: the overall k-th best is among them.
    let mut tops: Vec<f32> = Vec::new();
    let scan = |p: usize, out: &mut [f32]| {
        let start = p * per;
        for (j, o) in out.iter_mut().enumerate() {
            let i = start + j;
            if ok(i) {
                *o = embed::dot_fast(qemb, &idx.embs[i * dim..(i + 1) * dim]);
            }
        }
        let mut top: Vec<f32> = out.iter().copied().filter(|s| s.is_finite()).collect();
        if top.len() > k && k > 0 {
            top.select_nth_unstable_by(k - 1, |a, b| b.total_cmp(a));
        }
        top.truncate(k);
        top
    };
    if threads == 1 {
        tops = scan(0, &mut fast);
    } else {
        std::thread::scope(|sc| {
            let parts: Vec<_> = fast
                .chunks_mut(per)
                .enumerate()
                .map(|(p, out)| {
                    let scan = &scan;
                    sc.spawn(move || scan(p, out))
                })
                .collect();
            for p in parts {
                tops.extend(p.join().expect("scan thread"));
            }
        });
    }
    let id_of = |i: usize| idx.docs[i].mem.id;
    if tops.is_empty() || k == 0 {
        return Vec::new();
    }
    tops.sort_by(|a, b| b.total_cmp(a));
    let kth = tops[(k - 1).min(tops.len() - 1)];
    let qnorm = embed::dot(qemb, qemb).sqrt();
    let err = 2.0 * embed::dot_error(dim) * qnorm * idx.max_norm;
    let close: Vec<(usize, f32)> = fast
        .iter()
        .enumerate()
        .filter(|&(_, &f)| f >= kth - 2.0 * err)
        .map(|(i, _)| (i, embed::dot(qemb, &idx.embs[i * dim..(i + 1) * dim])))
        .collect();
    best(close, k, id_of)
}

/// The `k` best (document, score) pairs, best first; equal scores go to the
/// older memory. Partial selection: a large namespace is never fully sorted.
fn best(mut v: Vec<(usize, f32)>, k: usize, id_of: impl Fn(usize) -> i64) -> Vec<(usize, f32)> {
    let order = |a: &(usize, f32), b: &(usize, f32)| b.1.total_cmp(&a.1).then(id_of(a.0).cmp(&id_of(b.0)));
    if v.len() > k && k > 0 {
        v.select_nth_unstable_by(k - 1, order);
    }
    v.truncate(k);
    v.sort_by(order);
    v
}

/// BM25 sums per document: in a map, or in an array when most documents
/// get one.
enum Bm25 {
    Map(HashMap<usize, f32>),
    /// The sum per document, and the documents that have one, in order.
    Array(Vec<f32>, Vec<bool>, Vec<usize>),
}

impl Bm25 {
    fn new(docs: usize, touches: usize) -> Self {
        if touches * 8 < docs {
            Bm25::Map(HashMap::new())
        } else {
            Bm25::Array(vec![0.0; docs], vec![false; docs], Vec::new())
        }
    }

    fn add(&mut self, d: usize, x: f32) {
        match self {
            Bm25::Map(m) => *m.entry(d).or_default() += x,
            Bm25::Array(sum, has, order) => {
                if !has[d] {
                    has[d] = true;
                    order.push(d);
                }
                sum[d] += x;
            }
        }
    }

    fn scored(&self) -> Vec<(usize, f32)> {
        match self {
            Bm25::Map(m) => m.iter().map(|(&d, &s)| (d, s)).collect(),
            Bm25::Array(sum, _, order) => order.iter().map(|&d| (d, sum[d])).collect(),
        }
    }

    fn get(&self, d: usize) -> f32 {
        match self {
            Bm25::Map(m) => m.get(&d).copied().unwrap_or(0.0),
            Bm25::Array(sum, _, _) => sum[d],
        }
    }
}

/// Word-vector similarity of query words to the words of a few candidate
/// memories: for each query word, its best `embed::dot` with any of a
/// memory's words (at least 0), as a plain loop over every pair computes it.
/// Long memories share many words and each pair would be scored once per
/// memory holding it; here each distinct (query word, word) pair is scored
/// once, by one matrix product (`embed::dots`), and only the words within
/// the rounding bound of a memory's best are rescored with `dot` (as
/// `nearest` does), so the result is the plain loop's, bit for bit.
struct WordMatch<'a> {
    /// Vectors of the distinct candidate words, by column.
    cols: Vec<&'a [f32]>,
    /// Per candidate (in `picked` order): the columns of its words.
    of: Vec<Vec<usize>>,
    /// Row of each query word that has a vector of the right length.
    row: Vec<Option<usize>>,
    /// Fast products, `cols.len()` per row.
    fast: Vec<f32>,
    /// Per row: how far a fast product may be from `dot`, times two (see `nearest`).
    err: Vec<f32>,
}

impl<'a> WordMatch<'a> {
    fn new(idx: &'a NsIndex, q: &Query, picked: &[usize]) -> Self {
        let mut col: HashMap<u32, usize> = HashMap::new();
        let mut cols: Vec<&[f32]> = Vec::new();
        let of = picked
            .iter()
            .map(|&i| {
                if q.cues { idx.words_of(i) } else { idx.own_words_of(i) }
                    .iter()
                    .filter_map(|&(w, _)| {
                        let v = idx.wvec(w)?;
                        Some(*col.entry(w).or_insert_with(|| {
                            cols.push(v);
                            cols.len() - 1
                        }))
                    })
                    .collect()
            })
            .collect();
        let dim = idx.wdim;
        let mut row = vec![None; q.wvecs.len()];
        let mut rows: Vec<f32> = Vec::new();
        let mut n = 0;
        for (j, qv) in q.wvecs.iter().enumerate() {
            if qv.len() == dim && dim > 0 {
                row[j] = Some(n);
                rows.extend_from_slice(qv);
                n += 1;
            }
        }
        let fast = if n * cols.len() * dim >= 1 << 20 {
            let flat: Vec<f32> = cols.iter().flat_map(|v| v.iter().copied()).collect();
            embed::dots(&rows, &flat, dim)
        } else {
            rows.chunks_exact(dim.max(1))
                .flat_map(|r| cols.iter().map(move |c| embed::dot_fast(r, c)))
                .collect()
        };
        let max_norm = cols.iter().map(|v| embed::dot(v, v).sqrt()).fold(0.0f32, f32::max);
        let err = rows
            .chunks_exact(dim.max(1))
            .map(|qv| 2.0 * embed::dot_error(dim) * embed::dot(qv, qv).sqrt() * max_norm)
            .collect();
        Self { cols, of, row, fast, err }
    }

    /// Query word `j`'s best match among the words of candidate `c` (its
    /// place in `picked`), whose words are `words`.
    fn best(&self, idx: &NsIndex, q: &Query, j: usize, c: usize, words: &[(u32, u32)]) -> f32 {
        let Some(qv) = q.wvecs.get(j) else { return 0.0 };
        let Some(r) = self.row[j] else {
            // A vector of another length: the plain loop.
            return words
                .iter()
                .filter_map(|&(w, _)| idx.wvec(w))
                .map(|v| embed::dot(qv, v))
                .fold(0.0, f32::max);
        };
        let line = &self.fast[r * self.cols.len()..(r + 1) * self.cols.len()];
        let of = &self.of[c];
        let top = of.iter().map(|&k| line[k]).fold(f32::NEG_INFINITY, f32::max);
        let cut = top - 2.0 * self.err[r];
        of.iter().filter(|&&k| line[k] >= cut).map(|&k| embed::dot(qv, self.cols[k])).fold(0.0f32, f32::max)
    }
}

/// Documents an index held when a batch of new memories was prepared, near
/// enough one memory's vector to hold its `k` best cosines (`nearest`), found
/// for the whole batch in one pass over the vectors (`nearest_batch`)
/// instead of one pass per memory. While the batch is saved the index grows
/// and may lose documents: what was added since is scanned on its own, and
/// up to `NEAR_SLACK` removals are covered by keeping `k + NEAR_SLACK`
/// documents; past that, or in another index, `nearest` runs as usual.
struct Near {
    generation: u64,
    /// `docs.len()` and `removed` when this was computed.
    len: usize,
    removed: u64,
    /// Every document that had a vector then is in `close`.
    complete: bool,
    /// (position, `embed::dot`) of the documents that may be among the best.
    close: Vec<(usize, f32)>,
}

/// Removals a `Near` survives.
const NEAR_SLACK: usize = 8;

/// Below this many documents the cosine scan per memory is cheap enough.
const NEAR_BATCH_MIN: usize = 4096;

impl Near {
    /// The `k` documents `nearest(idx, qemb, k, |_| true)` would return, if
    /// this still applies to `idx`.
    fn nearest(&self, idx: &NsIndex, qemb: &[f32], k: usize) -> Option<Vec<(usize, f32)>> {
        if self.generation != idx.generation
            || !self.complete && idx.removed - self.removed > NEAR_SLACK as u64
            || idx.docs.len() < self.len
        {
            return None;
        }
        let ok = |i: usize| idx.has_emb[i] && idx.docs[i].alive;
        let mut v: Vec<(usize, f32)> = self.close.iter().filter(|(i, _)| ok(*i)).copied().collect();
        v.extend((self.len..idx.docs.len()).filter(|&i| ok(i)).map(|i| (i, embed::dot(qemb, idx.emb(i)))));
        Some(best(v, k, |i| idx.docs[i].mem.id))
    }
}

/// `Near` for each of `qs` (vectors of the index's dimension) with `k`
/// best: `k + NEAR_SLACK` best by fast products (`embed::dots`) and
/// everything within the rounding bound of the last of them, as `nearest`
/// picks. A document left out scores below each of those (by `dot`), so it
/// stays out of the `k` best while at least `k` of them are live. The
/// vectors are scored in blocks, by one matrix product for all of `qs` each.
fn nearest_batch(idx: &NsIndex, qs: &[&[f32]], k: usize) -> Vec<Near> {
    const BLOCK: usize = 8192;
    let (n, dim) = (idx.docs.len(), idx.dim);
    let keep = k + NEAR_SLACK;
    let ok = |i: usize| idx.has_emb[i] && idx.docs[i].alive;
    let err: Vec<f32> =
        qs.iter().map(|q| 2.0 * embed::dot_error(dim) * embed::dot(q, q).sqrt() * idx.max_norm).collect();
    let flat: Vec<f32> = qs.iter().flat_map(|q| q.iter().copied()).collect();
    let threads = std::thread::available_parallelism().map_or(1, |t| t.get()).min(8);
    // Per query: (fast score, position) of everything that may be close,
    // pruned against the `keep`-th best so far.
    let mut found: Vec<Vec<(f32, u32)>> = vec![Vec::new(); qs.len()];
    let mut cut = vec![f32::NEG_INFINITY; qs.len()];
    let mut limit = vec![4 * keep + 64; qs.len()];
    for start in (0..n).step_by(BLOCK) {
        let end = (start + BLOCK).min(n);
        let width = end - start;
        let fast = embed::dots(&flat, &idx.embs[start * dim..end * dim], dim);
        let live: Vec<usize> = (start..end).filter(|&i| ok(i)).collect();
        // Queries are independent: a share of them per thread.
        let per = qs.len().div_ceil(threads).max(1);
        std::thread::scope(|sc| {
            let parts = found
                .chunks_mut(per)
                .zip(cut.chunks_mut(per))
                .zip(limit.chunks_mut(per))
                .zip(fast.chunks(per * width).zip(err.chunks(per)));
            for (((found, cut), limit), (fast, err)) in parts {
                let live = &live;
                sc.spawn(move || {
                    for (b, line) in fast.chunks_exact(width).enumerate() {
                        for &i in live {
                            let f = line[i - start];
                            if f >= cut[b] {
                                found[b].push((f, i as u32));
                                if found[b].len() >= limit[b] {
                                    cut[b] = prune(&mut found[b], keep, err[b]);
                                    limit[b] = 2 * found[b].len() + 4 * keep + 64;
                                }
                            }
                        }
                    }
                });
            }
        });
    }
    let total = (0..n).filter(|&i| ok(i)).count();
    found
        .into_iter()
        .enumerate()
        .map(|(b, mut all)| {
            prune(&mut all, keep, err[b]);
            let close: Vec<(usize, f32)> =
                all.iter().map(|&(_, i)| (i as usize, embed::dot(qs[b], idx.emb(i as usize)))).collect();
            Near {
                generation: idx.generation,
                len: n,
                removed: idx.removed,
                complete: close.len() == total,
                close,
            }
        })
        .collect()
}

/// Keep what scores within `2·err` of the `keep`-th best (everything if
/// there are fewer); returns that cut-off.
fn prune(v: &mut Vec<(f32, u32)>, keep: usize, err: f32) -> f32 {
    if v.len() <= keep {
        return f32::NEG_INFINITY;
    }
    v.select_nth_unstable_by(keep - 1, |a, b| b.0.total_cmp(&a.0));
    let cut = v[keep - 1].0 - 2.0 * err;
    v.retain(|x| x.0 >= cut);
    cut
}

pub(crate) fn split_tags(s: &str) -> Vec<String> {
    s.split(',').map(str::trim).filter(|t| !t.is_empty()).map(str::to_string).collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn eng() -> Engine {
        Engine::in_memory(None).unwrap()
    }

    pub fn fake() -> Arc<dyn Embedder> {
        Arc::new(Bow)
    }

    /// Bag-of-words vectors: enough to exercise the embedding code paths offline.
    struct Bow;
    impl Embedder for Bow {
        fn id(&self) -> &str {
            "bow-test"
        }
        fn embed(&self, texts: &[String]) -> Vec<Vec<f32>> {
            texts
                .iter()
                .map(|t| {
                    let mut v = vec![0.0f32; 64];
                    for w in text::terms(t) {
                        let h = w.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
                        v[(h % 64) as usize] += 1.0;
                    }
                    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
                    v.iter().map(|x| x / n).collect()
                })
                .collect()
        }
    }

    /// `remember` before batching (linear scans for duplicates and keys, the
    /// plain word-alignment loop, a cosine scan per memory): what it decides
    /// for `text` against the index as it is now.
    #[allow(clippy::type_complexity)]
    fn old_outcome(
        e: &mut Engine,
        ns: &str,
        text: &str,
        key: Option<&str>,
        replaces: Option<i64>,
        expiry: &Expiry,
    ) -> (Option<i64>, Vec<i64>, Vec<(i64, String, f32)>) {
        let hidden = e.hidden().unwrap();
        let scoped = e.expiring_ids().unwrap();
        let replaceable = |id: i64| expiry.is_never() || scoped.contains(&id);
        let (masked, _) = secrets::redact(text.trim());
        let text_in = masked.as_str();
        let key = key.map(str::trim).filter(|k| !k.is_empty());
        let q = e.query(text_in);
        let p = e.params;
        let scorer = if e.embedder.is_some() { Scorer::Hybrid } else { Scorer::Lexical };
        let sig: Vec<String> =
            text::words(&e.index_text(text_in)).into_iter().map(|(_, stem)| stem).collect();
        let idx = e.index(ns).unwrap();
        let sig: Option<Vec<u32>> = sig.iter().map(|s| idx.vocab.get(s)).collect();
        let dup = idx.docs.iter().enumerate().find(|&(i, d)| {
            d.alive
                && !hidden.contains(&d.mem.id)
                && d.mem.key.as_deref() == key
                && (replaces.is_none() || d.mem.text == text_in)
                && (key.is_none()
                    && sig.as_ref().is_some_and(|sig| idx.words_of(i).iter().map(|(_, s)| s).eq(sig))
                    && tidy::same(&d.mem.text, text_in)
                    || key.is_some() && d.mem.text == text_in)
        });
        if let Some((_, d)) = dup {
            let d = d.mem.id;
            return (Some(d), replaces.filter(|&r| r != d).into_iter().collect(), vec![]);
        }
        let mut sup: Vec<i64> = idx
            .docs
            .iter()
            .filter(|d| key.is_some() && d.alive && d.mem.key.as_deref() == key && replaceable(d.mem.id))
            .map(|d| d.mem.id)
            .collect();
        // Another session's note is not there to be replaced.
        sup.retain(|&id| !e.anothers(id));
        let idx = e.indexes.get(ns).expect("loaded above");
        if let Some(r) = replaces.filter(|r| !sup.contains(r)) {
            sup.push(r);
        }
        let twin = idx.docs.iter().enumerate().find(|&(i, d)| {
            key.is_some()
                && replaces.is_some()
                && d.alive
                && d.mem.key.is_none()
                && !hidden.contains(&d.mem.id)
                && sig.as_ref().is_some_and(|sig| idx.words_of(i).iter().map(|(_, s)| s).eq(sig))
                && tidy::same(&d.mem.text, text_in)
        });
        let twin = twin.filter(|(_, d)| d.mem.text == text_in && replaceable(d.mem.id));
        sup.extend(twin.map(|(_, d)| d.mem.id).filter(|id| !sup.contains(id)));
        let old = old_candidates(idx, &q, 10);
        // Recall's first stage is unchanged too, field by field.
        let new = score_candidates(idx, &q, 10, None);
        assert_eq!(format!("{old:?}"), format!("{new:?}"), "candidates for {text:?}");
        let mut similar: Vec<(i64, String, f32)> = old
            .into_iter()
            .filter(|c| !sup.contains(&c.id) && !hidden.contains(&c.id))
            .map(|c| (c.id, score_as(&p, scorer, &c)))
            .filter(|(_, s)| *s >= p.similar)
            .take(2)
            .filter_map(|(id, s)| idx.get(id).map(|d| (id, d.mem.text.clone(), s)))
            .collect();
        let near = idx.docs.iter().enumerate().find(|&(i, d)| {
            key.is_none()
                && d.alive
                && d.mem.key.is_none()
                && !hidden.contains(&d.mem.id)
                && !sup.contains(&d.mem.id)
                && sig.as_ref().is_some_and(|sig| idx.words_of(i).iter().map(|(_, s)| s).eq(sig))
        });
        if let Some((_, d)) = near {
            similar.retain(|s| s.0 != d.mem.id);
            similar.insert(0, (d.mem.id, d.mem.text.clone(), 1.0));
            similar.truncate(2);
        }
        (None, sup, similar)
    }

    /// The first stage as it was: every (query word, memory word) pair of
    /// every candidate scored with `embed::dot`.
    fn old_candidates(idx: &NsIndex, q: &Query, per_side: usize) -> Vec<Candidate> {
        let qterms: Vec<Option<u32>> = q.words.iter().map(|(_, s)| idx.vocab.get(s)).collect();
        let qemb = &q.emb[..];
        let n = idx.alive.max(1) as f32;
        let avg_len = (idx.total_len as f32 / n).max(1.0);
        let idfs: Vec<f32> = qterms.iter().map(|&t| idx.idf(t)).collect();
        let idf_total: f32 = idfs.iter().sum();
        let id_of = |i: usize| idx.docs[i].mem.id;
        let mut bm25: HashMap<usize, f32> = HashMap::new();
        for (&t, &idf) in qterms.iter().zip(&idfs) {
            let Some(t) = t else { continue };
            for &(d, _) in &idx.postings[t as usize] {
                let d = d as usize;
                let doc = &idx.docs[d];
                if !doc.alive {
                    continue;
                }
                let tf = idx.tf_of(d).iter().find(|(x, _)| *x == t).map_or(0, |(_, c)| *c) as f32;
                let norm = tf * 2.2 / (tf + 1.2 * (0.25 + 0.75 * doc.len as f32 / avg_len));
                *bm25.entry(d).or_default() += idf * norm;
            }
        }
        let lex = best(bm25.iter().map(|(&d, &s)| (d, s)).collect(), per_side, id_of);
        let mut sem: Vec<(usize, f32)> = Vec::new();
        if !qemb.is_empty() && qemb.len() == idx.dim {
            sem = nearest(idx, qemb, per_side, &|_| true);
        }
        let mut seen = HashSet::new();
        lex.iter()
            .chain(sem.iter())
            .filter(|(i, _)| seen.insert(*i))
            .map(|&(i, _)| {
                let doc = &idx.docs[i];
                let tf = idx.tf_of(i);
                let words = idx.words_of(i);
                let has = |t: Option<u32>| t.is_some_and(|t| tf.iter().any(|(x, _)| *x == t));
                let matched: f32 =
                    qterms.iter().zip(&idfs).filter(|(t, _)| has(**t)).map(|(_, idf)| idf).sum();
                let cov = if idf_total > 0.0 { matched / idf_total } else { 0.0 };
                let emb = idx.emb(i);
                let cos =
                    if qemb.is_empty() || emb.len() != qemb.len() { 0.0 } else { embed::dot(qemb, emb) };
                let align: Vec<f32> = qterms
                    .iter()
                    .enumerate()
                    .map(|(j, stem)| {
                        if stem.is_some_and(|stem| words.iter().any(|(_, s)| *s == stem)) {
                            return 1.0;
                        }
                        let Some(qv) = q.wvecs.get(j) else { return 0.0 };
                        words
                            .iter()
                            .filter_map(|&(w, _)| idx.wvec(w))
                            .map(|v| embed::dot(qv, v))
                            .fold(0.0f32, f32::max)
                    })
                    .collect();
                let soft = if idf_total > 0.0 {
                    align.iter().zip(&idfs).map(|(a, i)| a * i).sum::<f32>() / idf_total
                } else {
                    0.0
                };
                let weakest = align.iter().copied().reduce(f32::min).unwrap_or(0.0);
                let named = align.iter().zip(&q.named).filter(|(_, n)| **n).map(|(a, _)| *a).collect();
                let bm25 = bm25.get(&i).copied().unwrap_or(0.0);
                Candidate {
                    id: doc.mem.id,
                    cos,
                    cov,
                    telling: cov,
                    soft,
                    weakest,
                    bm25,
                    rr: None,
                    lang: None,
                    named,
                    has_asked: None,
                    clash: false,
                    at: doc.mem.created_at,
                }
            })
            .collect()
    }

    /// (namespace, text, key, created_at) of the memories of a `hippo-mem bench` dataset.
    /// (namespace, text, key, created_at, expiry) of a memory to save.
    type Mem = (String, String, Option<String>, Option<i64>, Expiry);

    fn dataset_memories(path: &str) -> Vec<Mem> {
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        v["memories"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| {
                (
                    m["namespace"].as_str().unwrap().to_string(),
                    m["text"].as_str().unwrap().to_string(),
                    m["key"].as_str().map(str::to_string),
                    m["created_at"].as_i64(),
                    Expiry::never(),
                )
            })
            .collect()
    }

    /// Save `mems` one at a time, checking each outcome against the old
    /// `remember` on the same index, and again with `remember_many` in
    /// batches: the same outcomes, and the same rows in SQLite.
    fn check_bulk_matches_old(embedder: Option<Arc<dyn Embedder>>, mems: &[Mem]) {
        let mut one = Engine::in_memory(embedder.clone()).unwrap();
        let mut many = Engine::in_memory(embedder).unwrap();
        many.near_min = 0;
        // Recalling in session s1 at a fixed time (see `expiries`).
        for e in [&mut one, &mut many] {
            e.session = Some("s1".into());
            e.params.clock = Some(CLOCK);
        }
        let mut expected = Vec::new();
        let mut replaces: Vec<Option<i64>> = Vec::new();
        // The keys they were saved under: `remember_until` gives one to what
        // replaces a keyed note, before either way of saving sees it.
        let mut keys: Vec<Option<String>> = Vec::new();
        for (i, (ns, text, key, at, x)) in mems.iter().enumerate() {
            // Every seventh save also retires the newest memory it may (one
            // `remember` may replace), duplicates included.
            let scoped = one.expiring_ids().unwrap();
            let r = (i % 7 == 3)
                .then(|| {
                    let idx = one.index(ns).unwrap();
                    let ok = |d: &&Doc| d.alive && (x.is_never() || scoped.contains(&d.mem.id));
                    let mut ids: Vec<i64> = idx.docs.iter().filter(ok).map(|d| d.mem.id).collect();
                    ids.sort_unstable();
                    ids.into_iter().rev().find(|&id| !one.anothers(id))
                })
                .flatten();
            replaces.push(r);
            let had = r.filter(|_| key.is_none()).and_then(|r| one.key_to_keep(ns, r, text).unwrap());
            let key = key.clone().or(had);
            keys.push(key.clone());
            let (dup, sup, similar) = old_outcome(&mut one, ns, text, key.as_deref(), r, x);
            // Said again: the wider expiry wins.
            let widened = dup.map(|d| {
                let was = one.expiry_of(d).unwrap();
                if was.widened_by(x) { x.clone() } else { was }
            });
            let o = one.remember_until(ns, text, key.as_deref(), &[], r, x).unwrap();
            assert_eq!(o.duplicate_of, dup, "{text:?}");
            assert_eq!((&o.superseded, &o.similar), (&sup, &similar), "{text:?}");
            if let (Some(d), Some(w)) = (dup, widened) {
                assert_eq!(one.expiry_of(d).unwrap(), w);
            }
            if let (Some(t), None) = (at, o.duplicate_of) {
                one.set_created_at(ns, o.id, *t).unwrap();
            }
            expected.push(o);
        }
        let mut got = Vec::new();
        for ((chunk, rs), ks) in mems.chunks(97).zip(replaces.chunks(97)).zip(keys.chunks(97)) {
            let news: Vec<NewMemory> = chunk
                .iter()
                .zip(rs.iter().zip(ks))
                .map(|((ns, text, _, at, x), (r, key))| NewMemory {
                    ns,
                    text,
                    key: key.as_deref(),
                    tags: &[],
                    replaces: *r,
                    created_at: *at,
                    expiry: x.clone(),
                })
                .collect();
            got.extend(many.remember_many(&news).unwrap());
        }
        for (a, b) in expected.iter().zip(&got) {
            assert_eq!(
                (a.id, a.duplicate_of, &a.superseded, &a.similar, &a.redacted),
                (b.id, b.duplicate_of, &b.superseded, &b.similar, &b.redacted)
            );
        }
        let rows = |e: &Engine| -> Vec<String> {
            let mut s = e
                .conn
                .prepare(
                    "SELECT id, namespace, text, key, tags, superseded_by, hex(embedding), model, source,
                     expires_at, session,
                     CASE WHEN created_at > 1780000000 THEN 'now' ELSE created_at END FROM memories ORDER BY id",
                )
                .unwrap();
            s.query_map([], |r| {
                Ok((0..12).map(|i| format!("{:?}", r.get_ref(i).unwrap())).collect::<Vec<_>>().join("|"))
            })
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
        };
        assert_eq!(rows(&one), rows(&many));
        let dups = expected.iter().filter(|o| o.duplicate_of.is_some()).count();
        let similar = expected.iter().filter(|o| !o.similar.is_empty()).count();
        let superseded = expected.iter().filter(|o| !o.superseded.is_empty()).count();
        eprintln!(
            "{} memories: {dups} duplicates, {similar} with similar, {superseded} superseding",
            mems.len()
        );
    }

    /// The eval sets, saved twice over (every second save is a duplicate),
    /// then with each keyed fact's value changed (a supersession).
    /// "Now" for the expiry checks of `check_bulk_matches_old`.
    const CLOCK: i64 = 1_790_000_000;

    /// A mix of expiries: permanent, a day or a week, this session's,
    /// another session's (hidden from s1), already expired (hidden).
    fn expiry(i: usize) -> Expiry {
        match i % 9 {
            1 => Expiry { at: Some(CLOCK + 86_400), session: None },
            2 => Expiry { at: Some(CLOCK + 7 * 86_400), session: None },
            3 => Expiry::session("s1", CLOCK),
            4 => Expiry::session("s2", CLOCK),
            5 => Expiry { at: Some(CLOCK - 60), session: None },
            _ => Expiry::never(),
        }
    }

    /// The eval sets with mixed expiries, again with other expiries (a
    /// duplicate, wider or not, or a new copy of a hidden one), again for
    /// good, then with each keyed fact's value changed (a supersession,
    /// unless an expiring value meets a permanent one).
    fn eval_memories() -> Vec<Mem> {
        let base: Vec<Mem> = ["eval/dataset.json", "eval/dev_dataset.json", "eval/heldout_dataset.json"]
            .iter()
            .flat_map(|p| dataset_memories(p))
            .collect();
        let with = |shift: Option<usize>| -> Vec<Mem> {
            let x = |i: usize| shift.map_or(Expiry::never(), |s| expiry(i + s));
            base.iter()
                .enumerate()
                .map(|(i, (n, t, k, at, _))| (n.clone(), t.clone(), k.clone(), *at, x(i)))
                .collect()
        };
        let mut mems = with(Some(0));
        mems.extend(with(Some(4)));
        mems.extend(with(None));
        let changed: Vec<Mem> = base
            .iter()
            .enumerate()
            .filter(|(_, m)| m.2.is_some())
            .map(|(i, (ns, t, k, at, _))| {
                (ns.clone(), format!("{t} (changed)"), k.clone(), *at, expiry(i + 2))
            })
            .collect();
        mems.extend(changed);
        mems
    }

    /// A pseudo-random unit vector per text: word vectors that are all a
    /// little alike, as real ones are, so word alignment is never trivial.
    struct Noise;
    impl Embedder for Noise {
        fn id(&self) -> &str {
            "noise-test"
        }
        fn embed(&self, texts: &[String]) -> Vec<Vec<f32>> {
            texts
                .iter()
                .map(|t| {
                    let mut seed = t.bytes().fold(7u64, |h, b| h.wrapping_mul(31).wrapping_add(u64::from(b)));
                    let v: Vec<f32> = (0..256)
                        .map(|_| {
                            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                            ((seed >> 33) as f32 / (1u64 << 31) as f32) - 0.3
                        })
                        .collect();
                    let n = embed::dot(&v, &v).sqrt();
                    v.into_iter().map(|x| x / n).collect()
                })
                .collect()
        }
    }

    #[test]
    fn a_memory_must_share_more_with_a_long_prompt_than_the_usual() {
        // About the prompt: many plain words, more than the rest shares, and read so.
        assert!(heard(1.2, 1.5, 1.0, false, 100) > 0.0);
        // The same as any other of the store, and the reranker sees nothing in it.
        assert!(heard(0.6, 0.0, -8.0, false, 100) < 0.0);
        // A long memory, or the best of more of them, needs more.
        let of = |long, n| heard(1.0, 0.8, -3.0, long, n);
        assert!(of(true, 100) < of(false, 100) && of(false, 1000) < of(false, 100));
        // Shared words and the reranker's word each count for more.
        assert!(heard(1.0, 0.9, -3.0, false, 100) > of(false, 100));
        assert!(heard(1.0, 0.8, -2.0, false, 100) > of(false, 100));
    }

    #[test]
    fn input_and_output_are_not_the_user() {
        for q in ["why is disk I/O slow?", "async i/o runtime", "i18n files"] {
            assert!(!about_user(q), "{q}");
        }
        for q in ["which editor do I use?", "my editor", "when should I avoid I/O?"] {
            assert!(about_user(q), "{q}");
        }
    }

    #[test]
    fn bulk_saves_decide_as_one_at_a_time_did() {
        let mut mems = eval_memories();
        check_bulk_matches_old(Some(Arc::new(Bow)), &mems);
        check_bulk_matches_old(None, &mems);
        // Long memories too (many words: the matrix product path).
        let long: Vec<_> = mems
            .chunks(9)
            .map(|c| {
                let text = c.iter().map(|m| m.1.as_str()).collect::<Vec<_>>().join(" ");
                (c[0].0.clone(), text, None, None, c[0].4.clone())
            })
            .collect();
        mems.extend(long.clone());
        mems.extend(long);
        check_bulk_matches_old(Some(Arc::new(Noise)), &mems);
    }

    #[test]
    fn batched_neighbours_match_a_plain_scan() {
        let mut seed = 7u64;
        let mut rnd = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((seed >> 33) as f32 / (1u64 << 31) as f32) - 0.5
        };
        let mut unit = |n: usize| {
            let v: Vec<f32> = (0..n).map(|_| rnd()).collect();
            let l = embed::dot(&v, &v).sqrt();
            v.into_iter().map(|x| x / l).collect::<Vec<f32>>()
        };
        let mut idx = NsIndex::fresh();
        let add = |idx: &mut NsIndex, id: i64, v: Vec<f32>| {
            idx.insert(
                Memory { id, text: String::new(), key: None, tags: vec![], created_at: id },
                0,
                v,
                false,
                None,
            )
        };
        let mut id = 0;
        for _ in 0..9000 {
            // Exact copies make ties.
            let v = if id % 50 == 1 { idx.emb(idx.docs.len() - 1).to_vec() } else { unit(64) };
            add(&mut idx, id, v);
            id += 1;
        }
        for d in (0..9000).step_by(11) {
            idx.remove(d);
        }
        let qs: Vec<Vec<f32>> =
            (0..40).map(|t| if t % 3 == 0 { idx.emb(t * 100).to_vec() } else { unit(64) }).collect();
        let refs: Vec<&[f32]> = qs.iter().map(Vec::as_slice).collect();
        let near = nearest_batch(&idx, &refs, 10);
        // The index changes after the batch: removals within the slack, and new memories.
        let live: Vec<i64> = (1..9000).step_by(997).filter(|&d| idx.pos(d).is_some()).collect();
        for (n, &d) in live.iter().take(NEAR_SLACK).enumerate() {
            assert!(idx.remove(d));
            add(&mut idx, id, if n % 2 == 0 { qs[n].clone() } else { unit(64) });
            id += 1;
        }
        let id_of = |i: usize| idx.docs[i].mem.id;
        for (q, n) in qs.iter().zip(&near) {
            assert_eq!(n.nearest(&idx, q, 10), Some(nearest(&idx, q, 10, &|_| true)));
            let plain =
                (0..idx.docs.len()).filter(|&i| idx.docs[i].alive).map(|i| (i, embed::dot(q, idx.emb(i))));
            assert_eq!(n.nearest(&idx, q, 10), Some(best(plain.collect(), 10, id_of)));
        }
        // Past the slack it no longer applies.
        assert!(idx.remove(2));
        assert!(near.iter().all(|n| n.nearest(&idx, &qs[0], 10).is_none()));
    }

    /// The same with the real embedding model, on the eval sets and on any
    /// dataset files in `HIPPO_EQUIV_DATA` (comma-separated; e.g. a sample of
    /// LongMemEval turns). `HIPPO_EQUIV_MODEL`: the model's folder.
    /// `cargo test --release bulk_saves_with_the_model -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn bulk_saves_with_the_model_decide_as_one_at_a_time_did() {
        let dir = std::env::var("HIPPO_EQUIV_MODEL").expect("HIPPO_EQUIV_MODEL");
        let model: Arc<dyn Embedder> = Arc::new(embed::Model2Vec::load(&dir, Path::new(&dir)).unwrap());
        check_bulk_matches_old(Some(model.clone()), &eval_memories());
        for f in std::env::var("HIPPO_EQUIV_DATA").unwrap_or_default().split(',').filter(|f| !f.is_empty()) {
            check_bulk_matches_old(Some(model.clone()), &dataset_memories(f));
        }
    }

    #[test]
    fn newer_near_duplicate_comes_first() {
        let mut e = Engine::in_memory(Some(Arc::new(Bow))).unwrap();
        e.params.tau = 0.0;
        e.params.margin = 10.0;
        e.remember("d", "The atlas staging API listens on internal port 8080", None, &[], None).unwrap();
        let new =
            e.remember("d", "The atlas staging API listens on internal port 9090", None, &[], None).unwrap();
        let hits = e.recall(&["d"], "atlas api port", 5).unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].memory.id, new.id);
    }

    #[test]
    fn the_current_value_comes_first_for_a_question_about_now() {
        let mut e = eng();
        e.params.tau_lex = 0.0;
        // So narrow that the move is not a close runner-up: it is brought in.
        e.params.margin_lex = 0.01;
        let moved =
            e.remember("d", "We moved staging from Heroku to Fly.io in March", None, &[], None).unwrap();
        let old = e.remember("d", "Staging used to run on Heroku", None, &[], None).unwrap();
        let ids = |e: &mut Engine, q: &str| -> Vec<i64> {
            e.recall(&["d"], q, 5).unwrap().iter().map(|h| h.memory.id).collect()
        };
        assert_eq!(ids(&mut e, "where does staging run now?"), vec![moved.id, old.id]);
        assert_eq!(ids(&mut e, "where does staging run?")[0], moved.id);
        // A question about the past keeps the reranker's order.
        assert_eq!(ids(&mut e, "where did staging run before?")[0], old.id);
        e.params.current_first = false;
        assert_eq!(ids(&mut e, "where does staging run now?"), vec![old.id]);
        // The reply marks the old memory.
        e.params.current_first = true;
        let hits = e.recall(&["d"], "where does staging run now?", 5).unwrap();
        let notes = crate::mcp::reply_notes(&e, &hits.iter().map(|h| &h.memory).collect::<Vec<_>>());
        assert_eq!(
            notes.get(&old.id).map(String::as_str),
            Some(format!("superseded by #{}", moved.id).as_str())
        );
        assert!(!notes.contains_key(&moved.id));
    }

    #[test]
    fn another_projects_change_marks_and_moves_nothing() {
        let mut e = eng();
        e.params.tau_lex = 0.0;
        e.params.margin_lex = 100.0;
        let ours = e.remember("orbit", "Staging runs on Heroku", None, &[], None).unwrap();
        let theirs =
            e.remember("global", "Tidewater moved staging from Heroku to Fly.io", None, &[], None).unwrap();
        let mut reply = |ns: &str| {
            let hits = e.recall(&[ns, "global"], "where does staging run on Heroku?", 5).unwrap();
            let mems: Vec<&Memory> = hits.iter().map(|h| &h.memory).collect();
            (mems.iter().map(|m| m.id).collect::<Vec<_>>(), crate::mcp::reply_notes(&e, &mems))
        };
        let (ids, notes) = reply("orbit");
        assert_eq!(ids, vec![ours.id, theirs.id]);
        assert!(notes.is_empty(), "{notes:?}");
    }

    #[test]
    fn sees_writes_from_another_process() {
        let path = std::env::temp_dir().join(format!("hippo-shared-{}.db", std::process::id()));
        let mut server = Engine::open(&path, None).unwrap();
        assert!(server.recall(&["d"], "favourite editor", 5).unwrap().is_empty());
        let mut hook = Engine::open(&path, None).unwrap();
        hook.remember("d", "User's favourite editor is Helix", None, &[], None).unwrap();
        assert_eq!(server.recall(&["d"], "favourite editor", 5).unwrap().len(), 1);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn model_change_reembeds_on_load() {
        let path = std::env::temp_dir().join(format!("hippo-reembed-{}.db", std::process::id()));
        {
            let mut e = Engine::open(&path, None).unwrap();
            e.remember("d", "User drives a Tesla", None, &[], None).unwrap();
        }
        let mut e = Engine::open(&path, Some(Arc::new(Bow))).unwrap();
        e.params.tau = 0.0;
        assert_eq!(e.recall(&["d"], "tesla", 3).unwrap().len(), 1);
        let n: i64 = e
            .conn
            .query_row("SELECT COUNT(*) FROM memories WHERE model = ?1", [e.embed_tag()], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 1);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn remember_then_recall_lexically() {
        let mut e = eng();
        e.remember("d", "The atlas API listens on port 8080", None, &[], None).unwrap();
        e.remember("d", "User prefers oat milk in coffee", None, &[], None).unwrap();
        let hits = e.recall(&["d"], "which port does atlas api use", 3).unwrap();
        assert_eq!(hits.len(), 1);
        assert!(hits[0].memory.text.contains("8080"));
    }

    #[test]
    fn abstains_when_nothing_matches() {
        let mut e = eng();
        e.remember("d", "User prefers oat milk in coffee", None, &[], None).unwrap();
        assert!(e.recall(&["d"], "what is the staging database password", 3).unwrap().is_empty());
    }

    #[test]
    fn silent_when_the_attribute_asked_for_is_not_stored() {
        let mut e = eng();
        e.remember("d", "User has a ginger cat named Miso, adopted in 2021.", None, &[], None).unwrap();
        e.remember("d", "Prod AWS account is lumen-prod; the API listens on port 8443.", None, &[], None)
            .unwrap();
        assert!(e.recall(&["d"], "Who is Miso's vet?", 3).unwrap().is_empty());
        assert!(!e.recall(&["d"], "What is Miso's name?", 3).unwrap().is_empty());
        assert!(e.recall(&["d"], "What's the AWS account ID for lumen-prod?", 3).unwrap().is_empty());
        assert!(!e.recall(&["d"], "What port does the API listen on?", 3).unwrap().is_empty());
        // Without the check, only the threshold decides (here: answer anything).
        e.params.tau_lex = 0.0;
        assert!(e.recall(&["d"], "Who is Miso's vet?", 3).unwrap().is_empty());
        e.params.asked_check = false;
        assert!(!e.recall(&["d"], "Who is Miso's vet?", 3).unwrap().is_empty());
    }

    #[test]
    fn glossary_hints_do_not_hold_an_attribute() {
        // The hint says 1Password is "a password manager"; the memory names
        // no password, so it can't answer a question asking for one.
        let mut e = eng();
        e.params.tau_lex = 0.0;
        e.remember("d", "Developer keeps API credentials in 1Password", None, &[], None).unwrap();
        assert!(e.recall(&["d"], "1password", 3).unwrap().len() == 1);
        assert!(e.recall(&["d"], "What is my bank password?", 3).unwrap().is_empty());
        e.params.asked_check = false;
        assert!(!e.recall(&["d"], "What is my bank password?", 3).unwrap().is_empty());
    }

    #[test]
    fn silent_when_the_best_match_is_for_another_qualifier() {
        let mut e = eng();
        e.params.tau_lex = 0.0;
        e.remember("d", "Release owner for the payments service is Priya.", None, &[], None).unwrap();
        e.remember("d", "Staging listens on 8443.", None, &[], None).unwrap();
        assert!(e.recall(&["d"], "Who is the release owner for the search service?", 3).unwrap().is_empty());
        assert!(
            !e.recall(&["d"], "Who is the release owner for the payments service?", 3).unwrap().is_empty()
        );
        assert!(e.recall(&["d"], "What port does production use?", 3).unwrap().is_empty());
        assert!(!e.recall(&["d"], "What port does staging use?", 3).unwrap().is_empty());
        e.params.qualifier_check = false;
        assert!(!e.recall(&["d"], "Who is the release owner for the search service?", 3).unwrap().is_empty());
    }

    #[test]
    fn value_hints_are_found_but_hold_no_attribute() {
        let mut e = eng();
        e.params.tau_lex = 0.0;
        e.remember("d", "The admin UI runs at http://10.20.0.15:9000.", None, &[], None).unwrap();
        // "9000 is a network port": found by "port", but it holds no phone
        // number.
        assert!(!e.recall(&["d"], "port", 3).unwrap().is_empty());
        assert!(e.recall(&["d"], "What's the support phone number?", 3).unwrap().is_empty());
    }

    fn cues(c: &[&str]) -> Vec<String> {
        c.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn cues_find_a_memory_but_say_nothing_about_it() {
        let mut e = eng();
        e.params.tau_lex = 0.0;
        let id = e.remember("d", "User drives a Tesla Model 3", None, &[], None).unwrap().id;
        assert!(e.recall(&["d"], "what car do I own", 3).unwrap().is_empty());
        e.set_cues(&[(id, cues(&["which car do I own?", "vehicle"]))]).unwrap();
        let hits = e.recall(&["d"], "what car do I own", 3).unwrap();
        assert_eq!(hits[0].memory.text, "User drives a Tesla Model 3", "only its own text is returned");
        // A cue holds no attribute and no name.
        let cat = e.remember("d", "User has a ginger cat named Miso", None, &[], None).unwrap().id;
        e.set_cues(&[(cat, cues(&["who is Miso's vet?", "Copilot the cat"]))]).unwrap();
        assert!(e.recall(&["d"], "Who is Miso's vet?", 3).unwrap().is_empty());
        let c = e.candidates(&["d"], "is the cat called Copilot").unwrap();
        assert_eq!(c.iter().find(|c| c.id == cat).unwrap().named, [0.0]);
        // Saying it again is still a duplicate, and keeps the cues when it gives none.
        let o = e.remember("d", "User drives a Tesla Model 3", None, &[], None).unwrap();
        assert_eq!(o.duplicate_of, Some(id));
        e.set_cues(&[(id, vec![])]).unwrap();
        assert_eq!(e.cues_of(id).unwrap(), ["which car do I own?", "vehicle"]);
        let o = e.remember("d", "The staging DB password is hunter2-Xk29", None, &[], None).unwrap();
        e.set_cues(&[(o.id, cues(&["hunter2-Xk29"]))]).unwrap();
        assert!(!o.redacted.is_empty() && e.cues_of(o.id).unwrap().is_empty());
        // Nor does a new memory look similar because of them.
        e.params.similar = 0.0;
        e.params.tau_lex = 0.0;
        let o = e.remember("d", "Which vehicle fleet does the depot run", None, &[], None).unwrap();
        assert!(o.similar.iter().filter(|s| s.0 == id).all(|s| s.2 == 0.0), "{:?}", o.similar);
    }

    #[test]
    fn cues_reach_other_processes_and_snapshots() {
        let (path, dir) = temp_db("cues");
        let open = || {
            let mut e = Engine::open(&path, Some(Arc::new(Bow))).unwrap();
            e.snapshot_min = 1;
            e
        };
        let (mut a, mut b) = (open(), open());
        let id = a.remember("d", "User drives a Tesla Model 3", None, &[], None).unwrap().id;
        a.remember("d", "The blog is hosted on Netlify", None, &[], None).unwrap();
        let q = "which vehicle";
        let bare = ranked(&mut b, q);
        a.set_cues(&[(id, cues(&["vehicle"]))]).unwrap();
        let want = ranked(&mut a, q);
        assert_ne!(want, bare);
        assert_eq!(ranked(&mut b, q), want, "a live index catches up");
        a.save_snapshot("d").unwrap();
        assert!(open().read_snapshot("d").is_some());
        assert_eq!(ranked(&mut open(), q), want);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Whether any file beside the database holds `word`.
    fn on_disk(dir: &Path, word: &str) -> Vec<String> {
        let mut found = Vec::new();
        let mut todo = vec![dir.to_path_buf()];
        while let Some(d) = todo.pop() {
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                if e.path().is_dir() {
                    todo.push(e.path());
                } else if std::fs::read(e.path())
                    .is_ok_and(|b| b.windows(word.len()).any(|w| w == word.as_bytes()))
                {
                    found.push(e.file_name().to_string_lossy().into_owned());
                }
            }
        }
        found
    }

    fn snapshotting(path: &Path) -> Engine {
        let mut e = Engine::open(path, Some(Arc::new(Bow))).unwrap();
        e.snapshot_min = 1;
        e
    }

    /// Two notes in `d`, one of them about to be deleted, and no snapshot.
    fn two_notes(name: &str) -> (std::path::PathBuf, std::path::PathBuf, i64) {
        let (path, dir) = temp_db(name);
        let mut e = snapshotting(&path);
        let id = e.remember("d", "The vault phrase is quetzalcoatlus", None, &[], None).unwrap().id;
        e.remember("d", "The blog is hosted on Netlify", None, &[], None).unwrap();
        let _ = std::fs::remove_dir_all(snapshot::dir(&path));
        (path, dir, id)
    }

    /// `what` runs after a process has read the notes and before it writes
    /// their snapshot.
    fn between_read_and_write(path: &Path, what: impl FnOnce() + 'static) {
        BEFORE_SNAPSHOT.set(Some(Box::new(what)));
        snapshotting(path).load(&["d"]).unwrap();
        assert!(BEFORE_SNAPSHOT.take().is_none(), "a snapshot was to be written");
    }

    #[test]
    fn a_snapshot_read_before_a_forget_is_not_written_after_it() {
        let (path, dir, id) = two_notes("forget-race");
        let other = path.clone();
        between_read_and_write(&path, move || assert!(snapshotting(&other).forget(id).unwrap()));
        assert_eq!(on_disk(&dir, "quetzalcoatlus"), Vec::<String>::new());
        // The next process writes one.
        snapshotting(&path).load(&["d"]).unwrap();
        assert!(snapshotting(&path).read_snapshot("d").is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_snapshot_read_before_a_redaction_is_not_written_after_it() {
        let (path, dir, id) = two_notes("redact-race");
        let other = path.clone();
        between_read_and_write(&path, move || {
            let clean = secrets::redact_memory("The vault phrase is elsewhere", None, &[]);
            snapshotting(&other).rewrite(&[(id, clean)]).unwrap();
        });
        assert_eq!(on_disk(&dir, "quetzalcoatlus"), Vec::<String>::new());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_process_that_read_before_a_forget_reads_again_to_write() {
        let (path, dir, id) = two_notes("forget-own");
        let mut a = snapshotting(&path);
        a.load(&["d"]).unwrap();
        let _ = std::fs::remove_dir_all(snapshot::dir(&path));
        assert!(snapshotting(&path).forget(id).unwrap());
        // Its index keeps the words of what it no longer holds.
        a.load(&["d"]).unwrap();
        a.save_snapshot("d").unwrap();
        assert_eq!(on_disk(&dir, "quetzalcoatlus"), Vec::<String>::new());
        assert!(snapshotting(&path).read_snapshot("d").is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn forgetting_takes_what_a_killed_writer_left_and_the_snapshot_a_memory_moved_out_of() {
        let (path, dir, id) = two_notes("forget-left");
        let mut e = snapshotting(&path);
        e.load(&["d"]).unwrap();
        let file = snapshot::path(&path, "d");
        std::fs::copy(&file, file.with_extension("tmp999-0")).unwrap();
        assert!(e.forget(id).unwrap());
        assert_eq!(on_disk(&dir, "quetzalcoatlus"), Vec::<String>::new());

        let id = e.remember("d", "The spare phrase is archaeopteryx", None, &[], None).unwrap().id;
        e.save_snapshot("d").unwrap();
        e.adopt("elsewhere", &[id]).unwrap();
        assert!(e.forget(id).unwrap());
        assert_eq!(on_disk(&dir, "archaeopteryx"), Vec::<String>::new());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn opening_deletes_the_snapshots_that_will_not_be_read_again() {
        let (path, dir, id) = two_notes("sweep");
        snapshotting(&path).load(&["d"]).unwrap();
        let file = snapshot::path(&path, "d");
        let good = std::fs::read(&file).unwrap();
        let there = || {
            drop(snapshotting(&path));
            file.exists()
        };
        assert!(there(), "a good one stays");
        // As another version left it, in a project that may never be opened again.
        std::fs::write(&file, b"HIPPOIX3 a snapshot with quetzalcoatlus").unwrap();
        assert!(!there());
        // A deletion that did not get to delete the file.
        std::fs::write(&file, &good).unwrap();
        snapshotting(&path).conn.execute("DELETE FROM memories WHERE id = ?1", [id]).unwrap();
        assert!(!there());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_fact_that_goes_leaves_the_snapshot_usable() {
        let (path, dir, _) = two_notes("fact-goes");
        let mut e = snapshotting(&path);
        let fact = e.remember("d", "Node 20", Some("manifest.node"), &[], None).unwrap().id;
        e.conn.execute("UPDATE memories SET source = 'manifest' WHERE id = ?1", [fact]).unwrap();
        e.save_snapshot("d").unwrap();
        e.conn.execute("DELETE FROM memories WHERE id = ?1", [fact]).unwrap();
        assert!(e.read_snapshot("d").is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_the_user_saved_under_a_facts_key_counts_as_theirs() {
        let (path, dir, _) = two_notes("fact-key");
        let mut e = snapshotting(&path);
        let id = e.remember("d", "It is archaeopteryx", Some("manifest.vault"), &[], None).unwrap().id;
        for source in [None, Some("agent"), Some("import")] {
            let id = match source {
                None => id,
                _ => e.remember("d", "It is archaeopteryx", Some("manifest.vault"), &[], None).unwrap().id,
            };
            e.conn.execute("UPDATE memories SET source = ?1 WHERE id = ?2", params![source, id]).unwrap();
            let _ = std::fs::remove_dir_all(snapshot::dir(&path));
            let other = path.clone();
            between_read_and_write(&path, move || assert!(snapshotting(&other).forget(id).unwrap()));
            assert_eq!(on_disk(&dir, "archaeopteryx"), Vec::<String>::new(), "{source:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_database_of_before_that_is_being_written_opens_without_a_long_wait() {
        let (path, dir, id) = two_notes("gone-busy");
        let c = Connection::open(&path).unwrap();
        c.execute_batch(
            "DROP TRIGGER hippo_gone_delete; DROP TRIGGER hippo_gone_update; DROP TABLE hippo_gone; BEGIN IMMEDIATE",
        )
        .unwrap();
        let t = std::time::Instant::now();
        let mut e = snapshotting(&path);
        assert!(t.elapsed() < std::time::Duration::from_secs(3), "{:?}", t.elapsed());
        // It reads, and leaves no snapshot that a deletion could not take back.
        e.load(&["d"]).unwrap();
        assert!(!snapshot::path(&path, "d").exists());
        c.execute_batch("COMMIT").unwrap();
        // Masking makes what is missing.
        let clean = secrets::redact_memory("The vault phrase is elsewhere", None, &[]);
        e.rewrite(&[(id, clean)]).unwrap();
        assert!(gone_of(&e.conn, "d").is_some_and(|g| g != 0));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_database_of_before_that_cannot_be_written_is_read() {
        let (path, dir, _) = two_notes("gone-readonly");
        let c = Connection::open(&path).unwrap();
        c.execute_batch(
            "DROP TRIGGER hippo_gone_delete; DROP TRIGGER hippo_gone_update; DROP TABLE hippo_gone",
        )
        .unwrap();
        c.execute_batch("PRAGMA query_only = ON").unwrap();
        add_gone_triggers(&c).unwrap();
        assert_eq!(gone_of(&c, "d"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn nothing_is_written_once_the_data_is_deleted() {
        let (path, dir, _) = two_notes("uninstalled");
        let db = path.clone();
        between_read_and_write(&path, move || {
            std::fs::remove_file(&db).unwrap();
            let _ = std::fs::remove_dir_all(snapshot::dir(&db));
        });
        assert_eq!(on_disk(&dir, "quetzalcoatlus").iter().filter(|f| f.ends_with(".idx")).count(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_memory_with_a_secret_key_or_tag_keeps_no_cues() {
        let mut e = eng();
        let tok = format!("ghp_{}", "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xYz2A4");
        let id = e.remember("d", "The CI login is ci-bot", None, &[], None).unwrap().id;
        e.set_cues(&[(id, cues(&["who does aB3dE5f belong to?"]))]).unwrap();
        // As an older version stored it.
        e.conn
            .execute("UPDATE memories SET key = ?1 WHERE id = ?2", params![format!("ci.{tok}"), id])
            .unwrap();
        let clean = secrets::redact_memory("The CI login is ci-bot", Some(&format!("ci.{tok}")), &[]);
        e.rewrite(&[(id, clean)]).unwrap();
        assert!(e.cues_of(id).unwrap().is_empty());
    }

    #[test]
    fn a_view_set_aside_comes_back_even_after_a_panic() {
        let (path, dir) = temp_db("view");
        let (work, play) = (dir.join("work/shop"), dir.join("play/shop"));
        let mut e = Engine::open(&path, None).unwrap();
        for d in [&work, &play] {
            std::fs::create_dir_all(d.join(".git")).unwrap();
        }
        e.remember("shop", "The till is blue", None, &[], None).unwrap();
        crate::project::resolve(e.conn(), &work);
        let namesake = crate::project::resolve(e.conn(), &play);
        assert_ne!(namesake.ns, "shop");
        e.view = crate::project::View::of(e.conn(), &namesake).unwrap();
        assert!(e.view.is_some());
        let before = e.view.clone();
        assert!(e.set_view_aside() && e.view.is_none());
        // Twice loses nothing.
        assert!(!e.set_view_aside());
        e.view_again();
        assert_eq!(e.view, before);
        let m = std::sync::Mutex::new(e);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            lock(&m).set_view_aside();
            let _held = lock(&m);
            panic!("in the middle of a call");
        }));
        assert_eq!(lock(&m).view, before);
        drop(m);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_damaged_database_is_named_with_a_way_out_and_left_alone() {
        let (path, dir) = temp_db("damaged");
        std::fs::write(&path, "not a database at all ".repeat(100)).unwrap();
        let x = Engine::open(&path, None).err().unwrap();
        assert!(x.to_string().contains("is damaged") && x.to_string().contains(".recover"), "{x}");
        assert!(std::fs::read_to_string(&path).unwrap().starts_with("not a database"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn databases_from_before_cues_get_the_column() {
        let (path, dir) = temp_db("cues-old");
        let id = {
            let mut e = Engine::open(&path, None).unwrap();
            let id = e.remember("d", "We deploy on Fridays", None, &[], None).unwrap().id;
            e.conn
                .execute_batch(
                    "DROP TRIGGER cue_vectors_update; DROP TRIGGER cue_vectors_delete;
                     DROP TABLE cue_vectors; ALTER TABLE memories DROP COLUMN cues",
                )
                .unwrap();
            id
        };
        let mut e = Engine::open(&path, None).unwrap();
        assert!(e.cues_of(id).unwrap().is_empty());
        e.set_cues(&[(id, cues(&["release day"]))]).unwrap();
        drop(e);
        assert_eq!(Engine::open(&path, None).unwrap().cues_of(id).unwrap(), ["release day"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_bulk_save_catches_up_with_other_processes() {
        let (path, dir) = temp_db("bulk-race");
        let (mut a, mut b) = (Engine::open(&path, None).unwrap(), Engine::open(&path, None).unwrap());
        a.remember("d", "one", Some("k"), &[], None).unwrap();
        b.remember("d", "two", Some("k"), &[], None).unwrap();
        let item = NewMemory {
            ns: "d",
            text: "three",
            key: Some("k"),
            tags: &[],
            replaces: None,
            created_at: None,
            expiry: Expiry::never(),
        };
        assert_eq!(a.remember_many(&[item]).unwrap()[0].superseded.len(), 1);
        assert_eq!(a.list("d", 9, None).unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn two_processes_leave_one_value_under_a_key() {
        let (path, dir) = temp_db("one-value");
        Engine::open(&path, None).unwrap().remember("d", "start", Some("k"), &[], None).unwrap();
        let go = std::sync::Barrier::new(2);
        std::thread::scope(|s| {
            for who in ["a", "b"] {
                let (path, go) = (&path, &go);
                s.spawn(move || {
                    let mut e = Engine::open(path, None).unwrap();
                    e.load(&["d"]).unwrap();
                    for i in 0..60 {
                        go.wait();
                        e.remember("d", &format!("value {who} number {i}"), Some("k"), &[], None).unwrap();
                        go.wait();
                        let n: i64 = e
                            .conn
                            .query_row("SELECT count(*) FROM memories WHERE superseded_by IS NULL", [], |r| {
                                r.get(0)
                            })
                            .unwrap();
                        assert_eq!(n, 1, "round {i}");
                    }
                });
            }
        });
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn two_processes_lose_no_step_of_a_playbook() {
        let (path, dir) = temp_db("one-playbook");
        let save = |e: &mut Engine, text: &str, old: Option<i64>| {
            playbook::save(e, "d", text, None, &[], old, &Expiry::never(), None)
        };
        let go = std::sync::Barrier::new(2);
        let failed: usize = std::thread::scope(|s| {
            let run = |who: &'static str| {
                let (path, go) = (&path, &go);
                s.spawn(move || {
                    let mut e = Engine::open(path, None).unwrap();
                    let mut bad = 0;
                    for i in 0..60 {
                        // The whole, by its name; both succeed and one is left.
                        let whole = format!(
                            "Playbook: release relkit\nWhen: ship or publish relkit\n1. `relkit build`\n\
                             2. `relkit tag {who}{i}`"
                        );
                        go.wait();
                        bad += usize::from(save(&mut e, &whole, None).is_err());
                        go.wait();
                        let live = e.live_playbooks("d").unwrap();
                        bad += usize::from(live.len() != 1);
                        // One more step each, on the version both have read.
                        go.wait();
                        let step = format!("After step 2: `relkit announce {who}{i}`");
                        let r = save(&mut e, &step, Some(live[0].id));
                        if let Err(x) = &r {
                            bad += usize::from(!x.to_string().contains("was replaced by"));
                        }
                        go.wait();
                        let live = e.live_playbooks("d").unwrap();
                        let kept = live.len() == 1 && live[0].text.contains(&step[14..]);
                        bad += usize::from(kept != r.is_ok());
                        bad += usize::from(e.index(&format!("d{PLAYBOOKS}")).unwrap().alive != 1);
                        go.wait();
                    }
                    bad
                })
            };
            let threads = [run("a"), run("b")];
            threads.into_iter().map(|t| t.join().unwrap()).sum()
        });
        assert_eq!(failed, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Rows without a vector are given one while catching up, which happens
    /// inside the write transaction when they arrive just before it.
    #[test]
    fn catching_up_inside_a_write_transaction_computes_vectors() {
        let (path, dir) = temp_db("inside");
        let mut a = Engine::open(&path, Some(Arc::new(Bow))).unwrap();
        a.remember("d", "The first note is about apples", None, &[], None).unwrap();
        let mut b = Engine::open(&path, None).unwrap();
        b.remember("d", "The second note is about pears", Some("k"), &[], None).unwrap();
        a.conn.execute_batch("BEGIN IMMEDIATE").unwrap();
        assert_eq!(a.index("d").unwrap().alive, 2);
        assert!(!a.conn.is_autocommit());
        a.conn.execute_batch("COMMIT").unwrap();
        let without = "SELECT count(*) FROM memories WHERE embedding IS NULL";
        assert_eq!(b.conn.query_row(without, [], |r| r.get::<_, i64>(0)).unwrap(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A search computes the vectors that notes lack. It must not wait out
    /// another process to store them, nor lose them for that.
    #[test]
    fn a_search_does_not_wait_to_store_vectors() {
        let (path, dir) = temp_db("unstored");
        let mut a = Engine::open(&path, Some(Arc::new(Bow))).unwrap();
        a.set_encoder(crate::sentence::tests::Fake::new("fake"), None);
        a.wait_for_lock(busy::ASKED).unwrap();
        a.remember("d", "The first note is about apples", None, &[], None).unwrap();
        a.recall_asked(&["d"], "apples", 5, false).unwrap();
        // Saved without a model, as by a hook that has none.
        let mut b = Engine::open(&path, None).unwrap();
        b.remember("d", "The second note is about pears", None, &[], None).unwrap();
        let lacking = |c: &rusqlite::Connection| -> (i64, i64) {
            let q = "SELECT count(*) - count(embedding), count(*) - count(enc) FROM memories";
            c.query_row(q, [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap()
        };
        let other = rusqlite::Connection::open(&path).unwrap();
        let before = lacking(&other);
        assert!(before.0 == 1 && before.1 > 0, "{before:?}");
        other.execute_batch("BEGIN IMMEDIATE").unwrap();
        let t = std::time::Instant::now();
        let (hits, close) = a.recall_asked(&["d"], "pears", 5, false).unwrap();
        let found: Vec<&Hit> = hits.iter().chain(&close.hits).collect();
        assert!(t.elapsed() < std::time::Duration::from_secs(4), "{:?}", t.elapsed());
        assert!(found.iter().any(|h| h.memory.text.contains("pears")), "{found:?}");
        assert!(!a.save_vectors().unwrap());
        assert_eq!(lacking(&other), before);
        other.execute_batch("COMMIT").unwrap();
        assert!(a.save_vectors().unwrap());
        assert_eq!(lacking(&other), (0, 0));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_panic_does_not_leave_the_short_wait() {
        let mut e = Engine::in_memory(None).unwrap();
        e.wait_for_lock(busy::ASKED).unwrap();
        let quiet = std::panic::AssertUnwindSafe(|| {
            e.briefly_mut(|_| std::panic::resume_unwind(Box::new("mid-way")))
        });
        assert!(std::panic::catch_unwind::<_, ()>(quiet).is_err());
        assert_eq!(e.lock_wait.get(), busy::ASKED);
    }

    #[test]
    fn a_failed_write_is_undone_and_the_connection_still_works() {
        // SQLite undoes the statement (ABORT), or by itself everything
        // (ROLLBACK, as on a full disk).
        for how in ["ABORT", "ROLLBACK"] {
            let (path, dir) = temp_db(&format!("failed-{how}"));
            let (mut a, mut b) = (Engine::open(&path, None).unwrap(), Engine::open(&path, None).unwrap());
            a.remember("d", "The port is 1", Some("k"), &[], None).unwrap();
            let trigger = format!(
                "CREATE TRIGGER no BEFORE UPDATE OF superseded_by ON memories
                 BEGIN SELECT RAISE({how}, 'no'); END"
            );
            a.conn.execute_batch(&trigger).unwrap();
            let texts = |e: &mut Engine| -> Vec<String> {
                let mut v: Vec<String> = e.list("d", 9, None).unwrap().into_iter().map(|m| m.text).collect();
                let indexed = e.index("d").unwrap().alive as usize;
                assert_eq!(indexed, v.len(), "{how}: index and database differ");
                v.sort();
                v
            };

            assert!(a.remember("d", "The port is 2", Some("k"), &[], None).is_err());
            assert!(a.conn.is_autocommit());
            assert_eq!(texts(&mut a), ["The port is 1"]);

            let item = |text, key| NewMemory {
                ns: "d",
                text,
                key,
                tags: &[],
                replaces: None,
                created_at: None,
                expiry: Expiry::never(),
            };
            let items = [item("Deploys run on Fridays", None), item("The port is 3", Some("k"))];
            assert!(a.remember_many(&items).is_err());
            assert!(a.conn.is_autocommit());
            let kept: &[&str] = if how == "ABORT" {
                &["Deploys run on Fridays", "The port is 1"]
            } else {
                &["The port is 1"]
            };
            assert_eq!(texts(&mut a), kept);

            a.conn.execute_batch("DROP TRIGGER no").unwrap();
            b.remember("d", "The port is 4", Some("k"), &[], None).unwrap();
            assert_eq!(a.remember("d", "The port is 5", Some("k"), &[], None).unwrap().superseded.len(), 1);
            assert_eq!(texts(&mut a), texts(&mut b));
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn key_supersedes_previous_value() {
        let mut e = eng();
        let a = e.remember("d", "User lives in London", Some("user.city"), &[], None).unwrap();
        let b = e.remember("d", "User moved to Berlin", Some("user.city"), &[], None).unwrap();
        assert_eq!(b.superseded, vec![a.id]);
        let live = e.list("d", 10, None).unwrap();
        assert_eq!(live.len(), 1);
        assert!(live[0].text.contains("Berlin"));
    }

    #[test]
    fn duplicates_are_not_stored_twice() {
        let mut e = eng();
        let a = e.remember("d", "User likes dark roast coffee", None, &[], None).unwrap();
        let b = e.remember("d", "User likes dark  roast coffee.", None, &[], None).unwrap();
        assert_eq!(b.duplicate_of, Some(a.id));
    }

    #[test]
    fn recall_searches_several_namespaces() {
        let mut e = Engine::in_memory(None).unwrap();
        e.remember("global", "User prefers pnpm over npm", None, &[], None).unwrap();
        e.remember("shop", "The shop deploys to Fly.io from the main branch", None, &[], None).unwrap();
        e.remember("blog", "The blog is hosted on Netlify", None, &[], None).unwrap();
        let hits = e.recall(&["shop", "global"], "pnpm or npm", 5).unwrap();
        assert!(hits[0].memory.text.contains("pnpm"));
        let hits = e.recall(&["shop", "global"], "deploys Fly.io", 5).unwrap();
        assert!(hits[0].memory.text.contains("Fly.io"));
        assert!(e.recall(&["shop", "global"], "Netlify hosted blog", 5).unwrap().is_empty());
    }

    #[test]
    fn time_questions_search_their_window() {
        let mut e = eng();
        let day = 86_400;
        let old = e.remember("d", "We decided to drop the GraphQL gateway", None, &[], None).unwrap().id;
        e.set_created_at("d", old, now() - 40 * day).unwrap();
        let recent = e.remember("d", "We decided to ship the beta on Fridays", None, &[], None).unwrap().id;
        // Four days back: two would fall in the padded "yesterday" window late in a UTC day.
        e.set_created_at("d", recent, now() - 4 * day).unwrap();
        let ids = |hits: Vec<Hit>| hits.into_iter().map(|h| h.memory.id).collect::<Vec<_>>();
        assert_eq!(ids(e.recall(&["d"], "what did we decide recently?", 5).unwrap()), [recent]);
        assert_eq!(ids(e.recall(&["d"], "what did we decide 40 days ago", 5).unwrap()), [old]);
        // A topic plus a time still has to match the topic.
        assert!(e.recall(&["d"], "the kubernetes ingress broke recently", 5).unwrap().is_empty());
        assert!(e.recall(&["d"], "what did we decide yesterday", 5).unwrap().is_empty());
    }

    #[test]
    fn comparisons_return_each_event_oldest_first() {
        let mut e = eng();
        e.params.tau_lex = 0.0;
        let day = 86_400;
        let later = e.remember("d", "Volunteered at the charity bake sale for the school", None, &[], None);
        let later = later.unwrap().id;
        e.set_created_at("d", later, now() - 5 * day).unwrap();
        let first =
            e.remember("d", "Wore a suit to the charity gala at the museum", None, &[], None).unwrap().id;
        e.set_created_at("d", first, now() - 30 * day).unwrap();
        e.remember("d", "The museum cafe makes good espresso", None, &[], None).unwrap();
        let q = "Which event did I go to first, the charity gala or the bake sale?";
        let (_, hints) = e.search(&["d"], q).unwrap();
        assert_eq!(hints.events, [first, later]);
        let ids: Vec<i64> = e.recall(&["d"], q, 5).unwrap().into_iter().map(|h| h.memory.id).collect();
        assert_eq!(ids[..2], [first, later]);
    }

    #[test]
    fn wide_recall_of_a_topic_in_a_time_window() {
        // A window bonus scaled by an unbounded margin once made every
        // in-window score infinite (or NaN), and wide recall said nothing.
        let mut e = eng();
        e.params.tau_lex = 0.0;
        let day = 86_400;
        let mut ids = Vec::new();
        for (t, ago) in
            [("Baked sourdough bread with rye", 3), ("Baked banana bread", 9), ("Baked bread rolls", 60)]
        {
            let id = e.remember("d", t, None, &[], None).unwrap().id;
            e.set_created_at("d", id, now() - ago * day).unwrap();
            ids.push(id);
        }
        let hits =
            e.recall_wide(&["d"], "how many times did I bake bread in the past two weeks?", 10).unwrap();
        let got: Vec<i64> = hits.iter().map(|h| h.memory.id).collect();
        assert_eq!(got.len(), 3, "{got:?}");
        // In-window first.
        assert!(got[..2].contains(&ids[0]) && got[..2].contains(&ids[1]), "{got:?}");
        assert!(hits.iter().all(|h| h.score.is_finite()));
    }

    #[test]
    fn reordered_names_are_not_duplicates() {
        let mut e = eng();
        e.remember("d", "Alice reports to Bob", None, &[], None).unwrap();
        let b = e.remember("d", "Bob reports to Alice", None, &[], None).unwrap();
        assert_eq!(b.duplicate_of, None);
    }

    #[test]
    fn tidy_merges_and_undoes() {
        let mut e = Engine::in_memory(Some(Arc::new(Bow))).unwrap();
        let old = e.remember("global", "User's editor is Helix", None, &[], None).unwrap().id;
        let new = e.remember("global", "User's editor is Neovim", None, &[], None).unwrap().id;
        let short = e.remember("shop", "We deploy to Fly.io", None, &["auto".into()], None).unwrap().id;
        let long = e.remember("shop", "The shop deploys to Fly.io from main", None, &[], None).unwrap().id;
        e.remember("shop", "Staging API listens on 8080", None, &[], None).unwrap();
        e.remember("shop", "Production API listens on 9090", None, &[], None).unwrap();
        let groups = e.tidy(&["shop", "global"], "global").unwrap();
        let summary: Vec<(i64, Vec<i64>)> =
            groups.iter().map(|g| (g.keep.1.id, g.drop.iter().map(|d| d.1.id).collect())).collect();
        assert_eq!(summary, vec![(long, vec![short]), (new, vec![old])]);
        for g in &groups {
            let drop: Vec<i64> = g.drop.iter().map(|d| d.1.id).collect();
            assert_eq!(e.merge(g.keep.1.id, &drop).unwrap(), drop.len());
        }
        assert!(e.tidy(&["shop", "global"], "global").unwrap().is_empty());
        assert_eq!(e.list("global", 10, None).unwrap().len(), 1);
        assert_eq!(e.list("shop", 10, None).unwrap().len(), 3);
        let mut back = e.untidy().unwrap();
        back.sort();
        assert_eq!(back, vec![old, short]);
        let restored = e.list("shop", 10, None).unwrap();
        assert_eq!(restored.iter().find(|m| m.id == short).unwrap().tags, vec!["auto".to_string()]);
        assert_eq!(e.list("global", 10, None).unwrap().len(), 2);
    }

    #[test]
    fn an_undone_tidy_leaves_one_value_under_a_key() {
        let mut e = Engine::in_memory(None).unwrap();
        let old = e.remember("shop", "The till listens on port 7000", Some("till"), &[], None).unwrap().id;
        let more = "The till of the hall listens on port 7000";
        let other = e.remember("shop", more, None, &[], None).unwrap().id;
        e.merge(other, &[old]).unwrap();
        let new = e.remember("shop", "The till listens on port 8003", Some("till"), &[], None).unwrap().id;
        assert!(e.untidy().unwrap().is_empty());
        let live: Vec<i64> = e.list("shop", 9, Some("till")).unwrap().iter().map(|m| m.id).collect();
        assert_eq!(live, [new]);
        let by = "SELECT superseded_by FROM memories WHERE id = ?1";
        let by: Option<i64> = e.conn().query_row(by, [old], |r| r.get(0)).unwrap();
        assert_eq!(by, Some(new), "an older value of it");
        assert!(e.forget(new).unwrap());
    }

    #[test]
    fn undoing_two_tidies_brings_a_memory_back_once() {
        for again in [false, true] {
            let mut e = Engine::in_memory(Some(Arc::new(Bow))).unwrap();
            let say = |e: &mut Engine, t: &str| e.remember("shop", t, None, &[], None).unwrap().id;
            for _ in 0..2 {
                let short = say(&mut e, "We deploy to Fly.io");
                let long = say(&mut e, "We deploy to Fly.io from main");
                assert_eq!(e.merge(long, &[short]).unwrap(), 1);
            }
            if again {
                say(&mut e, "We deploy to Fly.io");
            }
            assert_eq!(e.untidy().unwrap().len(), usize::from(!again));
            assert_eq!(e.list("shop", 10, None).unwrap().len(), 2);
            assert!(e.untidy().unwrap().is_empty());
        }
    }

    #[test]
    fn namespaces_are_isolated() {
        let mut e = eng();
        e.remember("a", "Deploy with make ship", None, &[], None).unwrap();
        assert!(e.recall(&["b"], "how do I deploy", 3).unwrap().is_empty());
    }

    #[test]
    fn names_are_capitalised_words_after_the_first() {
        let mut n: Vec<String> =
            names("Who is Miso's vet in Berlin? Does GitHub Copilot help\nPlease ask Elena on Friday in May")
                .into_iter()
                .collect();
        n.sort();
        assert_eq!(n, ["berlin", "copilot", "elena", "github", "miso"]);
    }

    #[test]
    fn generic_acronyms_are_not_names() {
        let mut n: Vec<String> =
            names("What port does the API use? How many approvals does a PR need for the AUR package?")
                .into_iter()
                .collect();
        n.sort();
        assert_eq!(n, ["aur"]);
    }

    fn ranked(e: &mut Engine, q: &str) -> Vec<(i64, String)> {
        let p = e.params;
        let mut c = e.candidates(&["d"], q).unwrap();
        c.sort_by(|a, b| first_stage(&p, b).total_cmp(&first_stage(&p, a)).then(a.id.cmp(&b.id)));
        c.iter().map(|c| (c.id, format!("{:.6} {:.6} {:.6}", c.cos, c.soft, c.bm25))).collect()
    }

    #[test]
    fn snapshots_load_and_catch_up_to_the_same_index() {
        let dir = std::env::temp_dir().join(format!("hippo-snap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("m.db");
        let facts = [
            "The atlas API listens on port 8080",
            "User prefers pnpm over npm",
            "We deploy the shop to Fly.io from main",
            "User's editor is Helix",
            "Staging database is Postgres 16 on Neon",
            "The blog is hosted on Netlify",
        ];
        let open = |min: usize| {
            let mut e = Engine::open(&path, Some(Arc::new(Bow))).unwrap();
            e.snapshot_min = min;
            e
        };
        let mut writer = open(usize::MAX);
        let mut ids = Vec::new();
        for (i, f) in facts.iter().cycle().take(60).enumerate() {
            ids.push(writer.remember("d", &format!("{f} (note {i})"), None, &[], None).unwrap().id);
        }
        let file = snapshot::path(&path, "d");
        let queries = ["which port does atlas use", "package manager", "where is the blog hosted", "editor"];
        // First load builds from SQLite and saves a snapshot; the next loads from it.
        let mut a = open(1);
        let built: Vec<_> = queries.iter().map(|q| ranked(&mut a, q)).collect();
        assert!(file.is_file() && open(1).read_snapshot("d").is_some());
        let mut b = open(1);
        assert_eq!(queries.iter().map(|q| ranked(&mut b, q)).collect::<Vec<_>>(), built);
        // Changes after the snapshot: new, forgotten and superseded memories.
        writer.remember("d", "The atlas API moved to port 9090", None, &[], Some(ids[0])).unwrap();
        writer.forget(ids[1]).unwrap();
        writer.remember("d", "User switched from pnpm to bun", Some("user.pm"), &[], None).unwrap();
        let mut fresh = rebuilt(&path);
        let want: Vec<_> = queries.iter().map(|q| ranked(&mut fresh, q)).collect();
        assert_ne!(want, built);
        // A live index catches up, and so does a new one loaded from the old snapshot.
        assert_eq!(queries.iter().map(|q| ranked(&mut b, q)).collect::<Vec<_>>(), want);
        let mut c = open(1);
        assert_eq!(queries.iter().map(|q| ranked(&mut c, q)).collect::<Vec<_>>(), want);
        // A damaged snapshot is ignored: cut short, or one byte changed.
        let bytes = std::fs::read(&file).unwrap();
        std::fs::write(&file, &bytes[..bytes.len() / 2]).unwrap();
        let mut d = open(usize::MAX);
        assert_eq!(queries.iter().map(|q| ranked(&mut d, q)).collect::<Vec<_>>(), want);
        let at = bytes.windows(5).position(|w| w == b"Helix").unwrap();
        let mut flipped = bytes.clone();
        flipped[at] = b'F';
        std::fs::write(&file, &flipped).unwrap();
        assert!(open(usize::MAX).read_snapshot("d").is_none());
        std::fs::write(&file, &bytes).unwrap();
        assert!(open(usize::MAX).read_snapshot("d").is_some());
        // Shrunk below the size worth one, the next load removes it.
        open(1000).load(&["d"]).unwrap();
        assert!(!file.exists());
        // One of another database at the same path is ignored.
        std::fs::write(&file, &bytes).unwrap();
        drop(writer);
        for f in ["m.db", "m.db-wal", "m.db-shm"] {
            let _ = std::fs::remove_file(dir.join(f));
        }
        let mut other = open(usize::MAX);
        other.remember("d", "User's editor is Zed", None, &[], None).unwrap();
        assert!(open(usize::MAX).read_snapshot("d").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Every live memory of `ns` as `e`'s index holds it, and as SQLite does.
    fn indexed_and_stored(e: &mut Engine, ns: &str) -> (Vec<Memory>, Vec<Memory>) {
        e.load(&[ns]).unwrap();
        let idx = &e.indexes[ns];
        let mut held: Vec<Memory> = idx.docs.iter().filter(|d| d.alive).map(|d| d.mem.clone()).collect();
        held.sort_by_key(|m| m.id);
        assert_eq!(held.len(), idx.alive as usize, "alive count");
        assert_eq!(held.len(), idx.by_id.len(), "one document per id");
        let stored = e.list(ns, usize::MAX, None).unwrap().into_iter().rev().collect();
        (held, stored)
    }

    /// An engine that builds every index from SQLite, never from a snapshot.
    fn rebuilt(path: &Path) -> Engine {
        let mut e = Engine::open(path, Some(Arc::new(Bow))).unwrap();
        e.db = None;
        e
    }

    fn temp_db(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("hippo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        (dir.join("m.db"), dir)
    }

    /// Whether any of the database's files has `word` in it.
    fn in_db(path: &Path, word: &str) -> bool {
        ["", "-wal"].iter().any(|end| {
            let mut file = path.as_os_str().to_owned();
            file.push(end);
            std::fs::read(file).unwrap_or_default().windows(word.len()).any(|w| w == word.as_bytes())
        })
    }

    #[test]
    fn a_process_stopped_right_after_the_commit_leaves_the_log_to_the_next_one() {
        type Delete = fn(&mut Engine, i64) -> Result<()>;
        let ways: [(&str, Delete); 3] = [
            ("forget", |e, id| e.forget(id).map(drop)),
            ("alone", |e, id| e.forget_alone(&[id], |_| true).map(drop)),
            ("mask", |e, id| {
                let text = "The vault phrase is [redacted]".to_string();
                let clean = secrets::Clean { text, key: None, tags: vec![], kinds: vec![] };
                e.rewrite(&[(id, clean)]).map(drop)
            }),
        ];
        for (name, delete) in ways {
            let (path, dir) = temp_db(&format!("killed-{name}"));
            let mut e = Engine::open(&path, None).unwrap();
            let id = e.remember("d", "The vault phrase is quetzalcoatlus", None, &[], None).unwrap().id;
            // Another process has the database open: the log outlives this one.
            let other = Connection::open(&path).unwrap();
            other.query_row("SELECT count(*) FROM memories", [], |r| r.get::<_, i64>(0)).unwrap();
            KILL.set(true);
            let err = delete(&mut e, id).unwrap_err().to_string();
            assert!(err.contains("killed"), "{name}: {err}");
            drop(e);
            assert!(in_db(&path, "quetzalcoatlus"), "{name}: the log still has it");
            assert!(scrub::owed(&path), "{name}: nobody would empty it");
            let e = Engine::open(&path, None).unwrap();
            assert!(!in_db(&path, "quetzalcoatlus"), "{name}");
            assert!(!scrub::owed(&path), "{name}");
            drop((e, other));
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn catching_up_sees_ids_reused_after_a_restore() {
        let (path, dir) = temp_db("reuse");
        let open = |min: usize| {
            let mut e = Engine::open(&path, Some(Arc::new(Bow))).unwrap();
            e.snapshot_min = min;
            e
        };
        let mut writer = open(usize::MAX);
        for i in 0..20 {
            writer.remember("d", &format!("Background fact number {i}"), None, &[], None).unwrap();
        }
        let backup = dir.join("backup.db");
        writer.conn.execute("VACUUM INTO ?1", [backup.to_str().unwrap()]).unwrap();
        writer.remember("d", "The vault door code is 4711", None, &[], None).unwrap();
        // A server, and a snapshot, that hold the vault code.
        let mut server = open(1);
        assert_eq!(server.recall(&["d"], "vault door code", 3).unwrap().len(), 1);
        // The backup comes back (through SQLite's backup API, as the sqlite3
        // shell's .restore does) and a keyword-only hook saves something
        // else, which gets the vault code's id.
        writer.conn.execute("ATTACH ?1 AS bak", [backup.to_str().unwrap()]).unwrap();
        writer
            .conn
            .execute_batch(
                "BEGIN IMMEDIATE; DELETE FROM main.memories; INSERT INTO main.memories SELECT * FROM bak.memories;
                 UPDATE main.sqlite_sequence SET seq = (SELECT seq FROM bak.sqlite_sequence); COMMIT;
                 DETACH bak;",
            )
            .unwrap();
        let mut hook = Engine::open(&path, None).unwrap();
        let garage = hook.remember("d", "Our garage is painted purple", None, &[], None).unwrap().id;
        assert!(server.indexes["d"].by_id.contains_key(&garage), "the id is reused");
        for e in [&mut server, &mut open(1)] {
            let hits = e.recall(&["d"], "vault door code", 3).unwrap();
            assert!(hits.iter().all(|h| !h.memory.text.contains("vault")));
            assert_eq!(e.recall(&["d"], "garage painted purple", 3).unwrap()[0].memory.id, garage);
            let (held, stored) = indexed_and_stored(e, "d");
            assert_eq!(held, stored);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn catching_up_sees_memories_backdated_by_another_process() {
        let (path, dir) = temp_db("backdate");
        let open = |min: usize| {
            let mut e = Engine::open(&path, Some(Arc::new(Bow))).unwrap();
            e.snapshot_min = min;
            e
        };
        let mut server = open(1);
        server.remember("d", "We decided to ship the beta on Fridays", None, &[], None).unwrap();
        server.load(&["d"]).unwrap();
        // An import: saved, seen by the server, then backdated.
        let mut import = open(usize::MAX);
        let id = import.remember("d", "We decided to drop the GraphQL gateway", None, &[], None).unwrap().id;
        server.load(&["d"]).unwrap();
        let snapshot = open(1);
        snapshot.write_snapshot("d", &server.indexes["d"]);
        import.set_created_at("d", id, now() - 40 * 86_400).unwrap();
        let ids = |hits: Vec<Hit>| hits.into_iter().map(|h| h.memory.id).collect::<Vec<_>>();
        for e in [&mut server, &mut open(1)] {
            assert!(!ids(e.recall(&["d"], "what did we decide recently?", 5).unwrap()).contains(&id));
            assert_eq!(ids(e.recall(&["d"], "what did we decide 40 days ago", 5).unwrap()), [id]);
            let (held, stored) = indexed_and_stored(e, "d");
            assert_eq!(held, stored);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_database_from_before_change_tracking_starts_over() {
        let (path, dir) = temp_db("epoch");
        let mut server = Engine::open(&path, Some(Arc::new(Bow))).unwrap();
        let id = server.remember("d", "The vault door code is 4711", None, &[], None).unwrap().id;
        server.load(&["d"]).unwrap();
        // Restored from a copy made by hippo 0.4.1: no epoch, every rev 0,
        // and an old hippo saved something else under the same id.
        let old = Connection::open(&path).unwrap();
        old.execute_batch(
            "BEGIN IMMEDIATE; DROP TABLE hippo_meta; DROP TRIGGER memories_rev_insert;
             DELETE FROM memories; COMMIT;",
        )
        .unwrap();
        old.execute(
            "INSERT INTO memories (id, namespace, text, tags, created_at, rev) VALUES (?1, 'd', ?2, '', 1, ?3)",
            params![id, "Our garage is painted purple", server.indexes["d"].docs[0].rev],
        )
        .unwrap();
        let hits = server.recall(&["d"], "vault door code", 3).unwrap();
        assert!(hits.iter().all(|h| !h.memory.text.contains("vault")));
        assert_eq!(server.recall(&["d"], "garage painted purple", 3).unwrap()[0].memory.id, id);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_id_is_indexed_once() {
        let mut idx = NsIndex::default();
        let m = |text: &str| Memory { id: 7, text: text.into(), key: None, tags: vec![], created_at: 0 };
        idx.insert(m("first text"), 1, vec![], false, None);
        idx.insert(m("second text"), 2, vec![], false, None);
        assert_eq!((idx.alive, idx.by_id.len(), idx.docs.iter().filter(|d| d.alive).count()), (1, 1, 1));
        assert_eq!(idx.get(7).unwrap().mem.text, "second text");
        assert_eq!(idx.df[idx.vocab.get("first").unwrap() as usize], 0);
    }

    /// A write that must not be refused. When it is, says why: `writes` counts
    /// those of everybody.
    fn allowed<T>(writes: &std::sync::atomic::AtomicU64, write: impl FnOnce() -> Result<T>) -> T {
        use std::sync::atomic::Ordering::Relaxed;
        let (before, t) = (writes.load(Relaxed), std::time::Instant::now());
        let r = write();
        let (others, waited) = (writes.load(Relaxed) - before, t.elapsed());
        match r {
            Ok(v) => {
                writes.fetch_add(1, Relaxed);
                v
            }
            Err(x) if waited < busy::WAIT => panic!("refused without waiting (after {waited:?}): {x:#}"),
            Err(x) if others == 0 => {
                panic!("deadlock, or a disk that stands still: nobody wrote for {waited:?}: {x:#}")
            }
            Err(x) => panic!("starved: the others wrote {others} times in {waited:?}: {x:#}"),
        }
    }

    /// Several processes (connections) writing to one namespace at once: each
    /// one's index ends up holding exactly what SQLite does, scored the same
    /// as a fresh build.
    #[test]
    fn concurrent_writers_stay_in_sync() {
        let (path, dir) = temp_db("concurrent");
        Engine::open(&path, None).unwrap();
        let writes = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let kept = Arc::new(std::sync::atomic::AtomicI64::new(0));
        let workers: Vec<_> = (0..3)
            .map(|w| {
                let path = path.clone();
                let writes = writes.clone();
                let kept = kept.clone();
                std::thread::spawn(move || {
                    let mut e = Engine::open(&path, Some(Arc::new(Bow))).unwrap();
                    e.wait_for_lock(busy::ASKED).unwrap();
                    e.snapshot_min = 40;
                    let mut mine = Vec::new();
                    for i in 0..60 {
                        let text = format!("Worker {w} note {i} about topic{}", i % 7);
                        let key = (i % 5 == 0).then(|| format!("k{}", i % 3));
                        let o = allowed(&writes, || e.remember("d", &text, key.as_deref(), &[], None));
                        mine.push(o.id);
                        if i % 4 == 0 {
                            allowed(&writes, || e.set_created_at("d", o.id, 1_000_000 + i));
                        }
                        if i % 6 == 0 {
                            allowed(&writes, || e.forget(mine[i as usize / 2]));
                        }
                        e.recall(&["d"], &format!("topic{}", i % 7), 3).unwrap();
                        if w == 0 && i == 30 {
                            // A snapshot of an index caught up mid-way, kept
                            // aside: the others' `forget` deletes snapshots.
                            kept.store(e.indexes["d"].gone.unwrap(), std::sync::atomic::Ordering::Relaxed);
                            let tag = e.snapshot_tag().unwrap();
                            let aside = path.with_extension("aside");
                            snapshot::write_atomic(
                                &aside,
                                |s| e.indexes["d"].encode(s, &tag, e.epoch),
                                || Some(()),
                            )
                            .unwrap();
                        }
                    }
                    e
                })
            })
            .collect();
        let mut engines: Vec<Engine> = workers.into_iter().map(|t| t.join().unwrap()).collect();
        let mut fresh = rebuilt(&path);
        let queries = ["topic3 note", "worker 1 topic5", "about topic0"];
        let want: Vec<_> = queries.iter().map(|q| ranked(&mut fresh, q)).collect();
        let mut from_snapshot = Engine::open(&path, Some(Arc::new(Bow))).unwrap();
        from_snapshot.snapshot_min = 40;
        let snap = snapshot::path(&path, "d");
        std::fs::create_dir_all(snap.parent().unwrap()).unwrap();
        std::fs::rename(path.with_extension("aside"), snap).unwrap();
        // The deletions since make it one nobody reads. To catch up from it
        // all the same, say that there were none.
        assert!(from_snapshot.read_snapshot("d").is_none());
        let was = kept.load(std::sync::atomic::Ordering::Relaxed);
        from_snapshot.conn.execute("UPDATE hippo_gone SET v = ?1 WHERE ns = 'd'", [was]).unwrap();
        assert!(from_snapshot.read_snapshot("d").is_some());
        engines.push(from_snapshot);
        for e in &mut engines {
            let (held, stored) = indexed_and_stored(e, "d");
            assert_eq!(held, stored);
            assert_eq!(queries.iter().map(|q| ranked(e, q)).collect::<Vec<_>>(), want);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fast_scan_picks_exactly_what_a_plain_scan_would() {
        // Pseudo-random unit vectors, with exact duplicates and near-ties,
        // across the parallel threshold.
        let mut seed = 42u64;
        let mut rnd = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((seed >> 33) as f32 / (1u64 << 31) as f32) - 0.5
        };
        let unit = |v: Vec<f32>| {
            let n = embed::dot(&v, &v).sqrt();
            v.into_iter().map(|x| x / n).collect::<Vec<f32>>()
        };
        let mut idx = NsIndex::default();
        let mut prev: Vec<f32> = Vec::new();
        for id in 0..(PARALLEL_SCAN as i64 + 5000) {
            let v = if id % 97 == 0 && !prev.is_empty() {
                prev.clone()
            } else if id % 89 == 0 && !prev.is_empty() {
                unit(prev.iter().map(|x| x + 1e-7 * rnd()).collect())
            } else {
                unit((0..48).map(|_| rnd()).collect())
            };
            prev = v.clone();
            let mem = Memory { id, text: String::new(), key: None, tags: vec![], created_at: id };
            idx.insert(mem, 0, v, false, None);
        }
        for id in (0..2000).step_by(7) {
            idx.remove(id);
        }
        let id_of = |i: usize| idx.docs[i].mem.id;
        for t in 0..20 {
            let q =
                if t % 2 == 0 { idx.emb(5000 + t).to_vec() } else { unit((0..48).map(|_| rnd()).collect()) };
            let keep = |m: &Memory| m.created_at % 3 != 0 || t % 4 == 0;
            for k in [1, 10, 50] {
                let plain: Vec<(usize, f32)> = (0..idx.docs.len())
                    .filter(|&i| idx.docs[i].alive && keep(&idx.docs[i].mem))
                    .map(|i| (i, embed::dot(&q, idx.emb(i))))
                    .collect();
                assert_eq!(nearest(&idx, &q, k, &keep), best(plain, k, id_of), "query {t}, k {k}");
            }
        }
    }

    #[test]
    fn forget_removes_from_recall() {
        let mut e = eng();
        let a = e.remember("d", "The atlas API listens on port 8080", None, &[], None).unwrap();
        assert!(e.forget(a.id).unwrap());
        assert!(e.recall(&["d"], "atlas api port", 3).unwrap().is_empty());
    }

    #[test]
    fn a_date_expires_at_the_end_of_that_day_here() {
        use crate::day::tests::{at, auckland, kolkata, phoenix};
        for (zone, hours) in [(phoenix as fn(i64) -> i64, 7.0), (kolkata, -5.5), (auckland, -13.0)] {
            at(zone, || {
                let x = Expiry::parse("2026-12-31", None, 1_000_000).unwrap();
                assert_eq!(x.at, Some(1_798_761_600 + (hours * 3_600.0) as i64));
                assert_eq!(crate::mcp::expiry_note(&x), "until 2026-12-31");
            });
        }
    }

    #[test]
    fn expiry_parses_durations_dates_and_session() {
        let now = 1_000_000;
        let p = |s: &str, sess: Option<&str>| Expiry::parse(s, sess, now);
        assert_eq!(p("7d", None).unwrap().at, Some(now + 7 * 86_400));
        assert_eq!(p("12h", None).unwrap().at, Some(now + 12 * 3_600));
        assert_eq!(p("30m", None).unwrap().at, Some(now + 1_800));
        assert_eq!(p("2w", None).unwrap().at, Some(now + 14 * 86_400));
        assert_eq!(p("2026-12-31", None).unwrap().at, Some(1_798_761_600));
        assert_eq!(p("999999999999999w", None).unwrap().at, Some(i64::MAX));
        assert!(p("never", None).unwrap().is_never() && p("", None).unwrap().is_never());
        assert_eq!(p("session", Some("s1")).unwrap(), Expiry::session("s1", now));
        assert!(p("session", None).is_err() && p("session", Some("")).is_err());
        assert!(p("soon", None).is_err() && p("0d", None).is_err() && p("3y", None).is_err());
    }

    #[test]
    fn a_start_finds_old_notes_on_how_work_is_done() {
        let path = std::env::temp_dir().join(format!("hippo-older-{}.db", std::process::id()));
        let mut e = Engine::open(&path, None).unwrap();
        let old = e.remember("d", "Commit messages are in German", None, &[], None).unwrap().id;
        let gone = e.remember("d", "Code review goes through Gerrit", None, &[], None).unwrap().id;
        let fact = e.remember("d", "The barn has a red door", None, &[], None).unwrap().id;
        let other = e.remember("other", "Commit messages are in Dutch", None, &[], None).unwrap().id;
        for i in 0..12 {
            e.remember("d", &format!("Lorry {i} came with {} kilos", 300 + i * 7), None, &[], None).unwrap();
        }
        e.forget(gone).unwrap();
        // As a hook does, which loads no notes.
        let e = Engine::open(&path, None).unwrap();
        let ids: Vec<i64> = e.older_on_work("d", 5).unwrap().iter().map(|m| m.id).collect();
        assert_eq!(ids, [old], "not {gone}, {fact}, {other}");
        drop(e);
        for end in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{end}", path.display()));
        }
    }

    #[test]
    fn expired_memories_are_never_recalled_and_tidy_deletes_them() {
        let mut e = Engine::in_memory(None).unwrap();
        let t0 = now();
        e.params.clock = Some(t0);
        let week = Expiry::parse("7d", None, t0).unwrap();
        let o =
            e.remember_until("d", "The staging cluster is frozen for the release", None, &[], None, &week);
        let id = o.unwrap().id;
        e.remember("d", "The staging cluster runs on Kubernetes", None, &[], None).unwrap();
        let ask = |e: &mut Engine| -> Vec<i64> {
            e.recall(&["d"], "staging cluster", 5).unwrap().iter().map(|h| h.memory.id).collect()
        };
        assert!(ask(&mut e).contains(&id));
        assert!(e.list("d", 10, None).unwrap().iter().any(|m| m.id == id));
        assert!(e.tidy(&["d"], "global").unwrap().is_empty(), "expiring memories are never merged");
        e.params.clock = Some(t0 + 8 * 86_400);
        assert!(!ask(&mut e).contains(&id), "expired");
        assert!(!ask(&mut e).is_empty(), "the permanent one still answers");
        assert!(e.list("d", 10, None).unwrap().iter().all(|m| m.id != id));
        assert!(e.keyed_and_recent("d", 10).unwrap().iter().all(|m| m.id != id));
        assert_eq!(e.expired(Some(&["d"])).unwrap().len(), 1);
        assert_eq!(e.expired(Some(&["other"])).unwrap().len(), 0);
        assert_eq!(e.purge_expired(None).unwrap().0, 1);
        assert!(e.expired(None).unwrap().is_empty() && e.expiry_of(id).unwrap().is_never());
    }

    #[test]
    fn what_a_note_with_an_end_replaced_is_there_again() {
        let mut e = Engine::in_memory(None).unwrap();
        let t0 = now();
        e.params.clock = Some(t0);
        let old = e.remember("d", "The till listens on port 7000", Some("till"), &[], None).unwrap().id;
        let week = Expiry::parse("7d", None, t0).unwrap();
        let a = e.remember("d", "The till listens on port 7001", None, &[], Some(old)).unwrap().id;
        // Given an end only later: a note with one replaces none without.
        e.set_expiry(a, &week).unwrap();
        e.remember_until("d", "The till listens on port 7002", None, &[], Some(a), &week).unwrap();
        e.params.clock = Some(t0 + 8 * 86_400);
        assert_eq!(e.purge_expired(None).unwrap().0, 1);
        let m = e.list("d", 9, None).unwrap();
        assert_eq!((m.len(), m[0].id, m[0].key.as_deref()), (1, old, Some("till")));
        assert_eq!(e.all_rows().unwrap().len(), 1, "the other one had an end too");
    }

    #[test]
    fn saying_it_again_with_replaces_retires_the_old_note() {
        let mut e = Engine::in_memory(None).unwrap();
        let old = e.remember("p", "API settings live in config.py", None, &[], None).unwrap().id;
        let new = e.remember("p", "API settings live in settings/api.py", None, &[], None).unwrap().id;
        let o = e.remember("p", "API settings live in settings/api.py", None, &[], Some(old)).unwrap();
        assert_eq!((o.duplicate_of, o.superseded), (Some(new), vec![old]));
        assert!(e.list("p", 10, None).unwrap().iter().all(|m| m.id != old));
        assert!(
            e.recall(&["p"], "where do API settings live", 5).unwrap().iter().all(|h| h.memory.id != old)
        );
    }

    #[test]
    fn session_memories_stay_in_their_session() {
        let mut e = Engine::in_memory(None).unwrap();
        let t0 = now();
        e.session = Some("s1".into());
        let x = Expiry::session("s1", t0);
        let id =
            e.remember_until("d", "For now, skip the integration tests.", None, &[], None, &x).unwrap().id;
        let finds = |e: &mut Engine, s: Option<&str>| {
            e.session = s.map(str::to_string);
            let hit = e.recall(&["d"], "integration tests", 5).unwrap().iter().any(|h| h.memory.id == id);
            assert_eq!(hit, e.list("d", 10, None).unwrap().iter().any(|m| m.id == id), "{s:?}");
            hit
        };
        assert!(finds(&mut e, Some("s1")));
        assert!(!finds(&mut e, Some("s2")), "another session");
        assert!(!finds(&mut e, Some("")), "a hook that got no session id");
        assert!(finds(&mut e, None), "the user, from the CLI");
        // Another session says the same: a copy of its own.
        e.session = Some("s2".into());
        let o = e.remember_until("d", "For now, skip the integration tests.", None, &[], None, &x).unwrap();
        assert!(o.duplicate_of.is_none());
        // Said for good in s1: the session memory becomes permanent.
        e.session = Some("s1".into());
        let o = e.remember("d", "For now, skip the integration tests.", None, &[], None).unwrap();
        assert_eq!(o.duplicate_of, Some(id));
        assert!(e.expiry_of(id).unwrap().is_never());
        assert!(finds(&mut e, Some("s2")));
    }

    #[test]
    fn an_expiring_memory_never_replaces_a_permanent_one() {
        let mut e = Engine::in_memory(None).unwrap();
        let p = e.remember("d", "The API listens on port 8080", Some("api.port"), &[], None).unwrap().id;
        let x = Expiry::parse("1d", None, now()).unwrap();
        let o = e.remember_until("d", "The API listens on port 3001 today", Some("api.port"), &[], None, &x);
        assert!(o.unwrap().superseded.is_empty());
        assert_eq!(e.list("d", 10, None).unwrap().len(), 2);
        assert!(e.remember_until("d", "Port 3001 for now", None, &[], Some(p), &x).is_err());
        // A permanent one replaces an expiring one as usual.
        let t = e.remember_until("d", "Deploys are paused", Some("deploy.state"), &[], None, &x).unwrap().id;
        let o = e.remember("d", "Deploys run from main", Some("deploy.state"), &[], None).unwrap();
        assert_eq!(o.superseded, [t]);
    }

    #[test]
    fn databases_from_before_expiry_get_the_columns() {
        let (path, dir) = temp_db("expiry");
        {
            // As hippo 0.5.1 left it: rev and source, no expiry.
            let c = Connection::open(&path).unwrap();
            c.execute_batch(SCHEMA).unwrap();
            c.execute_batch("ALTER TABLE memories ADD COLUMN source TEXT").unwrap();
            c.execute(
                "INSERT INTO memories (namespace, text, created_at) VALUES ('d', 'We deploy on Fridays', 1)",
                [],
            )
            .unwrap();
        }
        let mut e = Engine::open(&path, None).unwrap();
        assert_eq!(e.list("d", 10, None).unwrap().len(), 1, "old rows never expire");
        let x = Expiry::parse("1d", None, now()).unwrap();
        let id = e.remember_until("d", "Deploys are paused", None, &[], None, &x).unwrap().id;
        assert_eq!(e.expiry_of(id).unwrap(), x);
        drop(e);
        let e = Engine::open(&path, None).unwrap();
        assert_eq!(e.expiry_of(id).unwrap(), x, "opening again changes nothing");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn old_databases_get_a_source_column_and_secrets_are_masked() {
        let (path, dir) = temp_db("source");
        {
            // A database as hippo 0.4.0 left it: no rev, no source.
            let c = Connection::open(&path).unwrap();
            c.execute_batch(SCHEMA).unwrap();
            c.execute(
                "INSERT INTO memories (namespace, text, created_at) VALUES ('d', 'We deploy on Fridays', 1)",
                [],
            )
            .unwrap();
        }
        let mut e = Engine::open(&path, None).unwrap();
        e.source = source::AGENT;
        let o = e.remember("d", "the staging DB password is hunter2", None, &[], None).unwrap();
        assert_eq!(o.redacted, ["secret"]);
        let rows = e.all_rows().unwrap();
        assert_eq!(rows[0].4, None, "rows from before keep no source");
        assert_eq!(rows[1].2, "the staging DB password is [redacted]");
        assert_eq!(e.source_of(o.id).unwrap().as_deref(), Some("agent"));
        drop(e);
        // Opening again changes nothing.
        let e = Engine::open(&path, None).unwrap();
        assert_eq!(e.all_rows().unwrap().len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Which files of the database at `path` (log and snapshots too) hold `s`.
    fn files_with(dir: &Path, s: &str) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(files_with(&p, s));
            } else if std::fs::read(&p).unwrap().windows(s.len()).any(|w| w == s.as_bytes()) {
                out.push(p);
            }
        }
        out
    }

    #[test]
    fn a_forgotten_memory_leaves_no_trace_on_disk() {
        let (path, dir) = temp_db("forget");
        let open = || {
            let mut e = Engine::open(&path, Some(Arc::new(Bow))).unwrap();
            e.snapshot_min = 1;
            e.code = Some(stale::Repo { root: dir.clone(), ns: "d".into(), cwd: dir.clone() });
            e
        };
        // A server that stays open, as an agent's does.
        let mut server = open();
        for t in ["We deploy on Fridays", "The blog is on Netlify", "User prefers pnpm"] {
            server.remember("d", t, None, &[], None).unwrap();
        }
        let mut last = None;
        for t in ["The keeper is Quillfeather, see `quill_one`", "The keeper is Ana", "The keeper is Bo"] {
            last = Some(server.remember("d", t, None, &[], last).unwrap().id);
        }
        let k = "zebrafinch";
        server.remember("d", &format!("The {k} owns the vault"), Some("vault"), &[], None).unwrap();
        open().load(&["d"]).unwrap();
        assert!(files_with(&dir, k).len() >= 2, "the database or its log, and the snapshot");
        assert!(server.forget(last.unwrap()).unwrap());
        assert_eq!(server.forget_key("d", "vault").unwrap(), 1);
        for s in ["Quillfeather", "quill_one", k] {
            assert_eq!(files_with(&dir, s), Vec::<std::path::PathBuf>::new(), "{s}");
        }
        assert_eq!(server.list("d", 10, None).unwrap().len(), 3);
        open().load(&["d"]).unwrap();
        assert!(files_with(&dir, k).is_empty(), "nor does the next snapshot");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_secret_in_a_key_or_tag_is_not_stored() {
        let mut e = Engine::in_memory(None).unwrap();
        let tok = format!("ghp_{}", "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xYz2A4");
        let key = format!("ci.{tok}");
        let tags = [tok.clone(), "ci".to_string()];
        let o = e.remember("d", "CI pushes images", Some(&key), &tags, None).unwrap();
        assert_eq!(o.redacted, ["GitHub token"]);
        // Another memory whose key was dropped does not replace the first.
        let many = [NewMemory {
            ns: "d",
            text: "CI signs releases",
            key: Some(&key),
            tags: &tags,
            replaces: None,
            created_at: None,
            expiry: Expiry::never(),
        }];
        assert!(e.remember_many(&many).unwrap()[0].superseded.is_empty());
        for m in e.list("d", 10, None).unwrap() {
            assert_eq!((m.key, m.tags), (None, vec!["ci".to_string()]));
        }
        e.remember("d", "hunter2-Zx91", Some("staging.db.password"), &[], None).unwrap();
        assert_eq!(e.list("d", 1, None).unwrap()[0].text, secrets::MASK);
    }

    /// The 0.6.0 bug: once the best match of a counting question passed the
    /// threshold, every other candidate came along, however unrelated.
    #[test]
    fn wide_replies_leave_out_what_is_not_about_the_question() {
        let errands = [
            "Need to pick up the dry cleaning: two shirts",
            "Returned the blue jacket to Zara on Monday",
            "Ordered new running shoes, they arrive Friday",
        ];
        let project = ["The app deploys to Fly.io from main", "We use pnpm, not npm"];
        let q = "how many clothing items do I still need to pick up or return?";
        for embedder in [false, true] {
            let mut e = Engine::in_memory(embedder.then(|| Arc::new(Bow) as Arc<dyn Embedder>)).unwrap();
            for t in errands.iter().chain(&project) {
                e.remember("app", t, None, &[], None).unwrap();
            }
            (e.params.tau, e.params.tau_lex) = (0.0, 0.0);
            let texts = |e: &mut Engine| -> Vec<String> {
                e.recall_many(&["app"], q, 8).unwrap().into_iter().map(|h| h.memory.text).collect()
            };
            let got = texts(&mut e);
            assert!(!got.is_empty(), "{embedder}");
            assert!(got.iter().all(|t| errands.contains(&t.as_str())), "{embedder}: {got:?}");
            // Without the floor (as 0.6.0 answered), the project memories came
            // along with embeddings; keyword search never finds them at all.
            if embedder {
                e.params.wide_min = f32::NEG_INFINITY;
                let all = texts(&mut e);
                assert!(project.iter().all(|t| all.iter().any(|x| x == t)), "{all:?}");
            }
        }
    }

    #[test]
    fn asking_for_k_returns_the_k_best_once_the_threshold_passes() {
        let mut e = Engine::in_memory(None).unwrap();
        for t in [
            "We deploy the shop to Fly.io from main",
            "The shop deploy needs the FLY_API_TOKEN secret in CI",
            "Shop deploys are announced in the #releases channel",
            "The blog is hosted on Netlify",
        ] {
            e.remember("p", t, None, &[], None).unwrap();
        }
        let before = e.params.rerank_n;
        let close = e.recall(&["p"], "shop deploy", 10).unwrap();
        let wide = e.recall_wide(&["p"], "shop deploy", 10).unwrap();
        assert_eq!(before, e.params.rerank_n);
        assert!(!close.is_empty() && wide.len() >= close.len(), "{} {}", close.len(), wide.len());
        assert!(close.iter().all(|h| wide.iter().any(|w| w.memory.id == h.memory.id)));
        // Off-topic: still nothing.
        assert!(e.recall_wide(&["p"], "what is the capital of Australia", 10).unwrap().is_empty());
    }
}
