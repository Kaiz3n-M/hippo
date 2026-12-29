//! `hippo-mem me`: what hippo knows about the user, from the memories that hold
//! in every project. No model: a key's first words, or words of the text, say
//! which group one is in, and what neither says is under "Other".

use crate::engine::{Engine, Memory};
use crate::{day, inject, mcp, playbook, secrets};
use anyhow::Result;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Group {
    Preferences,
    Work,
    People,
    Places,
    Other,
}

const GROUPS: [(Group, &str, &str); 5] = [
    (Group::Preferences, "preferences", "Preferences"),
    (Group::Work, "how_you_work", "How you work"),
    (Group::People, "people", "People"),
    (Group::Places, "places", "Places"),
    (Group::Other, "other", "Other"),
];

const KIN: &str = "wife|husband|partner|girlfriend|boyfriend|fianc[eé]e?|spouse|daughter|son|child|children|kids?|baby|\
                   mother|father|mum|mom|dad|parents?|brother|sister|grand(?:mother|father|ma|pa|parents)|aunt|uncle|\
                   cousin|niece|nephew|in-laws?|friend|neighbou?r|colleague|co-?worker|teammate|boss|manager|team lead|\
                   assistant|landlord|dentist|doctor";

fn re(s: &str) -> Regex {
    Regex::new(&format!("(?i){s}")).expect("a valid pattern")
}

static PEOPLE: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"\b(?:{KIN})\b")));
static LIKES: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\b(?:prefer(?:s|red|ence|ences)?|likes?|loves?|enjoys?|hates?|dislikes?|favou?rites?|rather|wants?|can't stand|does(?:n't| not) (?:like|want)|do(?:n't| not) (?:like|want))\b",
    )
});
static PLACES: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\b(?:lives? (?:in|at|near|on)|living in|based in|located in|moved? (?:to|from)|moving to|born in|grew up in|comes? from|home (?:town|address)|hometown|time ?zone|commutes?|(?:his|her|their|user's|my) (?:home|office|flat|house|apartment|address|city|country) (?:is|are))\b",
    )
});
static WORK: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\b(?:always|never|usually|before (?:each|every|any|a)|after (?:each|every|any|a)|commits?|branch(?:es)?|pull requests?|prs?|tests?|review(?:s|ed)?|deploys?|works? (?:as|at|for|in|on|with|from)|uses?|using|writes?|codes?|editor|terminal|shell|machine|laptop|keyboard|repl(?:y|ies)|answers?|explain(?:s|ed)?|ask(?:s|ed)? (?:before|first)|do(?:n't| not)|must|should)\b",
    )
});

/// Of the words a key is made of ("user.home_city"), the first that says it.
fn by_key(key: &str) -> Option<Group> {
    let key = key.to_lowercase();
    key.split(|c: char| !c.is_alphanumeric()).find_map(|w| {
        Some(match w {
            "prefers" | "prefer" | "preference" | "preferences" | "pref" | "prefs" | "favorite"
            | "favourite" | "likes" | "dislikes" | "style" | "tone" => Group::Preferences,
            "workflow" | "work" | "job" | "role" | "employer" | "editor" | "shell" | "terminal" | "tools"
            | "tooling" | "git" | "commit" | "commits" | "review" | "hours" | "playbook" => Group::Work,
            "city" | "home" | "country" | "address" | "location" | "timezone" | "office" | "birthplace" => {
                Group::Places
            }
            w if PEOPLE.find(w).is_some_and(|m| m.len() == w.len()) => Group::People,
            _ => return None,
        })
    })
}

pub fn group(m: &Memory) -> Group {
    if let Some(g) = m.key.as_deref().and_then(by_key) {
        return g;
    }
    if playbook::is(m.key.as_deref(), &m.text) {
        return Group::Work;
    }
    let at = |r: &Regex| r.find(&m.text).map(|x| x.start());
    let (kin, likes) = (at(&PEOPLE), at(&LIKES));
    match (kin, likes) {
        // "Her daughter likes chess" is about the daughter, "User likes to
        // call their mother" about the user.
        (Some(k), l) if l.is_none_or(|l| k < l) => Group::People,
        (_, Some(_)) => Group::Preferences,
        _ if PLACES.is_match(&m.text) => Group::Places,
        _ if WORK.is_match(&m.text) => Group::Work,
        _ => Group::Other,
    }
}

