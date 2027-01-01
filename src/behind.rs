//! What a memory had replaced, or `tidy` merged into it, is deleted with it.
//! So it is named before, and can be kept: then the older value holds again.

use crate::engine::{Engine, Memory};
use crate::mcp;
use crate::model::capture;
use anyhow::Result;
use rusqlite::OptionalExtension;
use std::io::{BufRead, Write};

/// What becomes of the older ones.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Older {
    Delete,
    Restore,
}

impl Older {
    pub fn named(s: &str) -> Option<Older> {
        match s {
            "delete" => Some(Older::Delete),
            "restore" => Some(Older::Restore),
            _ => None,
        }
    }
}

/// What would go with `ids`, the newest first. Those `ids` name themselves are
/// not in it.
pub fn of(e: &Engine, ids: &[i64]) -> Result<Vec<Memory>> {
    let mut found: Vec<Memory> = Vec::new();
    let q = "WITH RECURSIVE b(id) AS (SELECT id FROM memories WHERE superseded_by = ?1
                 UNION SELECT m.id FROM memories m JOIN b ON m.superseded_by = b.id)
             SELECT id FROM b";
    for id in ids {
        let mut q = e.conn().prepare_cached(q)?;
        for b in q.query_map([id], |r| r.get::<_, i64>(0))? {
            let b = b?;
            if !ids.contains(&b) && !found.iter().any(|m| m.id == b) {
                found.extend(e.stored(b)?);
            }
        }
    }
    found.sort_by_key(|m| std::cmp::Reverse((m.created_at, m.id)));
    Ok(found)
}

/// Of `ids`, those that something took the place of which holds now, with that.
/// Who gives such a number read the note before it was changed.
pub fn replaced(e: &Engine, ids: &[i64]) -> Result<Vec<(i64, i64, String)>> {
    let mut v = Vec::new();
    for &id in ids {
        if let Some(now) = now(e, id)?.filter(|m| !ids.contains(&m.1.id)) {
            v.push((id, now.1.id, mcp::line(&now.1)));
        }
    }
    Ok(v)
}

