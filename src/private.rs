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
    if home.file_name().is_some_and(|n| n == ".hippo") {
        return chmod(home, 0o700);
    }
    for f in ["memory.db", "memory.db-wal", "memory.db-shm", "llm-usage.json"] {
        chmod(&home.join(f), 0o600);
    }
    for d in ["memory.db-index", "sessions"] {
        chmod(&home.join(d), 0o700);
    }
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
}
