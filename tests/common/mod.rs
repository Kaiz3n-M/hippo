//! Shared by the tests that run what only a person may.

use std::path::Path;
use std::process::Command;

/// `c` as a person's shell runs it, also where an agent runs the tests: without
/// its variables, and with a `ps` in `dir` that names no process above it.
pub fn by_a_person<'a>(c: &'a mut Command, dir: &Path) -> &'a mut Command {
    for v in [
        "CLAUDECODE",
        "CODEX_SANDBOX",
        "CODEX_THREAD_ID",
        "GEMINI_CLI",
        "CURSOR_AGENT",
        "OPENCODE",
        "AI_AGENT",
    ] {
        c.env_remove(v);
    }
    #[cfg(unix)]
    {
        let bin = dir.join("no-ps");
        std::fs::create_dir_all(&bin).unwrap();
        let _ = std::os::unix::fs::symlink("/usr/bin/true", bin.join("ps"));
        let set = c.get_envs().find(|(k, _)| *k == "PATH").and_then(|(_, v)| v.map(|v| v.to_owned()));
        let path = set.or_else(|| std::env::var_os("PATH")).unwrap_or_default();
        let all = std::iter::once(bin).chain(std::env::split_paths(&path));
        c.env("PATH", std::env::join_paths(all).unwrap());
    }
    #[cfg(not(unix))]
    let _ = dir;
    c
}