/// What holds now in the place of `id`, and its namespace; None if `id` itself
/// holds, or is not here.
pub fn now(e: &Engine, id: i64) -> Result<Option<(String, Memory)>> {
    if e.stored(id)?.is_none() {
        return Ok(None);
    }
    let q = "WITH RECURSIVE n(id) AS (SELECT superseded_by FROM memories WHERE id = ?1
                 UNION SELECT m.superseded_by FROM memories m JOIN n ON m.id = n.id)
             SELECT m.namespace, m.id FROM n JOIN memories m ON m.id = n.id AND m.superseded_by IS NULL";
    let mut q = e.conn().prepare_cached(q)?;
    let found: Option<(String, i64)> = q.query_row([id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
    let Some((ns, now)) = found else { return Ok(None) };
    Ok(e.stored(now)?.map(|m| (ns, m)))
}

pub fn replaced_said(v: &[(i64, i64, String)]) -> String {
    v.iter()
        .map(|(old, _, now)| format!("  #{old} was replaced. Now this holds: {now}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether the old version alone is to go, asked on a terminal.
pub fn meant_old(said: &str, input: &mut dyn BufRead, out: &mut dyn Write) -> Result<bool> {
    write!(out, "{said}\nDelete only the old version, which your agent does not get any more? [y/N] ")?;
    yes(input, out)
}

/// What a call to delete names, and all that stands behind it, each with whether it holds.
#[derive(PartialEq, Debug)]
pub struct Reach {
    named: Vec<(i64, bool)>,
    behind: Vec<(i64, bool)>,
}

/// Taken before and after a sync: what the call means can have changed in between.
pub fn reach(e: &Engine, named: &[i64]) -> Result<Reach> {
    let holds =
        |ids: Vec<i64>| ids.into_iter().map(|id| Ok((id, e.holds_now(id)?))).collect::<Result<Vec<_>>>();
    let mut there = Vec::new();
    for id in named {
        if e.stored(*id)?.is_some() {
            there.push(*id);
        }
    }
    let behind = of(e, &there)?.iter().map(|m| m.id).collect();
    Ok(Reach { named: holds(there)?, behind: holds(behind)? })
}

impl Reach {
    /// Whether the call means more now than its caller can know: something would go
    /// that would not have gone before, or something named holds that did not.
    pub fn more_than(&self, before: &Reach) -> bool {
        let known = |id: i64| before.named.iter().chain(&before.behind).any(|b| b.0 == id);
        self.named.iter().chain(&self.behind).any(|m| !known(m.0))
            || self.named.iter().any(|m| m.1 && !before.named.contains(m))
    }

    /// Whether anything that is named holds.
    fn holds(&self) -> bool {
        self.named.iter().any(|m| m.1)
    }

    /// What to say if nothing that a key named holds any more: what is left of it, by number.
    pub fn left(&self, e: &Engine) -> Result<Option<String>> {
        if self.holds() {
            return Ok(None);
        }
        let mut old = Vec::new();
        for m in self.named.iter().chain(&self.behind) {
            old.extend(e.stored(m.0)?);
        }
        Ok(Some(if old.is_empty() {
            String::new()
        } else {
            format!("\nIn the history, to be deleted by its number:\n{}", lines(&old))
        }))
    }

    /// The same is named, and as much of it holds.
    pub fn names_the_same(&self, before: &Reach) -> bool {
        self.named == before.named
    }

    /// What of the named holds, and what is behind them.
    pub fn said(&self, e: &Engine) -> Result<String> {
        let texts = |ids: Vec<i64>| -> Result<Vec<Memory>> {
            ids.into_iter().filter_map(|id| e.stored(id).transpose()).collect()
        };
        let live = texts(self.named.iter().filter(|m| m.1).map(|m| m.0).collect())?;
        let behind: Vec<i64> = self.named.iter().filter(|m| !m.1).chain(&self.behind).map(|m| m.0).collect();
        let mut v = vec![if live.is_empty() {
            "None of it holds now.".to_string()
        } else {
            format!("Now this holds:\n{}", lines(&live))
        }];
        if !behind.is_empty() {
            v.push(format!("And this stands behind it:\n{}", lines(&texts(behind)?)));
        }
        Ok(v.join("\n"))
    }
}

/// Every memory of the projects `scope` under `key`, live or not.
pub fn under(e: &Engine, scope: &[String], key: Option<&str>) -> Result<Vec<i64>> {
    let q = "SELECT id FROM memories WHERE key = ?1 ORDER BY id";
    let ids: Vec<i64> =
        e.conn().prepare_cached(q)?.query_map([key], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    ids.into_iter().filter_map(|id| e.within(scope, id).map(|w| w.then_some(id)).transpose()).collect()
}

/// "#3 [till.port] The till listens on port 7000 (2026-12-01)", a line each.
pub fn lines(older: &[Memory]) -> String {
    const SHOWN: usize = 10;
    let mut v: Vec<String> = older.iter().take(SHOWN).map(|m| format!("  {}", mcp::line(m))).collect();
    if older.len() > SHOWN {
        v.push(format!("  and {} more", older.len() - SHOWN));
    }
    v.join("\n")
}

/// What came of an undo, as the store has it afterwards.
#[derive(Default, Debug)]
pub struct Restored {
    /// Deleted, of what was to go.
    pub gone: usize,
    /// Older ones that hold again.
    pub again: Vec<Memory>,
    /// Older ones that are gone, as the team took them back or replaced them since.
    pub lost: Vec<Memory>,
    /// Live ones the sync brought from the team's file: the value from before,
    /// where this store never had it.
    pub came: Vec<Memory>,
    /// Of `again`, the user's own that the team had taken back: they hold here alone.
    pub alone: Vec<i64>,
    older: Vec<Memory>,
    /// Where the deleted ones were, and the last id given out before the sync.
    places: Vec<String>,
    last: i64,
}

impl Restored {
    /// Read it back from the store, once more after a sync with the team.
    pub fn look(&mut self, e: &Engine) -> Result<()> {
        (self.again, self.lost) = (Vec::new(), Vec::new());
        for m in &self.older {
            if e.stored(m.id)?.is_none() {
                self.lost.push(m.clone());
            } else if e.holds_now(m.id)? {
                self.again.push(m.clone());
            }
        }
        self.came = crate::team::came_after(e, &self.places, self.last)?;
        // There again under another number.
        self.lost.retain(|m| !self.came.iter().any(|c| c.text == m.text));
        self.alone = crate::team::taken_back(e, &self.again)?;
        Ok(())
    }

    /// Whether there is anything to say of what stood behind it.
    pub fn any(&self) -> bool {
        !self.older.is_empty() || !self.came.is_empty()
    }

    /// `lines`, or that there was nothing.
    pub fn said(&self) -> String {
        if self.any() { self.lines() } else { "Nothing stood behind it here.".into() }
    }

    /// What holds again and what does not, a line each.
    pub fn lines(&self) -> String {
        let mut v: Vec<String> = Vec::new();
        let some = |ms: &[Memory]| {
            let mut s: Vec<String> = ms.iter().take(10).map(|m| format!("  {}", mcp::line(m))).collect();
            if ms.len() > 10 {
                s.push(format!("  and {} more", ms.len() - 10));
            }
            s.join("\n")
        };
        if !self.again.is_empty() {
            v.push(format!("Holds again:\n{}", some(&self.again)));
        }
        for id in &self.alone {
            v.push(format!(
                "#{id} holds for you alone, as a teammate had taken it back. To share it again: hippo-mem team share {id}"
            ));
        }
        if !self.came.is_empty() {
            v.push(format!("New here from the team's file:\n{}", some(&self.came)));
        }
        if !self.older.is_empty() && self.again.is_empty() && self.lost.is_empty() && self.came.is_empty() {
            v.push("What it had replaced stays in the history: something newer holds in its place.".into());
        }
        if !self.lost.is_empty() {
            v.push(format!(
                "Not brought back, as a teammate replaced it or took it back since:\n{}",
                some(&self.lost)
            ));
        }
        v.join("\n")
    }
}

/// Do `undo`, which deletes `ids`, and read back from the store what of all
/// that stood behind them is live now, and what is gone.
pub fn watch(e: &mut Engine, ids: &[i64], undo: impl FnOnce(&mut Engine) -> Result<()>) -> Result<Restored> {
    let older = of(e, ids)?;
    let mut places = Vec::new();
    for id in ids {
        let mut q = e.conn().prepare_cached("SELECT namespace FROM memories WHERE id = ?1")?;
        places.extend(q.query_map([id], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?);
    }
    places.sort();
    places.dedup();
    undo(e)?;
    let last = e.conn().query_row(
        "SELECT IFNULL(MAX(seq), 0) FROM sqlite_sequence WHERE name = 'memories'",
        [],
        |r| r.get(0),
    )?;
    let mut r = Restored { older, places, last, ..Restored::default() };
    for id in ids {
        r.gone += usize::from(e.stored(*id)?.is_none());
    }
    r.look(e)?;
    Ok(r)
}

/// Delete `ids` alone: what each had replaced last holds again, with what came
/// before that behind it.
pub fn restore(e: &mut Engine, ids: &[i64]) -> Result<Restored> {
    let mut there = Vec::new();
    for id in ids {
        if e.stored(*id)?.is_some() && !there.contains(id) {
            there.push(*id);
        }
    }
    watch(e, &there, |e| {
        for &id in &there {
            capture::make_way(e, id)?;
            e.undo_alone(&[id], |_| false)?;
        }
        Ok(())
    })
}

/// Ask on a terminal; None: nothing is to go.
pub fn ask(older: &[Memory], input: &mut dyn BufRead, out: &mut dyn Write) -> Result<Option<Older>> {
    writeln!(out, "Older values stand behind it and would be deleted too:\n{}", lines(older))?;
    write!(
        out,
        "Delete all of it (d), or only the newest, so that the one before holds again (r)? [Enter: nothing] "
    )?;
    out.flush()?;
    let mut l = String::new();
    input.read_line(&mut l)?;
    Ok(match l.trim().to_lowercase().as_str() {
        "d" => Some(Older::Delete),
        "r" => Some(Older::Restore),
        _ => None,
    })
}

/// A sync has just changed what `forget` was given means, and `said` is that now: whether
/// it is to go on, asked on a terminal.
pub fn meant(said: &str, input: &mut dyn BufRead, out: &mut dyn Write) -> Result<bool> {
    write!(out, "The team has just changed what this command means.\n{said}\nGo on with this? [y/N] ")?;
    yes(input, out)
}

fn yes(input: &mut dyn BufRead, out: &mut dyn Write) -> Result<bool> {
    out.flush()?;
    let mut l = String::new();
    input.read_line(&mut l)?;
    Ok(matches!(l.trim().to_lowercase().as_str(), "y" | "yes"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_values_are_named_and_the_last_can_hold_again() {
        let mut e = Engine::in_memory(None).unwrap();
        let mut say = |port: u32, key| {
            e.remember("shop", &format!("The till listens on port {port}"), key, &[], None).unwrap().id
        };
        let key = Some("till.port");
        let (a, b, c, lamp) = (say(7000, key), say(7001, key), say(7002, key), say(9, None));
        e.merge(c, &[lamp]).unwrap();
        let ids = |v: Vec<Memory>| v.into_iter().map(|m| m.id).collect::<Vec<_>>();
        assert_eq!(ids(of(&e, &[c]).unwrap()), [lamp, b, a]);
        assert!(of(&e, &[a]).unwrap().is_empty() && ids(of(&e, &[c, b]).unwrap()) == [lamp, a]);
        let mut out = Vec::new();
        let older = of(&e, &[c]).unwrap();
        for (says, want) in [("\n", None), ("r\n", Some(Older::Restore)), ("D\n", Some(Older::Delete))] {
            assert_eq!(ask(&older, &mut says.as_bytes(), &mut out).unwrap(), want);
        }
        assert!(String::from_utf8(out).unwrap().contains("#2 [till.port] The till listens on port 7001"));
        let r = restore(&mut e, &[c, c, 99]).unwrap();
        assert_eq!((r.gone, ids(r.again), r.lost.len()), (1, vec![lamp, b], 0));
        let mut live = ids(e.list("shop", 9, None).unwrap());
        live.sort_unstable();
        assert_eq!(live, [b, lamp], "and the merged one is a memory again");
        assert_eq!(ids(of(&e, &[b]).unwrap()), [a]);
    }
}
