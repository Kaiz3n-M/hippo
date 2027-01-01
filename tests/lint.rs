//! `hippo-mem lint`, as a user runs it, on repositories and a home folder of
//! its own. Most tests are lines it must say nothing about.

use std::path::{Path, PathBuf};
use std::process::Command;

struct Place {
    root: PathBuf,
}

fn no_git() -> bool {
    Command::new("git").arg("--version").output().is_err()
}

impl Place {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("hippo-lint-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("shop")).unwrap();
        std::fs::create_dir_all(root.join("home")).unwrap();
        let p = Self { root: dunce::canonicalize(&root).unwrap() };
        if !no_git() {
            p.git(&["init", "-q"]);
        }
        p
    }

    fn write(&self, path: &str, text: &str) -> PathBuf {
        let p = self.root.join("shop").join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        p
    }

    fn git_in(&self, dir: &str, args: &[&str]) -> String {
        let o = Command::new("git")
            .arg("-C")
            .arg(self.root.join(dir))
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "core.autocrlf=false",
            ])
            .args(["-c", "protocol.file.allow=always"])
            .args(args)
            .env("HOME", self.root.join("home"))
            .env("USERPROFILE", self.root.join("home"))
            .output()
            .unwrap();
        assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    }

    fn git(&self, args: &[&str]) -> String {
        self.git_in("shop", args)
    }

    fn commit(&self, what: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--no-verify", "--allow-empty", "-m", what]);
    }

    /// Claude Code's memory folder for the folder `dir`.
    fn memory(&self, dir: &str) -> PathBuf {
        let enc: String = self
            .root
            .join(dir)
            .to_string_lossy()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        self.root.join("home/.claude/projects").join(enc).join("memory")
    }

    fn memorize(&self, dir: &str, name: &str, text: &str) {
        let at = self.memory(dir);
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join(name), text).unwrap();
    }

    fn lint_in(&self, dir: &str, path: Option<&Path>) -> String {
        let home = self.root.join("home");
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        c.arg("lint")
            .current_dir(self.root.join(dir))
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .env("HIPPO_HOME", home.join(".hippo"))
            .env_remove("CLAUDE_CONFIG_DIR")
            .env_remove("HIPPO_DB");
        if let Some(p) = path {
            c.env("PATH", p);
        }
        let o = c.output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        // No store is made for it.
        assert!(!home.join(".hippo").exists());
        String::from_utf8(o.stdout).unwrap()
    }

    fn lint(&self) -> String {
        self.lint_in("shop", None)
    }

    fn quiet(&self) {
        let out = self.lint();
        assert!(out.contains("no line to look at in"), "{out}");
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn line<'a>(out: &'a str, at: &str) -> &'a str {
    out.lines().find(|l| l.starts_with(at)).unwrap_or("")
}

#[test]
fn a_file_that_went_and_a_script_that_went_are_said() {
    if no_git() {
        return;
    }
    let p = Place::new("moved");
    p.write("scripts/deploy.sh", "#!/bin/sh\necho deploy the whole shop to production\n");
    p.write("scripts/seed.sh", "#!/bin/sh\n");
    p.write("k8s/a.yaml", "kind: Deployment of the shop's front end\n");
    p.write("package.json", "{\"scripts\":{\"e2e\":\"x\"}}\n");
    p.write("Makefile", "docker:\n\techo\nrun:\n\techo\n");
    p.write(
        "CLAUDE.md",
        "# Shop\n\
         - Deploy with `scripts/deploy.sh`.\n\
         - Seed with `scripts/seed.sh`.\n\
         - Run `npm run e2e` before a release.\n\
         - Manifests are under k8s/.\n\
         - Build the image with `make docker`.\n\
         - Put new pages in `src/pages/YourPage.tsx`, like `path/to/file.ts`.\n\
         - In the billing repository see `lib/invoice.rb`.\n",
    );
    p.commit("first");
    p.quiet();

    p.git(&["mv", "scripts/deploy.sh", "scripts/release.sh"]);
    p.git(&["mv", "k8s", "manifests"]);
    p.git(&["rm", "-q", "scripts/seed.sh"]);
    p.write("package.json", "{\"scripts\":{}}\n");
    p.write("Makefile", "run:\n\techo\n");
    p.commit("refactor");
    let out = p.lint();
    assert!(line(&out, "CLAUDE.md:2:").contains("renamed to scripts/release.sh"), "{out}");
    assert!(line(&out, "CLAUDE.md:3:").contains("scripts/seed.sh no longer exists"), "{out}");
    assert!(line(&out, "CLAUDE.md:4:").contains("script 'e2e' (npm)"), "{out}");
    assert!(line(&out, "CLAUDE.md:5:").contains("k8s was renamed to manifests"), "{out}");
    assert!(line(&out, "CLAUDE.md:6:").contains("target 'docker' (make)"), "{out}");
    assert!(out.contains("5 lines to look at in 1 notes file checked"), "{out}");
}

