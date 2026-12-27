//! The `post-tool` hook through the real binary: a word to the agent after a
//! question dialog, and none while saving is paused.

use serde_json::{Value, json};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn hippo(home: &Path, args: &[&str], stdin: &str) -> String {
    let mut c = Command::new(env!("CARGO_BIN_EXE_hippo"))
        .args(args)
        .env("HIPPO_HOME", home)
        .env("HIPPO_NO_MODEL", "1")
        .env_remove("HIPPO_DB")
        .current_dir(home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    c.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    let out = c.wait_with_output().unwrap();
    assert!(out.status.success(), "{args:?}");
    String::from_utf8(out.stdout).unwrap()
}

fn answered(home: &Path, session: &str, answer: &str) -> String {
    let answers = json!({"Which linter should the project use?": answer});
    let ev = json!({"session_id": session, "cwd": home, "hook_event_name": "PostToolUse", "tool_name": "AskUserQuestion",
                    "tool_input": {"answers": answers}, "tool_response": {"answers": answers, "annotations": {}}});
    hippo(home, &["hook", "post-tool"], &ev.to_string())
}

fn prompt(home: &Path, session: &str, text: &str) {
    let ev =
        json!({"session_id": session, "cwd": home, "hook_event_name": "UserPromptSubmit", "prompt": text});
    hippo(home, &["hook", "prompt"], &ev.to_string());
}

#[test]
fn a_dialogs_answer_is_offered_for_keeping_unless_saving_is_paused() {
    let home = std::env::temp_dir().join(format!("hippo-dialog-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    // Before anything is stored, and without making a database.
    let v: Value = serde_json::from_str(&answered(&home, "a", "Biome")).unwrap();
    let h = &v["hookSpecificOutput"];
    assert_eq!(h["hookEventName"], "PostToolUse");
    let text = h["additionalContext"].as_str().unwrap();
    assert!(text.contains("remember") && !text.contains("Biome"), "{text}");
    assert!(v.get("decision").is_none());
    assert_eq!(answered(&home, "a", "Biome, for now"), "");
    // The user's switch holds for the session it was typed in.
    prompt(&home, "a", "hippo pause");
    assert_eq!(answered(&home, "a", "Biome"), "");
    assert_ne!(answered(&home, "b", "Biome"), "");
    prompt(&home, "a", "hippo resume");
    assert_ne!(answered(&home, "a", "Biome"), "");
    // And in a shell for the project.
    hippo(&home, &["pause"], "");
    assert_eq!(answered(&home, "b", "Biome"), "");
    std::fs::remove_dir_all(&home).unwrap();
}
