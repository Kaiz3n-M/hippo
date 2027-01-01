//! The first and the last thing someone does with hippo: `setup` for every
//! agent found here, what to do once it is set up, and `uninstall`.

use crate::namesake::{self, NAME};
use crate::setup::{self, AGENTS, Agent};
use anyhow::{Result, bail};
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

/// An agent hippo can be set up in.
#[derive(Clone, Copy)]
pub enum Target {
    ClaudeCode,
    Other(Agent),
}

impl Target {
    fn all() -> impl Iterator<Item = Target> {
        std::iter::once(Target::ClaudeCode).chain(AGENTS.into_iter().map(Target::Other))
    }

    fn name(self) -> &'static str {
        match self {
            Target::ClaudeCode => "Claude Code",
            Target::Other(a) => a.name(),
        }
    }

    fn installed(self) -> bool {
        match self {
            Target::ClaudeCode => setup::claude_here(),
            Target::Other(a) => setup::installed(a),
        }
    }

    fn preview(
        self,
        remove: bool,
        no_hooks: bool,
        all_notes: Option<usize>,
        first_note: Option<bool>,
        newest: Option<bool>,
    ) -> Result<setup::Preview> {
        match self {
            Target::ClaudeCode => setup::claude_preview(remove, no_hooks, all_notes, first_note, newest),
            Target::Other(a) => setup::preview(a, remove, no_hooks),
        }
    }

    fn run(self, o: setup::Options) -> Result<()> {
        match self {
            Target::ClaudeCode => setup::claude_code(o, || Ok(())),
            Target::Other(a) => setup::agent(a, o, || Ok(())),
        }
    }
}

pub struct SetupAll {
    pub yes: bool,
    pub dry_run: bool,
    pub no_hooks: bool,
    /// `--all-notes` as given: for Claude Code.
    pub all_notes: Option<usize>,
    /// `--first-note` as given: for Claude Code.
    pub first_note: Option<bool>,
    /// `--newest-notes` as given: for Claude Code.
    pub newest: Option<bool>,
}

/// `hippo-mem setup`: find the agents, say what would change, ask once.
/// `download` fetches the models; `notes` counts what `import` would take.
pub fn setup_all(
    o: SetupAll,
    download: impl FnOnce() -> Result<()>,
    notes: impl FnOnce() -> Option<usize>,
    past: impl FnOnce() -> usize,
) -> Result<()> {
    let found: Vec<Target> = Target::all().filter(|t| t.installed()).collect();
    if found.is_empty() {
        let names: Vec<&str> = Target::all().map(Target::name).collect();
        bail!(
            "none of the supported agents was found on this computer ({}). To set one up anyway: \
             hippo-mem setup <agent> (hippo-mem setup --help lists them)",
            names.join(", ")
        );
    }
    let claude = found.iter().any(|t| matches!(t, Target::ClaudeCode));
    for flag in setup::for_claude(o.all_notes, o.first_note, o.newest) {
        if !claude {
            println!("{flag} is for Claude Code only, which was not found: nothing of it is set up.");
        } else if setup::plugin_only() {
            println!("{flag}: {}", setup::plugin_has_one(flag));
        } else if o.no_hooks {
            println!("{flag} needs the hooks: with --no-hooks nothing of it is set up.");
        } else if found.len() > 1 {
            println!("{flag} is for Claude Code only; the other agents are set up without it.");
        }
    }
    println!("Found on this computer:");
    let (mut todo, mut broken) = (Vec::new(), Vec::new());
    for t in found {
        match t.preview(false, o.no_hooks, o.all_notes, o.first_note, o.newest) {
            Ok(p) if p.lines.is_empty() && p.left.is_empty() => println!("  {}: already set up", t.name()),
            Ok(p) => {
                println!("  {}", t.name());
                p.lines.iter().for_each(|l| println!("      {l}"));
                p.left.iter().for_each(|l| println!("      left alone: {l}"));
                if !p.lines.is_empty() {
                    todo.push(t);
                }
                if !p.left.is_empty() {
                    broken.push(t.name());
                }
            }
            Err(e) => {
                println!("  {}: left alone, {e:#}", t.name());
                broken.push(t.name());
            }
        }
    }
    if claude
        && !o.no_hooks
        && !setup::plugin_only()
        && let Some(why) = setup::no_look()
    {
        println!("  Claude Code: {why}");
    }
    let unfinished = |failed: &[&str]| -> Result<()> {
        if failed.is_empty() {
            return Ok(());
        }
        bail!("not set up in full: {} (see above)", failed.join(", "))
    };
    if o.dry_run {
        println!("\nNothing was changed (--dry-run).");
        return unfinished(&broken);
    }
    if !todo.is_empty() {
        println!(
            "\n{}",
            match crate::embed::offline() {
                true => "HF_HUB_OFFLINE is set: search models that are not there are not downloaded.",
                false => "The search models (~290 MB, once) are downloaded first if they are not there.",
            }
        );
        println!("Every file that is changed is copied to <file>.hippo-backup before.");
        if !o.yes && !asked("Set these up? [y/N] ")? {
            if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
                bail!(
                    "nothing was changed: there is no terminal to ask in. To go ahead: hippo-mem setup --yes"
                );
            }
            println!("Nothing was changed.");
            return Ok(());
        }
        download()?;
        for t in todo {
            println!("\n{}", t.name());
            let options = setup::Options {
                dry_run: false,
                no_hooks: o.no_hooks,
                remove: false,
                many: true,
                all_notes: o.all_notes,
                first_note: o.first_note,
                newest: o.newest,
            };
            if let Err(e) = t.run(options) {
                println!("    {e:#}");
                if !broken.contains(&t.name()) {
                    broken.push(t.name());
                }
            }
        }
    }
    ending(notes(), past());
    unfinished(&broken)
}

