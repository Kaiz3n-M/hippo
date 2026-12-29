//! Team sharing as a user meets it: `hippo-mem team init` and `remember --share`
//! in one clone, `git clone`, then the session-start hook in the other clone
//! picks the shared memories up. Keyword-only (`HIPPO_NO_MODEL=1`), offline,
//! and skipped when git is not installed.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com", "-c", "commit.gpgsign=false"])
        .args(["-c", "init.defaultBranch=main", "-c", "core.hooksPath=/dev/null"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" })
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// Run hippo in `dir` with its own database; (success, stdout + stderr).
fn hippo(root: &Path, who: &str, dir: &Path, args: &[&str], stdin: Option<&str>) -> (bool, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
    c.args(args)
        .current_dir(dir)
        .env("HIPPO_HOME", root.join(format!("home-{who}")))
        .env("HIPPO_DB", root.join(format!("{who}.db")))
        .env("HIPPO_NO_MODEL", "1")
        .env_remove("HIPPO_NAMESPACE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = c.spawn().unwrap();
    child.stdin.take().unwrap().write_all(stdin.unwrap_or("").as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    (out.status.success(), text)
}

#[test]
fn shared_memories_reach_a_teammate_through_git() {
    if !Command::new("git").arg("--version").output().is_ok_and(|o| o.status.success()) {
        eprintln!("git not found: skipping");
        return;
    }
    let root = std::env::temp_dir().join(format!("hippo-team-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("alice/shop")).unwrap();
    let root: PathBuf = dunce::canonicalize(&root).unwrap();
    let alice = root.join("alice/shop");
    git(&alice, &["init", "-q"]);

    let run = |dir: &Path, who: &str, args: &[&str]| hippo(&root, who, dir, args, None);
    let (ok, out) = run(&alice, "alice", &["remember", "--share", "We deploy to Fly.io from main"]);
    assert!(!ok && out.contains("hippo-mem team init"), "{out}");
    run(&alice, "alice", &["remember", "The release checklist is in docs/release.md"]);
    // --all shows what it would share and writes nothing without --yes.
    let (ok, out) = run(&alice, "alice", &["team", "init", "--all"]);
    assert!(ok && out.contains("release checklist") && out.contains("--yes"), "{out}");
    assert!(!alice.join(".hippo").exists());
    let (ok, out) = run(&alice, "alice", &["team", "init"]);
    assert!(ok, "{out}");
    let (ok, out) =
        run(&alice, "alice", &["remember", "--share", "--key", "deploy", "We deploy to Fly.io from main"]);
    assert!(ok && out.contains("shared with the team"), "{out}");
    let (ok, out) = run(&alice, "alice", &["remember", "--global", "--share", "User prefers pnpm"]);
    assert!(!ok, "{out}");
    run(&alice, "alice", &["remember", "--global", "User prefers pnpm"]);
    let file = std::fs::read_to_string(alice.join(".hippo/memories.jsonl")).unwrap();
    assert_eq!(file.lines().count(), 1, "{file}");
    assert!(file.contains("Fly.io") && !file.contains("pnpm") && !file.contains("release checklist"));
    git(&alice, &["add", "-A"]);
    git(&alice, &["commit", "-q", "-m", "Share project memory"]);

    std::fs::create_dir_all(root.join("bob")).unwrap();
    git(&root.join("bob"), &["clone", "-q", alice.to_str().unwrap(), "shop"]);
    let bob = root.join("bob/shop");
    let input = format!(r#"{{"cwd": {}}}"#, serde_json::json!(bob.to_str().unwrap()));
    let (ok, brief) = hippo(&root, "bob", &root, &["hook", "session-start"], Some(&input));
    assert!(ok && brief.contains("We deploy to Fly.io from main"), "{brief}");
    let (_, list) = run(&bob, "bob", &["list"]);
    assert!(list.contains("[deploy] We deploy to Fly.io from main") && !list.contains("pnpm"), "{list}");

    // Bob replaces the shared fact: written back to his checkout's file.
    run(&bob, "bob", &["remember", "--key", "deploy", "We deploy to Render from main"]);
    let file = std::fs::read_to_string(bob.join(".hippo/memories.jsonl")).unwrap();
    assert!(file.contains("Render") && file.contains("superseded_by"), "{file}");
    let (ok, status) = run(&bob, "bob", &["team", "status"]);
    assert!(ok && status.contains("shares 1 memory ") && status.contains("Render"), "{status}");

    // A playbook keeps its lines on the way, and a changed step goes back.
    let steps = "Playbook: deploy\nWhen: roll out the site\n1. `make build`\n2. Upload it:\n   `make push`";
    let (ok, out) = run(&bob, "bob", &["remember", "--share", steps]);
    assert!(ok && out.contains("shared with the team"), "{out}");
    let path = |d: &Path| d.join(".hippo/memories.jsonl");
    std::fs::copy(path(&bob), path(&alice)).unwrap();
    let (_, out) = run(&alice, "alice", &["recall", "roll out the site"]);
    assert!(out.contains("1. `make build`\n2. Upload it:\n   `make push`"), "{out}");
    let id = out[out.find('#').unwrap() + 1..].split(' ').next().unwrap().to_string();
    let (_, out) = run(&alice, "alice", &["remember", "--replaces", &id, "1. `make site`"]);
    assert!(out.contains("step 1 changed"), "{out}");
    std::fs::copy(path(&alice), path(&bob)).unwrap();
    let (_, out) = run(&bob, "bob", &["recall", "roll out the site"]);
    assert!(
        out.contains("1. `make site`") && out.contains("`make push`") && !out.contains("make build"),
        "{out}"
    );
    std::fs::remove_dir_all(&root).unwrap();
}
