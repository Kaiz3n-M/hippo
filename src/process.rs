//! Which running process is which, so that a server knows the hooks of the very
//! Claude Code that started it (`session::followed`). A process id alone does not
//! say: containers, machines that share a hippo home and later processes have the
//! same ones. Known on macOS and Linux; elsewhere nothing is.
#![cfg_attr(not(any(target_os = "macos", target_os = "linux")), allow(dead_code, unused_imports))]

use sha2::{Digest, Sha256};

/// A running process.
pub struct Process {
    parent: u32,
    name: String,
    /// The same for this process only: a hash, so that nothing of the machine is written down.
    pub key: String,
}

/// Between a hook and the Claude Code that runs it there is at most one of these.
const SHELLS: [&str; 6] = ["sh", "bash", "zsh", "dash", "ksh", "fish"];

fn key(parts: &[&str]) -> String {
    let hash = Sha256::digest(parts.join("|").as_bytes());
    hash.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

#[cfg(target_os = "macos")]
pub fn of(pid: u32) -> Option<Process> {
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as libc::c_int;
    // SAFETY: the buffer is `size` bytes, and no more is written to it.
    let n = unsafe {
        let to = (&raw mut info).cast();
        libc::proc_pidinfo(pid.try_into().ok()?, libc::PROC_PIDTBSDINFO, 0, to, size)
    };
    if n != size {
        return None;
    }
    let name: Vec<u8> = info.pbi_comm.iter().map(|c| *c as u8).take_while(|c| *c != 0).collect();
    // Started to the microsecond: no two processes anywhere share that and the id.
    let started = format!("{}.{:06}", info.pbi_start_tvsec, info.pbi_start_tvusec);
    Some(Process {
        parent: info.pbi_ppid,
        name: String::from_utf8_lossy(&name).into_owned(),
        key: key(&[&pid.to_string(), &started]),
    })
}

#[cfg(target_os = "linux")]
pub fn of(pid: u32) -> Option<Process> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // "pid (name) state parent ...": the name may hold spaces and parentheses.
    let (head, rest) = stat.rsplit_once(')')?;
    let name = head.split_once('(')?.1.to_string();
    let fields: Vec<&str> = rest.split_whitespace().collect();
    // Which boot of which machine, and which container.
    let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    let space = std::fs::read_link(format!("/proc/{pid}/ns/pid")).ok()?;
    // The 22nd field of the line: when it started, in ticks since the boot.
    let (parent, started) = (fields.get(1)?.parse().ok()?, fields.get(19)?);
    let key = key(&[boot.trim(), &space.to_string_lossy(), &pid.to_string(), started]);
    Some(Process { parent, name, key })
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn of(_: u32) -> Option<Process> {
    None
}

/// The key of the process that started this one.
pub fn parent_key() -> Option<String> {
    #[cfg(unix)]
    return of(std::os::unix::process::parent_id()).map(|p| p.key);
    #[cfg(not(unix))]
    None
}

/// The key of process `pid`, if it runs this one itself or through a shell. Not when
/// anything else is between: another agent started from Claude Code has its variables.
pub fn runner_key(pid: u32) -> Option<String> {
    #[cfg(unix)]
    {
        let parent = std::os::unix::process::parent_id();
        let through_shell =
            || of(parent).is_some_and(|p| p.parent == pid && SHELLS.contains(&p.name.as_str()));
        if parent == pid || through_shell() {
            return of(pid).map(|p| p.key);
        }
    }
    let _ = pid;
    None
}

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
mod tests {
    use super::*;

    #[test]
    fn a_process_is_told_from_any_other() {
        let me = std::process::id();
        let mine = of(me).unwrap();
        assert_eq!(of(me).unwrap().key, mine.key);
        let parent = parent_key().unwrap();
        assert_ne!(parent, mine.key);
        assert_eq!(of(mine.parent).unwrap().key, parent);
        assert_eq!(runner_key(mine.parent), Some(parent));
        assert_eq!(runner_key(me), None);
        // The same id, started at another time or in another place.
        assert_ne!(key(&["boot", "ns", "42", "100"]), key(&["boot", "ns", "42", "101"]));
        assert_ne!(key(&["boot", "ns", "42", "100"]), key(&["boot", "other", "42", "100"]));
    }
}
