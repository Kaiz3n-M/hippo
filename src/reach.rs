//! What `forget` cannot reach, said where it applies and nowhere else. It is
//! looked at before the memories go, and said once they are gone and the team's
//! file is written. No text of a deleted memory or of a waiting save is in what
//! is said.

use crate::engine::Engine;
use crate::{origin, secrets, team, text, transcripts, waiting};
use anyhow::Result;
use rusqlite::{OptionalExtension, params};
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

const TRANSCRIPTS: &str = "The transcripts of past sessions still say it: delete them to remove it \
                           (`hippo-mem sessions search \"words\"` finds which).";
const TEAM: &str = "The line is gone from the file; git history and clones of others keep it.";

/// A memory that may go, and what of it is elsewhere.
struct Item {
    id: i64,
    text: String,
    session: bool,
    /// The team files it has a line in, and the line's id.
    lines: Vec<(PathBuf, String)>,
    facts: Vec<i64>,
    waits: Vec<i64>,
}

#[derive(Default)]
pub struct Before(Vec<Item>);

#[derive(Default, Debug, PartialEq)]
pub struct Reach {
    transcripts: bool,
    team: bool,
    /// What model mode made of it and is still stored, each with its text.
    facts: Vec<(i64, String)>,
    /// Saves on the same subject that wait for the user's yes.
    waits: Vec<i64>,
}