/// A yes at a terminal. Without one, nothing is read and the answer is no.
pub fn asked(question: &str) -> Result<bool> {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Ok(false);
    }
    print!("\n{question}");
    std::io::stdout().flush()?;
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line)?;
    Ok(matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes"))
}

/// How to call this binary: `hippo-mem` if that is what PATH finds first,
/// otherwise where it is.
pub fn command_name() -> String {
    let Ok(exe) = setup::this_exe() else { return NAME.into() };
    let name = if cfg!(windows) { "hippo-mem.exe" } else { NAME };
    let first = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .find_map(|d| dunce::canonicalize(d.join(name)).ok());
    if first.as_deref() == Some(&exe) { NAME.into() } else { setup::shell_path(&exe) }
}

/// What to do now that hippo is set up: `notes` is what `import` would take.
/// `past`: how many sessions Claude Code has kept.
pub fn ending(notes: Option<usize>, past: usize) {
    let hippo = command_name();
    println!(
        "\nNow try it. In a new session, say:\n    \
         Remember that I like short commit messages.\n\
         Then start another session and ask:\n    \
         How do I like my commit messages?\n\n\
         To check that it worked:\n    \
         {hippo} last      what the latest session got from hippo\n    \
         {hippo} list      what is stored\n    \
         {hippo} doctor    the whole setup"
    );
    match notes {
        Some(n) if n > 0 => println!(
            "\nYou have notes hippo can take in ({n} memories, found from this folder):\n    \
             {hippo} import          shows them\n    \
             {hippo} import --yes    saves them"
        ),
        _ => println!(
            "\nHave notes in a project (CLAUDE.md, AGENTS.md, another memory server)? \
             `{hippo} import` there shows what it would keep."
        ),
    }
    if past > 0 {
        println!(
            "\nClaude Code has kept {past} past session{} on this computer. In a project, `{hippo} capture past` says \
             what it takes to have a model save the lasting facts of its own, and asks.",
            if past == 1 { "" } else { "s" }
        );
    }
}

