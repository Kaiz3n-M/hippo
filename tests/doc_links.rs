//! A link from one file of the repository to another leads somewhere. Only the file is
//! looked for, not the heading after `#`.

use std::path::{Path, PathBuf};

fn markdown(dir: &Path, out: &mut Vec<PathBuf>) {
    for f in std::fs::read_dir(dir).unwrap().flatten() {
        let path = f.path();
        if f.file_type().unwrap().is_dir() {
            markdown(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

/// The targets of `[words](target)` and `![words](target)`, outside of code.
fn targets(text: &str) -> Vec<String> {
    let mut fenced = false;
    let mut out = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            // Every other part of a line stands between backticks.
            let prose: String = line.split('`').step_by(2).collect();
            let after = prose.split("](").skip(1);
            out.extend(after.filter_map(|a| a.split([')', ' ']).next()).map(String::from));
        }
    }
    out
}

#[test]
fn links_between_the_files_of_the_repository_lead_somewhere() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("README.md")];
    markdown(&root.join("docs"), &mut files);
    markdown(&root.join("eval"), &mut files);
    let mut dead = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        for to in targets(&text) {
            let path = to.split('#').next().unwrap_or_default();
            // A heading of the same file, or somewhere else altogether.
            if path.is_empty() || path.contains(':') {
                continue;
            }
            if !file.parent().unwrap().join(path).exists() {
                dead.push(format!("{}: {to}", file.strip_prefix(root).unwrap().display()));
            }
        }
    }
    assert!(dead.is_empty(), "links to files that are not there:\n{}", dead.join("\n"));
}
