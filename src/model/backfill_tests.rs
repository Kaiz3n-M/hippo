use super::super::super::tests::Fake;
use super::super::tests::Dice;
use super::super::{date, run as run_hooks, runs, seen, undo as undo_one, waiting};
use super::*;
use crate::engine::source;
use crate::waiting as waiting_saves;
use serde_json::{Value, json};
use std::sync::Arc;

const NOW: i64 = 1_771_300_000; // 2026-02-17
type Told = Vec<(String, usize, Option<i64>, bool)>;

struct Home(PathBuf);

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Home {
    fn new(name: &str) -> Home {
        let d = std::env::temp_dir().join(format!("hippo-past-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Home(d)
    }

    fn path(&self, id: &str) -> PathBuf {
        self.0.join(format!("{id}.jsonl"))
    }

    /// Session `id`: what the user said, and when.
    fn says(&self, id: &str, said: &[(&str, &str)]) {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(self.path(id)).unwrap();
        for (day, text) in said {
            let at = format!("{day}T09:00:00.000Z");
            writeln!(f, "{}", json!({"type": "user", "timestamp": at, "message": {"content": text}}))
                .unwrap();
        }
    }

    fn ask(&self) -> Ask {
        let mut ids: Vec<String> = std::fs::read_dir(&self.0)
            .unwrap()
            .map(|f| f.unwrap().path().file_stem().unwrap().to_string_lossy().into_owned())
            .collect();
        ids.sort();
        let past = |id: String| Past {
            path: self.path(&id),
            id,
            cwd: "/x".into(),
            own: true,
            other: false,
            names: vec!["shop".into()],
        };
        Ask { sessions: ids.into_iter().map(past).collect(), since: None, limit: None, ignored: vec![] }
    }

    fn plan(&self, e: &Engine) -> Plan {
        plan(e, self.ask(), NOW).unwrap()
    }

    fn read(&self, e: &mut Engine, fake: &Arc<Fake>) -> (Done, Told) {
        let p = self.plan(e);
        go(e, fake, &p)
    }
}

fn go(e: &mut Engine, fake: &Arc<Fake>, p: &Plan) -> (Done, Told) {
    let mut told = Vec::new();
    let done = run(e, &cfg(fake), "shop", p, |s, _, n, r, over| told.push((s.id.clone(), r.saved, n, over)));
    (done.unwrap(), told)
}

fn cfg(fake: &Arc<Fake>) -> Config {
    Config::with_provider(fake.clone(), &[Stage::Capture], None)
}

fn engine() -> Engine {
    let mut e = Engine::in_memory(None).unwrap();
    e.params.clock = Some(NOW);
    e.project = Some("shop".into());
    e
}

fn ids(p: &Plan) -> Vec<&str> {
    p.sessions.iter().map(|s| s.id.as_str()).collect()
}

fn texts(e: &mut Engine) -> Vec<String> {
    e.list("shop", 50, None).unwrap().into_iter().map(|m| m.text).collect()
}

/// The id of the stored memory shown that holds `word`.
fn shown(p: &str, word: &str) -> Option<i64> {
    let l = p.lines().find(|l| l.starts_with("<memory") && l.contains(word))?;
    l.split('"').nth(1)?.parse().ok()
}

/// A model that takes each "the till listens on N" as a fact, in place of the
/// stored memory about it.
fn till() -> Arc<Fake> {
    Fake::new(|p| {
        let said = p.split("<session").nth(1).unwrap().split("</session>").next().unwrap().to_string();
        let facts: Vec<Value> = said
            .lines()
            .filter(|l| l.contains("till listens on "))
            .map(|l| {
                let port: String =
                    l.split("listens on ").nth(1).unwrap().chars().take_while(char::is_ascii_digit).collect();
                let n: i64 = l.split('"').nth(1).unwrap().parse().unwrap();
                json!({"n": n, "quote": format!("till listens on {port}"), "text": format!("The till listens on port {port}."),
                       "about": "project", "kind": "fact", "replaces": shown(p, "till listens")})
            })
            .collect();
        Ok(json!({"facts": facts}).to_string())
    })
}

#[test]
fn the_newest_are_read_the_oldest_first_and_dated_as_said() {
    let h = Home::new("order");
    for (id, day, port) in [
        ("c", "2026-02-10", 8003),
        ("a", "2026-01-10", 8001),
        ("b", "2026-01-20", 8002),
        ("z", "2025-11-01", 7000),
    ] {
        h.says(id, &[(day, &format!("fix the export, the till listens on {port} as you know"))]);
    }
    h.says("short", &[("2026-02-01", "go on")]);
    h.says("now", &[("2026-02-17", "the till listens on 9999 while I look at the export")]);
    let mut e = engine();
    e.params.clock = Some(NOW);
    let fake = till();
    let p =
        plan(&e, Ask { limit: Some(3), ..h.ask() }, pause::seconds("2026-02-17T09:05:00Z").unwrap() as i64)
            .unwrap();
    assert_eq!((ids(&p), p.others, p.calls()), (vec!["a", "b", "c"], 1, 3), "one goes on, one says nothing");
    assert!(
        p.cost(true).contains("about 3 calls to the model; 24,000 to 108,000 tokens in all, $0.006 to $0.042 at Haiku's list price, the upper figure worked out from the tokens (about 8,000 to 36,000 tokens, $0.002 to $0.014 a call)")
    );
    assert!(fake.prompts.lock().unwrap().is_empty() && !used(e.conn()).unwrap(), "planning changes nothing");
    let (done, told) = go(&mut e, &fake, &p);
    assert_eq!((done.read, done.left, done.report.saved, done.report.replaced), (3, 0, 3, 2));
    assert_eq!(
        told.iter().map(|t| (t.0.as_str(), t.2)).collect::<Vec<_>>(),
        [("a", Some(1)), ("b", Some(2)), ("c", Some(3))]
    );
    let live = e.list("shop", 9, None).unwrap();
    assert_eq!(live.len(), 1);
    assert_eq!(
        (live[0].text.as_str(), date(live[0].created_at).as_str()),
        ("The till listens on port 8003.", "2026-02-10")
    );
    // Then those before them: older than what is stored, so its history.
    let p = plan(&e, Ask { since: when("2026-01-01"), ..h.ask() }, NOW).unwrap();
    assert!(p.sessions.is_empty(), "{:?}", ids(&p));
    let (done, _) = h.read(&mut e, &fake);
    assert_eq!((done.report.saved, done.report.former, done.report.replaced), (1, 1, 0));
    assert!(fake.prompts.lock().unwrap().last().unwrap().contains("This session is older than"));
    assert_eq!(texts(&mut e), ["The till listens on port 8003."]);
    let s = crate::history::Store::read(&e).unwrap();
    let line: Vec<&str> = s.lines(&[live[0].id])[0].iter().map(|r| r.memory.text.as_str()).collect();
    assert_eq!(line, [7000, 8001, 8002, 8003].map(|p| format!("The till listens on port {p}.")));
    // It is known since today, whatever day it was said.
    let row = &s.rows[&live[0].id];
    assert!(!s.held(row, NOW) && s.held(row, NOW + 1));
    assert!(s.rows.values().filter(|r| r.by.is_some()).all(|r| !s.held(r, NOW + 1)));
    assert!(h.plan(&e).sessions.is_empty(), "never twice");
}

fn when(day: &str) -> Option<i64> {
    crate::when::parse_day(day)
}

#[test]
fn what_is_known_or_was_replaced_since_does_not_come_back() {
    let h = Home::new("known");
    h.says("a", &[("2026-01-10", "fix the export, the till listens on 8001 as you know")]);
    h.says("b", &[("2026-01-12", "look at the import, the till listens on 8002 as you know")]);
    let mut e = engine();
    let mut old = 0;
    for (day, port) in [("2026-01-15", 8001), ("2026-01-20", 8002)] {
        let id =
            e.remember("shop", &format!("The till listens on port {port}."), None, &[], None).unwrap().id;
        e.set_created_at("shop", id, pause::seconds(&format!("{day}T09:00:00Z")).unwrap() as i64).unwrap();
        if old > 0 {
            e.supersede("shop", old, id).unwrap();
        }
        old = id;
    }
    let (done, _) = h.read(&mut e, &till());
    assert_eq!((done.read, done.report.saved, done.report.refused), (2, 0, 2));
    assert_eq!(texts(&mut e), ["The till listens on port 8002."]);
}

/// A memory under a key stays the current one, with the older fact behind it.
#[test]
fn an_older_fact_goes_behind_a_memory_with_a_key() {
    let h = Home::new("key");
    h.says("a", &[("2026-01-10", "fix the export, the till listens on 8001 as you know")]);
    let mut e = engine();
    e.source = crate::engine::source::CLI;
    let id = e.remember("shop", "The till listens on port 9000.", Some("till-port"), &[], None).unwrap().id;
    let (done, _) = h.read(&mut e, &till());
    assert_eq!((done.report.saved, done.report.former), (1, 1));
    let live = e.list("shop", 9, None).unwrap();
    assert_eq!((live.len(), live[0].id, live[0].key.as_deref()), (1, id, Some("till-port")));
    assert_eq!(undo(&mut e, NOW).unwrap().map(|u| (u.0, u.1)), Some((1, 1)));
    assert_eq!(texts(&mut e), ["The till listens on port 9000."]);
    assert_eq!(undo(&mut e, NOW).unwrap().map(|u| (u.0, u.1)), None);
    assert!(h.plan(&e).sessions.is_empty(), "nor is it read again after that");
}

#[test]
fn a_limit_stops_it_and_it_goes_on_there() {
    let h = Home::new("limit");
    for (id, day, port) in [("a", "2026-01-10", 8001), ("b", "2026-01-20", 8002), ("c", "2026-02-10", 8003)] {
        h.says(id, &[(day, &format!("fix the export, the till listens on {port} as you know"))]);
    }
    let mut e = engine();
    let good = till();
    let calls = std::sync::atomic::AtomicUsize::new(0);
    let ok = good.clone();
    let stops = Fake::new(move |p| {
        if calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 1 {
            return Err(Limited(Some(NOW + 600)).into());
        }
        (ok.answer)(p)
    });
    let (done, _) = h.read(&mut e, &stops);
    assert_eq!((done.read, done.left, done.report.failed), (1, 2, 0));
    assert!(done.stopped.unwrap().starts_with("the usage limit is reached"));
    assert_eq!(left(e.conn()).unwrap(), 2);
    // No background run goes on with it, though they know nothing of it.
    super::super::go_on(e.conn()).unwrap();
    assert!(waiting(e.conn(), NOW).unwrap().is_empty());
    assert_eq!(run_hooks(&mut e, &cfg(&good), None, NOW).unwrap(), Report::default());
    // A newer one came meanwhile: first the rest of these.
    h.says("d", &[("2026-02-11", "look at the import, the till listens on 8004 as you know")]);
    let was = stamp(e.conn()).unwrap();
    let p = h.plan(&e);
    assert_eq!((ids(&p), p.again, p.others), (vec!["b", "c"], true, 1));
    let (done, _) = go(&mut e, &good, &p);
    assert_ne!(stamp(e.conn()).unwrap(), was);
    assert_eq!((done.read, done.left, left(e.conn()).unwrap()), (2, 0, 0));
    assert_eq!(texts(&mut e), ["The till listens on port 8003."]);
    assert_eq!(
        undo(&mut e, NOW).unwrap().map(|u| (u.0, u.1)),
        Some((3, 3)),
        "one batch, though it was stopped"
    );
    assert!(texts(&mut e).is_empty());
    let q = "SELECT count(*) FROM memories";
    assert_eq!(e.conn().query_row(q, [], |r| r.get::<_, i64>(0)).unwrap(), 0);
}

/// Cut off between two pieces of a session: what was read is not read again,
/// and the session stays one reading.
#[test]
fn a_session_cut_off_in_the_middle_goes_on_in_the_same_reading() {
    let h = Home::new("middle");
    let long = "the till has a long story and here is some of it. ".repeat(48);
    let said: Vec<(&str, String)> =
        (0..12).map(|i| ("2026-01-10", format!("{long} the till listens on {}", 8000 + i))).collect();
    h.says("a", &said.iter().map(|(d, t)| (*d, t.as_str())).collect::<Vec<_>>());
    let mut e = engine();
    let p = h.plan(&e);
    let calls = p.calls();
    assert!(calls > 1);
    let first = std::sync::atomic::AtomicBool::new(true);
    let good = till();
    let ok = good.clone();
    let dies = Fake::new(move |p| {
        if first.swap(false, std::sync::atomic::Ordering::Relaxed) {
            (ok.answer)(p)
        } else {
            Err(anyhow::anyhow!("gone"))
        }
    });
    let (done, told) = go(&mut e, &dies, &p);
    assert_eq!((done.read, done.left, done.report.failed, told[0].2), (0, 1, 1, Some(1)));
    let p = h.plan(&e);
    assert_eq!(p.calls(), calls - 1);
    let (done, told) = go(&mut e, &good, &p);
    assert_eq!((done.read, done.report.calls, told[0].2), (1, calls - 1, Some(1)));
    let sent = good.prompts.lock().unwrap().clone();
    assert!(sent.iter().all(|p| !p.split("<session").nth(1).unwrap().contains("listens on 8000")));
    assert_eq!(runs(&e, 9).unwrap().len(), 1);
    assert_eq!(undo_one(&mut e, Some(1), NOW).unwrap().map(|x| x.0), Some(1));
    assert!(texts(&mut e).is_empty());
}

#[test]
fn undoing_one_session_leaves_the_line_of_the_others_whole() {
    let h = Home::new("one");
    for (id, day, port) in [("a", "2026-01-10", 8001), ("b", "2026-01-20", 8002), ("c", "2026-02-10", 8003)] {
        h.says(id, &[(day, &format!("fix the export, the till listens on {port} as you know"))]);
    }
    let mut e = engine();
    h.read(&mut e, &till());
    assert_eq!(undo_one(&mut e, Some(2), NOW).unwrap().map(|u| (u.0, u.1)), Some((2, 1)));
    assert_eq!(texts(&mut e), ["The till listens on port 8003."], "the first is not current again");
    assert_eq!(undo_one(&mut e, Some(3), NOW).unwrap().map(|u| (u.0, u.1)), Some((3, 1)));
    assert_eq!(texts(&mut e), ["The till listens on port 8001."], "but now it is");
    // An older batch, behind this memory, outlives it.
    h.says("0", &[("2025-12-10", "fix the export, the till listens on 8000 as you know")]);
    let (done, _) = h.read(&mut e, &till());
    assert_eq!(done.report.former, 1);
    assert_eq!(undo_one(&mut e, Some(1), NOW).unwrap().map(|u| (u.0, u.1)), Some((1, 1)));
    assert_eq!(texts(&mut e), ["The till listens on port 8000."]);
}

#[test]
fn what_capture_has_read_is_not_read_again() {
    let h = Home::new("hooks");
    let said = |p: u32| format!("fix the export, the till listens on {p} as you know");
    // It was on from the second message on.
    h.says("a", &[("2026-01-10", &said(8001))]);
    let mut e = engine();
    seen(e.conn(), "a", &h.path("a").to_string_lossy(), "shop", NOW - 9000).unwrap();
    h.says("a", &[("2026-01-11", &said(8002))]);
    let fake = till();
    assert_eq!(run_hooks(&mut e, &cfg(&fake), None, NOW).unwrap().calls, 1);
    // Seen by a hippo that did not note where it began.
    h.says("b", &[("2026-01-10", &said(8005))]);
    seen(e.conn(), "b", &h.path("b").to_string_lossy(), "shop", NOW).unwrap();
    e.conn().execute("DELETE FROM capture_before WHERE session = 'b'", []).unwrap();
    // Forked from the first, with a copy of it.
    h.says("c", &[("2026-01-10", &said(8001)), ("2026-01-11", &said(8002)), ("2026-01-12", &said(8003))]);
    let p = h.plan(&e);
    assert_eq!((ids(&p), p.calls()), (vec!["a", "c"], 2));
    fake.prompts.lock().unwrap().clear();
    let (done, _) = go(&mut e, &fake, &p);
    assert_eq!((done.read, done.report.calls), (2, 2));
    let sent = fake.prompts.lock().unwrap().clone();
    let session = |i: usize| sent[i].split("<session").nth(1).unwrap().to_string();
    assert!(session(0).contains("8001") && !session(0).contains("8002"), "{}", session(0));
    assert!(session(1).contains("8003") && !session(1).contains("8001") && !session(1).contains("8002"));
    assert_eq!(texts(&mut e).len(), 1);
    assert!(texts(&mut e)[0].starts_with("The till listens on port 8003."));
    // More is said in one that was read: only that is new.
    h.says("c", &[("2026-01-20", &said(8004))]);
    let p = h.plan(&e);
    assert_eq!((ids(&p), p.calls()), (vec!["c"], 1));
}

// What is paused is known to the whole process: see tests/capture_past.rs.
#[test]
fn private_and_listed_words_stay_out() {
    let h = Home::new("private");
    let private = "fix the export please <private>the till listens on 8001</private> as we said before";
    h.says(
        "a",
        &[
            ("2026-01-10", private),
            ("2026-01-14", "and look at the kiosk, the till listens on 8003 there"),
            ("2026-01-15", "the lamp is green now, so we go on with the import of the week"),
        ],
    );
    let mut e = engine();
    crate::never::add(e.conn(), None, "8003").unwrap();
    let fake = till();
    let (done, _) = h.read(&mut e, &fake);
    assert_eq!((done.read, done.report.saved), (1, 0));
    let p = fake.prompts.lock().unwrap()[0].clone();
    assert!(p.contains("lamp is green") && !["8001", "8003", "kiosk"].iter().any(|w| p.contains(w)), "{p}");
    assert!(texts(&mut e).is_empty());
}

#[test]
fn a_past_fact_about_another_customer_or_region_is_not_taken_for_known() {
    let e = Engine::in_memory(None).unwrap();
    let m = |text: &str| Memory { id: 1, text: text.into(), key: None, tags: vec![], created_at: 0 };
    for (held, past) in [
        ("The EU cluster is deployed on Mondays", "The US cluster is deployed on Mondays"),
        ("Acme pays the invoices monthly by card", "Globex pays the invoices monthly by card"),
        ("Events flow from the shop into the ledger", "Events flow from the ledger into the shop"),
        ("Scale the build workers up at noon", "Scale the build workers down at noon"),
    ] {
        assert!(!says(&e, &m(held), past), "{past} / {held}");
        assert!(says(&e, &m(held), &format!("{held}.")), "{held}");
    }
}

/// A model that never says which memory a fact is about, and `says` when it
/// is asked about the pairs.
fn forgetful(says: &'static str) -> Arc<Fake> {
    let reads = till();
    Fake::new(move |p| {
        if p.contains("<session") {
            return Ok((reads.answer)(p)?.replace("\"replaces\":", "\"x\":"));
        }
        let n = p.matches("<earlier").count();
        let all: Vec<Value> = (1..=n).map(|n| json!({"n": n, "overtaken": says})).collect();
        Ok(json!({"pairs": all}).to_string())
    })
}

/// The older fact, a newer note about it in other words and under a key.
fn beside_a_key(name: &str, fake: &Arc<Fake>) -> (Engine, i64, Report) {
    let h = Home::new(name);
    h.says("a", &[("2026-01-10", "fix the export, the till listens on 8001 as you know")]);
    let mut e = engine();
    let new = "For the cash desk, reach the till on port 9000: a proxy listens in front of it.";
    let id = e.remember("shop", new, Some("till-port"), &[], None).unwrap().id;
    let p = h.plan(&e);
    assert_eq!((p.calls(), p.more()), (1, 1));
    assert!(
        p.cost(true).contains(
            "about 1 call to the model and at most 1 short one more, to compare with newer memories; \
             8,000 to 43,000 tokens in all, $0.002 to $0.016 at"
        ),
        "{}",
        p.cost(true)
    );
    let (done, _) = go(&mut e, fake, &p);
    (e, id, done.report)
}

#[test]
fn an_old_value_the_model_named_no_memory_for_goes_behind_the_newer_one() {
    for (name, says, live) in
        [("yes", "yes", 1), ("unclear", "unclear", 1), ("odd", "perhaps", 1), ("no", "no", 2)]
    {
        let fake = forgetful(says);
        let (mut e, id, r) = beside_a_key(name, &fake);
        assert_eq!((r.calls, r.saved, r.former), (2, 1, 2 - live), "{says}");
        let asked = fake.prompts.lock().unwrap()[1].clone();
        assert!(
            asked.contains("8001") && asked.contains("9000") && !asked.contains("fix the export"),
            "{asked}"
        );
        assert_eq!(texts(&mut e).len(), live, "{says}");
        assert_eq!(runs(&e, 1).unwrap()[0].calls, 2);
        let q =
            "SELECT key, superseded_by, date(created_at, 'unixepoch') FROM memories WHERE text LIKE '%8001%'";
        let row = |r: &rusqlite::Row| Ok((r.get(0)?, r.get(1)?, r.get(2)?));
        let old: (Option<String>, Option<i64>, String) = e.conn().query_row(q, [], row).unwrap();
        // Dated as it was said, and with the key of what came after it.
        let want = if live == 1 { (Some("till-port".into()), Some(id)) } else { (None, None) };
        assert_eq!(old, (want.0, want.1, "2026-01-10".into()), "{says}");
        assert_eq!(undo(&mut e, NOW).unwrap().map(|u| (u.0, u.1)), Some((1, 1)));
        assert!(texts(&mut e)[0].contains("9000"));
    }
}

/// One word in common is enough to ask, where no encoder can tell more.
#[test]
fn without_an_encoder_a_note_in_quite_other_words_is_asked_about() {
    let h = Home::new("word");
    h.says("a", &[("2026-01-10", "fix the export, the till listens on 8001 as you know")]);
    let mut e = engine();
    e.remember("shop", "Cash desk: use 9000 for the till, behind a proxy.", None, &[], None).unwrap();
    let (done, _) = h.read(&mut e, &forgetful("yes"));
    assert_eq!((done.report.calls, done.report.former), (2, 1));
}

#[test]
fn a_note_that_tells_of_the_change_does_not_say_the_old_value() {
    let e = engine();
    let m = |t: &str| Memory::of_text(t);
    let moved = m("The till queue moved from Rabbit to Kafka");
    assert!(!says(&e, &moved, "The till queue is Rabbit"));
    assert!(says(&e, &moved, "The till queue moved to Kafka"));
    assert!(says(&e, &m("The till queue is Kafka"), "The till queue is Kafka."));
}

/// The same words but for the value: no question is needed.
#[test]
fn one_value_that_differs_is_decided_here() {
    let h = Home::new("rule");
    h.says("a", &[("2026-01-10", "fix the export, the till listens on 8001 as you know")]);
    let mut e = engine();
    e.remember("shop", "The till listens on port 9000.", Some("till-port"), &[], None).unwrap();
    let fake = forgetful("no");
    let (done, _) = h.read(&mut e, &fake);
    assert_eq!((done.report.calls, done.report.saved, done.report.former), (1, 1, 1));
    assert_eq!(texts(&mut e), ["The till listens on port 9000."]);
}

#[test]
fn a_question_that_fails_leaves_the_session_for_the_next_time() {
    let ok = forgetful("yes");
    let good = ok.clone();
    let fails = Fake::new(
        move |p| {
            if p.contains("<session") { (ok.answer)(p) } else { Err(anyhow::anyhow!("gone")) }
        },
    );
    let h = Home::new("fails");
    h.says("a", &[("2026-01-10", "fix the export, the till listens on 8001 as you know")]);
    let mut e = engine();
    e.remember("shop", "Reach the till on port 9000, where a proxy listens.", None, &[], None).unwrap();
    let (done, _) = h.read(&mut e, &fails);
    assert_eq!((done.left, done.report.failed, done.report.saved), (1, 1, 0));
    let (done, _) = h.read(&mut e, &good);
    assert_eq!((done.left, done.report.former), (0, 1));
}

#[test]
fn with_no_newer_memory_there_is_no_second_call() {
    let h = Home::new("plain");
    h.says("a", &[("2026-01-10", "fix the export, the till listens on 8001 as you know")]);
    let mut e = engine();
    let id = e
        .remember("shop", "Reach the till on port 7000, where a proxy listens.", None, &[], None)
        .unwrap()
        .id;
    e.set_created_at("shop", id, when("2025-12-01").unwrap() * 86_400).unwrap();
    let p = h.plan(&e);
    assert_eq!(p.more(), 0);
    let (done, _) = go(&mut e, &forgetful("yes"), &p);
    assert_eq!((done.report.calls, done.report.former), (1, 0));
}

/// The same said in other words, which only the encoder can tell.
#[test]
#[ignore = "needs a model: HIPPO_TEST_MODELS"]
fn with_an_encoder_what_is_known_in_other_words_is_not_saved_again() {
    let h = Home::new("meaning");
    h.says("a", &[("2026-01-10", "fix the export, the till listens on 8001 as you know")]);
    let read = |e: &mut Engine| {
        e.params.clock = Some(NOW);
        e.remember("shop", "Port 8001 is what the till is listening on.", None, &[], None).unwrap();
        h.read(e, &forgetful("no")).0.report
    };
    let r = read(&mut Engine::in_memory(meaning()).unwrap());
    assert_eq!((r.saved, r.refused, r.calls), (0, 1, 1));
}

/// What the user says yes to is saved, though something as good as the same
/// came meanwhile, which `capture` would have left at that.
#[test]
#[ignore = "needs a model: HIPPO_TEST_MODELS"]
fn with_an_encoder_an_accepted_fact_is_saved_however_like_another() {
    let h = Home::new("accept");
    h.says("a", &[("2026-01-10", "fix the export, the till listens on 8001 as you know")]);
    let mut e = Engine::in_memory(meaning()).unwrap();
    (e.params.clock, e.project) = (Some(NOW), Some("shop".into()));
    crate::waiting::turn(e.conn(), true).unwrap();
    let (done, _) = h.read(&mut e, &forgetful("no"));
    assert_eq!((done.report.saved, done.report.waiting), (0, 1));
    let like = "Our shop till listens on port 8001 there.";
    let near = e.closeness("The till listens on port 8001.", &[like.to_string()])[0];
    assert!(near > 0.8, "{near}");
    e.remember("shop", like, None, &[], None).unwrap();
    let w = crate::waiting::all(e.conn()).unwrap()[0].id;
    let id = crate::waiting::accept(&mut e, w).unwrap().id;
    assert!(e.get(id).unwrap().text.starts_with("The till listens on port 8001"));
    assert_eq!(texts(&mut e).len(), 2);
    assert_eq!(crate::waiting::count(e.conn()), 0);
}

/// The default model, for the tests that need what notes mean: HIPPO_TEST_MODELS
/// is a folder of models as `~/.hippo/models` is.
fn meaning() -> Option<Arc<dyn crate::embed::Embedder>> {
    let dir = std::env::var_os("HIPPO_TEST_MODELS").expect("HIPPO_TEST_MODELS");
    let name = crate::embed::DEFAULT_MODEL;
    assert!(crate::embed::is_available(name, Path::new(&dir)), "never downloaded by a test");
    Some(Arc::new(crate::embed::Model2Vec::load(name, Path::new(&dir)).unwrap()))
}

/// Not a test: what the rules say of each pair of notes in HIPPO_PAIRS_IN
/// (`{"pairs": [{id, old, old_ns, new, new_ns}]}`), one JSON line each.
#[test]
#[ignore = "a measurement: see eval/past"]
fn pairs_as_the_rules_see_them() {
    let read = std::env::var("HIPPO_PAIRS_IN").expect("HIPPO_PAIRS_IN");
    let d: Value = serde_json::from_str(&std::fs::read_to_string(read).unwrap()).unwrap();
    let model = meaning();
    for p in d["pairs"].as_array().unwrap() {
        let s = |k: &str| p[k].as_str().unwrap().to_string();
        let mut e = Engine::in_memory(model.clone()).unwrap();
        let id = e.remember(&s("new_ns"), &s("new"), None, &[], None).unwrap().id;
        let m = e.get(id).unwrap();
        let f = Fact {
            text: s("old"),
            quote: String::new(),
            theirs: true,
            global: false,
            replaces: None,
            was: None,
            before: None,
            at: m.created_at - 86_400,
        };
        let scope = [s("old_ns"), s("new_ns"), mcp::GLOBAL.to_string()];
        let close = e.closeness(&f.text, std::slice::from_ref(&m.text))[0];
        let row = json!({"id": p["id"], "close": close, "alike": past::alike(&f.text, &m.text),
            "beside": past::beside(&f.text, &m.text), "same": says(&e, &m, &f.text),
            "rule": overtaken(&e, &scope, &f, &m, Some(close)), "rule_words": overtaken(&e, &scope, &f, &m, None)});
        println!("{row}");
    }
}

/// The user's own memories, as they are.
fn own(e: &Engine) -> Vec<String> {
    let q = "SELECT id, text, key, superseded_by, created_at, tags FROM memories WHERE source = 'cli' ORDER BY id";
    let mut q = e.conn().prepare(q).unwrap();
    let row = |r: &rusqlite::Row| {
        let (id, text, key): (i64, String, Option<String>) = (r.get(0)?, r.get(1)?, r.get(2)?);
        let (by, at, tags): (Option<i64>, i64, String) = (r.get(3)?, r.get(4)?, r.get(5)?);
        Ok(format!("{id} {text} {key:?} {by:?} {at} {tags}"))
    };
    q.query_map([], row).unwrap().map(Result::unwrap).collect()
}

/// Sessions read as they end and by `capture past`, with limits, failed calls,
/// `review` on and off and notes saved in between; then all of it undone, in
/// any order.
#[test]
fn whatever_was_read_and_undone_the_users_notes_are_as_before() {
    let mut kinds = [0; 4];
    for seed in 1..=120_u64 {
        let mut d = Dice(0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(seed));
        let h = Home::new(&format!("any{seed}"));
        let mut e = engine();
        e.source = source::CLI;
        let day = |d: &mut Dice| format!("2026-01-{:02}", 1 + d.below(28));
        let mut port = 8000;
        // Each as it was when the user saved it.
        let mut before: Vec<String> = Vec::new();
        let mut note = |e: &mut Engine, d: &mut Dice| {
            port += 1;
            let text = [format!("The till listens on port {port}."), format!("Lamp {port} is green.")]
                [d.below(2)]
            .clone();
            let key = (d.below(3) == 0).then(|| format!("k{port}"));
            let o = e.remember("shop", &text, key.as_deref(), &[], None).unwrap();
            e.set_created_at("shop", o.id, when(&day(d)).unwrap()).unwrap();
            before.extend(own(e).pop());
        };
        for _ in 0..1 + d.below(3) {
            note(&mut e, &mut d);
        }
        let dice = std::sync::Mutex::new(Dice(d.0));
        let fake = Fake::new(move |p| {
            let mut d = dice.lock().unwrap();
            match d.below(12) {
                0 => return Err(Limited(Some(NOW + 600)).into()),
                1 => return Err(anyhow::anyhow!("gone")),
                _ => {}
            }
            if !p.contains("<session") {
                let n = p.matches("<earlier").count();
                let say = |n| json!({"n": n, "overtaken": (["yes", "no", "unclear"][d.below(3)])});
                return Ok(json!({"pairs": (1..=n).map(say).collect::<Vec<_>>()}).to_string());
            }
            let said = p.split("<session").nth(1).unwrap().split("</session>").next().unwrap();
            let there: Vec<i64> = p
                .lines()
                .filter(|l| l.starts_with("<memory"))
                .filter_map(|l| l.split('"').nth(1)?.parse().ok())
                .collect();
            let mut facts = Vec::new();
            for l in said.lines().filter(|l| l.contains("till listens on ")) {
                let port: String =
                    l.split("listens on ").nth(1).unwrap().chars().take_while(char::is_ascii_digit).collect();
                let n: i64 = l.split('"').nth(1).unwrap().parse().unwrap();
                let old = if d.below(3) > 0 { d.of(&there) } else { None };
                facts.push(json!({"n": n, "quote": format!("till listens on {port}"), "replaces": old,
                                  "text": format!("The till listens on port {port}."), "about": "project", "kind": "fact"}));
            }
            Ok(json!({"facts": facts}).to_string())
        });
        let mut said = 0;
        for step in 0..3 + d.below(6) {
            match d.below(8) {
                0 => waiting_saves::turn(e.conn(), !waiting_saves::on(e.conn())).unwrap(),
                1 => note(&mut e, &mut d),
                2 | 3 => {
                    for w in waiting_saves::all(e.conn()).unwrap() {
                        if d.below(2) == 0 {
                            waiting_saves::accept(&mut e, w.id).unwrap();
                        }
                    }
                }
                k => {
                    for i in 0..1 + d.below(3) {
                        said += 1;
                        let (id, at) = (format!("s{step}x{i}"), day(&mut d));
                        let text = format!(
                            "fix the export, the till listens on {} as you know",
                            7000 + d.below(6) * 100 + said
                        );
                        if k > 5 {
                            seen(e.conn(), &id, &h.path(&id).to_string_lossy(), "shop", NOW - 9000).unwrap();
                        }
                        h.says(&id, &[(&at, &text)]);
                    }
                    e.source = source::SESSION;
                    if k > 5 {
                        run_hooks(&mut e, &cfg(&fake), None, NOW).unwrap();
                    } else {
                        let ask = Ask { limit: (d.below(2) == 0).then(|| 1 + d.below(3)), ..h.ask() };
                        let p = plan(&e, ask, NOW).unwrap();
                        let r = run(&mut e, &cfg(&fake), "shop", &p, |_, _, _, _, _| {}).unwrap().report;
                        kinds[0] += r.former;
                        kinds[1] += r.replaced;
                        kinds[2] += usize::from(r.failed > 0);
                    }
                    e.source = source::CLI;
                }
            }
        }
        loop {
            let there: Vec<i64> = runs(&e, 99).unwrap().iter().filter(|r| !r.undone).map(|r| r.id).collect();
            let Some(id) = d.of(&there) else { break };
            kinds[3] += 1;
            let done = if d.below(4) == 0 { undo(&mut e, NOW).unwrap().is_some() } else { false };
            if !done && undo_one(&mut e, Some(id), NOW).unwrap().is_none() {
                e.conn().execute("UPDATE capture_runs SET undone = 1 WHERE id = ?1", [id]).unwrap();
            }
            assert_eq!(own(&e).len(), before.len(), "seed {seed}");
        }
        assert_eq!(own(&e), before, "seed {seed}");
        let q = "SELECT (SELECT count(*) FROM memories WHERE source != 'cli') + (SELECT count(*) FROM waiting_saves)";
        waiting_saves::turn(e.conn(), true).unwrap();
        assert_eq!(e.conn().query_row(q, [], |r| r.get::<_, i64>(0)).unwrap(), 0, "seed {seed}");
    }
    assert!(kinds.iter().all(|k| *k > 20), "{kinds:?}");
}
