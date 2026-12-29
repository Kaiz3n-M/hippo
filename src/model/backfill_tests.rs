use super::super::super::tests::Fake;
use super::super::{date, run as run_hooks, runs, seen, undo as undo_one, waiting};
use super::*;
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
            names: vec!["shop".into()],
        };
        Ask { sessions: ids.into_iter().map(past).collect(), since: None, limit: None }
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
        p.cost(true).contains("about 3 calls to the model, 50,000 to 78,000 tokens in all, $0.02 to $0.03")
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
    assert_eq!(undo(&mut e, NOW).unwrap(), Some((1, 1)));
    assert_eq!(texts(&mut e), ["The till listens on port 9000."]);
    assert_eq!(undo(&mut e, NOW).unwrap(), None);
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
    assert_eq!(undo(&mut e, NOW).unwrap(), Some((3, 3)), "one batch, though it was stopped");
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
    assert_eq!(undo_one(&mut e, Some(2), NOW).unwrap(), Some((2, 1)));
    assert_eq!(texts(&mut e), ["The till listens on port 8003."], "the first is not current again");
    assert_eq!(undo_one(&mut e, Some(3), NOW).unwrap(), Some((3, 1)));
    assert_eq!(texts(&mut e), ["The till listens on port 8001."], "but now it is");
    // An older batch, behind this memory, outlives it.
    h.says("0", &[("2025-12-10", "fix the export, the till listens on 8000 as you know")]);
    let (done, _) = h.read(&mut e, &till());
    assert_eq!(done.report.former, 1);
    assert_eq!(undo_one(&mut e, Some(1), NOW).unwrap(), Some((1, 1)));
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
        &[("2026-01-10", private), ("2026-01-14", "and look at the kiosk, the till listens on 8003 there")],
    );
    let mut e = engine();
    crate::never::add(e.conn(), None, "8003").unwrap();
    let fake = till();
    let (done, _) = h.read(&mut e, &fake);
    assert_eq!((done.read, done.report.saved), (1, 0));
    let p = fake.prompts.lock().unwrap()[0].clone();
    assert!(p.contains("look at the kiosk") && !p.contains("8001"), "{p}");
    assert!(texts(&mut e).is_empty());
}
