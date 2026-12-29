//! `hippo-mem never`: words and phrases hippo must not store. Matched as whole
//! words, in any case, with simple plurals; it matches words, not meanings.
//!
//! The list is in the database, in a table that is only there once it was
//! used, and goes nowhere else: not in exports, not in the team file.
//! `Engine::remember` and `remember_many` refuse what names a term, so every
//! way of saving is covered; `on_memory` covers what is stored beside one.

use crate::engine::Engine;
use anyhow::{Result, bail};
use rusqlite::{Connection, params};
use tokenizers::normalizers::NFC;
use tokenizers::{NormalizedString, Normalizer};

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS never_save
    (namespace TEXT NOT NULL, term TEXT NOT NULL, PRIMARY KEY (namespace, term))";
/// The namespace of a term that holds everywhere.
const EVERYWHERE: &str = "";

/// What a save is refused with. It does not repeat the text or the term.
#[derive(Debug)]
pub struct Refused;

pub const SAID: &str = "not saved: it names something on the user's never-save list (hippo-mem never)";

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(SAID)
    }
}

impl std::error::Error for Refused {}

/// A save that was refused is None; any other failure stays one.
pub fn or_none<T>(saved: Result<T>) -> Result<Option<T>> {
    match saved {
        Ok(v) => Ok(Some(v)),
        Err(x) if x.is::<Refused>() => Ok(None),
        Err(x) => Err(x),
    }
}

/// `s` with each accented letter as one: `ü` can also be written as `u` and a
/// mark after it, which looks the same and compares as different.
fn composed(s: &str) -> std::borrow::Cow<'_, str> {
    if s.is_ascii() {
        return s.into();
    }
    let mut n = NormalizedString::from(s);
    match NFC.normalize(&mut n) {
        Ok(()) => n.get().to_string().into(),
        Err(_) => s.into(),
    }
}

