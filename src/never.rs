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

/// First words that are taken as what is to be done: `never add kestrel` puts "kestrel" on
/// the list, not "add kestrel", which would protect nothing.
const ADD: &[&str] = &["add"];
const REMOVE: &[&str] = &["remove", "delete", "rm"];
const LIST: &[&str] = &["list", "show", "ls"];
/// Those that may as well begin a phrase ("store manager"): asked back.
const SAVE: &[&str] = &["save", "store", "remember", "keep"];
/// By themselves these are no words to keep out either.
const ALONE: &[&str] = &["help", "clear", "reset", "status", "on", "off"];

fn is(list: &[&str], word: &str) -> bool {
    list.iter().any(|w| w.eq_ignore_ascii_case(word))
}

/// Whether `term` reads like a command that an older hippo-mem took for a phrase.
fn like_a_command(term: &str) -> bool {
    match term.split_once(' ') {
        Some((first, _)) => [ADD, REMOVE, LIST, SAVE].iter().any(|l| is(l, first)),
        None => [ADD, REMOVE, LIST, SAVE, ALONE].iter().any(|l| is(l, term)),
    }
}

/// `term` as it is typed after `hippo-mem never` to stand for itself.
fn typed(term: &str) -> String {
    match term.contains(' ') {
        true => format!("\"{term}\""),
        false if like_a_command(term) => format!("-- {term}"),
        false => term.to_string(),
    }
}

/// The terms like a command that the user has put on the list as they are.
const MEANT: &str = "CREATE TABLE IF NOT EXISTS never_meant
    (namespace TEXT NOT NULL, term TEXT NOT NULL, PRIMARY KEY (namespace, term))";

/// What to say of terms on the list that were most likely meant as commands. They stay.
fn doubts(conn: &Connection, ns: &str) -> Result<String> {
    let list = all(conn)?;
    let mut out = String::new();
    if !list.iter().any(|(_, t)| like_a_command(t)) {
        return Ok(out);
    }
    conn.execute_batch(MEANT)?;
    let mut meant = conn.prepare("SELECT 1 FROM never_meant WHERE namespace = ?1 AND term = ?2")?;
    for (p, t) in list.iter().filter(|(_, t)| like_a_command(t)) {
        if meant.exists([p, t])? {
            continue;
        }
        let (at, global) = match p.as_str() {
            EVERYWHERE => (String::new(), " --global"),
            p if p == ns => (String::new(), ""),
            p => (format!(" -n \"{p}\""), ""),
        };
        let run = |what: &str| format!("  hippo-mem{at} never{global} {what}\n");
        let take_out = run(&format!("--remove {}", if t.contains(' ') { typed(t) } else { t.clone() }));
        let has = |x: &str| list.iter().any(|(q, u)| q == p && u == x);
        let (first, rest) = t.split_once(' ').unwrap_or((t, ""));
        out.push_str(&match rest {
            "" => format!("\nCheck \"{t}\": was it meant as a command? To take it off the list:\n{take_out}"),
            _ if is(REMOVE, first) => {
                let too = if has(rest) { run(&format!("--remove {}", typed(rest))) } else { String::new() };
                format!(
                    "\nCheck \"{t}\": it is a phrase on the list, and took nothing off it. If you meant to take \"{rest}\" \
                     off:\n{too}{take_out}"
                )
            }
            _ => {
                let too = if has(rest) { String::new() } else { run(&typed(rest)) };
                let now = if has(rest) { "" } else { ", and \"{}\" alone is stored" }.replace("{}", rest);
                format!(
                    "\nCheck \"{t}\": it keeps out only these words in a row{now}. If you meant \"{rest}\":\n{too}{take_out}"
                )
            }
        });
        out.push_str(&format!("If it is right as it is, this says so for good:\n{}", run(&typed(t))));
    }
    Ok(out)
}

