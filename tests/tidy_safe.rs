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
];

#[test]
fn nothing_that_differs_is_merged_unasked() {
    let home = dir("different");
    let store = home.0.as_path();
    assert!(DIFFERENT.len() >= 40);
    for (i, (a, b)) in DIFFERENT.iter().enumerate() {
        let ns = format!("p{i}");
        run(store, &["-n", &ns, "remember", a]);
        run(store, &["-n", &ns, "remember", b]);
    }
    run(store, &["tidy", "--all", "--apply"]);
    for (i, (a, b)) in DIFFERENT.iter().enumerate() {
        let list = run(store, &["-n", &format!("p{i}"), "list"]);
        assert!(list.contains(a) && list.contains(b), "{a} / {b}:\n{list}");
    }
}

#[test]
fn the_same_words_are_merged_and_a_proposal_waits_to_be_named() {
    let home = dir("same");
    let store = home.0.as_path();
    // The same but for case, punctuation and articles.
    for (ns, text) in [
        ("global", "We deploy the shop to Fly.io"),
        ("shop", "we deploy shop to Fly.io."),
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