/// Before `ids` go: they, and what stands behind each.
pub fn look(e: &Engine, ids: &[i64]) -> Result<Before> {
    let c = e.conn();
    let derived = c
        .prepare_cached("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'model_derived'")?
        .exists([])?;
    let waiting = waiting::all(c)?;
    let mut seen = HashSet::new();
    let mut items = Vec::new();
    let q = "WITH RECURSIVE gone(id) AS (
                 SELECT id FROM memories WHERE id = ?1
                 UNION SELECT m.id FROM memories m JOIN gone g ON m.superseded_by = g.id)
             SELECT m.id, m.namespace, m.text, m.key FROM gone JOIN memories m USING (id)";
    for id in ids {
        let rows: Vec<(i64, String, String, Option<String>)> = c
            .prepare_cached(q)?
            .query_map([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (id, ns, text, key) in rows {
            if !seen.insert(id) {
                continue;
            }
            let facts = if derived {
                c.prepare_cached("SELECT id FROM model_derived WHERE source_id = ?1")?
                    .query_map([id], |r| r.get(0))?
                    .collect::<rusqlite::Result<_>>()?
            } else {
                vec![]
            };
            let terms = terms(&text);
            let waits = waiting
                .iter()
                .filter(|w| {
                    let s = &w.save;
                    [s.replaces, s.before, s.line].contains(&Some(id))
                        || s.ns == ns
                            && (key.is_some() && s.key == key || alike(&terms, &self::terms(&s.text)))
                })
                .map(|w| w.id)
                .collect();
            items.push(Item {
                id,
                session: origin::of(c, id)
                    .and_then(|o| o.session)
                    .is_some_and(|s| origin::real(&s).is_some()),
                lines: team::lines_of(e, id)?,
                text,
                facts,
                waits,
            });
        }
    }
    Ok(Before(items))
}

/// Once they are gone: what of those that did go is still elsewhere. `home`
/// has the index of past sessions. `named`: saves that wait and name what the
/// user asked to forget.
pub fn after(e: &Engine, home: Option<&Path>, before: Before, named: &[i64]) -> Result<Reach> {
    let c = e.conn();
    let stored = |id: i64| -> Result<Option<String>> {
        let q = "SELECT text FROM memories WHERE id = ?1";
        Ok(c.prepare_cached(q)?.query_row(params![id], |r| r.get(0)).optional()?)
    };
    let mut gone = Vec::new();
    for i in before.0 {
        if stored(i.id)?.is_none() {
            gone.push(i);
        }
    }
    if gone.is_empty() {
        return Ok(Reach::default());
    }
    let texts: Vec<&str> = gone.iter().map(|i| i.text.as_str()).collect();
    let mut facts = Vec::new();
    for id in gone.iter().flat_map(|i| &i.facts).copied().collect::<BTreeSet<i64>>() {
        if let Some(t) = stored(id)? {
            let t = secrets::redact(&t).0;
            let t: String = t.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
            facts.push((id, t.chars().take(100).collect()));
        }
    }
    let there: HashSet<i64> = waiting::all(c)?.iter().map(|w| w.id).collect();
    let waits: BTreeSet<i64> =
        gone.iter().flat_map(|i| &i.waits).chain(named).copied().filter(|w| there.contains(w)).collect();
    Ok(Reach {
        transcripts: gone.iter().any(|i| i.session)
            || home.map_or(Ok(false), |h| transcripts::says(h, &texts))?,
        team: gone.iter().flat_map(|i| &i.lines).any(|(file, sid)| !team::still_says(file, sid)),
        facts,
        waits: waits.into_iter().collect(),
    })
}

fn terms(t: &str) -> HashSet<String> {
    text::terms(t).into_iter().collect()
}

/// Two texts say much the same: two thirds of the words of the shorter one,
/// and at least three, are in both.
pub(crate) fn alike(a: &HashSet<String>, b: &HashSet<String>) -> bool {
    let both = a.intersection(b).count();
    both >= 3 && 3 * both >= 2 * a.len().min(b.len())
}

impl Reach {
    /// For the command line, a line each.
    pub fn lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.transcripts {
            out.push(TRANSCRIPTS.to_string());
        }
        if self.team {
            out.push(TEAM.to_string());
        }
        if !self.facts.is_empty() {
            let named: Vec<String> = self.facts.iter().map(|(id, t)| format!("#{id} \"{t}\"")).collect();
            let ids: Vec<String> = self.facts.iter().map(|f| f.0.to_string()).collect();
            out.push(format!(
                "Model mode made this from it, and it is still stored: {}. To forget that too: hippo-mem forget {}",
                named.join(", "),
                ids.join(" ")
            ));
        }
        if !self.waits.is_empty() {
            let ids: Vec<String> = self.waits.iter().map(|w| format!("w{w}")).collect();
            out.push(format!(
                "Still waiting for your yes, on the same subject: {0}. To delete: hippo-mem review drop {0}",
                ids.join(" ")
            ));
        }
        out
    }

    /// After `forget --about` and the Forget page: the same lines, and then of
    /// the other copies only what those have not said.
    pub fn about_lines(&self) -> Vec<String> {
        let mut kinds = vec!["backups", "files made by hippo-mem export"];
        if !self.team {
            kinds.push("the git history of a memories file shared with a team");
        }
        let own = if self.transcripts { "notes" } else { "transcripts and notes" };
        let mut out = self.lines();
        out.push(format!(
            "This does not reach copies elsewhere: {}, and your agent's own {own}.",
            kinds.join(", ")
        ));
        out
    }

    /// For the agent, after "forgot": ids only, and short.
    pub fn told(&self) -> String {
        let mut out = String::new();
        if self.transcripts {
            out.push_str("\nTell the user: transcripts of past sessions still say it.");
        }
        if self.team {
            out.push_str("\nTell the user: gone from the team's file; git history and clones keep it.");
        }
        if !self.facts.is_empty() {
            let ids: Vec<String> = self.facts.iter().map(|f| format!("#{}", f.0)).collect();
            out.push_str(&format!(
                "\nModel mode made {} from it, still stored: ask the user whether to forget that too.",
                ids.join(", ")
            ));
        }
        if !self.waits.is_empty() {
            let ids: Vec<String> = self.waits.iter().map(|w| format!("w{w}")).collect();
            out.push_str(&format!(
                "\nTell the user: {} on the same subject still waits for their yes (hippo-mem review).",
                ids.join(", ")
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn after_about_each_thing_is_said_once() {
        let nothing = Reach::default();
        assert!(nothing.lines().is_empty() && nothing.told().is_empty());
        assert_eq!(nothing.about_lines(), [crate::about::BEYOND]);
        for (transcripts, team) in [(true, false), (false, true), (true, true)] {
            let r = Reach { transcripts, team, facts: vec![(7, "Depot is in Bergen.".into())], waits: vec![2] };
            let said = r.about_lines();
            assert_eq!(said[..said.len() - 1], r.lines());
            let said = said.join("\n");
            let once = |word: &str| assert_eq!(said.to_lowercase().matches(word).count(), 1, "{word}: {said}");
            ["transcripts", "git history", "backups", "export"].into_iter().for_each(once);
            assert!(said.contains("#7 \"Depot is in Bergen.\"") && said.contains("review drop w2"), "{said}");
        }
    }
}