/// `hippo-mem never`, `never <term>`, `never --remove <term>`, and what people type
/// instead: `never add <term>`, `never remove <term>`, `never list`. `as_is`: the words
/// came after `--` and are the term, whatever they are.
pub fn command(
    conn: &Connection,
    ns: &str,
    said: &[String],
    as_is: bool,
    remove_it: bool,
    global: bool,
) -> Result<String> {
    let of = (!global && ns != crate::mcp::GLOBAL).then_some(ns);
    let here = |p: &str| if p == EVERYWHERE { "everywhere".to_string() } else { format!("in {p}") };
    let place = here(of.unwrap_or(EVERYWHERE));
    let whole = words(&said.join(" ")).join(" ");
    let (first, rest) = match said {
        [first, rest @ ..] if !as_is && !remove_it => (first.trim(), rest),
        _ => ("", said),
    };
    let what = words(&rest.join(" ")).join(" ");
    let to_add = |t: &str| format!("  hippo-mem never {}", typed(t));
    let (mut verb, mut remove_it) = (false, remove_it);
    if is(LIST, first) && !rest.is_empty() {
        bail!(
            "nothing was changed. To see the list:\n  hippo-mem never\nTo keep out this phrase:\n{}",
            to_add(&whole)
        );
    } else if is(SAVE, first) && !rest.is_empty() {
        bail!(
            "nothing was changed, as this can mean two things. To keep out \"{what}\":\n{}\nTo keep out only the whole \
             phrase:\n{}",
            to_add(&what),
            to_add(&whole)
        );
    } else if rest.is_empty() && [ADD, REMOVE, SAVE, ALONE].iter().any(|l| is(l, first)) {
        bail!(
            "nothing was changed. To keep a word out: hippo-mem never <word>. To take it off the list: hippo-mem never \
             --remove <word>. To see the list: hippo-mem never. To keep out the word \"{whole}\" itself:\n{}",
            to_add(&whole)
        );
    } else if is(ADD, first) || is(REMOVE, first) {
        (verb, remove_it) = (true, is(REMOVE, first));
    }
    let term = if verb { what } else { whole.clone() };
    let mut out = if said.is_empty() || is(LIST, first) {
        let list = all(conn)?;
        if list.is_empty() {
            "nothing is on the never-save list\n".into()
        } else {
            list.iter().map(|(p, t)| format!("{t}  ({})\n", here(p))).collect()
        }
    } else if remove_it {
        if remove(conn, of, &term)? {
            format!("removed \"{term}\": hippo-mem may store it again {place}\n")
        } else {
            format!("\"{term}\" is not on the list {place} (`hippo-mem never` shows it)\n")
        }
    } else {
        added(conn, of, &term, &place, if verb { rest } else { said })?
    };
    if verb {
        out.push_str(&format!("(For the phrase \"{whole}\" itself: hippo-mem never \"{whole}\")\n"));
    }
    out.push_str(&doubts(conn, ns)?);
    Ok(out)
}

/// Put `term` on the list; what is said of it. `said`: as it was typed.
fn added(conn: &Connection, of: Option<&str>, term: &str, place: &str, said: &[String]) -> Result<String> {
    let new = add(conn, of, term)?;
    if like_a_command(term) {
        conn.execute_batch(MEANT)?;
        let q = "INSERT OR IGNORE INTO never_meant (namespace, term) VALUES (?1, ?2)";
        conn.execute(q, params![of.unwrap_or(EVERYWHERE), term])?;
    }
    let mut out = if new {
        format!("added: from now on nothing that names \"{term}\" is stored {place}\n")
    } else {
        format!("already on the list {place}: \"{term}\"\n")
    };
    if let Some((first, rest)) = term.split_once(' ') {
        out.push_str(&if like_a_command(term) {
            format!("Only these words in a row: \"{rest}\" without \"{first}\" before it is still stored.\n")
        } else if said.len() > 1 || said[0].contains([',', ';']) {
            "Only these words in a row. To keep out each of them, run hippo-mem never once for each.\n".into()
        } else {
            "Only these words in a row.\n".into()
        });
    }
    out.push_str(
        "`capture` leaves out each message that names it, and the reply to it: with a common word, much is not \
         read (hippo-mem capture status says how much)\n",
    );
    let mut q = conn.prepare("SELECT namespace, text, coalesce(key, ''), tags FROM memories")?;
    let mut held = 0;
    for r in q.query_map([], |r| {
        let part = |i| r.get::<_, String>(i);
        Ok((part(0)?, format!("{} . {} . {}", part(1)?, part(2)?, part(3)?)))
    })? {
        let (p, said) = r?;
        held += usize::from(of.is_none_or(|o| o == p) && names(&said, term));
    }
    if held > 0 {
        let n =
            if held == 1 { "1 stored memory names".into() } else { format!("{held} stored memories name") };
        out.push_str(&format!(
            "{n} it already, history included: those stay until you remove them (hippo-mem forget --about)\n"
        ));
    }
    Ok(out)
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
