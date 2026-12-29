//! The `post-tool` hook through the real binary: a word to the agent after a
//! question dialog, and none while saving is paused.

use serde_json::{Value, json};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn hippo(home: &Path, args: &[&str], stdin: &str) -> String {
    let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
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
    prompt(&home, "a", "hippo-mem pause");
    assert_eq!(answered(&home, "a", "Biome"), "");
    assert_ne!(answered(&home, "b", "Biome"), "");
    prompt(&home, "a", "hippo-mem resume");
    assert_ne!(answered(&home, "a", "Biome"), "");
    // And in a shell for the project.
    hippo(&home, &["pause"], "");
    assert_eq!(answered(&home, "b", "Biome"), "");
    std::fs::remove_dir_all(&home).unwrap();
}

fn stop(home: &Path, session: &str) -> String {
    let ev =
        json!({"session_id": session, "cwd": home, "hook_event_name": "Stop", "stop_hook_active": false});
    let v: Value = serde_json::from_str(&hippo(home, &["hook", "stop"], &ev.to_string())).unwrap();
    v["reason"].as_str().unwrap_or_default().to_string()
}

/// The dialog speaks after the answer, the second look after a command, the
/// look back when the agent stops: never two of them at once, and the look
/// back asks only for what is not saved yet.
#[test]
fn the_look_back_and_the_dialog_do_not_ask_for_the_same() {
    let home = std::env::temp_dir().join(format!("hippo-dialog-back-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    let work = "Now fix the exporter and run its tests.";
    for s in ["a", "b", "c"] {
        for _ in 0..3 {
            prompt(&home, s, work);
            assert_eq!(stop(&home, s), "");
        }
    }
    // An answer asks by itself, and is no prompt: the look back does not come earlier for it.
    assert_ne!(answered(&home, "a", "Biome"), "");
    hippo(&home, &["remember", "The project uses Biome as its linter, decided by the user"], "");
    assert_eq!(stop(&home, "a"), "");
    prompt(&home, "a", work);
    let once = stop(&home, "a");
    assert!(once.contains("not saved yet") && once.matches("hippo-mem:").count() == 1, "{once}");
    assert!(!once.contains("just decided"), "{once}");
    assert_eq!(stop(&home, "a"), "", "asked once");
    // "Don't save this" typed into a dialog holds as in a prompt.
    assert_eq!(answered(&home, "b", "Biome. Don't save this."), "");
    for _ in 0..6 {
        prompt(&home, "b", work);
        assert_eq!(stop(&home, "b"), "");
    }
    prompt(&home, "c", work);
    assert!(stop(&home, "c").contains("not saved yet"));
    std::fs::remove_dir_all(&home).unwrap();
}
