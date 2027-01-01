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
  hippo-mem lint                  outdated lines in CLAUDE.md, AGENTS.md and rules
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
    "lint",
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
    ("project", &["use", "move", "rename"]),
    ("team", &["share", "unshare", "sync"]),
];

/// Words that say what is to be done, or ask for something: where hippo-mem would take
/// one for a name or a fact, whoever typed it most likely meant that.
const VERBS: &[&str] = &[
    "-", "add", "all", "allow", "clear", "del", "delete", "disable", "edit", "enable", "forget", "get",
    "help", "info", "list", "ls", "move", "new", "none", "off", "on", "remove", "rename", "reset", "restore",
    "rm", "save", "search", "set", "show", "status", "store", "sync", "undo", "unset", "update", "use",
];

pub fn is_verb(word: &str) -> bool {
    VERBS.contains(&word.trim().to_ascii_lowercase().as_str())
}

/// Whether `words` were typed behind `--`, so that they are meant as they are.
pub fn as_is(words: &[String]) -> bool {
    let typed: Vec<String> = std::env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
    typed.strip_suffix(words).is_some_and(|t| t.last().is_some_and(|x| x == "--"))
}

/// What to say when `word` is no command of `args`' own command (`team list`): None if that
/// is not where it stands.
pub fn no_such(root: &clap::Command, args: &[String], word: &str) -> Option<String> {
    let before = args.iter().take_while(|a| *a != word);
    let of = before.filter_map(|a| root.find_subcommand(a)).find(|c| c.has_subcommands())?;
    let all: Vec<&str> = of.get_subcommands().map(|c| c.get_name()).filter(|n| *n != "help").collect();
    let name = of.get_name();
    let alone = match of.is_subcommand_required_set() {
        true => String::new(),
        false => format!(" Without one, `hippo-mem {name}` shows what there is."),
    };
    let word: String = word.chars().filter(|c| !c.is_control()).take(60).collect();
    Some(format!(
        "hippo-mem: nothing was done: `{name}` has no command `{word}`, only {}.{alone}",
        all.join(", ")
    ))
}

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
pub fn distance(a: &str, b: &str) -> usize {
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