fn words(s: &str) -> Vec<String> {
    composed(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Whether `a` is `b` or its plural.
fn plural_of(a: &str, b: &str) -> bool {
    a.strip_prefix(b).is_some_and(|rest| matches!(rest, "" | "s" | "es"))
        || b.strip_suffix('y').is_some_and(|stem| a.strip_prefix(stem) == Some("ies"))
}

/// Whether `text` has the words of `term` in a row.
pub fn names(text: &str, term: &str) -> bool {
    let (t, w) = (words(text), words(term));
    !w.is_empty()
        && t.windows(w.len()).any(|x| x.iter().zip(&w).all(|(a, b)| plural_of(a, b) || plural_of(b, a)))
}

fn made(conn: &Connection) -> bool {
    conn.prepare_cached("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'never_save'")
        .and_then(|mut s| s.exists([]))
        .unwrap_or(false)
}

/// Every term, with the project it holds in ("" for all).
pub fn all(conn: &Connection) -> Result<Vec<(String, String)>> {
    if !made(conn) {
        return Ok(vec![]);
    }
    let mut q = conn.prepare_cached("SELECT namespace, term FROM never_save ORDER BY namespace, term")?;
    let v = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

/// The terms that hold for a save to or from the projects `names`.
pub fn terms(conn: &Connection, names: &[&str]) -> Result<Vec<String>> {
    Ok(all(conn)?
        .into_iter()
        .filter(|(ns, _)| ns == EVERYWHERE || names.contains(&ns.as_str()))
        .map(|(_, t)| t)
        .collect())
}

/// Whether any of `said` names a term that holds there. A list that cannot
/// be read is an error: nothing is saved past it.
pub fn hit(conn: &Connection, projects: &[&str], said: &[&str]) -> Result<bool> {
    Ok(terms(conn, projects)?.iter().any(|t| said.iter().any(|s| names(s, t))))
}

/// `hit` for what is stored beside memory `id`: cues, a guard, steps.
pub fn on_memory(e: &Engine, id: i64, said: &str) -> Result<bool> {
    let conn = e.conn();
    if !made(conn) {
        return Ok(false);
    }
    let q = "SELECT coalesce((SELECT namespace FROM memories WHERE id = ?1), '')";
    let ns: String = conn.query_row(q, [id], |r| r.get(0))?;
    let names: Vec<&str> = std::iter::once(ns.as_str()).chain(e.project.as_deref()).collect();
    hit(conn, &names, &[said])
}

/// `hippo-mem never <term>`; `ns` None for every project. False if it was there.
pub fn add(conn: &Connection, ns: Option<&str>, term: &str) -> Result<bool> {
    let term = words(term).join(" ");
    if term.is_empty() {
        bail!("a term needs a letter or a digit");
    }
    conn.execute_batch(SCHEMA)?;
    let q = "INSERT OR IGNORE INTO never_save (namespace, term) VALUES (?1, ?2)";
    Ok(conn.execute(q, params![ns.unwrap_or(EVERYWHERE), term])? > 0)
}

pub fn remove(conn: &Connection, ns: Option<&str>, term: &str) -> Result<bool> {
    if !made(conn) {
        return Ok(false);
    }
    let q = "DELETE FROM never_save WHERE namespace = ?1 AND term = ?2";
    Ok(conn.execute(q, params![ns.unwrap_or(EVERYWHERE), words(term).join(" ")])? > 0)
}

/// `hippo-mem never`, `never <term>`, `never --remove <term>`.
pub fn command(
    conn: &Connection,
    ns: &str,
    term: Option<&str>,
    remove_it: bool,
    global: bool,
) -> Result<String> {
    let of = (!global && ns != crate::mcp::GLOBAL).then_some(ns);
    let here = |p: &str| if p == EVERYWHERE { "everywhere".to_string() } else { format!("in {p}") };
    let place = here(of.unwrap_or(EVERYWHERE));
    Ok(match term {
        None => {
            let list = all(conn)?;
            if list.is_empty() {
                "nothing is on the never-save list\n".into()
            } else {
                list.iter().map(|(p, t)| format!("{t}  ({})\n", here(p))).collect()
            }
        }
        Some(t) if remove_it => {
            if remove(conn, of, t)? {
                format!("removed: hippo-mem may store it again {place}\n")
            } else {
                format!("not on the list {place} (`hippo-mem never` shows it)\n")
            }
        }
        Some(t) => {
            let new = add(conn, of, t)?;
            let mut out = if new {
                format!("added: nothing that names it is stored {place}\n")
            } else {
                format!("already on the list {place}\n")
            };
            out.push_str(
                "`capture` leaves out each message that names it, and the reply to it: with a common word, much is not \
                 read (hippo-mem capture status says how much)\n",
            );
            let mut q = conn.prepare("SELECT namespace, text, coalesce(key, ''), tags FROM memories")?;
            let mut held = 0;
            for r in q.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    format!(
                        "{} . {} . {}",
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?
                    ),
                ))
            })? {
                let (p, said) = r?;
                held += usize::from(of.is_none_or(|o| o == p) && names(&said, t));
            }
            if held > 0 {
                let n = if held == 1 {
                    "1 stored memory names".into()
                } else {
                    format!("{held} stored memories name")
                };
                out.push_str(&format!(
                    "{n} it already, history included: those stay until you remove them (hippo-mem forget --about)\n"
                ));
            }
            out
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_words_any_case_and_simple_plurals() {
        for (text, term) in [
            ("Her SALARY is high", "salary"),
            ("All salaries are due", "salary"),
            ("user.salary_band is B", "salary"),
            ("The salary's review", "salary"),
            ("the Bonuses came", "bonus"),
            ("one home address here", "home addresses"),
            ("Health-Insurance renewal", "health insurance"),
            // An accent as a mark of its own, on either side.
            ("Mu\u{308}ller rang", "M\u{fc}ller"),
            ("M\u{fc}ller rang", "Mu\u{308}ller"),
        ] {
            assert!(names(text, term), "{text} / {term}");
        }
        for (text, term) in [
            ("unsalaried work", "salary"),
            ("the pinboard", "pin"),
            ("insurance for health", "health insurance"),
            ("userSalary", "salary"),
            ("anything", "--"),
        ] {
            assert!(!names(text, term), "{text} / {term}");
        }
    }

    #[test]
    fn it_holds_for_what_is_stored_beside_a_memory() {
        let mut e = Engine::in_memory(None).unwrap();
        e.project = Some("shop".into());
        add(e.conn(), Some("shop"), "salary").unwrap();
        // The global memory is saved from the shop: its list holds there too.
        for ns in ["shop", crate::mcp::GLOBAL] {
            let id = e.remember(ns, &format!("Payday is the 25th in {ns}"), None, &[], None).unwrap().id;
            let cues = ["when is the salary paid?".to_string(), "when is payday?".to_string()];
            e.set_cues(&[(id, cues.to_vec())]).unwrap();
            assert_eq!(e.cues_of(id).unwrap(), ["when is payday?"]);

            let guard = |s: &str| crate::guard::parse(s).unwrap();
            assert!(!crate::guard::set(&e, id, &guard("payctl export salary")).unwrap());
            crate::guard::restore(&e, id, Some("payctl export salary")).unwrap();
            assert_eq!(crate::guard::of(e.conn(), id).unwrap(), None);
            assert!(crate::guard::set(&e, id, &guard("payctl export rota")).unwrap());

            let steps = ["payctl send salaries".to_string(), "payctl close".to_string()];
            crate::playbook::set_went_on(&e, id, &steps, true).unwrap();
            assert_eq!(crate::playbook::went_on(e.conn(), id), ["payctl close"]);

            crate::paths::add(&e, id, &["src/salary/**".into(), "src/pay/**".into()]).unwrap();
            assert_eq!(crate::paths::of(e.conn(), id).unwrap(), ["src/pay/**"]);
        }
    }

    #[test]
    fn a_playbook_with_a_step_that_names_a_term_is_refused_whole() {
        let mut e = Engine::in_memory(None).unwrap();
        add(e.conn(), Some("shop"), "salary").unwrap();
        let text = "Playbook: payday\nWhen: close the month\n1. `payctl check`\n2. `payctl send salary`";
        let never = crate::engine::Expiry::default();
        let r = crate::playbook::save(&mut e, "shop", text, None, &[], None, &never, None);
        assert!(r.is_err_and(|x| x.is::<Refused>()));
        assert!(e.list("shop", 9, None).unwrap().is_empty());
    }
}