/// `hippo-mem uninstall`: take hippo out of every agent. `rules` removes what
/// `hippo-mem rules` wrote into instruction files.
pub fn uninstall(dry_run: bool, rules: impl FnOnce() -> Result<Vec<PathBuf>>) -> Result<()> {
    // (the agent, what is left in a file of its), said at the end.
    let (mut found, mut broken) = (false, Vec::<(&str, String)>::new());
    for t in Target::all() {
        let p = match t.preview(true, false, None, None, None) {
            Ok(p) => p,
            Err(e) => {
                broken.push((t.name(), format!("{e:#}")));
                continue;
            }
        };
        if p.lines.is_empty() {
            broken.extend(p.left.into_iter().map(|l| (t.name(), l)));
            continue;
        }
        found = true;
        println!("{}", t.name());
        if dry_run {
            p.lines.iter().for_each(|l| println!("    would {l}"));
            broken.extend(p.left.into_iter().map(|l| (t.name(), l)));
        } else if let Err(e) = t.run(setup::Options {
            dry_run: false,
            no_hooks: false,
            remove: true,
            many: true,
            all_notes: None,
            first_note: None,
            newest: None,
        }) {
            broken.push((t.name(), format!("{e:#}")));
        }
    }
    if setup::plugin_is_on() {
        found = true;
        println!("Claude Code has the hippo-mem plugin; there, run: /plugin uninstall hippo-mem@hippo-mem");
    }
    if !dry_run {
        match rules() {
            Ok(files) => files.iter().for_each(|p| {
                found = true;
                println!("removed the rules from {}", p.display());
            }),
            Err(e) => broken.push(("rules in instruction files", format!("{e:#}"))),
        }
    }
    // A file that could not be changed is named below.
    let known = |p: &Path| broken.iter().any(|(_, b)| b.contains(&p.display().to_string()));
    let mut others = if dry_run { vec![] } else { setup::others_with_us(known) };
    let servers = setup::not_by_setup(true);
    if !servers.is_empty() {
        others.push(format!("{}\n        {}", setup::claude_json().display(), servers.join("\n        ")));
    }
    if !found && broken.is_empty() {
        match others.is_empty() {
            true => println!("No agent here has anything of hippo's to take out."),
            false => println!("No agent here has anything that `hippo-mem setup` wrote."),
        }
    } else if !dry_run {
        println!(
            "\nAgents that are open still run it: close or restart them. So does a hippo-mem ui you started."
        );
    }
    if !others.is_empty() {
        println!(
            "\nThese still name hippo-mem. `hippo-mem setup` did not write that, so it stays; take it out if it is no longer wanted:"
        );
        others.iter().for_each(|l| println!("  {l}"));
    }
    if !broken.is_empty() {
        println!("\nHippo is still in these files:");
        broken.iter().for_each(|(name, l)| println!("  {name}: {l}"));
        let mut names: Vec<&str> = broken.iter().map(|b| b.0).collect();
        names.dedup();
        bail!("not taken out in full: {} (see above)", names.join(", "));
    }
    Ok(())
}

/// "1 memory", "2 memories".
fn memories(n: i64) -> String {
    format!("{n} {}", if n == 1 { "memory" } else { "memories" })
}

/// What `uninstall` leaves, and how to delete it.
pub fn stays(home: &Path, db: &Path, count: Option<i64>) {
    let hippo = command_name();
    println!("\nWhat stays:");
    let count = count.map_or_else(String::new, |n| format!(" ({})", memories(n)));
    if db.exists() {
        println!("  your memories{count}: {}\n      to delete them: {hippo} uninstall --data", db.display());
    }
    if home.join("models").exists() {
        println!(
            "  the models: {}\n      to delete them: {hippo} uninstall --data",
            home.join("models").display()
        );
    }
    // Beside the memories: the index of past sessions, what was shown in which one.
    let more: Vec<PathBuf> = data(home, db)
        .into_iter()
        .filter(|p| {
            !p.starts_with(home.join("models")) && !p.to_string_lossy().starts_with(&*db.to_string_lossy())
        })
        .collect();
    if !more.is_empty() {
        println!("  what it noted about sessions:");
        more.iter().for_each(|p| println!("      {}", p.display()));
        println!("      to delete it: {hippo} uninstall --data");
    }
    if let Ok(exe) = setup::this_exe() {
        println!("  the program: {}\n      to delete it: delete that file", exe.display());
        old_command(&exe);
    }
    println!(
        "  team files (.hippo/memories.jsonl in your repositories): they belong to the repository;\n      \
         to delete one: git rm .hippo/memories.jsonl"
    );
    let half = setup::unfinished();
    if !half.is_empty() {
        println!("  half-written files of a setup that was stopped (delete them):");
        half.iter().for_each(|p| println!("      {}", p.display()));
    }
    let (later, before): (Vec<PathBuf>, Vec<PathBuf>) =
        setup::backups().into_iter().partition(|b| setup::holds_ours(b));
    for (files, what) in [
        (before, "from before hippo changed them (delete when you no longer want them)"),
        (
            later,
            "from before a later change, with hippo's entries in them (delete when you no longer want them)",
        ),
    ] {
        if !files.is_empty() {
            println!("  copies of settings {what}:");
            files.iter().for_each(|b| println!("      {}", b.display()));
        }
    }
}