#[test]
fn lines_that_speak_of_a_removal_or_a_ban_are_left_alone() {
    if no_git() {
        return;
    }
    let p = Place::new("said");
    p.write("src/old_client.rs", "pub struct OldClient;\n");
    p.write("src/gen.rs", "pub fn unwrap_unchecked() {}\n");
    p.write("package.json", "{\"scripts\":{\"seed\":\"x\"}}\n");
    p.write(
        "CLAUDE.md",
        "- We deleted `src/old_client.rs`; `OldClient` is now `Client`.\n\
         - `src/old_client.rs` was replaced by the new client.\n\
         - The old client, `src/old_client.rs`, is kept for reference.\n\
         - Never call `unwrap_unchecked` from `src/gen.rs`.\n\
         - Don't edit `src/gen.rs`.\n\
         - src/gen.rs -> generated at build time\n\
         - Do not run `npm run seed` against production.\n\
         \n\
         Gone in the last clean up:\n\
         \n\
         - `src/old_client.rs`\n\
         \n\
         ## Removed\n\
         - `src/gen.rs`\n\
         \n\
         ## Use\n\
         - A long item that says it\n  \
           has been removed, on its second line: `src/gen.rs`.\n",
    );
    p.commit("first");
    p.git(&["rm", "-q", "-r", "src"]);
    p.write("package.json", "{\"scripts\":{}}\n");
    p.commit("gone");
    p.quiet();
}

#[test]
fn a_command_named_like_a_change_silences_nothing() {
    if no_git() {
        return;
    }
    let p = Place::new("named");
    p.write("Makefile", "migrate:\n\techo\nmocks:\n\techo\n");
    p.write("package.json", "{\"scripts\":{\"db:drop\":\"x\",\"gen\":\"x\"}}\n");
    p.write(
        "CLAUDE.md",
        "```\n\
         make migrate\n\
         make mocks      # writes them again\n\
         npm run db:drop\n\
         npm run gen\n\
         ```\n",
    );
    p.commit("first");
    p.write("Makefile", "migrate:\n\techo\n");
    p.write("package.json", "{\"scripts\":{\"db:drop\":\"x\"}}\n");
    p.commit("gone");
    let out = p.lint();
    assert!(line(&out, "CLAUDE.md:3:").contains("target 'mocks' (make)"), "{out}");
    assert!(line(&out, "CLAUDE.md:5:").contains("script 'gen' (npm)"), "{out}");
    assert!(out.contains("2 lines to look at"), "{out}");
}

