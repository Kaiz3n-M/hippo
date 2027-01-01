//! `tidy` merges by itself only what is surely the same, and saving stores
//! both of two notes that differ in a name, a number, a flag or a small word.

use std::path::{Path, PathBuf};
use std::process::Command;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn dir(name: &str) -> Dir {
    let d = std::env::temp_dir().join(format!("hippo-tidysafe-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    Dir(dunce::canonicalize(&d).unwrap())
}

fn run(home: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("HIPPO_HOME", home.join("store"))
        .env("CLAUDE_CONFIG_DIR", home.join("claude"))
        .env("HIPPO_NO_MODEL", "1")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

/// They look alike and say different things.
const DIFFERENT: &[(&str, &str)] = &[
    ("Deploy with ./scripts/deploy.sh", "Roll back with ./scripts/deploy.sh --undo"),
    ("The EU cluster is deployed on Mondays", "The US cluster is deployed on Mondays"),
    ("Invoices for Acme are sent monthly", "Invoices for Globex are sent monthly"),
    ("The US office closes at five", "The office closes at five"),
    ("IT approves new laptops", "Approves new laptops, it does"),
    ("The Berlin warehouse ships on Tuesdays", "The Madrid warehouse ships on Tuesdays"),
    ("Backups of the London database run at night", "Backups of the Dublin database run at night"),
    ("The Frankfurt region holds customer data", "The Virginia region holds customer data"),
    ("Region A takes the writes", "Region B takes the writes"),
    ("Region A takes the writes today", "Region takes the writes today"),
    ("Deploy the shop to staging first", "Deploy the shop to production first"),
    ("The staging database is reset on Sundays", "The production database is reset on Sundays"),
    ("Feature flags are on in dev", "Feature flags are off in dev"),
    ("The preview environment needs the VPN", "The sandbox environment needs the VPN"),
    ("Logs in QA are kept for a week", "Logs in UAT are kept for a week"),
    ("Acme pays the invoice within thirty days", "Initech pays the invoice within thirty days"),
    ("The Globex contract renews in March", "The Umbrella contract renews in March"),
    ("Alice signs off the release notes", "Bob signs off the release notes"),
    ("Alice reports to Bob", "Bob reports to Alice"),
    ("Priya owns the billing service", "Priya owns the mailing service"),
    ("Ask Marco before changing the schema", "Ask Marta before changing the schema"),
    ("The service runs on Node 18", "The service runs on Node 20"),
    ("The API is at version v1.2", "The API is at version v1.3"),
    ("Production runs Postgres 15", "Production runs Postgres 16"),
    ("The mobile app supports iOS 16", "The mobile app supports iOS 17"),
    ("Copy the dump from staging to production", "Copy the dump from production to staging"),
    ("Events flow from the shop into the ledger", "Events flow from the ledger into the shop"),
    ("Upgrade the client before the server", "Upgrade the server before the client"),
    ("Run the migrations before the deploy", "Run the migrations after the deploy"),
    ("Scale the workers up at noon", "Scale the workers down at noon"),
    ("Turn the cache on for reports", "Turn the cache off for reports"),
    ("Keep the latency over 100 ms in tests", "Keep the latency under 100 ms in tests"),
    ("Run the linter with -v", "Run the linter with -V"),
    ("Start the server with --watch", "Start the server with --no-watch"),
    ("Delete branches with git branch -d", "Delete branches with git branch -D"),
    ("Build the image with make release", "Build the image with make release --push"),
    ("The config lives in config/app.yml", "The config lives in config/App.yml"),
    ("Accept a coverage >= 80 percent", "Accept a coverage <= 80 percent"),
    ("Payroll runs on the first Monday", "Payroll runs on the first Friday"),
    ("The standup is on Tuesday mornings", "The standup is on Thursday mornings"),
    ("Releases are frozen in December", "Releases are frozen in November"),
    ("Only admins may merge to main", "Admins may merge to main"),
    ("Restart the worker once after a deploy", "Restart the worker after a deploy"),
    ("The limit is 100 requests per minute", "The limit is 1000 requests per minute"),
    ("Send alerts to #ops-eu", "Send alerts to #ops-us"),
    ("We test the checkout on Safari", "We test the checkout on Safari and Chrome"),
    // Found by a review: each was once merged or not stored.
    ("Match it with `[a-z]+` in the route", "Match it with `{a-z}+` in the route"),
    ("The id is `a - b` in the sheet", "The id is `a b` in the sheet"),
    ("The offset is - 5 hours", "The offset is 5 hours"),
    ("- 5 hours", "5 hours"),
    ("Default is ''", "Default is"),
    ("Test with go test ./...", "Test with go test ./"),
    ("Start it with docker-compose up", "Start it with docker compose up"),
    ("The writing method is save!", "The writing method is save"),
    ("The check is called empty?", "The check is called empty"),
    ("The type has name?: string", "The type has name: string"),
    ("The quota is 5 M", "The quota is 5 m"),
    ("The link does 100 Kb", "The link does 100 kb"),
    ("Will approves the budget", "will approves the budget"),
    ("May signs the lease", "may signs the lease"),
    ("The Polish team reviews copy", "The polish team reviews copy"),
    ("Backups go to drive C", "Backups go to drive c"),
    ("No, deploy on Friday", "No deploy on Friday"),
    ("Казнить, нельзя помиловать", "Казнить нельзя, помиловать"),
    ("We deploy on Fridays…?", "We deploy on Fridays…."),
    ("We deploy on Fridays?", "We deploy on Fridays."),
    ("The board is 5' long", "The board is 5\" long"),
    ("The board is 5\" long", "The board is 5 long"),
    ("Team a owns the pager", "Team owns the pager"),
    ("The pattern is ( not [", "The pattern is [ not ("),
    // More of the kind.
    ("The owner is `Admin`", "The owner is `admin`"),
    ("Read $HOME first", "Read HOME first"),
    ("Pass -- to stop the flags", "Pass - to stop the flags"),
    ("Clean with rm -rf build/", "Clean with rm -rf build"),
    ("Go up with cd ..", "Go up with cd ."),
    ("Search with ls .", "Search with ls"),
    ("The selector is .btn", "The selector is btn"),
    ("Install with npm i -g", "Install with npm i -G"),
    ("Wait 1.000 seconds", "Wait 1,000 seconds"),
    ("The budget is $5", "The budget is €5"),
    ("Alert above 90%", "Alert above 90"),
    ("The branch is feature/login", "The branch is feature-login"),
    ("The variable is user_id", "The variable is userId"),
    ("The glob is *.rs", "The glob is .rs"),
    ("Use a && b in the script", "Use a || b in the script"),
    ("Run `make  test` for both", "Run `make test` for both"),
    ("Retry on 5xx; never on 4xx", "Retry on 5xx, never on 4xx"),
    ("Steps:\n    make\n    make install", "Steps:\n    make install\n    make"),
    ("Run:\n```\nif x:\n  a\nb\n```", "Run:\n```\nif x:\n  a\n  b\n```"),
    ("Set it:\nkey:\n  port: 1", "Set it:\nkey:\nport: 1"),
    ("The cook said \"no nuts\"", "The cook said no nuts"),
    ("Do:\n- a\n- b - c", "Do:\n- a - b\n- c"),
    ("Do:\nfirst stop the queue", "Do: first stop the queue"),
    ("````\n```\nmake\n```\nclean\n````", "````\n```\nmake\n````\nclean\n```"),
    ("~~~\n```\na\n~~~\nb", "~~~\n```\na\nb\n~~~"),
    ("Order:\n1. tag\n2. build", "Order:\n1. tag 2. build"),
    ("Columns: a\tb  c", "Columns: a\tb c"),
];

#[test]
fn nothing_that_differs_is_merged_unasked() {
    let home = dir("different");
    let store = home.0.as_path();
    assert!(DIFFERENT.len() >= 40);
    for (i, (a, b)) in DIFFERENT.iter().enumerate() {
        let ns = format!("p{i}");
        run(store, &["-n", &ns, "remember", "--", a]);
        let said = run(store, &["-n", &ns, "remember", "--", b]);
        assert!(!said.contains("already known"), "{a} / {b}: {said}");
    }
    run(store, &["tidy", "--all", "--apply"]);
    for (i, (a, b)) in DIFFERENT.iter().enumerate() {
        let list = run(store, &["-n", &format!("p{i}"), "list", "--json"]);
        let stored = list.matches("\"id\"").count();
        assert_eq!(stored, 2, "{a} / {b}:\n{list}");
    }
}

#[test]
fn only_white_space_and_a_full_stop_make_two_notes_one() {
    let home = dir("spacing");
    let store = home.0.as_path();
    for (a, b) in [
        ("We deploy on Fridays", "We deploy on Fridays."),
        ("We test on Safari", "We   test on Safari  "),
        ("Run:\n    make x\nand stop.", "Run:\n    make x\nand stop.\n"),
    ] {
        run(store, &["-n", "p", "remember", "--", a]);
        let said = run(store, &["-n", "p", "remember", "--", b]);
        assert!(said.contains("already known"), "{a} / {b}: {said}");
    }
    // What is close but not the same is stored, and the near one is named.
    run(store, &["-n", "p", "remember", "The cluster is deployed on Mondays"]);
    let said = run(store, &["-n", "p", "remember", "the cluster is deployed on Mondays"]);
    assert!(said.contains("saved #") && said.contains("similar #"), "{said}");
}

#[test]
fn the_same_words_are_merged_and_a_proposal_waits_to_be_named() {
    let home = dir("same");
    let store = home.0.as_path();
    // The same but for white space and a final full stop.
    for (ns, text) in [
        ("global", "We deploy the shop to Fly.io"),
        ("shop", "We  deploy the shop to Fly.io."),
        ("shop", "User's editor is Helix"),
        ("shop", "User's editor is Neovim"),
    ] {
        run(store, &["-n", ns, "remember", text]);
    }
    let dry = run(store, &["-n", "shop", "tidy"]);
    assert!(dry.contains("duplicate") && dry.contains("may be an older value"), "{dry}");
    let applied = run(store, &["-n", "shop", "tidy", "--apply"]);
    assert!(applied.contains("merged 1 memory") && applied.contains("--apply leaves them"), "{applied}");
    let list = run(store, &["-n", "shop", "list"]);
    assert!(list.contains("Helix") && list.contains("Neovim") && !list.contains("shop to Fly"), "{list}");
    let id = list.lines().find(|l| l.contains("Helix")).unwrap();
    let id: String = id.trim_start_matches('#').chars().take_while(char::is_ascii_digit).collect();
    run(store, &["-n", "shop", "tidy", "--merge", &id]);
    let list = run(store, &["-n", "shop", "list"]);
    assert!(!list.contains("Helix") && list.contains("Neovim"), "{list}");
    let merged = run(store, &["-n", "shop", "tidy", "--merged"]);
    assert!(merged.contains("Helix") && merged.contains("merged into"), "{merged}");
    run(store, &["-n", "shop", "tidy", "--undo"]);
    let list = run(store, &["-n", "shop", "list"]);
    assert!(list.contains("Helix"), "{list}");
}
