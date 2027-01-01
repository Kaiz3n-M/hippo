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

/// The words of `s`, small. Made small before they are parted: `\u{130}` becomes an `i` with a
/// dot as a mark of its own, and that would part the word on the next reading.
fn words(s: &str) -> Vec<String> {
    composed(&composed(s).to_lowercase().replace("i\u{307}", "i"))
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// A term of the list as it is read now, whatever version wrote it.
fn read(term: &str) -> String {
    words(term).join(" ")
}

/// Whether `a` is `b` or its plural.
fn plural_of(a: &str, b: &str) -> bool {
    a.strip_prefix(b).is_some_and(|rest| matches!(rest, "" | "s" | "es"))
        || b.strip_suffix('y').is_some_and(|stem| a.strip_prefix(stem) == Some("ies"))
}

/// The words of a text or a term, ready to be compared: made once for each, as a long text is held
/// against every term.
pub struct Words(Vec<String>);

impl Words {
    pub fn of(s: &str) -> Words {
        let mut all = words(s);
        for w in all.iter_mut().filter(|w| !w.is_ascii()) {
            // A sigma has another form at a word's end, wherever that is. And the capital of the
            // Turkish i without a dot is I, as that of i is elsewhere: `I\u{11e}DIR` can be either.
            *w = w.replace('\u{3c2}', "\u{3c3}").replace('\u{131}', "i");
        }
        Words(all)
    }

    /// Whether the words of `term` are here in a row.
    pub fn name(&self, term: &Words) -> bool {
        let w = &term.0;
        let same = |(a, b): (&String, &String)| plural_of(a, b) || plural_of(b, a);
        !w.is_empty() && self.0.windows(w.len()).any(|x| x.iter().zip(w).all(same))
    }
}

/// Whether `text` has the words of `term` in a row.
pub fn names(text: &str, term: &str) -> bool {
    Words::of(text).name(&Words::of(term))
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
    let terms = terms(conn, projects)?;
    if terms.is_empty() {
        return Ok(false);
    }
    let said: Vec<Words> = said.iter().map(|s| Words::of(s)).collect();
    Ok(terms.iter().map(|t| Words::of(t)).any(|t| said.iter().any(|s| s.name(&t))))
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

/// The rows of `ns` that read as `term`, as they are stored.
fn rows(conn: &Connection, ns: Option<&str>, term: &str) -> Result<Vec<String>> {
    let (ns, term) = (ns.unwrap_or(EVERYWHERE), Words::of(term).0);
    Ok(all(conn)?.into_iter().filter(|(p, t)| p == ns && Words::of(t).0 == term).map(|x| x.1).collect())
}

/// `hippo-mem never <term>`; `ns` None for every project. False if it was there.
pub fn add(conn: &Connection, ns: Option<&str>, term: &str) -> Result<bool> {
    let new = read(term);
    if new.is_empty() {
        bail!("a term needs a letter or a digit");
    }
    // What a save would be asked, of a text that is nothing but this.
    if !names(term, &new) {
        bail!(
            "not added: hippo-mem would not find {} in a text, so it could not keep it out",
            crate::shell::told(term)
        );
    }
    conn.execute_batch(SCHEMA)?;
    let there = rows(conn, ns, term)?;
    let ns = ns.unwrap_or(EVERYWHERE);
    // One that an older version wrote otherwise is written anew.
    for old in there.iter().filter(|t| read(t) != **t) {
        conn.execute("DELETE FROM never_save WHERE namespace = ?1 AND term = ?2", params![ns, old])?;
    }
    if !there.iter().any(|t| read(t) == *t) {
        let q = "INSERT OR IGNORE INTO never_save (namespace, term) VALUES (?1, ?2)";
        conn.execute(q, params![ns, new])?;
    }
    Ok(there.is_empty())
}

pub fn remove(conn: &Connection, ns: Option<&str>, term: &str) -> Result<bool> {
    let there = rows(conn, ns, term)?;
    for old in &there {
        let q = "DELETE FROM never_save WHERE namespace = ?1 AND term = ?2";
        conn.execute(q, params![ns.unwrap_or(EVERYWHERE), old])?;
    }
    Ok(!there.is_empty())
}

const ENDINGS: &str = "\u{105}\u{107}\u{119}\u{142}\u{144}\u{15b}\u{17a}\u{17c}\u{10d}\u{10f}\u{11b}\u{148}\u{159}\u{161}\u{165}\u{16f}\u{17e}\u{13a}\u{13e}\u{155}\u{151}\u{171}\u{11f}\u{131}\u{15f}\u{117}\u{12f}\u{173}\u{123}\u{137}\u{13c}\u{146}";

/// What is not found of a term, by its script: the list compares whole words.
fn missed(term: &str) -> String {
    let any =
        |r: &[std::ops::RangeInclusive<u32>]| term.chars().any(|c| r.iter().any(|r| r.contains(&(c as u32))));
    let mut out = String::new();
    // Thai to Myanmar, Khmer, kana and Han, Hangul.
    let run_on = any(&[
        0xe00..=0x109f,
        0x1100..=0x11ff,
        0x1780..=0x17ff,
        0x3040..=0x30ff,
        0x3130..=0x318f,
        0x3400..=0x9fff,
        0xac00..=0xd7ff,
        0xf900..=0xfaff,
        0xff66..=0xff9f,
        0x20000..=0x3ffff,
    ]);
    // Greek to Indic scripts, Georgian.
    let endings = any(&[0x370..=0xdff, 0x10a0..=0x10ff, 0x1f00..=0x1fff]);
    if run_on {
        out.push_str(
            "Careful: it is found only where it stands alone, between spaces or punctuation. With other letters \
             right before or after it, as is usual in this script, it is still stored.\n",
        );
    } else if endings {
        out.push_str(
            "Careful: it is found only in this form. With another ending or a letter in front it is still stored: \
             add each form.\n",
        );
    }
    // Letters of Polish, Czech, Slovak, Hungarian, Turkish, Baltic and South Slavic words, which no
    // English or German word has. A word without one is not told apart from an English one.
    if term.contains(|c| ENDINGS.contains(c)) {
        out.push_str(
            "Careful: it is found only in this form and with -s or -es. If its language gives words other endings, \
             those are still stored: add each form.\n",
        );
    }
    if term.contains('\u{df}') {
        out.push_str(
            "Careful: written with ss instead of \u{df} (as in capitals) it is still stored: add that too.\n",
        );
    }
    if term.contains(|c| ('\u{ff10}'..='\u{ff5a}').contains(&c)) {
        out.push_str(
            "Careful: these are full-width letters. In ordinary ones it is still stored: add that too.\n",
        );
    }
    out
}

/// First words that are taken as what is to be done: `never add kestrel` puts "kestrel" on
/// the list, not "add kestrel", which would protect nothing.
const ADD: &[&str] = &["add"];
const REMOVE: &[&str] = &["remove", "delete", "rm"];
/// Those that say it too, but may begin a phrase ("drop table"): asked back.
/// The other languages have only forms that ask for something, and begin no name.
const OFF: &[&str] = &[
    "allow",
    "cancel",
    "clear",
    "drop",
    "permit",
    "restore",
    "revoke",
    "unblock",
    "undo",
    "unset",
    "erlaube",
    "erlauben",
    "entferne",
    "entfernen",
    "lösche",
    "löschen",
    "permite",
    "permitir",
    "permita",
    "autoriza",
    "autorizar",
    "autorise",
    "borra",
    "borrar",
    "efface",
    "effacer",
    "annule",
    "annuler",
    "annulla",
    "annullare",
    "autoriser",
    "permets",
    "permettre",
    "supprime",
    "supprimer",
    "enlève",
    "permetti",
    "permettere",
    "autorizza",
    "consenti",
    "rimuovi",
    "cancella",
    "elimina",
    "eliminar",
    "quita",
    "remova",
    "remover",
    "apagar",
    "разреши",
    "разрешить",
    "удали",
    "удалить",
    "убери",
];
const LIST: &[&str] = &["list", "show", "ls"];
/// Those that may as well begin a phrase ("store manager"): asked back.
const SAVE: &[&str] = &[
    "save", "store", "remember", "keep", "ban", "block", "exclude", "forget", "ignore", "include", "insert",
    "mention", "put", "record",
];
/// By themselves these are no words to keep out either.
const ALONE: &[&str] = &[
    "help",
    "reset",
    "status",
    "on",
    "off",
    "all",
    "disable",
    "edit",
    "enable",
    "everything",
    "get",
    "new",
    "set",
];

fn is(list: &[&str], word: &str) -> bool {
    list.contains(&&*composed(word).to_lowercase())
}

/// Whether `term` reads like a command that an older hippo-mem took for a phrase.
fn like_a_command(term: &str) -> bool {
    match term.split_once(' ') {
        Some((first, _)) => [ADD, REMOVE, OFF, LIST, SAVE].iter().any(|l| is(l, first)),
        None => [ADD, REMOVE, OFF, LIST, SAVE, ALONE].iter().any(|l| is(l, term)),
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

/// Which project a command is for that is shown to somebody.
#[derive(Default, Clone)]
struct At {
    /// ` -n shop`, or nothing.
    option: String,
    /// Said first if the project's name is not to be put in a command.
    note: String,
}

impl At {
    fn of(ns: &str) -> At {
        match crate::shell::option("-n", ns) {
            Some(o) => At { option: format!(" {o}"), note: String::new() },
            None => At { option: String::new(), note: "(run what follows in that project's folder) ".into() },
        }
    }
}

/// The terms like a command that the user has put on the list as they are.
const MEANT: &str = "CREATE TABLE IF NOT EXISTS never_meant
    (namespace TEXT NOT NULL, term TEXT NOT NULL, PRIMARY KEY (namespace, term))";

/// What to say of terms on the list that were most likely meant as commands. They stay.
/// `at`: what the commands need in front to mean this project.
fn doubts(conn: &Connection, ns: &str, at: &At) -> Result<String> {
    let list: Vec<(String, String)> = all(conn)?.into_iter().map(|(p, t)| (p, read(&t))).collect();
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
            EVERYWHERE => (At::default(), " --global"),
            p if p == ns => (at.clone(), ""),
            p => (At::of(p), ""),
        };
        let run = |what: &str| format!("  hippo-mem{} never{global} {what}\n", at.option);
        let take_out = run(&format!("--remove {}", if t.contains(' ') { typed(t) } else { t.clone() }));
        let has = |x: &str| list.iter().any(|(q, u)| q == p && u == x);
        let (first, rest) = t.split_once(' ').unwrap_or((t, ""));
        let whose = if p == EVERYWHERE || p == ns {
            String::new()
        } else {
            format!(" of project {}", crate::shell::told(p))
        };
        out.push_str(&match rest {
            "" => format!("\nCheck \"{t}\"{whose}: {}was it meant as a command? To take it off the list:\n{take_out}", at.note),
            _ if is(REMOVE, first) || is(OFF, first) => {
                let too = if has(rest) { run(&format!("--remove {}", typed(rest))) } else { String::new() };
                format!(
                    "\nCheck \"{t}\"{whose}: {}it is a phrase on the list, and took nothing off it. If you meant to take \"{rest}\" \
                     off:\n{too}{take_out}",
                    at.note
                )
            }
            _ => {
                let too = if has(rest) { String::new() } else { run(&typed(rest)) };
                let now = if has(rest) { "" } else { ", and \"{}\" alone is stored" }.replace("{}", rest);
                format!(
                    "\nCheck \"{t}\"{whose}: {}it keeps out only these words in a row{now}. If you meant \"{rest}\":\n{too}{take_out}",
                    at.note
                )
            }
        });
        out.push_str(&format!("If it is right as it is, this says so for good:\n{}", run(&typed(t))));
    }
    Ok(out)
}

/// Whether `command` would take something off the list.
pub fn removes(said: &[String], as_is: bool, remove_it: bool) -> bool {
    remove_it || !as_is && matches!(said, [first, _, ..] if is(REMOVE, first.trim()))
}

/// `hippo-mem never`, `never <term>`, `never --remove <term>`, and what people type
/// instead: `never add <term>`, `never remove <term>`, `never list`. `as_is`: the words
/// came after `--` and are the term, whatever they are. `chosen`: the project was named with
/// `-n`, so what is shown to be run needs that too.
pub fn command(
    conn: &Connection,
    ns: &str,
    chosen: bool,
    said: &[String],
    as_is: bool,
    remove_it: bool,
    global: bool,
) -> Result<String> {
    // `--global` means every project, whichever is named.
    let at = if chosen { At::of(ns) } else { At::default() };
    let note = &at.note;
    let never = format!("hippo-mem{} never", at.option);
    let of = (!global && ns != crate::mcp::GLOBAL).then_some(ns);
    let here = |p: &str| {
        if p == EVERYWHERE { "everywhere".to_string() } else { format!("in {}", crate::shell::seen(p)) }
    };
    let place = here(of.unwrap_or(EVERYWHERE));
    let whole = words(&said.join(" ")).join(" ");
    let (first, rest) = match said {
        [first, rest @ ..] if !as_is && !remove_it => (first.trim(), rest),
        _ => ("", said),
    };
    let what = words(&rest.join(" ")).join(" ");
    let to_add = |t: &str| format!("  {never} {}", typed(t));
    let (mut verb, mut remove_it) = (false, remove_it);
    if is(LIST, first) && !rest.is_empty() {
        bail!(
            "nothing was changed. {note}To see the list:\n  {never}\nTo keep out this phrase:\n{}",
            to_add(&whole)
        );
    } else if is(OFF, first) && !rest.is_empty() {
        bail!(
            "nothing was changed, as this can mean two things. {note}To take \"{what}\" off the list:\n  {never} \
             --remove {}\nTo keep out the whole phrase:\n{}",
            typed(&what).trim_start_matches("-- "),
            to_add(&whole)
        );
    } else if is(SAVE, first) && !rest.is_empty() {
        bail!(
            "nothing was changed, as this can mean two things. {note}To keep out \"{what}\":\n{}\nTo keep out only the whole \
             phrase:\n{}",
            to_add(&what),
            to_add(&whole)
        );
    } else if rest.is_empty() && [ADD, REMOVE, OFF, SAVE, ALONE].iter().any(|l| is(l, first)) {
        bail!(
            "nothing was changed. {note}To keep a word out: {never} <word>. To take it off the list: {never} \
             --remove <word>. To see the list: {never}. To keep out the word \"{whole}\" itself:\n{}",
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
            list.iter().map(|(p, t)| format!("{}  ({})\n", read(t), here(p))).collect()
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
        out.push_str(&format!("{note}(For the phrase \"{whole}\" itself: {never} \"{whole}\")\n"));
    }
    out.push_str(&doubts(conn, ns, &at)?);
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
            "Only these words in a row. To keep out each of them, run this once for each.\n".into()
        } else {
            "Only these words in a row.\n".into()
        });
    }
    out.push_str(&missed(term));
    out.push_str(
        "`capture` leaves out each message that names it, and the reply to it: with a common word, much is not \
         read (hippo-mem capture status says how much)\n",
    );
    let named = Words::of(term);
    let mut q = conn.prepare("SELECT namespace, text, coalesce(key, ''), tags FROM memories")?;
    let mut held = 0;
    for r in q.query_map([], |r| {
        let part = |i| r.get::<_, String>(i);
        Ok((part(0)?, format!("{} . {} . {}", part(1)?, part(2)?, part(3)?)))
    })? {
        let (p, said) = r?;
        held += usize::from(of.is_none_or(|o| o == p) && Words::of(&said).name(&named));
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

    /// A word is found in a text of that word, however it is written there, and what is
    /// stored reads as itself the next time.
    #[test]
    fn a_word_in_any_script_finds_itself() {
        let words = "Zo\u{eb} \u{130}ZM\u{130}R I\u{11f}d\u{131}r \u{15e}i\u{15f}li \u{141}\u{f3}d\u{17a} \u{10c}apek \u{1e9e}TRASSE Stra\u{df}e \u{39f}\u{394}\u{39f}\u{3a3} \u{3a3}\u{3af}\u{3c3}\u{3c5}\u{3c6}\u{3bf}\u{3c2} \u{41c}\u{430}\u{440}\u{438}\u{44f} \u{419}\u{43e}\u{440}\u{43a} \
             \u{5d9}\u{5e8}\u{5d5}\u{5e9}\u{5dc}\u{5d9}\u{5dd} \u{645}\u{64f}\u{62d}\u{64e}\u{645}\u{651}\u{64e}\u{62f} \u{939}\u{93f}\u{928}\u{94d}\u{926}\u{940} \u{e2a}\u{e21}\u{e0a}\u{e32}\u{e22} \u{5c71}\u{7530} \u{30ac}\u{30f3}\u{30c0}\u{30e0} \u{ae40}\u{bbfc}\u{c218} \u{10d7}\u{10d1}\u{10d8}\u{10da} \u{1c97}\u{1c91} \u{ff2b}\u{ff45}\u{ff53} \u{1c5} \u{fb01}n";
        let mut tried: Vec<String> = words.split_whitespace().map(str::to_string).collect();
        // Every letter up to kana, and each one beyond that has two sizes or another form, at the start of a word, within it and at its end.
        for c in ('\0'..=char::MAX).filter(|c| c.is_alphanumeric()).filter(|&c| {
            c < '\u{3040}' || c.to_lowercase().ne([c]) || composed(&c.to_string()) != c.to_string()
        }) {
            tried.push(format!("{c}ab"));
            tried.push(format!("a{c}b"));
            tried.push(format!("ab{c}"));
        }
        for w in &tried {
            let kept = read(w);
            assert_eq!(read(&kept), kept, "{w:?}");
            assert!(names(w, &kept) && names(&format!("(In {w}, today)"), &kept), "{w:?} as {kept:?}");
            assert!(names(&w.to_lowercase(), &kept), "{w:?} small");
        }
    }

    /// How `names` compared up to 0.31.1: each text split anew for each term.
    fn names_before(text: &str, term: &str) -> bool {
        let all = |s: &str| words(&words(s).join(" ").replace('\u{3c2}', "\u{3c3}"));
        let (t, w) = (all(text), all(term));
        !w.is_empty()
            && t.windows(w.len()).any(|x| x.iter().zip(&w).all(|(a, b)| plural_of(a, b) || plural_of(b, a)))
    }

    #[test]
    fn splitting_once_finds_what_splitting_each_time_found() {
        let bits: Vec<&str> = "city cities bus buses Bus\u{e9}s glass berry berries i I \u{130} \u{131} i\u{307} \u{131}\u{301} s es ies y \u{3a3} \u{3c3} \u{3c2} \u{39f}\u{394}\u{39f}\u{3a3} \
             \u{3bf}\u{3b4}\u{3cc}\u{3c2} u\u{308} \u{fc} M\u{dc}LLER \u{df} \u{1e9e} \u{5c71}\u{7530} \u{ff2b} \u{1c5} \u{fb01} \u{301} \u{327} \u{200b} \u{915}\u{93c} \u{1100}\u{1161} \u{ac00} \u{212b} x2 \u{2167} . , - _ ' \u{2019} / \n"
            .split(' ')
            .chain([" ", " ", "  "])
            .collect();
        let mut seed = 7u64;
        let mut pick = |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        let (mut hits, mut dotless) = (0, 0);
        for _ in 0..60_000 {
            let mut some = |n: usize| (0..1 + pick(n)).map(|_| bits[pick(bits.len())]).collect::<String>();
            let (text, term) = (some(14), some(3));
            let (was, now) = (names_before(&text, &term), names(&text, &term));
            hits += usize::from(was);
            if was != now {
                // Nothing that was found is lost, and what is new has the letter.
                assert!(now && format!("{text}{term}").contains('\u{131}'), "{text:?} / {term:?}");
                dotless += 1;
            }
        }
        assert!(hits > 500 && dotless > 10, "{hits} {dotless}");
    }

    #[test]
    fn the_turkish_i_without_a_dot_is_found_in_any_size() {
        let all = [
            "I\u{11f}d\u{131}r",
            "I\u{11e}DIR",
            "\u{131}\u{11f}d\u{131}r",
            "i\u{11f}dir",
            "\u{130}\u{11e}D\u{130}R",
        ];
        for (a, b) in all.iter().flat_map(|a| all.iter().map(move |b| (a, b))) {
            assert!(names(&format!("In {a} it rains"), b), "{a} {b}");
        }
        assert!(!names("In Igdir it rains", all[0]));
        let e = Engine::in_memory(None).unwrap();
        assert!(add(e.conn(), None, all[0]).unwrap());
        assert!(!add(e.conn(), None, all[1]).unwrap());
        assert_eq!(super::all(e.conn()).unwrap(), [(String::new(), "i\u{11f}d\u{131}r".to_string())]);
        assert!(remove(e.conn(), None, all[2]).unwrap() && super::all(e.conn()).unwrap().is_empty());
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
