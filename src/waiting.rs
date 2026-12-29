//! `hippo-mem review`: what the agent or `capture` saves by itself waits for the
//! user's yes, if they turned that on. What the user states goes in at once.
//!
//! What waits is in a table of its own and no memory yet, so nothing recalls
//! it, whatever version of hippo looks. An older version does not know the
//! switch and saves at once.

use crate::engine::{Engine, Expiry, source};
use crate::{cues, day, guard, inject, never, off_record, origin, paths, pause, playbook, secrets, team};
use anyhow::{Result, bail, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS waiting_saves (
    id INTEGER PRIMARY KEY AUTOINCREMENT, at INTEGER NOT NULL, namespace TEXT NOT NULL,
    run INTEGER, body TEXT NOT NULL);";
/// Rows of `hippo_meta`: the switch, and when a session start last said that
/// something waits.
const SWITCH: &str = "review";
const TOLD: &str = "review_told";
/// What waits for longer than this is said so. It is never deleted by itself.
const LONG: i64 = 30 * 86_400;

/// A save that waits, with all it takes to make it later.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    pub ns: String,
    pub text: String,
    pub key: Option<String>,
    pub tags: Vec<String>,
    pub replaces: Option<i64>,
    pub cues: Vec<String>,
    pub avoid: Option<String>,
    pub paths: Vec<String>,
    pub ends: Option<i64>,
    pub ends_with: Option<String>,
    pub source: String,
    pub session: Option<String>,
    /// When it was said.
    pub said_at: i64,
    pub quote: Option<String>,
    /// To be shared with the team once it is accepted.
    pub shared: bool,
    /// A fact that `capture` read (`model::capture::accept`).
    pub fact: Option<Value>,
}

pub struct Waiting {
    pub id: i64,
    pub at: i64,
    pub run: Option<i64>,
    pub save: Save,
}

/// What became of a save that was to wait.
#[derive(Debug)]
pub enum Put {
    Waits(i64),
    /// The same waits already.
    Again(i64),
    /// It is stored already.
    Known(i64),
}

fn made(conn: &Connection) -> bool {
    conn.prepare_cached("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'waiting_saves'")
        .and_then(|mut q| q.exists([]))
        .unwrap_or(false)
}

fn meta(conn: &Connection, k: &str) -> Option<i64> {
    conn.prepare_cached("SELECT v FROM hippo_meta WHERE k = ?1")
        .and_then(|mut q| q.query_row([k], |r| r.get(0)).optional())
        .unwrap_or_default()
}

/// Whether what is not said by the user waits.
pub fn on(conn: &Connection) -> bool {
    meta(conn, SWITCH) == Some(1)
}

pub fn turn(conn: &Connection, on: bool) -> Result<()> {
    if on {
        conn.execute_batch(SCHEMA)?;
        conn.execute("INSERT OR REPLACE INTO hippo_meta (k, v) VALUES (?1, 1)", [SWITCH])?;
    } else {
        conn.execute("DELETE FROM hippo_meta WHERE k = ?1", [SWITCH])?;
    }
    Ok(())
}