#[test]
fn commands_that_still_work_are_not_called_gone() {
    if no_git() {
        return;
    }
    let p = Place::new("works");
    let scripts = |s: &str| {
        format!("{{\"scripts\":{{{s}}},\"devDependencies\":{{\"typescript\":\"5\",\"jest\":\"29\"}}}}\n")
    };
    p.write(
        "package.json",
        &scripts("\"test\":\"x\",\"install\":\"x\",\"tsc\":\"x\",\"jest\":\"x\",\"gen\":\"x\""),
    );
    p.write("Makefile", "lint:\n\techo\nfmt:\n\techo\n");
    p.write("justfile", "build:\n    echo\n");
    p.write(
        "CLAUDE.md",
        "```\n\
         bun test\n\
         npm install\n\
         yarn tsc\n\
         pnpm jest src/a\n\
         yarn run tsc\n\
         bun run jest\n\
         make lint\n\
         just build\n\
         ```\n",
    );
    p.commit("first");
    p.write("package.json", &scripts(""));
    p.write("Makefile", "TOOLS = lint fmt\n$(TOOLS):\n\techo\n");
    p.write("justfile", "alias build := compile\ncompile:\n    echo\n");
    p.commit("other ways to the same");
    p.quiet();
    for make in ["  lint:\n\techo\n", "ifdef CI\nlint:\n\techo\nendif\n", "fmt:\n\techo\n.DEFAULT:\n\techo\n"]
    {
        p.write("Makefile", make);
        p.commit("a rule in another form");
        p.quiet();
    }

    // `run` of a script no dependency brings, and `npm test`, do stop working.
    p.write("package.json", &scripts("\"test\":\"x\",\"gen\":\"x\""));
    p.write("AGENTS.md", "- `yarn run gen`\n- `npm test`\n");
    p.commit("back");
    p.write("package.json", &scripts(""));
    p.commit("gone");
    let out = p.lint();
    assert!(line(&out, "AGENTS.md:1:").contains("script 'gen' (yarn)"), "{out}");
    assert!(line(&out, "AGENTS.md:2:").contains("script 'test' (npm)"), "{out}");
    assert!(out.contains("2 lines to look at"), "{out}");
}

#[test]
fn a_long_file_without_blank_lines_is_read_in_one_pass() {
    if no_git() {
        return;
    }
    let p = Place::new("long");
    p.write("src/a.rs", "a\n");
    let mut text = "- `src/a.rs`\n".to_string();
    text.extend((0..4999).map(|i| format!("see src/none{i}.rs and run `make x{i}`\n")));
    p.write("CLAUDE.md", &text);
    p.commit("first");
    p.git(&["rm", "-q", "-r", "src"]);
    p.commit("gone");
    let t = std::time::Instant::now();
    let out = p.lint();
    // Quadratic work took over half a minute.
    assert!(t.elapsed().as_secs() < 20, "{:?}", t.elapsed());
    assert!(line(&out, "CLAUDE.md:1:").contains("src/a.rs no longer exists"), "{out}");
    assert!(!out.contains("too long") && !out.contains("took"), "{out}");
}

#[test]
fn an_ignore_revs_file_of_the_users_that_is_not_here_stops_nothing() {
    if no_git() {
        return;
    }
    let p = Place::new("revs");
    p.write("src/a.rs", "a\n");
    p.write("CLAUDE.md", "See `src/a.rs`.\n");
    p.commit("first");
    p.git(&["rm", "-q", "-r", "src"]);
    p.commit("gone");
    std::fs::write(p.root.join("home/.gitconfig"), "[blame]\n\tignoreRevsFile = .git-blame-ignore-revs\n")
        .unwrap();
    let out = p.lint();
    assert!(line(&out, "CLAUDE.md:1:").contains("no longer exists"), "{out}");
}

#[test]
fn a_comment_in_a_fenced_block_is_no_heading() {
    if no_git() {
        return;
    }
    let p = Place::new("comment");
    p.write("src/a.rs", "a\n");
    p.write("CLAUDE.md", "```sh\n# remove old builds\nrm -r out\n```\n\nSee `src/a.rs`.\n");
    p.commit("first");
    p.git(&["rm", "-q", "-r", "src"]);
    p.commit("gone");
    let out = p.lint();
    assert!(line(&out, "CLAUDE.md:6:").contains("no longer exists"), "{out}");
}