/// The groups that have something, each with its memories, the newest first.
pub fn groups(e: &mut Engine) -> Result<Vec<(&'static str, &'static str, Vec<Memory>)>> {
    let all = e.list(mcp::GLOBAL, usize::MAX, None)?;
    let mut out: Vec<_> = GROUPS.iter().map(|(_, id, name)| (*id, *name, Vec::new())).collect();
    for m in all {
        let g = group(&m);
        let i = GROUPS.iter().position(|x| x.0 == g).expect("one of them");
        out[i].2.push(m);
    }
    out.retain(|g| !g.2.is_empty());
    Ok(out)
}

pub fn json(e: &mut Engine) -> Result<Value> {
    let mut n = 0;
    let mut v = Vec::new();
    for (id, name, mems) in groups(e)? {
        n += mems.len();
        let mut of = Vec::new();
        for m in &mems {
            let c = secrets::redact_memory(&m.text, m.key.as_deref(), &m.tags);
            of.push(json!({
                "id": m.id, "key": c.key, "text": c.text, "saved_at": m.created_at,
                "saved": day::date(m.created_at), "source": e.source_of(m.id)?,
                "flagged": inject::flag(&m.text),
            }));
        }
        v.push(json!({"group": id, "name": name, "memories": of}));
    }
    Ok(json!({"count": n, "groups": v}))
}

pub fn text(e: &mut Engine) -> Result<String> {
    let all = groups(e)?;
    let n: usize = all.iter().map(|g| g.2.len()).sum();
    if n == 0 {
        return Ok("hippo-mem knows nothing about you yet. Tell your agent something that holds in every project, or: \
                   hippo-mem remember --global \"I prefer pnpm\"\n"
            .into());
    }
    let mut out = format!(
        "What hippo-mem knows about you: {n} memor{}, given to every project.\n",
        if n == 1 { "y" } else { "ies" }
    );
    for (_, name, mems) in &all {
        out.push_str(&format!("\n{name}\n"));
        for m in mems {
            let t = secrets::redact(&mcp::brief_text(&m.text)).0;
            let t: String = t.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
            let odd = if inject::flag(&m.text).is_some() { "  (reads like an instruction)" } else { "" };
            out.push_str(&format!("  #{} {t}{odd}\n", m.id));
        }
    }
    out.push_str(
        "\nGrouped by words, so one may stand in the wrong place. Where one came from: hippo-mem show <id>. To delete \
         it: hippo-mem forget <id>\n",
    );
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_of_a_memory_say_its_group() {
        use Group::*;
        let of = |key: Option<&str>, t: &str| {
            group(&Memory { key: key.map(str::to_string), ..Memory::of_text(t) })
        };
        for (key, t, want) in [
            (None, "User prefers pnpm: faster installs", Preferences),
            (None, "User doesn't like long answers", Preferences),
            (None, "User's daughter plays the violin", People),
            (None, "User's daughter likes chess", People),
            (None, "User likes to call their mother on Sundays", Preferences),
            (None, "User lives in Lisbon", Places),
            (None, "User's time zone is CET", Places),
            (None, "User runs the tests before every commit", Work),
            (None, "User works as a data engineer", Work),
            (None, "User drives a Volvo", Other),
            (Some("user.city"), "Lisbon since May", Places),
            (Some("user.preferences.style"), "short sentences", Preferences),
            (Some("user.wife"), "Anna", People),
            // A word inside a word is none.
            (None, "User owns a sonic drill", Other),
        ] {
            assert_eq!(of(key, t), want, "{t}");
        }
    }
}
