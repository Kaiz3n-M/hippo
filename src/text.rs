//! Tokenisation for the lexical side of retrieval: lowercase, split on
//! non-alphanumerics, drop stopwords, Snowball-stem.

use rust_stemmers::{Algorithm, Stemmer};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

#[rustfmt::skip]
const STOPWORDS: &[&str] = &[
    "a", "about", "above", "after", "again", "against", "all", "am", "an", "and", "any", "are",
    "as", "at", "be", "because", "been", "before", "being", "below", "between", "both", "but", "by",
    "can", "could", "did", "do", "does", "doing", "down", "during", "each", "else", "ever", "few",
    "for", "from", "further", "get", "got", "had", "has", "have", "having", "he", "her", "here",
    "hers", "herself", "him", "himself", "his", "how", "i", "if", "in", "into", "is", "it", "its",
    "itself", "just", "know", "let", "like", "me", "might", "more", "most", "must", "my", "myself",
    "no", "nor", "not", "now", "of", "off", "on", "once", "only", "or", "other", "our", "ours",
    "ourselves", "out", "over", "own", "remind", "same", "she", "should", "so", "some", "such",
    "tell", "than", "that", "the", "their", "theirs", "them", "themselves", "then", "there",
    "these", "they", "this", "those", "through", "to", "too", "under", "until", "up", "us", "use",
    "used", "uses", "user", "very", "was", "we", "were", "what", "when", "where", "which", "while",
    "who", "whom", "why", "will", "with", "would", "you", "your", "yours", "yourself", "yourselves",
    "s", "t", "d", "ll", "m", "re", "ve", "don", "doesn", "didn", "isn", "wasn", "again", "also",
    "any", "currently", "current", "still", "one",
];

fn stopwords() -> &'static HashSet<&'static str> {
    static S: OnceLock<HashSet<&'static str>> = OnceLock::new();
    S.get_or_init(|| STOPWORDS.iter().copied().collect())
}

fn stemmer() -> &'static Stemmer {
    static S: OnceLock<Stemmer> = OnceLock::new();
    S.get_or_init(|| Stemmer::create(Algorithm::English))
}

/// Content words of `text` as (lowercase surface, stem), in order, with repeats.
pub fn tokens(text: &str) -> Vec<(String, String)> {
    if let Some(t) = crate::lang::tokens(text) {
        return t;
    }
    let stop = stopwords();
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .filter(|w| !stop.contains(w.as_str()))
        .map(|w| {
            let s = stem(&w);
            (w, s)
        })
        .collect()
}

/// Content terms of `text`, stemmed, in order, with repeats.
pub fn terms(text: &str) -> Vec<String> {
    tokens(text).into_iter().map(|(_, s)| s).collect()
}

/// Whether a lowercase word is too common to say anything on its own.
pub fn is_stopword(w: &str) -> bool {
    stopwords().contains(w)
}

/// Snowball stem of a lowercase word. Remembered: building an index stems
/// every word of every memory, and most words come back again and again.
pub fn stem(w: &str) -> String {
    static CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(s) = cache.lock().ok().and_then(|c| c.get(w).cloned()) {
        return s;
    }
    let s = stemmer().stem(w).into_owned();
    if let Ok(mut c) = cache.lock() {
        if c.len() >= 200_000 {
            c.clear();
        }
        c.insert(w.to_string(), s.clone());
    }
    s
}

/// Unique content words as (surface, stem), first occurrence kept. The
/// surface form is what gets a word vector; the stem is for exact matching.
pub fn words(text: &str) -> Vec<(String, String)> {
    unique(tokens(text))
}

/// Tokens with repeats of a stem dropped, first occurrence kept.
pub fn unique(tokens: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    tokens.into_iter().filter(|(_, stem)| seen.insert(stem.clone())).collect()
}

/// Rough token count for LLM-side budgets (≈4 chars per token).
pub fn approx_tokens(s: &str) -> usize {
    s.chars().count().div_ceil(4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_stopwords_and_stems() {
        assert_eq!(terms("What databases does the User run?"), vec!["databas", "run"]);
    }

    #[test]
    fn keeps_numbers() {
        assert_eq!(terms("API listens on port 8080"), vec!["api", "listen", "port", "8080"]);
    }
}