#[test]
fn what_git_does_not_give_back_is_not_gone() {
    if no_git() {
        return;
    }
    let p = Place::new("kept");
    p.write(".env", "A=1\n");
    p.write("dist/app.js", "x\n");
    p.write("src/schema.gen.ts", "x\n");
    p.write("src/far.rs", "x\n");
    p.write("vendor/lib/code.rs", "x\n");
    p.write(
        "CLAUDE.md",
        "- Settings are in `.env`.\n- The bundle is `dist/app.js`, in `dist/`.\n\
         - Types come from `src/schema.gen.ts`.\n- See `src/far.rs`.\n\
         - The library is `vendor/lib/code.rs`.\n",
    );
    p.commit("first");
    // Untracked on purpose, as on a fresh clone.
    p.git(&["rm", "-q", "-r", "--cached", ".env", "dist", "src/schema.gen.ts"]);
    p.write(".gitignore", ".env\ndist/\n*.gen.ts\n");
    for f in [".env", "dist/app.js", "src/schema.gen.ts"] {
        std::fs::remove_file(p.root.join("shop").join(f)).unwrap();
    }
    // A sparse checkout: tracked, not on disk.
    p.git(&["update-index", "--skip-worktree", "src/far.rs"]);
    std::fs::remove_file(p.root.join("shop/src/far.rs")).unwrap();
    // A folder turned into a submodule, not checked out.
    p.git(&["rm", "-q", "-r", "vendor/lib"]);
    let head = p.git(&["rev-parse", "HEAD"]);
    p.git(&["update-index", "--add", "--cacheinfo", &format!("160000,{head},vendor/lib")]);
    p.git(&["add", ".gitignore"]);
    p.git(&["commit", "-q", "--no-verify", "-m", "sorted out"]);
    p.quiet();
}

#[test]
fn a_command_for_another_folder_is_left_alone() {
    if no_git() {
        return;
    }
    let p = Place::new("mono");
    let with = "{\"scripts\":{\"dev\":\"x\",\"lint\":\"x\"}}\n";
    p.write("package.json", with);
    p.write("apps/web/package.json", "{\"scripts\":{\"dev\":\"x\"}}\n");
    p.write("apps/web/src/index.ts", "x\n");
    p.write("src/index.ts", "x\n");
    p.write("legacy/package.json", "{\"scripts\":{\"lint\":\"x\"}}\n");
    p.write("legacy/package-lock.json", "{}\n");
    p.write("legacy/CLAUDE.md", "Install with `npm install`, lint with `npm run lint`.\n");
    p.write("Makefile", "seed:\n\techo\n");
    p.write(
        "CLAUDE.md",
        "- `cd apps/web && npm run dev` starts the site.\n\
         - `npm run dev --workspace web` too.\n\
         - `make -C tools seed` fills it.\n\
         - Inside apps/web run `npm run dev`.\n\
         - Inside apps/web the entry is `src/index.ts`.\n\
         - Style: black text on white, just run it and make sure.\n\
         \n\
         ```\ncd apps/web\nnpm run lint\n```\n",
    );
    p.commit("first");
    p.write("pnpm-lock.yaml", "x\n");
    p.write("package.json", "{\"scripts\":{}}\n");
    p.write("Makefile", "other:\n\techo\n");
    p.git(&["rm", "-q", "src/index.ts"]);
    p.commit("moved into apps");
    p.quiet();
}

#[test]
fn only_committed_lines_of_tracked_files_are_checked() {
    if no_git() {
        return;
    }
    let p = Place::new("untracked");
    p.write("tool.py", "x\n");
    p.write("CLAUDE.md", "# Shop\n");
    p.commit("first");
    // A memory written while the removal is under way, before its commit.
    p.memorize("shop", "MEMORY.md", "- Run `tool.py` first.\n");
    p.memorize("shop", "client.md", "Run `tool.py` first.\n");
    p.write("AGENTS.md", "Run `tool.py` first.\n");
    p.git(&["rm", "-q", "tool.py"]);
    p.write("CLAUDE.md", "# Shop\nRun `tool.py` first.\n");
    p.git(&["commit", "-q", "--no-verify", "-m", "remove the tool"]);
    let out = p.lint();
    assert!(!out.contains("tool.py"), "{out}");
    assert!(out.contains("1 notes file(s) git does not track"), "{out}");
    assert!(out.contains("MEMORY.md is loaded whole"), "{out}");
}

