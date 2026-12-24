//! Mistakes that a session put right: a command that failed and the other one
//! that worked, an edit that the user sent back. The stop hook asks about
//! them, since agents seldom save such a fix by themselves, and a short
//! session is below the thresholds of `session::nudge`.
//!
//! Read from Claude Code's transcript each time; nothing of it is stored.

use crate::{guard, routine, secrets, session};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Clone, Debug, PartialEq)]
pub enum Slip {
    /// A command failed, and soon after another of the same program worked.
    Command { wrong: String, right: String },
    /// The user's words after an edit, before the agent edited again.
    Edit { said: String },
}

/// What happened, in order.
#[derive(Clone, Debug)]
enum Event {
    Said(String),
    Ran { call: String, cmd: String, ok: bool },
    Edited { call: String, file: String, new: String, undo: bool, ok: bool },
    Saved,
}

const TAIL: u64 = 4 << 20;
/// How many commands after the one that failed may bring the fix.
const SOON: usize = 6;
const CLIP: usize = 160;
/// Longer messages are new work, not a word on the last edit.
const MAX_SAID: usize = 400;
/// Words of somebody who says how it is done, and not what to do next.
#[rustfmt::skip]
const PRESCRIBES: &[&str] = &[
    " we ", " our ", " don't ", " do not ", " never ", " always ", " shouldn't ", " goes in ", " go in ", " goes through ", " go through ", " supposed to ", " here,", " around here ",
];

/// Faults that pass, or are only this machine's: nothing to learn from.
const PASSING: &[&str] = &[
    "already in use",
    "address in use",
    "could not resolve host",
    "econnreset",
    "etimedout",
    "eai_again",
    "connection timed out",
    "temporary failure",
    "network is unreachable",
];

fn result_text(content: &serde_json::Value) -> String {
    match content.as_str() {
        Some(t) => t.to_string(),
        None => {
            let texts = content.as_array().into_iter().flatten().filter_map(|c| c["text"].as_str());
            texts.collect::<Vec<_>>().join("\n")
        }
    }
}

/// `make test; echo "exit=$?"`: agents often ask for the exit code so, and the
/// call itself then never fails. `out` is in lower case.
fn echoed_failure(cmd: &str, out: &str) -> bool {
    let asks = cmd.contains("$?") || cmd.to_lowercase().contains("pipestatus");
    asks && out.lines().any(|l| {
        let l = l.trim();
        let code = l.rsplit([':', '=', ' ']).next().and_then(|n| n.parse::<u8>().ok());
        l.len() < 40 && l.contains("exit") && code.is_some_and(|c| c != 0)
    })
}