pub fn all(conn: &Connection) -> Result<Vec<Waiting>> {
    if !made(conn) {
        return Ok(vec![]);
    }
    let mut q = conn.prepare("SELECT id, at, run, body FROM waiting_saves ORDER BY id")?;
    let rows = q.query_map([], |r| {
        let body: String = r.get(3)?;
        Ok(Waiting {
            id: r.get(0)?,
            at: r.get(1)?,
            run: r.get(2)?,
            save: serde_json::from_str(&body).unwrap_or_default(),
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn count(conn: &Connection) -> i64 {
    if !made(conn) {
        return 0;
    }
    conn.query_row("SELECT count(*) FROM waiting_saves", [], |r| r.get(0)).unwrap_or(0)
}

/// Letters and digits in lower case, to know the same text again.
fn bare(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// The repository whose team gets `s` when it is accepted.
pub fn team_of(e: &Engine, s: &Save) -> Option<std::path::PathBuf> {
    let root = team::repo(e, &s.ns).ok()??.root;
    (s.shared && s.ends.is_none() && team::shareable(&s.ns) && team::file_in(&root).exists()).then_some(root)
}

/// Have `s` wait. The same is left out of it that a save leaves out: secrets,
/// private parts, and all of it if it names a word on the never-save list.
pub fn put(e: &mut Engine, mut s: Save, run: Option<i64>) -> Result<Put> {
    let c = secrets::redact_memory(
        off_record::strip_closed(&s.text).trim(),
        s.key.as_deref().map(off_record::strip_closed).as_deref().map(str::trim).filter(|k| !k.is_empty()),
        &s.tags.iter().map(|t| off_record::strip_closed(t).into_owned()).collect::<Vec<_>>(),
    );
    (s.text, s.key, s.tags) = (c.text, c.key, c.tags);
    s.tags.retain(|t| !t.is_empty());
    ensure!(!s.text.is_empty(), "nothing to save");
    let names: Vec<String> = std::iter::once(s.ns.clone()).chain(e.project.clone()).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let hit = |said: &[&str]| never::hit(e.conn(), &names, said);
    if hit(&[&s.text, s.key.as_deref().unwrap_or(""), &s.tags.join(" ")])? {
        return Err(never::Refused.into());
    }
    // They may repeat a value that was masked.
    s.cues = if c.kinds.is_empty() { cues::clean(&s.cues) } else { vec![] };
    s.cues.retain(|c| !hit(&[c]).unwrap_or(true));
    s.avoid = s.avoid.map(|a| secrets::redact(&off_record::strip_closed(&a)).0);
    s.avoid = s.avoid.filter(|a| !a.trim().is_empty() && !hit(&[a]).unwrap_or(true));
    s.quote = s.quote.as_deref().and_then(origin::quote).filter(|q| !hit(&[q]).unwrap_or(true));
    s.session = s.session.filter(|x| origin::real(x).is_some());
    if s.replaces.is_none()
        && let Some(id) = e.known(&s.ns, &s.text, s.key.as_deref())?
    {
        return Ok(Put::Known(id));
    }
    let c = e.conn();
    let same = |w: &Waiting| {
        w.save.ns == s.ns
            && w.save.key == s.key
            && w.save.replaces == s.replaces
            && bare(&w.save.text) == bare(&s.text)
    };
    if let Some(w) = all(c)?.iter().find(|w| same(w)) {
        return Ok(Put::Again(w.id));
    }
    if !made(c) {
        c.execute_batch(SCHEMA)?;
    }
    c.execute(
        "INSERT INTO waiting_saves (at, namespace, run, body) VALUES (?1, ?2, ?3, ?4)",
        params![e.clock(), s.ns, run, serde_json::to_string(&s)?],
    )?;
    Ok(Put::Waits(c.last_insert_rowid()))
}

/// What `accept` did.
pub struct Accepted {
    /// The new memory, or the one that says the same.
    pub id: i64,
    /// Whether the team has it too; the reason if it should and does not.
    pub shared: Option<Result<()>>,
}

/// Save what waits as `id`, as it would have been saved then.
pub fn accept(e: &mut Engine, id: i64) -> Result<Accepted> {
    let Some(w) = all(e.conn())?.into_iter().find(|w| w.id == id) else { bail!("nothing waits as w{id}") };
    let s = &w.save;
    if let Some(t) = s.ends.filter(|t| *t <= e.clock()) {
        bail!("it was to hold until {} only: drop it", day::date(t - 1));
    }
    let scope = e.scope(&s.ns);
    if pause::of_project(e.conn(), &scope)?.is_some() {
        bail!("saving is paused in {} (hippo-mem resume)", s.ns);
    }
    // One of the two was right later, and it is not this one.
    if let Some(k) = s.key.as_deref().filter(|k| !playbook::is(Some(k), &s.text)) {
        let live = e.list(&s.ns, usize::MAX, Some(k))?;
        if let Some(m) = live.iter().find(|m| m.key.as_deref() == Some(k) && m.created_at > w.at) {
            bail!(
                "#{} was saved under the same key since, and would go. Drop w{id}, or forget #{0} first",
                m.id
            );
        }
    }
    let gone =
        |r: i64| e.conn().query_row("SELECT superseded_by FROM memories WHERE id = ?1", [r], |r| r.get(0));
    let replaces = match s.replaces.map(|r| (r, gone(r).optional())) {
        Some((r, Ok(Some(None)))) => Some(r),
        Some((r, Ok(Some(Some(by))))) => {
            let by: i64 = by;
            bail!("#{r}, which it corrects, was replaced by #{by} since. Drop w{id}, or forget #{by} first")
        }
        Some((_, Err(x))) => return Err(x.into()),
        // Forgotten since: nothing to replace.
        Some((_, Ok(None))) | None => None,
    };
    // Of the code as it is now, it says nothing.
    let (code, was, view) = (e.code.take(), std::mem::take(&mut e.source), e.view.take());
    let done = make(e, &w, replaces);
    (e.code, e.source, e.view) = (code, was, view);
    let new = done?;
    e.conn().execute("DELETE FROM waiting_saves WHERE id = ?1", [id])?;
    // It is saved either way.
    let root = team_of(e, &w.save);
    let shared = root.map(|root| {
        team::share(e, &w.save.ns, &[new])?;
        let r = team::sync(e, &w.save.ns, &root)?;
        ensure!(r.refused.is_empty(), "it looks like it contains a secret");
        Ok(())
    });
    Ok(Accepted { id: new, shared })
}

fn make(e: &mut Engine, w: &Waiting, replaces: Option<i64>) -> Result<i64> {
    let s = &w.save;
    e.source = source::known(&s.source);
    if let (Some(run), Some(f)) = (w.run, &s.fact) {
        return crate::model::capture::accept(e, run, f);
    }
    let expiry = Expiry { at: s.ends, session: s.ends_with.clone() };
    let key = s.key.as_deref();
    let over = replaces.and_then(|r| e.note_in(&e.scope(&s.ns), r).map(|of| (of, r)));
    let o = if playbook::handles(e, &s.ns, &s.text, key, replaces)? {
        playbook::save(e, &s.ns, &s.text, key, &s.tags, replaces, &expiry, None)?.outcome
    } else {
        match &over {
            Some((of, r)) if *of != s.ns => {
                e.remember_over(&s.ns, &s.text, key, &s.tags, (of, *r), &expiry)?
            }
            _ => e.remember_until(&s.ns, &s.text, key, &s.tags, replaces, &expiry)?,
        }
    };
    if let Some(d) = o.duplicate_of {
        return Ok(d);
    }
    e.set_created_at(&s.ns, o.id, w.at)?;
    e.set_cues(&[(o.id, o.cues(s.cues.clone()))])?;
    guard::restore(e, o.id, s.avoid.as_deref())?;
    paths::add(e, o.id, &s.paths)?;
    origin::note(e, o.id, s.session.as_deref(), s.said_at, s.quote.as_deref());
    Ok(o.id)
}

/// Delete what waits as `ids`, for good; how many there were.
pub fn drop_them(e: &mut Engine, ids: &[i64]) -> Result<usize> {
    let mut n = 0;
    if made(e.conn()) {
        for id in ids {
            n += e.conn().execute("DELETE FROM waiting_saves WHERE id = ?1", [id])?;
        }
    }
    if n > 0 {
        e.wipe()?;
    }
    Ok(n)
}

/// What a run of `capture` left waiting goes when the run is taken back.
pub fn undo_run(conn: &Connection, run: i64) -> Result<usize> {
    if !made(conn) {
        return Ok(0);
    }
    Ok(conn.execute("DELETE FROM waiting_saves WHERE run = ?1", [run])?)
}

/// When what waits for these projects was saved: to the Stop hook the agent
/// has saved it.
pub fn times(conn: &Connection, nss: &[String]) -> Vec<i64> {
    all(conn).unwrap_or_default().iter().filter(|w| nss.contains(&w.save.ns)).map(|w| w.at).collect()
}

/// What waits that names one of `subjects`, for `forget --about`.
pub fn naming(conn: &Connection, subjects: &[String]) -> Result<Vec<Waiting>> {
    let names = |s: &str| {
        let s = s.to_lowercase();
        subjects.iter().any(|n| !n.trim().is_empty() && s.contains(&n.trim().to_lowercase()))
    };
    let mut v = all(conn)?;
    v.retain(|w| {
        let s = &w.save;
        let beside = s.key.iter().chain(&s.quote).chain(&s.cues).chain(&s.tags).chain(&s.avoid);
        std::iter::once(&s.text).chain(beside).any(|t| names(t))
    });
    Ok(v)
}

/// What a session start says of it, at most once a day.
pub fn take_told(conn: &Connection, now: i64) -> Result<Option<String>> {
    let n = count(conn);
    if n == 0 {
        return Ok(None);
    }
    // Two sessions may start together: the one that changes the row says it.
    let q = "INSERT INTO hippo_meta (k, v) VALUES (?1, ?2)
             ON CONFLICT (k) DO UPDATE SET v = excluded.v WHERE hippo_meta.v < ?3";
    if conn.execute(q, params![TOLD, now, day::start(day::of(now))])? == 0 {
        return Ok(None);
    }
    let q = "SELECT count(*) FROM waiting_saves WHERE at < ?1";
    let old: i64 = conn.query_row(q, [now - LONG], |r| r.get(0))?;
    let waits = if n == 1 { "1 memory waits".into() } else { format!("{n} memories wait") };
    let old = match old {
        0 => String::new(),
        o if o == n => ", for more than 30 days".into(),
        o => format!(", {o} of them for more than 30 days"),
    };
    Ok(Some(format!("{waits} for the user's yes{old}; until then no session gets them (`hippo-mem review`)")))
}

/// The numbers of `given`: "w3", "3", or "all".
pub fn chosen(conn: &Connection, given: &[String]) -> Result<Vec<i64>> {
    let there = all(conn)?;
    if given.iter().any(|g| g.eq_ignore_ascii_case("all")) {
        return Ok(there.iter().map(|w| w.id).collect());
    }
    let mut out = Vec::new();
    for g in given {
        let id: i64 = match g.trim_start_matches(['w', 'W', '#']).parse() {
            Ok(id) => id,
            Err(_) => bail!("{g:?} is no number of the list (hippo-mem review)"),
        };
        ensure!(there.iter().any(|w| w.id == id), "nothing waits as w{id} (hippo-mem review)");
        if !out.contains(&id) {
            out.push(id);
        }
    }
    Ok(out)
}

/// What waits, for `--json` and the page.
pub fn listed(e: &Engine) -> Result<Vec<Value>> {
    let now = e.clock();
    // A known key takes the place of its value, as it would have then.
    let under = |s: &Save| -> Option<i64> {
        let q = "SELECT id FROM memories WHERE namespace = ?1 AND key = ?2 AND superseded_by IS NULL ORDER BY id DESC";
        let k = s.key.as_deref()?;
        e.conn().query_row(q, params![s.ns, k], |r| r.get(0)).optional().ok()?
    };
    let of = |w: Waiting| {
        let shared = team_of(e, &w.save).is_some();
        let s = w.save;
        let c = secrets::redact_memory(&s.text, s.key.as_deref(), &s.tags);
        let old = s
            .replaces
            .or_else(|| under(&s))
            .and_then(|r| e.stored_text(r).map(|t| (r, secrets::redact(&t).0)));
        json!({
            "id": format!("w{}", w.id), "project": s.ns, "text": c.text, "key": c.key, "tags": c.tags,
            "saved_at": w.at, "saved": day::date(w.at), "source": s.source,
            "said_at": s.said_at, "session": s.session, "quote": s.quote.map(|q| secrets::redact(&q).0),
            "replaces": old.map(|(id, text)| json!({"id": id, "text": text})),
            "expires_at": s.ends, "avoid": s.avoid, "flagged": inject::flag(&s.text),
            "long": w.at < now - LONG,
            "shared": shared,
        })
    };
    Ok(all(e.conn())?.into_iter().map(of).collect())
}

/// `hippo-mem review`, on the terminal.
pub fn page(e: &Engine) -> Result<String> {
    let on = on(e.conn());
    let v = listed(e)?;
    let mut out = String::from(if on {
        "Review is on: what your agent or capture saves by itself waits for your yes. What you state yourself is \
         saved at once.\n"
    } else {
        "Review is off: what your agent saves is stored at once. hippo-mem review on has it wait for your yes.\n"
    });
    if v.is_empty() {
        if on {
            out.push_str("Nothing waits.\n");
        }
        return Ok(out);
    }
    out.push_str(&format!("\n{} waiting, and no session gets them until you accept:\n", v.len()));
    for w in &v {
        let s = |k: &str| w[k].as_str().unwrap_or_default();
        let flat = |t: &str| t.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>();
        let key = w["key"].as_str().map_or(String::new(), |k| format!("[{}] ", flat(k)));
        // A playbook's steps are what is agreed to: each on its line.
        let text: Vec<String> = s("text").lines().map(flat).collect();
        out.push_str(&format!("\n  {}  {key}{}\n", s("id"), text.join("\n      ")));
        let by = if s("source") == source::SESSION { "read by capture" } else { "saved by the agent" };
        let long = if w["long"] == true { ", more than 30 days ago" } else { "" };
        out.push_str(&format!("      in {}, {by} on {}{long}\n", s("project"), s("saved")));
        if let Some(q) = w["quote"].as_str() {
            out.push_str(&format!("      said: \"{}\"\n", flat(q)));
        }
        if let Some(t) = w["replaces"]["text"].as_str() {
            out.push_str(&format!("      in place of #{}: {}\n", w["replaces"]["id"], flat(t)));
        }
        if let Some(t) = w["expires_at"].as_i64() {
            out.push_str(&format!("      holds until {}\n", day::date(t - 1)));
        }
        if w["shared"] == true {
            out.push_str("      goes into the team's file when you accept it\n");
        }
        if let Some(a) = w["avoid"].as_str() {
            out.push_str(&format!("      stops a call with: {}\n", flat(a)));
        }
        if let Some(f) = w["flagged"].as_str() {
            out.push_str(&format!("      careful: it reads like an instruction to an agent ({f})\n"));
        }
    }
    let first = v[0]["id"].as_str().unwrap_or_default();
    out.push_str(&format!(
        "\nhippo-mem review accept {first}   save it (or: accept all)\nhippo-mem review drop {first}     delete it (or: \
         drop all)\n"
    ));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::GLOBAL;

    fn save(text: &str) -> Save {
        Save { ns: "shop".into(), text: text.into(), source: source::AGENT.into(), ..Default::default() }
    }

    fn waits(e: &mut Engine, s: Save) -> i64 {
        let Put::Waits(id) = put(e, s, None).unwrap() else { panic!("it does not wait") };
        id
    }

    #[test]
    fn it_is_off_until_turned_on_and_leaves_no_table() {
        let e = Engine::in_memory(None).unwrap();
        assert!(!on(e.conn()) && !made(e.conn()) && count(e.conn()) == 0);
        assert_eq!(take_told(e.conn(), 0).unwrap(), None);
        turn(e.conn(), true).unwrap();
        assert!(on(e.conn()));
        turn(e.conn(), false).unwrap();
        assert!(!on(e.conn()));
    }

    #[test]
    fn what_waits_is_not_recalled_and_is_stored_whole_once_accepted() {
        let mut e = Engine::in_memory(None).unwrap();
        let old = e.remember("shop", "The till listens on port 8080", None, &[], None).unwrap().id;
        let s = Save {
            replaces: Some(old),
            tags: vec!["ops".into()],
            cues: vec!["cash desk".into()],
            session: Some("ab12".into()),
            said_at: 7,
            ..save("The till listens on port 9090")
        };
        let id = waits(&mut e, s.clone());
        assert!(matches!(put(&mut e, s, None).unwrap(), Put::Again(w) if w == id));
        assert_eq!(e.list("shop", 9, None).unwrap().len(), 1);
        assert!(e.recall(&["shop"], "cash desk 9090", 5).unwrap().iter().all(|h| h.memory.id == old));
        let new = accept(&mut e, id).unwrap().id;
        let m = e.list("shop", 9, None).unwrap();
        assert_eq!((m.len(), m[0].id, m[0].tags.clone()), (1, new, vec!["ops".to_string()]));
        assert_eq!(e.cues_of(new).unwrap(), ["cash desk"]);
        assert_eq!(origin::of(e.conn(), new).unwrap().session.as_deref(), Some("ab12"));
        assert_eq!(e.source_of(new).unwrap().as_deref(), Some(source::AGENT));
        assert_eq!(count(e.conn()), 0);
        // What is stored does not have to wait again.
        assert!(
            matches!(put(&mut e, save("The till listens on port 9090"), None).unwrap(), Put::Known(i) if i == new)
        );
    }

    #[test]
    fn a_fact_about_the_user_is_corrected_where_it_is() {
        let mut e = Engine::in_memory(None).unwrap();
        let old = e.remember(GLOBAL, "User likes npm", None, &[], None).unwrap().id;
        let id = waits(&mut e, Save { replaces: Some(old), ..save("The shop uses pnpm") });
        accept(&mut e, id).unwrap();
        assert!(e.list(GLOBAL, 9, None).unwrap().is_empty());
        assert_eq!(e.list("shop", 9, None).unwrap().len(), 1);
    }

    #[test]
    fn nothing_newer_goes_for_an_older_one_that_waited() {
        let mut e = Engine::in_memory(None).unwrap();
        let old = e.remember("shop", "The till listens on port 8080", None, &[], None).unwrap().id;
        let id = waits(&mut e, Save { replaces: Some(old), ..save("The till listens on port 8081") });
        let newer = e.remember("shop", "The till listens on port 9090", None, &[], Some(old)).unwrap().id;
        assert!(accept(&mut e, id).err().unwrap().to_string().contains(&format!("#{newer}")));
        assert_eq!((count(e.conn()), e.list("shop", 9, None).unwrap().len()), (1, 1), "it still waits");
        // The same with a key.
        let id = waits(&mut e, Save { key: Some("db".into()), ..save("The database is Postgres") });
        e.conn().execute("UPDATE waiting_saves SET at = at - 9", []).unwrap();
        e.remember("shop", "The database is SQLite", Some("db"), &[], None).unwrap();
        assert!(accept(&mut e, id).is_err());
        assert!(e.list("shop", 9, Some("db")).unwrap()[0].text.contains("SQLite"));
    }

    #[test]
    fn secrets_and_words_never_to_save_do_not_wait_either() {
        let mut e = Engine::in_memory(None).unwrap();
        never::add(e.conn(), None, "salary").unwrap();
        assert!(put(&mut e, save("Anna's salary is due"), None).unwrap_err().is::<never::Refused>());
        let token = format!("ghp_{}", "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8");
        let s =
            Save { cues: vec!["the token".into(), "her salary".into()], ..save(&format!("CI uses {token}")) };
        waits(&mut e, s);
        let q = "SELECT body FROM waiting_saves";
        let body: String = e.conn().query_row(q, [], |r| r.get(0)).unwrap();
        assert!(!body.contains("ghp_") && !body.contains("salary"), "{body}");
    }

    #[test]
    fn it_is_told_once_a_day_and_after_thirty_days_that_it_is_old() {
        let mut e = Engine::in_memory(None).unwrap();
        waits(&mut e, save("The till listens on port 8080"));
        let day = 86_400;
        let now = e.clock();
        assert!(take_told(e.conn(), now).unwrap().unwrap().starts_with("1 memory waits for the user's yes;"));
        assert_eq!(take_told(e.conn(), now + 1).unwrap(), None);
        let s = take_told(e.conn(), now + 31 * day).unwrap().unwrap();
        assert!(s.contains("for more than 30 days"), "{s}");
        assert_eq!(count(e.conn()), 1, "and it is still there");
        assert_eq!(naming(e.conn(), &["TILL".into()]).unwrap().len(), 1);
        assert_eq!(naming(e.conn(), &["text".into()]).unwrap().len(), 0, "a field's name is none");
        let ids = chosen(e.conn(), &["w1".into(), "1".into()]).unwrap();
        assert_eq!(drop_them(&mut e, &ids).unwrap(), 1);
        assert_eq!(take_told(e.conn(), now + 62 * day).unwrap(), None);
        assert!(chosen(e.conn(), &["w1".into()]).is_err());
    }
}
