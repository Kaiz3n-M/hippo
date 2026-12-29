//! The days hippo shows are those of the time zone it runs in, whatever the
//! command; what is shared or stored does not depend on it. Through the real
//! program, with `TZ` set.

use rusqlite::Connection;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// 2026-07-01 03:00 and 2026-12-28 01:22 UTC.
const JULY: i64 = 1_782_874_800;
const EVENING: i64 = 1_798_420_920;

struct Shop(PathBuf);

impl Shop {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("hippo-day-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("shop/.git")).unwrap();
        Self(dunce::canonicalize(&root).unwrap())
    }

    fn run(&self, tz: &str, args: &[&str], stdin: &str) -> String {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
            .args(args)
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("HIPPO_HOME", self.0.join("hippo"))
            .env("HIPPO_NO_MODEL", "1")
            .env("TZ", tz)
            .env_remove("HIPPO_DB")
            .env_remove("HIPPO_NAMESPACE")
            .env_remove("CLAUDE_CONFIG_DIR")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        c.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        let o = c.wait_with_output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    }

    fn sql(&self, q: &str) {
        Connection::open(self.0.join("hippo/memory.db")).unwrap().execute_batch(q).unwrap();
    }

    /// `recall` over MCP.
    fn recall(&self, tz: &str, query: &str) -> String {
        let hello = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}"#;
        let call = format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"recall","arguments":{{"query":"{query}"}}}}}}"#
        );
        let ready = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        self.run(tz, &["serve"], &format!("{hello}\n{ready}\n{call}\n"))
    }
}

impl Drop for Shop {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn list_recall_and_the_brief_show_the_day_it_was_there() {
    let s = Shop::new("shown");
    s.run("UTC0", &["remember", "Ines runs the soldering table"], "");
    s.run("UTC0", &["remember", "Invoices go out from the harbour office"], "");
    s.sql(&format!(
        "UPDATE memories SET created_at = {EVENING} WHERE text LIKE 'Ines%';
         UPDATE memories SET created_at = {JULY} WHERE text LIKE 'Invoices%';"
    ));
    // As POSIX writes zones: what is west of Greenwich is counted up.
    let zones = [
        ("UTC0", "2026-12-28", "2026-07-01"),
        ("MST7", "2026-12-27", "2026-06-30"),
        ("IST-5:30", "2026-12-28", "2026-07-01"),
        // Not to be found: UTC.
        #[cfg(unix)]
        ("Nowhere/Atall", "2026-12-28", "2026-07-01"),
    ];
    let brief = r#"{"session_id":"s","source":"startup"}"#;
    for (tz, ines, invoices) in zones {
        for out in [s.run(tz, &["list"], ""), s.run(tz, &["hook", "session-start"], brief)] {
            assert!(out.contains(&format!("soldering table ({ines})")), "{tz}: {out}");
            assert!(out.contains(&format!("harbour office ({invoices})")), "{tz}: {out}");
        }
        let out = s.recall(tz, "who runs the soldering table");
        assert!(out.contains(&format!("soldering table ({ines})")), "{tz}: {out}");
    }
}

/// 11:30 UTC in Auckland: 23:30 in July, and 0:30 of the next day in December.
#[cfg(unix)]
#[test]
fn summer_time_holds_for_the_days_in_summer() {
    let s = Shop::new("summer");
    s.run("UTC0", &["remember", "The till in the hall is number four"], "");
    let auckland = "NZST-12NZDT,M9.5.0,M4.1.0/3";
    for (at, day) in [(JULY + 34_200 - 3_600, "2026-07-01"), (EVENING - 4_920 + 41_400, "2026-12-29")] {
        s.sql(&format!("UPDATE memories SET created_at = {at}"));
        let out = s.run(auckland, &["list"], "");
        assert!(out.contains(&format!("number four ({day})")), "{out}");
    }
}

#[test]
fn a_date_holds_to_the_end_of_that_day_and_exports_are_the_same_everywhere() {
    let s = Shop::new("expires");
    let out = s.run("MST7", &["remember", "--expires", "2099-12-31", "Staging is frozen"], "");
    assert!(out.contains("until 2099-12-31"), "{out}");
    let export = s.run("MST7", &["export"], "");
    // Midnight in Phoenix, 7:00 UTC, on New Year's Day.
    assert!(export.contains("\"expires_at\":4102470000"), "{export}");
    for tz in ["UTC0", "IST-5:30"] {
        assert_eq!(s.run(tz, &["export"], ""), export);
    }
}

#[test]
fn a_pause_says_its_hour_there() {
    let s = Shop::new("pause");
    s.run("UTC0", &["remember", "Ines runs the soldering table"], "");
    s.run("UTC0", &["pause"], "");
    s.sql(&format!("UPDATE paused SET since = {EVENING}"));
    let said = |tz| s.run(tz, &["pause"], "");
    assert!(said("UTC0").contains("since 2026-12-28 01:22 UTC"), "{}", said("UTC0"));
    let there = said("MST7");
    assert!(there.contains("since 2026-12-27 18:22") && !there.contains("18:22 UTC"), "{there}");
}