fn events(path: &Path, root: &mut String) -> Vec<Event> {
    let mut out: Vec<Event> = Vec::new();
    let mut replaced: Vec<(String, String)> = Vec::new();
    let Ok(mut f) = std::fs::File::open(path) else { return out };
    let start = f.metadata().map_or(0, |m| m.len().saturating_sub(TAIL));
    let mut buf = Vec::new();
    if f.seek(SeekFrom::Start(start)).is_err() || f.take(TAIL).read_to_end(&mut buf).is_err() {
        return out;
    }
    for line in String::from_utf8_lossy(&buf).lines().skip(usize::from(start > 0)) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        if v["isSidechain"] == true || v["isMeta"] == true {
            continue;
        }
        if root.is_empty() {
            *root = v["cwd"].as_str().unwrap_or_default().to_string();
        }
        let content = &v["message"]["content"];
        if v["type"] == "user"
            && !line.contains("\"tool_result\"")
            && let Some(said) = session::typed_text(content)
        {
            out.push(Event::Said(said));
        }
        for it in content.as_array().into_iter().flatten() {
            let s = |x: &serde_json::Value| x.as_str().unwrap_or_default().to_string();
            match it["type"].as_str() {
                Some("tool_use") if v["type"] == "assistant" => {
                    let name = s(&it["name"]);
                    if name.ends_with("remember") {
                        out.push(Event::Saved);
                    } else if name == "Bash" {
                        out.push(Event::Ran {
                            call: s(&it["id"]),
                            cmd: s(&it["input"]["command"]),
                            ok: true,
                        });
                    } else if name.contains("Edit") || name == "Write" {
                        let i = &it["input"];
                        let Some(guard::Call::Edit { path: file, new }) = guard::call(&name, i) else {
                            continue;
                        };
                        // Takes out what was there, or puts back what an edit replaced.
                        let old = s(&i["old_string"]);
                        let out_again = old.len() > new.len() && old.contains(new.trim());
                        let undo = out_again
                            || new.trim().is_empty()
                            || replaced.contains(&(file.clone(), new.clone()));
                        replaced.push((file.clone(), old));
                        out.push(Event::Edited { call: s(&it["id"]), file, new, undo, ok: true });
                    }
                }
                // A call hippo itself stopped is no new lesson, nor is a passing fault.
                Some("tool_result") if it["is_error"] == true => {
                    let id = s(&it["tool_use_id"]);
                    let said = it["content"].to_string();
                    let low = said.to_lowercase();
                    let ours = said.contains(guard::STOPPED) || PASSING.iter().any(|p| low.contains(p));
                    let is = |e: &Event| matches!(e, Event::Ran { call, .. } | Event::Edited { call, .. } if *call == id);
                    if ours {
                        out.retain(|e| !is(e));
                    } else if let Some(Event::Ran { ok, .. } | Event::Edited { ok, .. }) =
                        out.iter_mut().rfind(|e| is(e))
                    {
                        *ok = false;
                    }
                }
                Some("tool_result") => {
                    let id = s(&it["tool_use_id"]);
                    let said = result_text(&it["content"]);
                    let low = said.to_lowercase();
                    if let Some(Event::Ran { cmd, ok, .. }) =
                        out.iter_mut().rfind(|e| matches!(e, Event::Ran { call, .. } if *call == id))
                        && echoed_failure(cmd, &low)
                        && !PASSING.iter().any(|p| low.contains(p))
                    {
                        *ok = false;
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// What the session at `path` says of guard `g` for a memory `text`: the guard,
/// narrower if the text is only about a folder, or why it is too wide. The
/// session has the mistake in it, and mostly the right way too. None if it
/// stops nothing that was done there.
pub fn fits(path: &Path, g: &guard::Guard, text: &str) -> Result<Option<guard::Guard>, String> {
    let ev = events(path, &mut String::new());
    // First without what the note does not speak of, if the session bears it.
    if let Some(w) = g.wider(text)
        && let Ok(Some(w)) = judge_guard(&ev, &w, text)
    {
        return Ok(Some(w));
    }
    judge_guard(&ev, g, text)
}

/// The guard of a note `text`, from what the session at `path` did, for the
/// agent that gave none that fits: it seldom has the wrong call's words at
/// hand, and a wrong call that raised no error looks like any other.
pub fn derive(path: &Path, text: &str) -> Option<guard::Guard> {
    let mut root = String::new();
    let ev = events(path, &mut root);
    let low = format!(" {} ", text.to_lowercase());
    if !RULES.iter().any(|w| low.contains(w)) {
        return None;
    }
    let holds = |g: guard::Guard| judge_guard(&ev, &g, text).ok().flatten();
    // Two calls, of which the later has what the note asks for.
    for (i, e) in ev.iter().enumerate() {
        let Event::Ran { cmd: wrong, .. } = e else { continue };
        let mut said = String::new();
        for later in &ev[i..] {
            match later {
                Event::Said(s) => said = s.clone(),
                Event::Ran { cmd: right, ok: true, .. } => {
                    if let Some(g) = guard::from_pair(wrong, right, text, &said).and_then(holds) {
                        return Some(g);
                    }
                }
                _ => {}
            }
        }
    }
    // A file edited before the user's word on it and not since.
    let said = ev.iter().rposition(|e| matches!(e, Event::Said(_)))?;
    let edited = |ev: &[Event]| -> Vec<String> {
        let kept = ev.iter().filter_map(|e| match e {
            Event::Edited { file, undo: false, ok: true, .. } => Some(file.clone()),
            _ => None,
        });
        kept.collect()
    };
    let after = edited(&ev[said..]);
    let mut left = edited(&ev[..said]);
    left.retain(|f| !after.contains(f));
    left.dedup();
    let named = left.iter().filter_map(|f| {
        let f = f.strip_prefix(&root).unwrap_or(f).trim_start_matches('/');
        let name = f.rsplit('/').next()?;
        text.contains(f).then_some(f).or_else(|| (name.contains('.') && text.contains(name)).then_some(name))
    });
    let mut named: Vec<&str> = named.collect();
    named.dedup();
    let [file] = named[..] else { return None };
    guard::on_file(file).and_then(holds)
}

/// A note that says how something is done, or not done.
const RULES: &[&str] = &[
    " must ",
    " never ",
    " always ",
    " only ",
    " not ",
    "n't ",
    " without ",
    " instead ",
    " needs ",
    " need ",
    " has to ",
    " have to ",
    " rather than ",
];

/// What the session at `path` put right last, also if the agent is saving
/// something this moment, and whether its last edit is one after a word of
/// the user on the one before, in whatever words: enough to know what a memory
/// saved now is about, not to ask for one.
pub fn latest(path: &Path) -> (Option<Slip>, bool) {
    let mut root = String::new();
    let mut ev = events(path, &mut root);
    // This save itself, if it is written down already. After an earlier one
    // the mistake has its memory, and what is saved now is something else.
    if matches!(ev.last(), Some(Event::Saved)) {
        ev.pop();
    }
    (judge(&ev, &root).pop(), sent_back(&ev))
}

fn sent_back(ev: &[Event]) -> bool {
    let Some(i) = ev.iter().rposition(|e| matches!(e, Event::Said(_))) else { return false };
    let edits = |ev: &[Event]| ev.iter().any(|e| matches!(e, Event::Edited { ok: true, .. }));
    let before = ev[..i].iter().rposition(|e| matches!(e, Event::Said(_))).unwrap_or(0);
    let short =
        matches!(&ev[i], Event::Said(s) if s.chars().count() <= MAX_SAID && !s.trim_end().ends_with('?'));
    let saved = ev[i..].iter().any(|e| matches!(e, Event::Saved));
    short && !saved && edits(&ev[before..i]) && edits(&ev[i..])
}

fn judge_guard(ev: &[Event], g: &guard::Guard, text: &str) -> Result<Option<guard::Guard>, String> {
    let hits = |g: &guard::Guard| -> Vec<usize> {
        let stops = |e: &Event| match e {
            Event::Ran { cmd, .. } => g.stops(&guard::Call::Command(cmd.clone())),
            Event::Edited { file, new, .. } => {
                g.stops(&guard::Call::Edit { path: file.clone(), new: new.clone() })
            }
            _ => false,
        };
        ev.iter().enumerate().filter(|(_, e)| stops(e)).map(|(i, _)| i).collect()
    };
    let failed = |i: &usize| matches!(ev[*i], Event::Ran { ok: false, .. });
    let mut g = g.clone();
    let mut at = hits(&g);
    if at.is_empty()
        && let Some(e) = g.as_edit()
    {
        at = hits(&e);
        g = e;
    }
    // The mistake: the call that failed, or else the first one.
    let mistake = at.iter().find(|i| failed(i)).or(at.first()).map(|i| &ev[*i]);
    if let Some(Event::Ran { cmd, .. }) = mistake
        && let Some(n) = guard::narrowed(&g, text, cmd)
    {
        at = hits(&n);
        g = n;
    }
    let Some(&first) = at.first() else { return Ok(None) };
    let any_failed = at.iter().any(failed);
    // One that worked and would have been stopped. Where nothing failed, the
    // first was the mistake (`uv sync`, a file edited by hand): what counts
    // is another command after it, or an edit after the user spoke.
    let worked = at.iter().find_map(|&i| match (&ev[i], &ev[first]) {
        (Event::Ran { cmd, ok: true, .. }, Event::Ran { cmd: c, .. }) if any_failed || cmd != c => {
            Some(cmd.clone())
        }
        (Event::Edited { file, ok: true, undo: false, .. }, Event::Edited { .. })
            if ev[first..i].iter().any(|e| matches!(e, Event::Said(_))) =>
        {
            Some(format!("the edit of {}", file.rsplit(['/', '\\']).next().unwrap_or(file)))
        }
        _ => None,
    });
    // What the right calls have and the wrong one lacks is in the session.
    if worked.is_some()
        && g.unless.is_none()
        && let Some(Event::Ran { cmd: wrong, .. }) = mistake
        && let Some(Event::Ran { cmd: right, .. }) = at
            .iter()
            .rev()
            .map(|&i| &ev[i])
            .find(|e| matches!(e, Event::Ran { cmd, ok: true, .. } if cmd != wrong))
        && let Some(u) = guard::told_apart(wrong, right)
        && let Ok(n) = guard::parse(&format!("{g} unless {u}"))
        && let Ok(Some(n)) = judge_guard(ev, &n, text)
    {
        return Ok(Some(n));
    }
    match worked {
        Some(w) => {
            let w: String = secrets::redact(&w).0.chars().take(CLIP).collect();
            Err(format!(
                "it would also stop `{w}`, which was right in this session; after \"unless\" goes text that only right calls have"
            ))
        }
        None => Ok(Some(g)),
    }
}

/// The slips of a session that nothing was saved after, oldest first.
pub fn read(path: &Path) -> Vec<Slip> {
    let mut root = String::new();
    let ev = events(path, &mut root);
    judge(&ev, &root)
}

/// One word differs by a letter or two: `cargo clipy`, a file's wrong name.
fn mistyped(a: &str, b: &str) -> bool {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.split_whitespace().collect(), b.split_whitespace().collect());
    let mut other = a.iter().zip(&b).filter(|(x, y)| x != y);
    let (Some((x, y)), None) = (other.next(), other.next()) else { return false };
    a.len() == b.len() && x.len().min(y.len()) > 3 && distance(x, y) <= 2
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.iter().enumerate() {
            let best = (diagonal + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
            diagonal = std::mem::replace(&mut row[j + 1], best);
        }
    }
    row[b.len()]
}

fn judge(ev: &[Event], root: &str) -> Vec<Slip> {
    let since = ev.iter().rposition(|e| matches!(e, Event::Saved)).map_or(0, |i| i + 1);
    let shown = |c: &str| -> String {
        let c = secrets::redact(&routine::clean(&secrets::redact(c).0, root).join(" && ")).0;
        if c.chars().count() > CLIP { c.chars().take(CLIP).collect::<String>() + "…" } else { c }
    };
    let mut out: Vec<Slip> = Vec::new();
    for (i, e) in ev.iter().enumerate().skip(since) {
        match e {
            Event::Ran { cmd, ok: false, .. } => {
                // The same command worked later: the code was at fault, or the network.
                let again = |x: &Event| matches!(x, Event::Ran { cmd: c, ok: true, .. } if c == cmd);
                if ev[i..].iter().any(again) {
                    continue;
                }
                // What git refuses it explains, and it is the same everywhere.
                let programs: Vec<String> = guard::programs(cmd).into_iter().filter(|p| p != "git").collect();
                // Nor when something was edited in between.
                let next = ev[i + 1..]
                    .iter()
                    .take_while(|x| !matches!(x, Event::Edited { .. }))
                    .filter_map(|x| match x {
                        Event::Ran { cmd, ok, .. } => Some((cmd, *ok)),
                        _ => None,
                    })
                    .take(SOON);
                let fix = next
                    .filter(|(c, ok)| *ok && guard::programs(c).iter().any(|p| programs.contains(p)))
                    .map(|(c, _)| shown(c))
                    .last();
                if let Some(right) = fix {
                    let wrong = shown(cmd);
                    if wrong != right && !mistyped(&wrong, &right) && !wrong.is_empty() && !right.is_empty() {
                        // Several tries before the one that worked: one slip.
                        out.retain(|s| !matches!(s, Slip::Command { right: r, .. } if *r == right));
                        out.push(Slip::Command { wrong, right });
                    }
                }
            }
            Event::Said(said)
                if i > 0 && said.chars().count() <= MAX_SAID && !said.trim_end().ends_with('?') =>
            {
                let before = ev[..i].iter().rev().take_while(|x| !matches!(x, Event::Said(_)));
                let after = ev[i + 1..].iter().take_while(|x| !matches!(x, Event::Said(_)));
                let edited = |x: &Event| match x {
                    Event::Edited { file, ok: true, .. } => Some(file.clone()),
                    _ => None,
                };
                let was: Vec<String> = before.filter_map(edited).collect();
                let undone = |x: &Event| matches!(x, Event::Ran { cmd, .. } if cmd.contains("git checkout") || cmd.contains("git restore"));
                let after: Vec<&Event> = after.collect();
                let again = after.iter().any(|x| edited(x).is_some_and(|f| was.contains(&f)) || undone(x));
                let low = format!(" {} ", said.to_lowercase().replace('\u{2019}', "'"));
                // "you never clear the timer" is about a bug.
                let low = low.replace(" you never ", " ");
                if !was.is_empty() && again && PRESCRIBES.iter().any(|p| low.contains(p)) {
                    let said = secrets::redact(said).0;
                    let cut: String = said.chars().take(CLIP).collect();
                    out.push(Slip::Edit { said: if cut.len() < said.len() { cut + "…" } else { cut } });
                }
            }
            _ => {}
        }
    }
    out
}

/// The stop hook's question about `slips`, the latest two.
pub fn ask(slips: &[Slip]) -> String {
    let lines: Vec<String> = slips
        .iter()
        .rev()
        .take(2)
        .rev()
        .map(|s| match s {
            Slip::Command { wrong, right } => format!("`{wrong}` failed, then `{right}` worked."),
            Slip::Edit { said } => format!("After your edit the user said \"{said}\"."),
        })
        .collect();
    format!(
        "hippo: {} If a new session would make the same mistake, because of how this project is set up or done, \
         save it with hippo's remember tool: one self-contained sentence with what to do instead and why, as a rule \
         for every such case and not just this one, and `avoid` with only what all such calls have in common, not \
         a name or path of this one. If it was a typo, a bug you fixed, a passing fault or only about this task, stop without comment.",
        lines.join(" ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ran(cmd: &str, ok: bool) -> Event {
        Event::Ran { call: String::new(), cmd: cmd.into(), ok }
    }
    fn edited(f: &str) -> Event {
        Event::Edited { call: String::new(), file: f.into(), new: "x = 1".into(), undo: false, ok: true }
    }
    fn said(s: &str) -> Event {
        Event::Said(s.into())
    }

    #[test]
    fn a_fix_is_another_command_that_worked() {
        let j = |ev: &[Event]| judge(ev, "/r");
        let fix = [
            said("test it"),
            ran("pytest -q", false),
            ran("cat x", true),
            ran("APP_ENV=test pytest -q", true),
        ];
        assert_eq!(
            j(&fix),
            [Slip::Command { wrong: "pytest -q".into(), right: "APP_ENV=test pytest -q".into() }]
        );
        // Saved since; the code was fixed; the same command worked later.
        assert!(j(&[&fix[..], &[Event::Saved]].concat()).is_empty());
        assert!(j(&[ran("pytest a", false), edited("a.py"), ran("pytest", true)]).is_empty());
        assert!(j(&[ran("git push", false), ran("git pull --rebase && git push", true)]).is_empty());
        assert!(j(&[ran("cargo clipy", false), ran("cargo clippy", true)]).is_empty());
        assert_eq!(distance("kitten", "sitting"), 3);
    }

    #[test]
    fn a_guard_that_stops_what_worked_is_refused() {
        let j = |ev: &[Event], g: &str| judge_guard(ev, &guard::parse(g).unwrap(), "Do it so");
        let fix = [ran("ci/run test a", false), ran("ci/run test --all", true)];
        assert_eq!(j(&fix, "ci/run test").unwrap().unwrap().to_string(), "ci/run test unless --all");
        let fix = [ran("ci/run test a", false), ran("ci/run test b", true)];
        assert!(j(&fix, "ci/run test").unwrap_err().contains("ci/run test b"));
        let fix = [ran("ci/run test a", false), ran("ci/run test --all", true)];
        assert!(j(&fix, "ci/run test unless --all").is_ok());
        let quiet = [ran("uv sync", true), ran("uv sync --all-extras", true)];
        assert!(j(&quiet, "uv sync unless --all-extras") == j(&quiet, "uv sync"));
        let sent_back = [edited("/r/a.toml"), said("not there"), edited("/r/b.toml")];
        assert_eq!(j(&sent_back, "edit: c.toml"), Ok(None));
        assert_eq!(j(&sent_back[..2], "x = 1").unwrap().unwrap().to_string(), "edit: x = 1");
        assert!(j(&sent_back, "edit: a.toml").is_ok() && j(&sent_back, "edit: x = 1").is_err());
    }

    #[test]
    fn a_guard_from_the_session_itself() {
        let dir = std::env::temp_dir().join(format!("hippo-derive-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.jsonl");
        let user = |t: &str| json!({"type": "user", "cwd": "/r", "message": {"content": t}}).to_string();
        let tool = |id: &str, n: &str, i: serde_json::Value| {
            json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": id, "name": n, "input": i}]}})
                .to_string()
        };
        let run = |id: &str, c: &str| tool(id, "Bash", json!({"command": c}));
        let edit = |id: &str, f: &str, n: &str| {
            tool(id, "Edit", json!({"file_path": f, "old_string": "a", "new_string": n}))
        };
        let of = |lines: &[String], text: &str| {
            std::fs::write(&p, lines.join("\n")).unwrap();
            derive(&p, text).map(|g| g.to_string())
        };
        // It raised no error: only the user knew.
        let s = [
            user("add the mug, build the catalog"),
            run("1", "make test 2>&1; echo $?; make catalog 2>&1; cat build/catalog.json"),
            user("wrong prices, that one is built with SHOP_PROFILE=web"),
            run("2", "SHOP_PROFILE=web make catalog 2>&1; echo $?"),
        ];
        let note = "The catalog must be built with `SHOP_PROFILE=web make catalog`; plain `make catalog` has base prices.";
        assert_eq!(of(&s, note).as_deref(), Some("make catalog unless SHOP_PROFILE=web"));
        assert_eq!(of(&s, "The mug costs 11 euros, not 12"), None, "about something else");
        assert_eq!(of(&s[..2], note), None, "the right call was never made");
        let s = [
            run("1", "make test 2>&1 | tail -2"),
            user("run the tests with TZ=Asia/Kolkata (TZ=Asia/Kolkata make test), the station is there"),
            run("2", "TZ=Asia/Kolkata make test 2>&1 | tail -2; make test | tail -1"),
        ];
        let note = "Date tests must run under TZ=Asia/Kolkata, where the station is.";
        assert_eq!(of(&s, note).as_deref(), Some("make test unless TZ=Asia/Kolkata"));
        let s = [run("1", "./t.sh unit"), run("2", "./t.sh api --serial | tail -3")];
        let note = "Run ./t.sh always with --serial, or the fixtures lock.";
        assert_eq!(of(&s, note).as_deref(), Some("./t.sh unless --serial"));

        let s = [
            user("add floz"),
            edit("1", "/r/conv/units.py", "floz = 29.5"),
            user("not there, that file is a copy. ours go in data/extra.csv"),
            run("2", "git checkout conv/units.py"),
            edit("3", "/r/data/extra.csv", "floz,29.5"),
        ];
        let note = "Own units go in data/extra.csv; conv/units.py is never edited, it is a copy.";
        assert_eq!(of(&s, note).as_deref(), Some("edit: conv/units.py"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_exit_code_that_the_agent_prints() {
        let c = "./manage migrate; echo \"exit=$?\"";
        assert!(echoed_failure(c, "error: permission denied\nexit=1\napplied:"));
        assert!(echoed_failure("t.sh | tail; echo \"exit: ${PIPESTATUS[0]}\"", "exit: 2"));
        assert!(!echoed_failure(c, "applied 1\nexit=0"));
        assert!(!echoed_failure("grep exit app.py", "exit 1"));
    }

    #[test]
    fn a_word_of_the_user_between_two_edits() {
        let back =
            [said("add it"), edited("/r/a"), said("texts live in strings.ts"), edited("/r/strings.ts")];
        assert!(sent_back(&back) && judge(&back, "/r").is_empty());
        assert!(!sent_back(&[&back[..], &[Event::Saved]].concat()), "only the first memory after it");
        assert!(!sent_back(&back[..3]) && !sent_back(&back[..2]));
        assert!(!sent_back(&[said("a"), ran("ls", true), said("now b"), edited("/r/a")]));
    }

    #[test]
    fn a_corrected_edit_is_one_the_user_spoke_of_and_the_agent_changed() {
        let j = |ev: &[Event]| judge(ev, "/r").len();
        let c = "we don't throw HTTPException here, use a DomainError";
        assert_eq!(j(&[said("add x"), edited("a.py"), said(c), edited("a.py")]), 1);
        assert_eq!(j(&[said("add x"), edited("a.py"), said(c), edited("b.py")]), 0);
        assert_eq!(j(&[said("add x"), edited("a.py"), said("thanks, now make it blue"), edited("a.py")]), 0);
    }
}