/// The `hippo` left from before the new name: a link to this program, or an
/// older copy of it. Another tool's is a script and is not spoken of.
fn old_command(exe: &Path) {
    let old = if cfg!(windows) { "hippo.exe" } else { namesake::OLD_NAME };
    let mut links: Vec<PathBuf> = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .chain(exe.parent().map(Path::to_path_buf))
        .map(|d| d.join(old))
        .filter(|p| dunce::canonicalize(p).is_ok_and(|p| p == *exe))
        .collect();
    links.sort();
    links.dedup();
    for l in links {
        println!("  its old name, `hippo`: {}\n      to delete it: delete that link", l.display());
    }
    for o in namesake::on_path(exe).into_iter().filter(|o| !o.script) {
        println!(
            "  a program called `hippo`: {}\n      if it is this tool from before it was called hippo-mem, delete it too",
            o.path.display()
        );
    }
}

/// The files of `home` and `db` that are hippo's, by name: the folder can
/// hold another tool's too.
fn data(home: &Path, db: &Path) -> Vec<PathBuf> {
    let beside = |suffix: &str| {
        let mut p = db.as_os_str().to_owned();
        p.push(suffix);
        PathBuf::from(p)
    };
    let mut v = vec![db.to_path_buf()];
    v.extend(["-wal", "-shm", "-journal", "-index", "-scrub"].map(beside));
    v.extend(
        [
            "sessions",
            "processes",
            "run",
            "capture.json",
            "capture.lock",
            "consolidate.lock",
            "llm-usage.json",
        ]
        .map(|f| home.join(f)),
    );
    v.extend(crate::transcripts::FILES.map(|f| home.join(f)));
    let models = home.join("models");
    // Kept elsewhere and linked here: only the link goes.
    if std::fs::symlink_metadata(&models).is_ok_and(|m| m.is_symlink()) {
        v.push(models);
    } else {
        let ours = |n: &str| n.contains("__") || n.starts_with("close-encoders");
        for e in std::fs::read_dir(&models).into_iter().flatten().flatten() {
            if ours(&e.file_name().to_string_lossy()) {
                v.push(e.path());
            }
        }
    }
    v.retain(|p| std::fs::symlink_metadata(p).is_ok());
    v
}

/// Delete memories and models, after a `yes` typed to a question that says
/// how many memories go. Whether they did.
pub fn delete_data(home: &Path, db: &Path, count: i64, answer: Option<&mut dyn BufRead>) -> Result<bool> {
    let files = data(home, db);
    if files.is_empty() {
        println!("\nThere are no memories or models to delete.");
        return Ok(false);
    }
    let Some(answer) = answer else {
        bail!(
            "--data deletes {} for good, so it takes a `yes` typed at a terminal of your own: \
             run `hippo-mem uninstall --data` there. No memory or model was deleted",
            memories(count)
        );
    };
    println!("\nThis deletes {}, their history and the downloaded models, for good:", memories(count));
    files.iter().for_each(|f| println!("    {}", f.display()));
    print!("Type yes to delete them: ");
    std::io::stdout().flush()?;
    let mut line = String::new();
    answer.read_line(&mut line)?;
    if line.trim() != "yes" {
        println!("Kept.");
        return Ok(false);
    }
    for f in &files {
        if std::fs::symlink_metadata(f)?.is_dir() {
            std::fs::remove_dir_all(f)?;
        } else {
            std::fs::remove_file(f)?;
        }
    }
    // Only if nothing else is left in them.
    let _ = std::fs::remove_dir(home.join("models"));
    let _ = std::fs::remove_dir(home);
    println!("Deleted {} and the models.", memories(count));
    println!(
        "Close the agent sessions that are still open: hippo-mem runs in them, and has nothing to save to now."
    );
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_goes_only_after_yes_and_only_hippos() {
        let home = std::env::temp_dir().join(format!("hippo-data-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(home.join("models/org__model")).unwrap();
        std::fs::create_dir_all(home.join("models/theirs")).unwrap();
        std::fs::create_dir_all(home.join("run")).unwrap();
        let db = home.join("memory.db");
        for f in ["memory.db", "memory.db-wal", "sessions-index.db", "hippo.db"] {
            std::fs::write(home.join(f), "x").unwrap();
        }
        assert!(delete_data(&home, &db, 3, None).is_err());
        assert!(!delete_data(&home, &db, 3, Some(&mut "y\n".as_bytes())).unwrap());
        assert!(db.exists() && home.join("models/org__model").exists());
        assert!(delete_data(&home, &db, 3, Some(&mut "yes\n".as_bytes())).unwrap());
        assert!(!db.exists() && !home.join("memory.db-wal").exists());
        assert!(!home.join("sessions-index.db").exists());
        assert!(!home.join("models/org__model").exists() && !home.join("run").exists());
        assert!(home.join("hippo.db").exists() && home.join("models/theirs").exists());
        std::fs::remove_dir_all(&home).unwrap();
    }
}
