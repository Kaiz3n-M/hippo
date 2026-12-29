//! The first thing someone does with hippo: `setup` for every agent found
//! here, and what to do once it is set up.

use crate::setup::{self, AGENTS, Agent};
use anyhow::{Result, bail};
use std::io::{BufRead, IsTerminal, Write};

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

    fn preview(self, remove: bool, no_hooks: bool) -> Result<Vec<String>> {
        match self {
            Target::ClaudeCode => setup::claude_preview(remove, no_hooks),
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
}

/// `hippo setup`: find the agents, say what would change, ask once.
/// `download` fetches the models; `notes` counts what `import` would take.
pub fn setup_all(
    o: SetupAll,
    download: impl FnOnce() -> Result<()>,
    notes: impl FnOnce() -> Option<usize>,
) -> Result<()> {
    let found: Vec<Target> = Target::all().filter(|t| t.installed()).collect();
    if found.is_empty() {
        let names: Vec<&str> = Target::all().map(Target::name).collect();
        bail!(
            "none of the supported agents was found on this computer ({}). To set one up anyway: \
             hippo setup <agent> (hippo setup --help lists them)",
            names.join(", ")
        );
    }
    println!("Found on this computer:");
    let (mut todo, mut broken) = (Vec::new(), Vec::new());
    for t in found {
        match t.preview(false, o.no_hooks) {
            Ok(lines) if lines.is_empty() => println!("  {}: already set up", t.name()),
            Ok(lines) => {
                println!("  {}", t.name());
                lines.iter().for_each(|l| println!("      {l}"));
                todo.push(t);
            }
            Err(e) => {
                println!("  {}: left alone, {e:#}", t.name());
                broken.push(t.name());
            }
        }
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
        println!("\nThe search models (~190 MB, once) are downloaded first if they are not there.");
        println!("Every file that is changed is copied to <file>.hippo-backup before.");
        if !o.yes && !asked("Set these up? [y/N] ")? {
            if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
                bail!("nothing was changed: there is no terminal to ask in. To go ahead: hippo setup --yes");
            }
            println!("Nothing was changed.");
            return Ok(());
        }
        download()?;
        for t in todo {
            println!("\n{}", t.name());
            let options = setup::Options { dry_run: false, no_hooks: o.no_hooks, remove: false, many: true };
            if let Err(e) = t.run(options) {
                println!("    {e:#}");
                broken.push(t.name());
            }
        }
    }
    ending(notes());
    unfinished(&broken)
}

/// A yes at a terminal. Without one, nothing is read and the answer is no.
fn asked(question: &str) -> Result<bool> {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Ok(false);
    }
    print!("\n{question}");
    std::io::stdout().flush()?;
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line)?;
    Ok(matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes"))
}

/// How to call this binary: `hippo` if that is what PATH finds first,
/// otherwise where it is.
pub fn command_name() -> String {
    let Ok(exe) = setup::this_exe() else { return "hippo".into() };
    let name = if cfg!(windows) { "hippo.exe" } else { "hippo" };
    let first = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .find_map(|d| dunce::canonicalize(d.join(name)).ok());
    if first.as_deref() == Some(&exe) { "hippo".into() } else { setup::shell_path(&exe) }
}

/// What to do now that hippo is set up: `notes` is what `import` would take.
pub fn ending(notes: Option<usize>) {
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
}
