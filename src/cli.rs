//! What the command line says to someone who does not know it yet.

/// `hippo-mem` alone and `hippo-mem -h`. The full reference is `hippo-mem --help`.
pub const OVERVIEW: &str = r#"hippo-mem: long-term memory for your coding agent, on your computer.

Start
  hippo-mem setup                 set up the agents found on this computer
  hippo-mem demo                  see what it does, on a throwaway store
  hippo-mem doctor                check that it works

Memories
  hippo-mem remember <words>      save a fact
  hippo-mem recall "<question>"   search
  hippo-mem list                  the latest ones
  hippo-mem forget <id or key>    delete one
  hippo-mem show <id>             all that is known about one, and where it came from
  hippo-mem me                    what it knows about you
  hippo-mem history <id or key>   the values a fact had, oldest first
  hippo-mem never <word>          store nothing that names it
  hippo-mem ui --open             browse, edit and delete in a web page
  hippo-mem import                take in notes you already have

Your agent
  hippo-mem last                  what the latest session got from hippo
  hippo-mem sessions              list and search past Claude Code sessions
  hippo-mem rules                 the rules every session here starts with
  hippo-mem review on             what the agent saves waits for your yes
  hippo-mem pause, resume         store nothing in this project, and again

Sharing and leaving
  hippo-mem team init             share project memories through git
  hippo-mem export                write memories as JSON Lines
  hippo-mem uninstall             take hippo out of every agent

hippo-mem <command> -h explains a command; hippo-mem --help lists everything.
"#;

const COMMANDS: &[&str] = &[
    "serve",
    "remember",
    "last",
    "recall",
    "pause",
    "resume",
    "forget",
    "rules",
    "list",
    "show",
    "me",
    "review",
    "history",
    "never",
    "tidy",
    "team",
    "stats",
    "capture",
    "sessions",
    "consolidate",
    "scan",
    "doctor",
    "project",
    "ui",
    "export",
    "import",
    "setup",
    "uninstall",
    "demo",
];

/// Words other tools use for what hippo calls something else.
const ALSO: &[(&str, &[&str])] = &[
    ("recall", &["search", "find", "query", "ask", "get"]),
    ("remember", &["add", "save", "store", "note"]),
    ("forget", &["delete", "del", "rm", "remove"]),
    ("list", &["ls", "lst", "log"]),
    ("ui", &["web", "dashboard", "browse", "view"]),
    ("doctor", &["check", "status", "health"]),
    ("setup", &["install", "init", "configure"]),
];

/// The command someone who typed `word` most likely meant.
pub fn suggest(word: &str) -> Option<&'static str> {
    let word = word.to_ascii_lowercase();
    if let Some((c, _)) = ALSO.iter().find(|(_, w)| w.contains(&word.as_str())) {
        return Some(c);
    }
    // A slip of the finger: one letter in a short word, two in a long one.
    let most = if word.len() > 4 { 2 } else { 1 };
    let near = COMMANDS.iter().map(|c| (distance(&word, c), *c)).min_by_key(|x| x.0)?;
    (word.len() > 1 && near.0 <= most).then_some(near.1)
}

/// Letters added, dropped, changed or swapped with the next one.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d = vec![vec![0; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, x) in d[0].iter_mut().enumerate() {
        *x = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let change = d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = change.min(d[i - 1][j] + 1).min(d[i][j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_command_is_suggested_and_nothing_far() {
        for (typed, meant) in [
            ("search", "recall"),
            ("lst", "list"),
            ("recal", "recall"),
            ("docter", "doctor"),
            ("delete", "forget"),
        ] {
            assert_eq!(suggest(typed), Some(meant), "{typed}");
        }
        // What another tool's hooks call: nothing to suggest.
        for typed in ["context", "sleep", "x", "learn"] {
            assert_eq!(suggest(typed), None, "{typed}");
        }
    }
}
