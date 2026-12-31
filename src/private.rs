//! hippo's files are for the user's eyes only: folders 0700, files 0600.
//! On Windows the user's profile folder already keeps others out.

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

#[cfg(unix)]
fn chmod(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    // Links are left alone, and so is what others can't read already.
    if let Ok(m) = std::fs::symlink_metadata(path)
        && !m.is_symlink()
        && m.permissions().mode() & 0o077 != 0
    {
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
    }
}

#[cfg(not(unix))]
fn chmod(_path: &Path, _mode: u32) {}

/// `create_dir_all`, where every folder it makes is private. One that is
/// there already keeps its permissions.
pub fn create_dir_all(dir: &Path) -> io::Result<()> {
    let mut b = std::fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    b.create(dir)
}

/// `File::create`, private from the start if the file is new.
pub fn create(path: &Path) -> io::Result<File> {
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(path)
}

/// An empty private file at `path`, unless another process makes it first.
pub fn create_new(path: &Path) -> io::Result<()> {
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    match o.open(path) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => Err(e),
        _ => Ok(()),
    }
}

/// `fs::write` through `create`.
pub fn write(path: &Path, text: &str) -> io::Result<()> {
    create(path)?.write_all(text.as_bytes())
}

/// Close hippo's folder to others: versions up to 0.11.1 left it, and the
/// memories in it, readable by every user of the machine. A folder of
/// another name (`HIPPO_HOME`) may hold more than hippo's files, so there
/// only those are closed.
pub fn close(home: &Path) {
    let run = home.join("run");
    if home.file_name().is_some_and(|n| n == ".hippo") {
        chmod(home, 0o700);
        return close_run(&run);
    }
    for f in ["memory.db", "memory.db-wal", "memory.db-shm", "llm-usage.json"] {
        chmod(&home.join(f), 0o600);
    }
    for d in ["memory.db-index", "sessions"] {
        chmod(&home.join(d), 0o700);
    }
    close_run(&run);
}

/// The folder of the servers' sockets. As a link it is not used (`first`), and what it
/// leads to is not hippo's. What stood in it while it was open to others may be theirs:
/// it goes. A server that runs is then not asked any more; the next one is.
fn close_run(run: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |m: std::fs::Metadata| m.is_dir().then(|| m.permissions().mode() & 0o077);
        let now = || std::fs::symlink_metadata(run).ok().and_then(mode);
        if now().is_some_and(|m| m != 0) {
            chmod(run, 0o700);
            if now() == Some(0) {
                crate::first::clear(run);
            }
        }
    }
    #[cfg(not(unix))]
    let _ = run;
}

/// Write `text` in place of `path`, by way of `tmp` beside it, with the
/// permissions the file has: an agent's settings can hold API keys.
/// `exec`: a script, runnable by whoever can read it. A link (settings kept
/// in a dotfiles repository) stays one: the file it leads to is replaced.
pub fn replace(path: &Path, tmp: &Path, text: impl AsRef<[u8]>, exec: bool) -> io::Result<()> {
    let link = std::fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink());
    // One that leads nowhere yet: the file is made where it leads.
    let missing = || {
        let to = std::fs::read_link(path)
            .ok()
            .filter(|_| matches!(path.metadata(), Err(e) if e.kind() == io::ErrorKind::NotFound))?;
        let to = path.parent()?.join(to);
        std::fs::create_dir_all(to.parent()?).ok()?;
        Some(to)
    };
    if let Some(real) = link.then(|| dunce::canonicalize(path).ok().or_else(missing)).flatten() {
        let beside = real.with_file_name(tmp.file_name().unwrap_or_default());
        return replace(&real, &beside, text, exec);
    }
    // One left by a run that was cut short keeps its own permissions.
    let _ = std::fs::remove_file(tmp);
    create(tmp)?.write_all(text.as_ref())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let had = std::fs::metadata(path).ok().map(|m| m.permissions().mode() & 0o777);
        let mode = had.unwrap_or(0o644);
        let mode = if exec { mode | (mode & 0o444) >> 2 } else { mode };
        std::fs::set_permissions(tmp, std::fs::Permissions::from_mode(mode))?;
    }
    #[cfg(not(unix))]
    let _ = exec;
    std::fs::rename(tmp, path)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn mode(p: &Path) -> u32 {
        std::fs::metadata(p).unwrap().permissions().mode() & 0o777
    }

    fn set(p: &Path, m: u32) {
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(m)).unwrap();
    }

    #[test]
    fn hippos_folder_is_closed_and_other_folders_only_in_part() {
        let dir = std::env::temp_dir().join(format!("hippo-private-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (name, want) in [(".hippo", (0o700, 0o644, 0o644)), ("shared", (0o755, 0o600, 0o644))] {
            let home = dir.join(name);
            std::fs::create_dir_all(&home).unwrap();
            set(&home, 0o755);
            for f in ["memory.db", "other.txt"] {
                std::fs::write(home.join(f), "x").unwrap();
                set(&home.join(f), 0o644);
            }
            close(&home);
            assert_eq!((mode(&home), mode(&home.join("memory.db")), mode(&home.join("other.txt"))), want);
        }
        create_dir_all(&dir.join("a/b")).unwrap();
        write(&dir.join("a/b/f"), "x").unwrap();
        assert_eq!(
            (mode(&dir.join("a")), mode(&dir.join("a/b")), mode(&dir.join("a/b/f"))),
            (0o700, 0o700, 0o600)
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_replaced_file_keeps_its_permissions() {
        let dir = std::env::temp_dir().join(format!("hippo-replace-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (f, tmp) = (dir.join("settings.json"), dir.join("tmp"));
        std::fs::write(&f, "{}").unwrap();
        set(&f, 0o600);
        replace(&f, &tmp, "{ }", false).unwrap();
        assert_eq!((mode(&f), std::fs::read_to_string(&f).unwrap().as_str()), (0o600, "{ }"));
        replace(&dir.join("new"), &tmp, "x", false).unwrap();
        replace(&dir.join("hook.sh"), &tmp, "#!/bin/sh\n", true).unwrap();
        assert_eq!((mode(&dir.join("new")), mode(&dir.join("hook.sh"))), (0o644, 0o755));
        // Through a link: the file it leads to, in its own folder.
        std::fs::create_dir_all(dir.join("dotfiles")).unwrap();
        std::fs::write(dir.join("dotfiles/s.json"), "{}").unwrap();
        std::os::unix::fs::symlink(dir.join("dotfiles/s.json"), dir.join("link.json")).unwrap();
        replace(&dir.join("link.json"), &tmp, "{ }", false).unwrap();
        assert!(std::fs::symlink_metadata(dir.join("link.json")).unwrap().is_symlink());
        assert_eq!(std::fs::read_to_string(dir.join("dotfiles/s.json")).unwrap(), "{ }");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
