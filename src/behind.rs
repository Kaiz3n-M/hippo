//! What a memory had replaced, or `tidy` merged into it, is deleted with it.
//! So it is named before, and can be kept: then the older value holds again.

use crate::engine::{Engine, Memory};
use crate::mcp;
use crate::model::capture;
use anyhow::Result;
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

/// "#3 [till.port] The till listens on port 7000 (2026-12-01)", a line each.
pub fn lines(older: &[Memory]) -> String {
    const SHOWN: usize = 10;
    let mut v: Vec<String> = older.iter().take(SHOWN).map(|m| format!("  {}", mcp::line(m))).collect();
    if older.len() > SHOWN {
        v.push(format!("  and {} more", older.len() - SHOWN));
    }
    v.join("\n")
}

/// Delete `ids` alone: what each had replaced last holds again, with what came
/// before that behind it. How many went.
pub fn restore(e: &mut Engine, ids: &[i64]) -> Result<usize> {
    let mut n = 0;
    for &id in ids {
        capture::make_way(e, id)?;
        n += e.forget_alone(&[id], |_| false)?;
    }
    Ok(n)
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
        assert_eq!(restore(&mut e, &[c]).unwrap(), 1);
        let mut live = ids(e.list("shop", 9, None).unwrap());
        live.sort_unstable();
        assert_eq!(live, [b, lamp], "and the merged one is a memory again");
        assert_eq!(ids(of(&e, &[b]).unwrap()), [a]);
    }
}
