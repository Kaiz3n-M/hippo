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
    Edited { call: String, file: String, ok: bool },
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
    " we ", " our ", " don't ", " do not ", " never ", " always ", " instead", " shouldn't ", " should ", " must ",
    " not ", " goes in ", " go in ", " goes through ", " go through ", " supposed to ", " here,", " around here ",
];

fn events(path: &Path, root: &mut String) -> Vec<Event> {
    let mut out: Vec<Event> = Vec::new();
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
                        out.push(Event::Edited {
                            call: s(&it["id"]),
                            file: s(&it["input"]["file_path"]),
                            ok: true,
                        });
                    }
                }
                // A call hippo itself stopped is no new lesson.
                Some("tool_result") if it["is_error"] == true => {
                    let id = s(&it["tool_use_id"]);
                    let ours = it["content"].to_string().contains(guard::STOPPED);
                    let is = |e: &Event| matches!(e, Event::Ran { call, .. } | Event::Edited { call, .. } if *call == id);
                    if ours {
                        out.retain(|e| !is(e));
                    } else if let Some(Event::Ran { ok, .. } | Event::Edited { ok, .. }) =
                        out.iter_mut().rfind(|e| is(e))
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
         for every such case and not just this one, and `avoid`: what the mistake looks like in any later call. If \
         it was a typo, a bug you fixed, a passing fault or only about this task, stop without comment.",
        lines.join(" ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ran(cmd: &str, ok: bool) -> Event {
        Event::Ran { call: String::new(), cmd: cmd.into(), ok }
    }
    fn edited(f: &str) -> Event {
        Event::Edited { call: String::new(), file: f.into(), ok: true }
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
    fn a_corrected_edit_is_one_the_user_spoke_of_and_the_agent_changed() {
        let j = |ev: &[Event]| judge(ev, "/r").len();
        let c = "we don't throw HTTPException here, use a DomainError";
        assert_eq!(j(&[said("add x"), edited("a.py"), said(c), edited("a.py")]), 1);
        assert_eq!(j(&[said("add x"), edited("a.py"), said(c), edited("b.py")]), 0);
        assert_eq!(j(&[said("add x"), edited("a.py"), said("thanks, now make it blue"), edited("a.py")]), 0);
    }
}