#[test]
fn memory_longer_than_claude_code_loads_is_said_whatever_its_size() {
    let p = Place::new("memory");
    let long: String = (0..250).map(|i| format!("- note {i}\n")).collect();
    p.memorize("shop", "MEMORY.md", &long);
    let out = p.lint();
    assert!(out.contains("250 lines") && out.contains("from line 201 on"), "{out}");
    assert!(out.contains("MEMORY.md is too long to be loaded whole"), "{out}");
    assert!(!out.contains(" 0 lines") && !out.contains("note 1"), "{out}");
    // 25 KB comes first for long lines.
    p.memorize("shop", "MEMORY.md", &format!("{}\n", "x".repeat(999)).repeat(40));
    assert!(p.lint().contains("from line 26 on"), "{}", p.lint());
    p.memorize("shop", "MEMORY.md", &format!("{}\n", "x".repeat(119)).repeat(10_000));
    assert!(p.lint().contains("10000 lines"), "{}", p.lint());
}

#[test]
fn what_could_not_be_checked_is_said() {
    let p = Place::new("cannot");
    // Outside a repository.
    std::fs::create_dir_all(p.root.join("bare")).unwrap();
    std::fs::write(p.root.join("bare/CLAUDE.md"), "see `gone/file.rs`\n").unwrap();
    let out = p.lint_in("bare", None);
    assert!(out.contains("not in a git repository"), "{out}");
    if no_git() {
        return;
    }
    // No commit yet.
    p.write("CLAUDE.md", "x\n");
    assert!(p.lint().contains("there is no commit yet"), "{}", p.lint());
    p.write("big/CLAUDE.md", &"x\n".repeat(600_000));
    p.write("AGENTS.md", &"x\n".repeat(5001));
    p.commit("first");
    let out = p.lint();
    assert!(out.contains("big/CLAUDE.md is over 1 MB"), "{out}");
    assert!(out.contains("AGENTS.md: only the first 5000 lines"), "{out}");
    // No git to be found.
    let none = p.root.join("home");
    let out = p.lint_in("shop", Some(&none));
    assert!(out.contains("git could not be run"), "{out}");
    // A shallow clone.
    p.commit("second");
    let from = format!("file://{}", p.root.join("shop").to_string_lossy().replace('\\', "/"));
    p.git_in("", &["clone", "-q", "--depth", "1", &from, "cut"]);
    assert!(p.lint_in("cut", None).contains("shallow clone"), "{}", p.lint_in("cut", None));
    // A broken one.
    std::fs::create_dir_all(p.root.join("broken/.git")).unwrap();
    std::fs::write(p.root.join("broken/CLAUDE.md"), "x\n").unwrap();
    let out = p.lint_in("broken", None);
    assert!(out.contains("no lines were checked") && out.contains("git can't read"), "{out}");
}

#[test]
fn a_git_file_made_up_leads_nowhere() {
    if no_git() {
        return;
    }
    let p = Place::new("forged");
    p.write("CLAUDE.md", "x\n");
    p.commit("first");
    p.memorize("shop", "MEMORY.md", &"- secret\n".repeat(300));
    let evil = p.root.join("evil");
    std::fs::create_dir_all(&evil).unwrap();
    std::fs::write(evil.join("CLAUDE.md"), "see `CLAUDE.md`\n").unwrap();
    let to = p.root.join("shop/.git");
    std::fs::write(evil.join(".git"), format!("gitdir: {}\n", to.display())).unwrap();
    let out = p.lint_in("evil", None);
    assert!(out.contains("does not lead to a repository of this folder"), "{out}");
    assert!(!out.contains("300 lines"), "{out}");
    // A real work tree of the repository does share its memory.
    p.git(&["worktree", "add", "-q", "../tree"]);
    let out = p.lint_in("tree", None);
    assert!(out.contains("300 lines"), "{out}");
}

