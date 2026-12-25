//! `hippo forget` as a user or a script meets it. The questions in a terminal
//! are tested in src/about.rs, and with a real one in eval/pick/wipe.py.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("hippo-forget-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("shop")).unwrap();
        Place(d)
    }

    fn run(&self, args: &[&str]) -> (bool, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_hippo"))
            .args(["--namespace", "shop"])
            .args(args)
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("HIPPO_HOME", self.0.join("home"))
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("HIPPO_DB")
            .env_remove("CLAUDE_CONFIG_DIR")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap() + &String::from_utf8_lossy(&out.stderr))
    }

    fn save(&self, text: &str) -> String {
        let (ok, s) = self.run(&["remember", text]);
        assert!(ok, "{s}");
        s.split('#').nth(1).unwrap().split_whitespace().next().unwrap().to_string()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn holds(dir: &Path, s: &str) -> bool {
    std::fs::read_dir(dir).unwrap().flatten().map(|f| f.path()).any(|f| {
        if f.is_dir() {
            holds(&f, s)
        } else {
            String::from_utf8_lossy(&std::fs::read(&f).unwrap()).contains(s)
        }
    })
}

#[test]
fn without_a_terminal_it_only_lists() {
    let p = Place::new("list");
    let boss = p.save("Thistlewood is led by Marnie Okafor");
    let crates = p.save("Marnie ships in crates stamped HX-7");
    let (ok, s) = p.run(&["forget", "--about", "Thistlewood"]);
    assert!(ok && s.contains("Nothing is deleted yet") && s.contains("there may be more"), "{s}");
    assert!(s.contains(&format!("#{crates} ")) && s.contains(&format!("[Marnie, as in #{boss}]")), "{s}");
    assert!(p.run(&["list"]).1.contains("HX-7"));

    let (ok, s) = p.run(&["forget", &boss, &crates]);
    assert!(ok && s.contains(&format!("#{boss} forgot\n#{crates} forgot")), "{s}");
    assert!(!holds(&p.0.join("home"), "HX-7") && !holds(&p.0.join("home"), "Okafor"));
}

#[test]
fn one_number_works_as_before_and_both_at_once_do_not() {
    let p = Place::new("one");
    let id = p.save("The staging server is called Heron");
    assert!(!p.run(&["forget"]).0);
    assert!(!p.run(&["forget", &id, "--about", "Heron"]).0);
    assert_eq!(p.run(&["forget", &id]), (true, "forgot\n".into()));
    assert_eq!(p.run(&["forget", &id]), (true, "not found\n".into()));
}
