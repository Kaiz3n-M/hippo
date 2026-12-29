//! The first thread's stack is small on Windows (1 MB): hippo must not depend
//! on it. Here with half of that.
#![cfg(unix)]

use std::process::Command;

#[test]
fn a_small_first_stack_is_enough() {
    let home = std::env::temp_dir().join(format!("hippo-stack-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    for args in ["--version", "doctor", "project", "list"] {
        let out = Command::new("/bin/sh")
            .args(["-c", &format!("ulimit -s 512 && exec \"$0\" {args}"), env!("CARGO_BIN_EXE_hippo-mem")])
            .current_dir(&home)
            .env("HOME", &home)
            .env("HIPPO_HOME", home.join("h"))
            .env("HIPPO_NO_MODEL", "1")
            .env_remove("CLAUDE_CONFIG_DIR")
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!err.contains("overflowed its stack"), "hippo {args}: {err}");
        assert!(out.status.code().is_some(), "hippo {args} was killed: {err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}
