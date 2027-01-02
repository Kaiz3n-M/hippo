use super::*;
use std::path::PathBuf;

fn repo(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hippo-stack-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, body) in files {
        let p = dir.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }
    dir
}

const PKG: &str = r#"{
  "name": "shop", "packageManager": "pnpm@9.1.0",
  "engines": {"node": ">=18"},
  "scripts": {"test": "vitest run", "lint": "eslint ."},
  "dependencies": {"next": "^14.2.3", "react": "^18.3.1", "@prisma/client": "^5.14.0", "lodash": "^4.17.21",
                   "@sentry/nextjs": "^8.0.0", "postcss": "^8.4.0", "dotenv": "^16.0.0"},
  "devDependencies": {"vitest": "^1.6.0", "typescript": "^5.4.0", "@types/react": "^18.3.0",
                      "tailwindcss": "^3.4.0", "prettier": "^3.2.0"}
}"#;

fn texts(facts: &[Fact]) -> Vec<&str> {
    facts.iter().map(|f| f.text.as_str()).collect()
}

#[test]
fn a_node_app_reads_as_a_few_plain_facts() {
    let root = repo(
        "node",
        &[
            ("package.json", PKG),
            ("pnpm-lock.yaml", "lockfileVersion: 9"),
            ("package-lock.json", "{}"),
            (".nvmrc", "20\n"),
            ("playwright.config.ts", "export default {}"),
            (".github/workflows/ci.yml", "on: push"),
            (
                "docker-compose.yml",
                "services:\n  db:\n    image: postgres:16-alpine\n  cache:\n    image: redis:7\n",
            ),
            (".env", "DATABASE_URL=postgres://admin:hunter2@db/prod\nSTRIPE_KEY=sk_live_abc"),
        ],
    );
    let f = detect(&root);
    let t = texts(&f);
    assert!(f.len() <= MAX_FACTS);
    assert_eq!(
        t[0], "The project's package manager is pnpm 9.1.0 (packageManager in package.json).",
        "{t:#?}"
    );
    assert!(t.contains(&"The project's Node version is 20 (.nvmrc)."), "{t:#?}");
    assert!(t.contains(&"The project is written in TypeScript."), "{t:#?}");
    assert!(t.contains(&"The project is built on Next.js 14 (package.json)."), "{t:#?}");
    assert!(t.contains(&"The project's tests run with Vitest (package.json)."), "{t:#?}");
    assert!(
        t.contains(&"The project's end-to-end (e2e) tests run with Playwright (playwright.config.ts)."),
        "{t:#?}"
    );
    assert!(t.contains(&"The project's database is Postgres 16 (docker-compose.yml)."), "{t:#?}");
    assert!(t.contains(&"The project's CI runs on GitHub Actions (.github/workflows)."), "{t:#?}");
    // Nothing from .env, no utility libraries, no PostCSS or dotenv.
    let all = t.join(" ");
    for no in ["hunter2", "sk_live", "lodash", "PostCSS", "postcss", "dotenv", "npm ("] {
        assert!(!all.contains(no), "{no} in {all}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn monorepo_packages_and_other_ecosystems() {
    let root = repo(
        "mono",
        &[
            (
                "package.json",
                r#"{"name":"m","private":true,"workspaces":["apps/*"],"devDependencies":{"turbo":"^2"}}"#,
            ),
            ("yarn.lock", ""),
            (
                "apps/web/package.json",
                r#"{"dependencies":{"vue":"^3.4.0"},"devDependencies":{"jest":"^29"}}"#,
            ),
            (
                "apps/api/pyproject.toml",
                "[project]\nrequires-python = \">=3.12\"\ndependencies = [\"fastapi>=0.110\", \"sqlalchemy[asyncio]>=2.0\"]\n[tool.ruff]\nline-length = 100\n",
            ),
            ("apps/api/uv.lock", ""),
            (
                "services/billing/go.mod",
                "module x\n\ngo 1.22\n\nrequire (\n\tgithub.com/gin-gonic/gin v1.9.1\n\tgorm.io/gorm v1.25.0\n\tgolang.org/x/sync v0.7.0 // indirect\n)\n",
            ),
            (
                "infra/main.tf",
                "terraform {\n required_providers {\n  aws = { source = \"hashicorp/aws\" }\n }\n}\n",
            ),
        ],
    );
    let f = detect(&root);
    let t = texts(&f);
    let all = t.join("\n");
    assert!(all.contains("The project's package manager is yarn (yarn.lock)."), "{all}");
    assert!(all.contains("Turborepo") && all.contains("Yarn workspaces"), "{all}");
    assert!(all.contains("Vue 3 (apps/web/package.json)"), "{all}");
    assert!(all.contains("FastAPI 0.110 (apps/api/pyproject.toml) and Gin (services"), "{all}");
    assert!(all.contains("Gin"), "{all}");
    assert!(all.contains("Python version is 3.12+ (apps/api/pyproject.toml)"), "{all}");
    assert!(all.contains("Go version is 1.22"), "{all}");
    assert!(all.contains("Terraform") && all.contains("AWS"), "{all}");
    assert!(all.contains("uv"), "{all}");
    assert!(f.len() <= MAX_FACTS);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn user_memories_win_over_manifest_facts() {
    let root = repo("conflict", &[("package.json", PKG), ("pnpm-lock.yaml", "")]);
    let mut e = Engine::in_memory(None).unwrap();
    e.remember("shop", "The staging API listens on port 8443", None, &[], None).unwrap();
    let r = refresh(&mut e, "shop", &root, false).unwrap();
    assert!(r.added >= 5 && !r.cached);
    let pm = live_text(&e, "shop", "manifest.package-manager").unwrap();
    assert!(pm.is_some_and(|t| t.contains("pnpm")));
    // Nothing changed: the cache answers.
    let r = refresh(&mut e, "shop", &root, false).unwrap();
    assert!(r.cached && r.added == 0);
    // The user says otherwise; the next session start drops the fact.
    e.remember("shop", "We're migrating from pnpm to bun this quarter", None, &[], None).unwrap();
    let r = refresh(&mut e, "shop", &root, false).unwrap();
    assert!(r.cached && r.removed >= 1);
    assert_eq!(live_text(&e, "shop", "manifest.package-manager").unwrap(), None);
    // A mention that is no statement about using a tool does not count.
    e.remember("shop", "Fixed the flaky jest snapshot by mocking Date", None, &[], None).unwrap();
    refresh(&mut e, "shop", &root, false).unwrap();
    assert!(live_text(&e, "shop", "manifest.test-runner").unwrap().is_some());
    // Still kept out after a full read.
    let r = refresh(&mut e, "shop", &root, true).unwrap();
    assert!(r.facts.iter().any(|(f, k)| f.key == "manifest.package-manager" && k.is_some()));
    assert_eq!(live_text(&e, "shop", "manifest.package-manager").unwrap(), None);
    let _ = std::fs::remove_dir_all(&root);
}

/// `tidy` may put a note of the user's behind a fact. The fact goes by itself
/// with the manifest's line, and the note does not go with it.
#[test]
fn a_note_behind_a_fact_outlives_it() {
    let root = repo("behind", &[("package.json", PKG)]);
    let mut e = Engine::in_memory(None).unwrap();
    refresh(&mut e, "shop", &root, false).unwrap();
    let id = |e: &Engine, key: &str| -> i64 {
        let q = "SELECT id FROM memories WHERE key = ?1 AND superseded_by IS NULL";
        e.conn().query_row(q, [key], |r| r.get(0)).unwrap()
    };
    let mine = e.remember("shop", "Releases are cut on Tuesdays", None, &[], None).unwrap().id;
    let fact = id(&e, "manifest.test-runner");
    e.merge(fact, &[mine]).unwrap();
    // A new version of the line, then none, then no facts at all.
    let write = |s: String| std::fs::write(root.join("package.json"), s).unwrap();
    write(PKG.replace("\"vitest\": \"^1.6.0\"", "\"jest\": \"^29.7.0\"").replace("vitest run", "jest"));
    refresh(&mut e, "shop", &root, false).unwrap();
    assert_ne!(id(&e, "manifest.test-runner"), fact);
    let there = |e: &mut Engine| e.list("shop", 99, None).unwrap().iter().any(|m| m.id == mine);
    assert!(!there(&mut e));
    write("{\"name\": \"shop\", \"packageManager\": \"pnpm@9.1.0\"}".into());
    refresh(&mut e, "shop", &root, false).unwrap();
    assert!(live_text(&e, "shop", "manifest.test-runner").unwrap().is_none() && there(&mut e));
    e.merge(id(&e, "manifest.package-manager"), &[mine]).unwrap();
    clear(&mut e, "shop").unwrap();
    assert!(there(&mut e) && e.list("shop", 99, None).unwrap().len() == 1);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_imported_fact_is_one_of_the_manifests_too() {
    let said = |v: &str| format!("{{\"name\": \"shop\", \"packageManager\": \"{v}\"}}");
    let root = repo("imported", &[("package.json", &said("yarn@4.0.0"))]);
    let write = |s: String| std::fs::write(root.join("package.json"), s).unwrap();
    let key = "manifest.package-manager";
    let mut e = Engine::in_memory(None).unwrap();
    refresh(&mut e, "shop", &root, false).unwrap();
    let import = |e: &mut Engine| {
        e.source = crate::engine::source::IMPORT;
        let text = "The project's package manager is pnpm 9.0.0 (packageManager in package.json).";
        e.remember("shop", text, Some(key), &[], None).unwrap();
        e.source = crate::engine::source::CLI;
    };
    // The manifests say what holds, though no file changed.
    import(&mut e);
    refresh(&mut e, "shop", &root, false).unwrap();
    assert!(live_text(&e, "shop", key).unwrap().unwrap().contains("yarn"));
    // And nothing comes back when they say no more.
    write("{\"name\": \"shop\"}".into());
    refresh(&mut e, "shop", &root, false).unwrap();
    assert_eq!(live_text(&e, "shop", key).unwrap(), None);
    import(&mut e);
    refresh(&mut e, "shop", &root, false).unwrap();
    assert_eq!(live_text(&e, "shop", key).unwrap(), None);
    // What the user saved under such a key is theirs.
    e.remember("shop", "We use bun here", Some(key), &[], None).unwrap();
    refresh(&mut e, "shop", &root, true).unwrap();
    assert_eq!(live_text(&e, "shop", key).unwrap().as_deref(), Some("We use bun here"));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_own_note_under_a_key_of_hippos_survives_export_and_import() {
    let key = "manifest.package-manager";
    let mut there = Engine::in_memory(None).unwrap();
    there.source = crate::engine::source::CLI;
    for (k, t) in
        [(key, "Yarn is what we take here"), ("manifest.deploy", "Deploys go out by hand on Fridays")]
    {
        there.remember("shop", t, Some(k), &[], None).unwrap();
    }
    let mut file = Vec::new();
    crate::transfer::export(&mut there, None, false, &mut file).unwrap();
    for (pkg, known) in [(true, true), (true, false), (false, true), (false, false)] {
        let root = repo("own", &[("package.json", if pkg { PKG } else { "{\"name\": \"shop\"}" })]);
        let mut e = Engine::in_memory(None).unwrap();
        crate::transfer::import(&mut e, &file[..], None, false).unwrap();
        if !known {
            e.conn().execute("UPDATE memories SET source_there = NULL", []).unwrap();
        }
        for _ in 0..2 {
            refresh(&mut e, "shop", &root, false).unwrap();
        }
        assert_eq!(live_text(&e, "shop", key).unwrap().as_deref(), Some("Yarn is what we take here"));
        assert!(live_text(&e, "shop", "manifest.deploy").unwrap().is_some());
        // Its source goes on with it.
        let mut again = Vec::new();
        crate::transfer::export(&mut e, None, false, &mut again).unwrap();
        let own = String::from_utf8(again).unwrap();
        let own = own.lines().find(|l| l.contains("Fridays")).unwrap();
        assert_eq!(own.contains("\"source\":\"cli\""), known, "{own}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[test]
fn a_fact_is_back_once_the_users_own_note_is_deleted() {
    let key = "manifest.package-manager";
    let root = repo("back", &[("package.json", PKG)]);
    let mut e = Engine::in_memory(None).unwrap();
    e.source = crate::engine::source::CLI;
    let id = e.remember("shop", "Yarn is what we take here", Some(key), &[], None).unwrap().id;
    refresh(&mut e, "shop", &root, false).unwrap();
    assert_eq!(live_text(&e, "shop", key).unwrap().as_deref(), Some("Yarn is what we take here"));
    assert!(refresh(&mut e, "shop", &root, false).unwrap().cached);
    e.forget(id).unwrap();
    refresh(&mut e, "shop", &root, false).unwrap();
    assert!(live_text(&e, "shop", key).unwrap().unwrap().contains("pnpm"));
    assert!(refresh(&mut e, "shop", &root, false).unwrap().cached);
    let _ = std::fs::remove_dir_all(&root);
}

/// Every fact that hippo writes is known as one, and what is only like it is not.
#[test]
fn facts_are_known_by_key_and_text() {
    let root = repo(
        "written",
        &[
            ("package.json", PKG),
            (".nvmrc", "20"),
            (
                "pyproject.toml",
                "[project]\nname = \"x\"\ndependencies = [\"fastapi>=0.110\", \"sqlalchemy\", \"redis\"]\n",
            ),
            ("Dockerfile", "FROM node:20\n"),
            ("Cargo.toml", "[package]\nname = \"x\"\n[dependencies]\naxum = \"0.7\"\ntokio = \"1\"\n"),
        ],
    );
    let made = facts(&detect::signals(&detect::survey(&root)));
    assert!(made.len() > 8);
    for f in &made {
        assert!(as_written(&f.key, &f.text), "{f:?}");
    }
    for (k, t) in [
        ("manifest.package-manager", "The project's package manager is yarn"),
        ("manifest.package-manager", "The project's package manager is yarn."),
        ("manifest.package-manager", "The project's package manager is yarn (we agreed on it)."),
        ("manifest.package-manager", "The project's package manager is whatever (package.json)."),
        ("manifest.deploy", "The project is deployed to Vercel (vercel.json)."),
        ("manifest.language", "The project is written in Rust, mostly."),
        ("manifest.node-version", "The project's Node version is the newest (see .nvmrc)."),
        ("package-manager", "The project's package manager is yarn 4.0.0 (packageManager in package.json)."),
    ] {
        assert!(!as_written(k, t), "{k}: {t}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_manifest_change_supersedes_and_a_replacement_sticks() {
    let root = repo("change", &[("package.json", PKG)]);
    let mut e = Engine::in_memory(None).unwrap();
    refresh(&mut e, "shop", &root, false).unwrap();
    let old = live_text(&e, "shop", "manifest.test-runner").unwrap().unwrap();
    assert!(old.contains("Vitest"));
    std::fs::write(
        root.join("package.json"),
        PKG.replace("\"vitest\": \"^1.6.0\"", "\"jest\": \"^29.7.0\"").replace("vitest run", "jest"),
    )
    .unwrap();
    // A different size, so the cache misses without waiting for the clock.
    let r = refresh(&mut e, "shop", &root, false).unwrap();
    assert!(!r.cached && r.updated >= 1, "{r:?}");
    let new = live_text(&e, "shop", "manifest.test-runner").unwrap().unwrap();
    assert!(new.contains("Jest") && !new.contains("Vitest"));
    let src: String = e
        .conn()
        .query_row(
            "SELECT source FROM memories WHERE key = 'manifest.test-runner' AND superseded_by IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(src, SOURCE);
    // The agent replaces the fact with what it learned: it stays replaced.
    let id: i64 = e
        .conn()
        .query_row(
            "SELECT id FROM memories WHERE key = 'manifest.test-runner' AND superseded_by IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    e.remember(
        "shop",
        "Unit tests run with node:test now; jest is only for the legacy package",
        None,
        &[],
        Some(id),
    )
    .unwrap();
    refresh(&mut e, "shop", &root, true).unwrap();
    assert_eq!(live_text(&e, "shop", "manifest.test-runner").unwrap(), None);
    // A fact the manifests no longer make is forgotten.
    std::fs::write(root.join("package.json"), r#"{"name":"shop"}"#).unwrap();
    refresh(&mut e, "shop", &root, false).unwrap();
    assert_eq!(live_text(&e, "shop", "manifest.web-framework").unwrap(), None);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_brief_shows_one_stack_line() {
    let root = repo("brief", &[("package.json", PKG), ("pnpm-lock.yaml", ""), (".nvmrc", "20")]);
    let mut e = Engine::in_memory(None).unwrap();
    // A first session: nothing saved yet, the brief still says what the stack is.
    refresh(&mut e, "shop", &root, false).unwrap();
    let b = crate::hook::session_start(&mut e, "shop", None, false, false).unwrap();
    assert!(
        b.contains("Stack (from the repository's manifests): pnpm 9.1.0, Node 20, TypeScript, Next.js 14"),
        "{b}"
    );
    assert!(!b.contains("[manifest."), "facts are not listed as notes: {b}");
    let line = line(&e, "shop").unwrap();
    assert!(line.len() <= LINE_CHARS);
    e.remember("shop", "Always run pnpm lint before committing", None, &[], None).unwrap();
    let b = crate::hook::session_start(&mut e, "shop", None, false, false).unwrap();
    assert!(b.contains("Stack (") && b.contains("Always run pnpm lint"), "{b}");
    assert_eq!(clear(&mut e, "shop").unwrap(), MAX_FACTS.min(detect(&root).len()));
    assert!(line_or_none(&e));
    let _ = std::fs::remove_dir_all(&root);
}

fn line_or_none(e: &Engine) -> bool {
    line(e, "shop").is_none()
}

#[test]
fn kept_out_needs_a_statement_about_the_same_kind_of_tool() {
    let f = detect::signals(&detect::Survey::default());
    assert!(facts(&f).is_empty());
    let fact = |key: &str| {
        let root = repo(&format!("k{}", key.len()), &[("package.json", PKG), (".python-version", "3.12.1")]);
        let f = detect(&root).into_iter().find(|f| f.key == key).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        f
    };
    let tests = fact("manifest.test-runner");
    assert!(kept_out_by(&tests, "No, we use jest here, not vitest"));
    assert!(kept_out_by(&tests, "We're moving the test suite to mocha"));
    assert!(!kept_out_by(&tests, "The CI job uploads coverage to Codecov"));
    assert!(!kept_out_by(&tests, "Deploy with pnpm deploy from main"));
    assert!(!kept_out_by(&tests, "Always run vitest with --run in CI"));
    assert!(kept_out_by(&tests, "We're dropping vitest for node:test"));
    let py = fact("manifest.python-version");
    assert!(!kept_out_by(&py, "Always use type hints in Python code"));
    assert!(kept_out_by(&py, "We're upgrading to Python 3.13 next sprint"));
}
