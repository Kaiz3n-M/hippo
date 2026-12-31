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

/// What a key names can change with a pull: a newer value of a teammate's, or the older one
/// holds again. The agent has read neither, so it is told first.
#[test]
fn a_key_does_not_take_what_a_pull_has_just_changed() {
    use serde_json::{Value, json};
    use std::io::{BufRead, BufReader};
    if !Command::new("git").arg("--version").output().is_ok_and(|o| o.status.success()) {
        eprintln!("git not found: skipping");
        return;
    }
    let root = std::env::temp_dir().join(format!("hippo-team-key-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let root: PathBuf = dunce::canonicalize(&root).unwrap();
    let restore = json!({"key": "till", "older": "restore"});
    // Who wrote 8001, and whether ann then replaces it or takes it back.
    for (n, (writer, newer, args)) in [
        (1, true, json!({"key": "till"})),
        (1, true, restore.clone()),
        (1, true, json!({"key": "till", "older": "delete"})),
        (1, true, json!({"id": 2})),
        (0, false, restore.clone()),
        (1, false, restore),
        (0, false, json!({"key": "till"})),
        // It was history when the agent read it, and holds again.
        (0, false, json!({"id": 1})),
        (1, false, json!({"id": 1, "older": "delete"})),
        (1, false, json!({"id": 1, "older": "restore"})),
    ]
    .into_iter()
    .enumerate()
    {
        let root = root.join(n.to_string());
        let dirs = ["ann", "bob"].map(|who| root.join(who).join("shop"));
        let run = |i: usize, args: &[&str]| {
            let (ok, out) = hippo(&root, ["ann", "bob"][i], &dirs[i], args, None);
            assert!(ok, "{args:?}: {out}");
            out
        };
        let pull = |to: usize| {
            let f = |i: usize| dirs[i].join(".hippo/memories.jsonl");
            std::fs::copy(f(1 - to), f(to)).unwrap();
        };
        let say = |i: usize, port: &str| {
            run(i, &["remember", "--key", "till", &format!("The till listens on port {port}")]);
            std::thread::sleep(std::time::Duration::from_millis(1100));
        };
        for (i, d) in dirs.iter().enumerate() {
            std::fs::create_dir_all(d).unwrap();
            git(d, &["init", "-q"]);
            run(i, &["team", "init"]);
        }
        run(0, &["remember", "--share", "--key", "till", "The till listens on port 7000"]);
        std::thread::sleep(std::time::Duration::from_millis(1100));
        pull(1);
        run(1, &["list"]);
        say(writer, "8001");
        pull(1 - writer);
        run(1 - writer, &["list"]);
        if newer {
            say(0, "9000");
        } else {
            run(0, &["forget", "2", "--restore"]);
        }
        pull(1);
        let holds = if newer { "port 9000" } else { "port 7000" };
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
            .arg("serve")
            .current_dir(&dirs[1])
            .env("HIPPO_HOME", root.join("home-bob"))
            .env("HIPPO_DB", root.join("bob.db"))
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_NAMESPACE")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (mut to, mut from) = (c.stdin.take().unwrap(), BufReader::new(c.stdout.take().unwrap()));
        let mut rpc = |method: &str, params: Value| -> String {
            writeln!(to, "{}", json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}))
                .unwrap();
            let mut l = String::new();
            from.read_line(&mut l).unwrap();
            let v: Value = serde_json::from_str(&l).unwrap();
            v["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string()
        };
        let who = json!({"name": "t", "version": "0"});
        rpc("initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": who}));
        let mut call = |args: &Value| rpc("tools/call", json!({"name": "forget", "arguments": args}));
        let s = call(&args);
        assert!(s.starts_with("Nothing is deleted yet") && s.contains(holds), "{n} {args}: {s}");
        assert!(run(1, &["list"]).contains(holds), "{n} {args}");
        // Told of it, the agent can delete it all the same.
        if n == 2 {
            let s = call(&args);
            assert!(s.starts_with("forgot 3 under till"), "{s}");
            assert!(!run(1, &["list"]).contains("till"));
            // Of what is gone it does not say that the same call would delete it.
            run(0, &["remember", "--share", "--key", "door", "The door is blue"]);
            pull(1);
            assert!(run(1, &["list"]).contains("door is blue"));
            run(0, &["forget", "door"]);
            pull(1);
            let s = call(&json!({"key": "door"}));
            assert!(s.starts_with("Nothing is deleted: nothing holds") && !s.contains("again acts"), "{s}");
        }
        drop(to);
        c.wait().unwrap();
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// Ann's 9000 was taken back by Bob, so 7000 holds. If she takes that back in turn, 9000 holds
/// for her alone: the command line and the tool say so, and what shares it.
#[test]
fn a_value_back_that_the_team_does_not_have_is_said_to_be_alone() {
    if !Command::new("git").arg("--version").output().is_ok_and(|o| o.status.success()) {
        eprintln!("git not found: skipping");
        return;
    }
    let root = std::env::temp_dir().join(format!("hippo-team-alone-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let base: PathBuf = dunce::canonicalize(&root).unwrap();
    for tool in [false, true] {
        let root = base.join(tool.to_string());
        let dirs = ["ann", "bob"].map(|who| root.join(who).join("shop"));
        let run = |i: usize, args: &[&str]| {
            let (ok, out) = hippo(&root, ["ann", "bob"][i], &dirs[i], args, None);
            assert!(ok, "{args:?}: {out}");
            out
        };
        let pull = |to: usize| {
            let f = |i: usize| dirs[i].join(".hippo/memories.jsonl");
            std::fs::copy(f(1 - to), f(to)).unwrap();
            run(to, &["list"])
        };
        for (i, d) in dirs.iter().enumerate() {
            std::fs::create_dir_all(d).unwrap();
            git(d, &["init", "-q"]);
            run(i, &["team", "init"]);
        }
        run(0, &["remember", "--share", "--key", "till", "The till listens on port 7000"]);
        std::thread::sleep(std::time::Duration::from_millis(1100));
        run(0, &["remember", "--key", "till", "The till listens on port 9000"]);
        let list = pull(1);
        let theirs = list[list.find('#').unwrap() + 1..].split(' ').next().unwrap();
        // Shared all the time: nothing to say.
        let out = run(1, &["forget", theirs, "--restore"]);
        assert!(!out.contains("alone"), "{out}");
        assert!(pull(0).contains("port 7000"));
        let out = if tool {
            let args = serde_json::json!({"id": 1, "older": "restore"});
            let ask = |id: u32, method: &str, params: serde_json::Value| {
                serde_json::json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
                    .to_string()
                    + "\n"
            };
            let who = serde_json::json!({"name": "t", "version": "0"});
            let hello =
                serde_json::json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": who});
            let lines = ask(1, "initialize", hello)
                + &ask(2, "tools/call", serde_json::json!({"name": "forget", "arguments": args}));
            hippo(&root, "ann", &dirs[0], &["serve"], Some(&lines)).1
        } else {
            run(0, &["forget", "1", "--restore"])
        };
        assert!(out.contains("Holds again") && out.contains("#2 holds for you alone"), "{tool}: {out}");
        assert!(out.contains("hippo-mem team share 2"), "{tool}: {out}");
        assert!(!pull(1).contains("port 9000"), "{tool}");
        run(0, &["team", "share", "2"]);
        assert!(pull(1).contains("port 9000"), "{tool}");
    }
    let _ = std::fs::remove_dir_all(&base);
}

/// `a_key_does_not_take_what_a_pull_has_just_changed` on the command line, which has nobody
/// to ask without a terminal.
#[test]
fn forget_by_a_key_stops_when_a_pull_brought_something_under_it() {
    if !Command::new("git").arg("--version").output().is_ok_and(|o| o.status.success()) {
        eprintln!("git not found: skipping");
        return;
    }
    let root = std::env::temp_dir().join(format!("hippo-team-forget-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let root: PathBuf = dunce::canonicalize(&root).unwrap();
    let dirs = ["ann", "bob"].map(|who| root.join(who).join("shop"));
    let run = |i: usize, args: &[&str]| hippo(&root, ["ann", "bob"][i], &dirs[i], args, None);
    let pull = |to: usize| {
        let f = |i: usize| dirs[i].join(".hippo/memories.jsonl");
        std::fs::copy(f(1 - to), f(to)).unwrap();
    };
    for (i, d) in dirs.iter().enumerate() {
        std::fs::create_dir_all(d).unwrap();
        git(d, &["init", "-q"]);
        assert!(run(i, &["team", "init"]).0);
    }
    assert!(run(0, &["remember", "--share", "--key", "till", "The till listens on port 7000"]).0);
    pull(1);
    assert!(run(1, &["list"]).1.contains("port 7000"));
    std::thread::sleep(std::time::Duration::from_millis(1100));
    assert!(run(0, &["remember", "--key", "till", "The till listens on port 9000"]).0);
    // By its number too, if it was history when it was read and holds again.
    pull(1);
    assert!(run(1, &["list"]).1.contains("port 9000"));
    assert!(run(0, &["forget", "2", "--restore"]).0);
    pull(1);
    let (ok, out) = run(1, &["forget", "1", "--with-older"]);
    assert!(!ok && out.contains("nothing is deleted yet") && out.contains("port 7000"), "{out}");
    assert!(run(1, &["list"]).1.contains("port 7000"));
    std::thread::sleep(std::time::Duration::from_millis(1100));
    assert!(run(0, &["remember", "--key", "till", "The till listens on port 9000"]).0);
    for more in [&[][..], &["--with-older"], &["--restore"]] {
        pull(1);
        std::fs::remove_file(root.join("bob.db")).unwrap();
        let args = [&["forget", "till"][..], more].concat();
        let (ok, out) = run(1, &args);
        assert!(
            !ok && out.contains("nothing is deleted yet") && out.contains("port 9000"),
            "{args:?}: {out}"
        );
        assert!(run(1, &["list"]).1.contains("port 9000"));
    }
    // The older one holds again.
    let id = |i: usize, port: &str| {
        let list = run(i, &["list"]).1;
        let line = list.lines().find(|l| l.contains(port)).unwrap_or_else(|| panic!("{list}"));
        line.split(['#', ' ']).find(|w| w.parse::<i64>().is_ok()).unwrap().to_string()
    };
    assert!(run(0, &["forget", &id(0, "9000"), "--restore"]).0);
    pull(1);
    let (ok, out) = run(1, &["forget", "till", "--with-older"]);
    assert!(!ok && out.contains("nothing is deleted yet") && out.contains("port 7000"), "{out}");
    let (ok, out) = run(1, &["forget", "till"]);
    assert!(ok && out.contains("forgot"), "{out}");
    assert!(!run(1, &["list"]).1.contains("port 7000"));
    // What is gone is not to be deleted by the same command again.
    assert!(run(0, &["remember", "--share", "--key", "door", "The door is blue"]).0);
    pull(1);
    assert!(run(1, &["list"]).1.contains("door is blue"));
    assert!(run(0, &["forget", "door"]).0);
    pull(1);
    let (ok, out) = run(1, &["forget", "door"]);
    assert!(!ok && out.contains("nothing holds under the key") && !out.contains("again acts"), "{out}");
    let _ = std::fs::remove_dir_all(&root);
}

/// A share that could not write its file, whose folder is gone: the next clone does not
/// pass for one that has the memory, and says how to share it.
#[cfg(unix)]
#[test]
fn a_clone_does_not_count_what_another_folder_could_not_write() {
    use std::os::unix::fs::PermissionsExt;
    if !Command::new("git").arg("--version").output().is_ok_and(|o| o.status.success()) {
        eprintln!("git not found: skipping");
        return;
    }
    let root = std::env::temp_dir().join(format!("hippo-team-clone-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (from, first, second) = (root.join("from/shop"), root.join("one/shop"), root.join("two/shop"));
    std::fs::create_dir_all(&from).unwrap();
    let run = |dir: &Path, args: &[&str]| hippo(&root, "ann", dir, args, None);
    git(&from, &["init", "-q"]);
    run(&from, &["team", "init"]);
    git(&from, &["add", "-A"]);
    git(&from, &["commit", "-q", "-m", "Share"]);
    for to in [&first, &second] {
        git(&root, &["clone", "-q", from.to_str().unwrap(), to.to_str().unwrap()]);
    }
    run(&first, &["remember", "The desk is green"]);
    let mode =
        |m| std::fs::set_permissions(first.join(".hippo"), std::fs::Permissions::from_mode(m)).unwrap();
    mode(0o555);
    let (ok, out) = run(&first, &["team", "share", "1"]);
    mode(0o755);
    if ok {
        eprintln!("a user who may write everything: skipping");
        return;
    }
    assert!(out.contains("not written") && out.contains("forgotten notes too"), "{out}");
    let status = || run(&second, &["team", "status"]).1;
    let out = status();
    assert!(out.contains("shares 0 memories") && out.contains("team share 1"), "{out}");
    std::fs::rename(&first, root.join("gone")).unwrap();
    let out = status();
    assert!(out.contains("shares 0 memories") && out.contains("team share 1"), "{out}");
    let (ok, out) = run(&second, &["team", "share", "1"]);
    assert!(ok, "{out}");
    let out = status();
    assert!(out.contains("shares 1 memory") && !out.contains("team share 1"), "{out}");
    let _ = std::fs::remove_dir_all(&root);
}