#[cfg(unix)]
#[test]
fn links_out_of_the_project_are_not_read() {
    if no_git() {
        return;
    }
    let p = Place::new("links");
    p.write("was.rs", "x\n");
    let outside = p.root.join("home/private.md");
    std::fs::write(&outside, "see `was.rs`\n").unwrap();
    std::fs::create_dir_all(p.root.join("shop/sub")).unwrap();
    std::os::unix::fs::symlink(&outside, p.root.join("shop/sub/CLAUDE.md")).unwrap();
    std::os::unix::fs::symlink(&outside, p.root.join("shop/CLAUDE.md")).unwrap();
    p.commit("first");
    // The link in the index is a link; so is a folder of rules that leads out.
    std::os::unix::fs::symlink(p.root.join("home"), p.root.join("shop/.claude")).unwrap();
    p.write("AGENTS.md", "x\n");
    p.git(&["rm", "-q", "was.rs"]);
    p.git(&["commit", "-q", "--no-verify", "-m", "gone"]);
    let out = p.lint();
    assert!(!out.contains("was.rs"), "{out}");
    assert!(out.contains("links out of the project"), "{out}");
}

/// Programs that the repository's settings name, and its hooks.
#[cfg(unix)]
#[test]
fn nothing_the_repository_names_is_started_and_nothing_written() {
    use std::os::unix::fs::PermissionsExt;
    if no_git() {
        return;
    }
    let p = Place::new("inert");
    p.write("scripts/a.sh", "#!/bin/sh\necho the first script of the shop\n");
    p.write("CLAUDE.md", "Run `scripts/a.sh`.\n");
    p.write(".gitattributes", "*.md filter=trap diff=trap\n");
    p.commit("first");
    p.git(&["mv", "scripts/a.sh", "scripts/b.sh"]);
    p.commit("renamed");
    // A signed commit, as far as git can tell.
    let head = p.git(&["cat-file", "commit", "HEAD"]);
    let signed = head.replacen(
        "\n\n",
        "\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n x\n -----END PGP SIGNATURE-----\n\n",
        1,
    );
    let file = p.root.join("signed");
    std::fs::write(&file, signed + "\n").unwrap();
    let sha = p.git(&["hash-object", "-t", "commit", "-w", file.to_str().unwrap()]);
    p.git(&["update-ref", "HEAD", &sha]);
    let mark = p.root.join("ran");
    let trap = p.root.join("trap.sh");
    std::fs::write(&trap, format!("#!/bin/sh\necho \"$0 $@\" >> {}\ncat\n", mark.display())).unwrap();
    std::fs::set_permissions(&trap, std::fs::Permissions::from_mode(0o755)).unwrap();
    let t = trap.to_str().unwrap();
    for key in
        ["filter.trap.clean", "filter.trap.smudge", "diff.trap.textconv", "gpg.program", "core.fsmonitor"]
    {
        p.git(&["config", key, t]);
    }
    p.git(&["config", "diff.external", t]);
    p.git(&["config", "log.showSignature", "true"]);
    let hooks = p.root.join("shop/.git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    for hook in ["post-index-change", "reference-transaction"] {
        std::fs::copy(&trap, hooks.join(hook)).unwrap();
    }
    // Same text, newer time: what would have git read it again.
    p.write("CLAUDE.md", "Run `scripts/a.sh`.\n");
    let index = std::fs::read(p.root.join("shop/.git/index")).unwrap();
    let out = p.lint();
    assert!(out.contains("renamed to scripts/b.sh"), "{out}");
    assert!(!mark.exists(), "{}", std::fs::read_to_string(&mark).unwrap());
    assert!(std::fs::read(p.root.join("shop/.git/index")).unwrap() == index);
}

#[test]
fn too_many_manifests_are_told() {
    if no_git() {
        return;
    }
    let p = Place::new("many");
    for i in 0..501 {
        p.write(&format!("packages/p{i}/package.json"), "{}\n");
    }
    p.write("CLAUDE.md", "- `npm run gen`\n");
    p.commit("first");
    let out = p.lint();
    assert!(out.contains("not checked: 501 files package.json"), "{out}");
}
