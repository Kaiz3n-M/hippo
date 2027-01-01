use super::*;
use crate::engine::Engine;
use crate::stale;
use std::fs;

/// A folder of its own for each test, removed afterwards.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("hippo-project-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        Dir(dunce::canonicalize(&d).unwrap())
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.0.join(rel)
    }

    /// A git directory at `rel`, with `origin` at `url` (none if empty).
    fn git(&self, rel: &str, url: &str) -> PathBuf {
        let d = self.at(rel);
        fs::create_dir_all(d.join("worktrees")).unwrap();
        self.origin(rel, url);
        d
    }

    fn origin(&self, rel: &str, url: &str) {
        let remote =
            if url.is_empty() { String::new() } else { format!("[remote \"origin\"]\n\turl = {url}\n") };
        fs::write(self.at(rel).join("config"), format!("[core]\n\tbare = false\n{remote}")).unwrap();
    }

    /// A repository in folder `rel`.
    fn repo(&self, rel: &str, url: &str) -> PathBuf {
        self.git(&format!("{rel}/.git"), url);
        self.at(rel)
    }

    /// A worktree at `rel` of the repository whose git directory is `git`.
    fn worktree(&self, git: &Path, rel: &str) -> PathBuf {
        let d = self.at(rel);
        let own = git.join("worktrees").join(d.file_name().unwrap());
        fs::create_dir_all(&own).unwrap();
        fs::create_dir_all(&d).unwrap();
        fs::write(own.join("commondir"), "../..\n").unwrap();
        fs::write(own.join("gitdir"), format!("{}\n", d.join(".git").display())).unwrap();
        fs::write(d.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
        d
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn engine() -> Engine {
    Engine::in_memory(None).unwrap()
}

fn ns(e: &Engine, dir: &Path) -> String {
    resolve(e.conn(), dir).ns
}

/// `e` as a hippo started in `dir`.
fn enter(e: &mut Engine, dir: &Path) -> Project {
    let p = resolve(e.conn(), dir);
    e.code = stale::Repo::detect(dir, &p.ns);
    e.view = View::of(e.conn(), &p).unwrap();
    p
}

fn save(e: &mut Engine, ns: &str, text: &str, key: Option<&str>) -> i64 {
    e.remember(ns, text, key, &[], None).unwrap().id
}

/// Save as 0.15 did: under the folder's name, with where it was saved from.
fn save_old(e: &mut Engine, dir: &Path, text: &str) -> i64 {
    let ns = lower_name(dir).unwrap();
    let id = save(e, &ns, text, None);
    let root = dir.to_string_lossy();
    e.conn()
        .execute("INSERT OR REPLACE INTO memory_code (id, root, refs) VALUES (?1, ?2, '')", params![id, root])
        .unwrap();
    id
}

/// Ids a project's recall and list show, which must agree.
fn sees(e: &mut Engine, ns: &str) -> Vec<i64> {
    let mut l: Vec<i64> = e.list_project(ns, 99, None).unwrap().iter().map(|m| m.id).collect();
    let names = e.own_names(ns);
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut c: Vec<i64> = e.candidates(&names, "fact").unwrap().iter().map(|c| c.id).collect();
    l.sort();
    c.sort();
    assert_eq!(l, c);
    l
}

#[test]
fn a_remote_without_its_secrets() {
    for (url, want) in [
        ("https://github.com/Acme/Shop.git", Some("github.com/acme/shop")),
        ("https://bot:ghp_s3cret@github.com/acme/shop", Some("github.com/acme/shop")),
        ("https://ghp_s3cret@github.com:443/acme/shop/", Some("github.com/acme/shop")),
        ("https://git.example.com/acme/shop.git?private_token=s3cret#x", Some("git.example.com/acme/shop")),
        ("git@github.com:acme/shop.git", Some("github.com/acme/shop")),
        ("me:s3cret@git.example.com:acme/shop.git", Some("git.example.com/acme/shop")),
        ("ssh://git@github.com:22/acme/shop.git", Some("github.com/acme/shop")),
        ("https://user:p@ss/word@github.com/acme/shop", None),
        ("/srv/git/shop.git", Some("/srv/git/shop.git")),
        ("file:///srv/git/shop.git", Some("/srv/git/shop.git")),
        ("../shop.git", None),
        ("C:\\src\\shop", if cfg!(windows) { Some("C:\\src\\shop") } else { None }),
        ("", None),
    ] {
        let got = address(url);
        assert_eq!(got.as_deref(), want, "{url}");
        assert!(!got.unwrap_or_default().contains("s3cret"));
    }
}

#[test]
fn worktrees_share_the_memory_of_their_repository() {
    let (d, e) = (Dir::new("worktrees"), engine());
    let shop = d.repo("work/Shop", "");
    let fix = d.worktree(&shop.join(".git"), "work/fix-1");
    fs::create_dir_all(fix.join("packages/api")).unwrap();
    // From the worktree first: its name comes from the main folder all the same.
    assert_eq!(ns(&e, &fix.join("packages/api")), "shop");
    assert_eq!(ns(&e, &shop), "shop");
    // Bare repositories, by themselves and hidden beside their worktrees.
    let bare = d.git("srv/api.git", "");
    assert_eq!(ns(&e, &d.worktree(&bare, "w/main")), "api");
    assert_eq!(ns(&e, &d.worktree(&bare, "w/next")), "api");
    let hidden = d.git("site/.bare", "");
    fs::write(d.at("site/.git"), "gitdir: ./.bare\n").unwrap();
    assert_eq!(ns(&e, &d.worktree(&hidden, "site/trunk")), "site");
    assert_eq!(ns(&e, &d.at("site")), "site");
    // A submodule is a repository of its own, and so are its worktrees.
    let lib = d.git("work/Shop/.git/modules/vendor/lib", "");
    fs::create_dir_all(shop.join("vendor/lib")).unwrap();
    fs::write(shop.join("vendor/lib/.git"), "gitdir: ../../.git/modules/vendor/lib\n").unwrap();
    fs::write(lib.join("config"), "[core]\n\tworktree = ../../../../vendor/lib\n").unwrap();
    assert_eq!(ns(&e, &d.worktree(&lib, "work/lib-fix")), "lib");
    assert_eq!(ns(&e, &shop.join("vendor/lib")), "lib");
    assert_eq!(ns(&e, &d.at("work")), DEFAULT);
}

#[test]
fn a_git_file_that_no_repository_knows_opens_no_memory() {
    let (d, e) = (Dir::new("forged"), engine());
    let shop = d.repo("work/shop", "");
    let fix = d.worktree(&shop.join(".git"), "work/fix");
    assert_eq!(ns(&e, &shop), "shop");
    // A download with a `.git` file that points at somebody's worktree.
    let bad = d.at("downloads/theme");
    fs::create_dir_all(&bad).unwrap();
    fs::copy(fix.join(".git"), bad.join(".git")).unwrap();
    assert_eq!(ns(&e, &bad), "theme");
    // Or straight at a repository, or at a submodule of it.
    let lib = d.git("work/shop/.git/modules/lib", "");
    fs::write(lib.join("config"), "[core]\n\tworktree = ../../../lib\n").unwrap();
    fs::create_dir_all(shop.join("lib")).unwrap();
    fs::write(shop.join("lib/.git"), "gitdir: ../.git/modules/lib\n").unwrap();
    assert_eq!(ns(&e, &shop.join("lib")), "lib");
    for (name, to) in [("skin", "work/shop/.git"), ("font", "work/shop/.git/modules/lib")] {
        let bad = d.at(&format!("downloads/{name}"));
        fs::create_dir_all(&bad).unwrap();
        fs::write(bad.join(".git"), format!("gitdir: ../../{to}\n")).unwrap();
        assert_eq!(ns(&e, &bad), name);
    }
    // A worktree moved by hand: git finds out later, hippo now.
    fs::rename(&fix, d.at("work/moved")).unwrap();
    assert_eq!(ns(&e, &d.at("work/moved")), "shop");
    // One whose repository can't be read.
    let lost = d.at("lost");
    fs::create_dir_all(&lost).unwrap();
    fs::write(lost.join(".git"), "gitdir: /nowhere/.git/worktrees/lost\n").unwrap();
    assert_eq!(ns(&e, &lost), "lost");
}

#[test]
fn repositories_of_one_name_are_apart() {
    let (d, e) = (Dir::new("names"), engine());
    assert_eq!(ns(&e, &d.repo("a/shop", "git@github.com:acme/shop.git")), "shop");
    // A fork, another without a remote, and more.
    assert_eq!(ns(&e, &d.repo("b/shop", "https://github.com/me/shop")), "me/shop");
    assert_eq!(ns(&e, &d.repo("play/shop", "")), "play/shop");
    assert_eq!(ns(&e, &d.repo("x/play/shop", "")), "shop-2");
    // Another clone of the first, over https; a worktree of the fork.
    assert_eq!(ns(&e, &d.repo("c/shop", "https://tok@github.com/acme/shop.git")), "shop");
    assert_eq!(ns(&e, &d.worktree(&d.at("b/shop/.git"), "b/wip")), "me/shop");
    // A clone of a folder on this machine.
    let local = d.at("play/shop").display().to_string();
    assert_eq!(ns(&e, &d.repo("y/shop", &local)), "play/shop");
    // Two projects started from one template are two projects.
    assert_eq!(ns(&e, &d.repo("one", "https://github.com/acme/template")), "one");
    assert_eq!(ns(&e, &d.repo("two", "https://github.com/acme/template")), "two");
    // Names that mean something else to hippo.
    assert_eq!(ns(&e, &d.repo("a/global", "https://github.com/acme/global")), "acme/global");
    assert_eq!(ns(&e, &d.repo("a/default", "")), "a/default");
    // All as before the second time.
    for (dir, want) in
        [("a/shop", "shop"), ("b/shop", "me/shop"), ("x/play/shop", "shop-2"), ("b/wip", "me/shop")]
    {
        assert_eq!(ns(&e, &d.at(dir)), want);
    }
    let stored: String =
        e.conn().query_row("SELECT group_concat(remote) FROM project_dirs", [], |r| r.get(0)).unwrap();
    assert!(!stored.contains("tok"), "{stored}");
}

#[test]
fn a_repository_keeps_its_name_when_it_changes() {
    let (d, e) = (Dir::new("changes"), engine());
    let shop = d.repo("a/shop", "");
    assert_eq!(ns(&e, &shop), "shop");
    // A remote is added, then changed.
    d.origin("a/shop/.git", "https://github.com/me/shop");
    assert_eq!(ns(&e, &shop), "shop");
    d.origin("a/shop/.git", "https://gitlab.com/acme/store");
    assert_eq!(ns(&e, &shop), "shop");
    // Its folder is renamed and moved.
    if !birth(&shop).is_empty() {
        fs::create_dir_all(d.at("b")).unwrap();
        fs::rename(&shop, d.at("b/store")).unwrap();
        assert_eq!(ns(&e, &d.at("b/store")), "shop");
        // Another takes the place it had, and its folder's name.
        assert_eq!(ns(&e, &d.repo("a/shop", "https://github.com/x/shop")), "x/shop");
        assert_eq!(ns(&e, &d.at("b/store")), "shop");
    }
}

#[test]
fn a_repository_that_comes_back() {
    let (d, mut e) = (Dir::new("back"), engine());
    let shop = d.repo("a/shop", "https://github.com/acme/shop");
    enter(&mut e, &shop);
    save(&mut e, "shop", "a fact", None);
    // Deleted and cloned again, there or elsewhere.
    fs::remove_dir_all(&shop).unwrap();
    d.repo("a/shop", "https://github.com/acme/shop");
    assert_eq!(ns(&e, &shop), "shop");
    fs::remove_dir_all(&shop).unwrap();
    // Windows tells a folder by its creation time alone, from a clock that ticks
    // every 16 ms: made at once, the next would be this one, moved.
    std::thread::sleep(std::time::Duration::from_millis(50));
    let p = enter(&mut e, &d.repo("b/shop", "https://github.com/acme/shop"));
    assert_eq!((p.ns.as_str(), take_news(e.conn(), &p).unwrap()), ("shop", None));
    // Another repository in its place is not it, though it is gone.
    fs::remove_dir_all(d.at("b/shop")).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(50));
    let p = enter(&mut e, &d.repo("b/shop", "https://github.com/x/shop"));
    assert_eq!(p.ns, "x/shop");
    let said = take_news(e.conn(), &p).unwrap().unwrap();
    assert!(said.contains("\"x/shop\", because \"shop\" is another repository"), "{said}");
    // One without a remote may be anything: not taken for it, and said.
    let p = enter(&mut e, &d.repo("c/shop", ""));
    assert_eq!(p.ns, "c/shop");
    assert_eq!(sees(&mut e, "c/shop"), [] as [i64; 0]);
    let said = take_news(e.conn(), &p).unwrap().unwrap();
    assert!(said.contains("1 memory under it is not shown") && said.contains("project use shop`"), "{said}");
    assert_eq!(take_news(e.conn(), &p).unwrap(), None, "said once");
}

/// The repository at `rel` is deleted and another made there.
fn replace(d: &Dir, rel: &str, url: &str) -> bool {
    let was = birth(&d.at(rel).join(".git"));
    fs::remove_dir_all(d.at(rel)).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(50));
    d.repo(rel, url);
    // Without a time of its making, or with that of the one before, nothing tells them apart.
    let is = birth(&d.at(rel).join(".git"));
    !is.is_empty() && is != was
}

const NONE: [i64; 0] = [];

#[test]
fn another_repository_in_the_same_folder_gets_nothing_of_the_first() {
    let acme = "https://github.com/acme/app";
    for (was, is) in [(acme, "git@github.com:initech/other.git"), (acme, ""), ("", acme), ("", "")] {
        let (d, mut e) = (Dir::new("replaced"), engine());
        let app = d.repo("w/app", was);
        enter(&mut e, &app);
        let plain = save(&mut e, "app", "a secret fact", Some("k"));
        // One with the folder written down beside it.
        let noted = save_old(&mut e, &app, "a fact with code");
        if !replace(&d, "w/app", is) {
            return;
        }
        let p = enter(&mut e, &app);
        assert_ne!(p.ns, "app", "{was} {is}");
        assert_eq!(sees(&mut e, &p.ns), NONE, "{was} {is}");
        let said = take_news(e.conn(), &p).unwrap().unwrap();
        assert!(said.contains("2 memories under it are not shown"), "{said}");
        assert!(said.contains("project use app`") && !said.contains("older hippo"), "{said}");
        assert!(!said.contains(PAST), "{said}");
        assert!(!describe(e.conn(), &p).unwrap().contains(PAST));
        // Nor does a third, elsewhere, whatever its remote.
        let third = enter(&mut e, &d.repo("x/app", "https://github.com/third/app"));
        assert_eq!(sees(&mut e, &third.ns), NONE);
        // A remote it gets later is no proof, and it keeps its name.
        d.origin("w/app/.git", "https://github.com/me/app");
        assert_eq!(ns(&e, &app), p.ns);
        // As the user is told: all of it is this one's, where it was saved too.
        let p = enter(&mut e, &app);
        use_name(e.conn(), p.place.as_ref().unwrap(), "app").unwrap();
        let p = enter(&mut e, &app);
        assert_eq!((p.ns.as_str(), sees(&mut e, "app")), ("app", vec![plain, noted]));
        assert!(is_one(e.conn(), "app"));
    }
}

#[test]
fn the_first_repository_comes_back_to_its_folder() {
    let acme = "https://github.com/acme/app";
    let (d, mut e) = (Dir::new("returns"), engine());
    let app = d.repo("w/app", acme);
    enter(&mut e, &app);
    let id = save_old(&mut e, &app, "a fact");
    if !replace(&d, "w/app", "https://github.com/initech/app") {
        return;
    }
    assert_eq!(enter(&mut e, &app).ns, "initech/app");
    let other = save_old(&mut e, &app, "a fact of the other");
    e.move_to(&[other], "initech/app").unwrap();
    // Cloned again elsewhere, and there.
    enter(&mut e, &d.repo("x/app", acme));
    assert_eq!(sees(&mut e, "app"), [id]);
    replace(&d, "w/app", "git@github.com:acme/app.git");
    assert_eq!(enter(&mut e, &app).ns, "app");
    assert_eq!(sees(&mut e, "app"), [id]);
}

#[test]
fn a_moved_repository_keeps_what_it_saved_where_it_was() {
    let (d, mut e) = (Dir::new("moved"), engine());
    let app = d.repo("w/app", "");
    if birth(&app).is_empty() {
        return;
    }
    enter(&mut e, &app);
    let id = save_old(&mut e, &app, "a fact");
    fs::rename(&app, d.at("w/old")).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(50));
    d.repo("w/app", "https://github.com/x/app");
    // Whichever is opened first.
    for dir in ["w/app", "w/old", "w/app"] {
        let p = enter(&mut e, &d.at(dir));
        assert_eq!(p.ns == "app", dir == "w/old", "{dir}");
        assert_eq!(sees(&mut e, &p.ns).contains(&id), dir == "w/old", "{dir}");
    }
}

#[test]
fn a_store_in_which_043_gave_them_away() {
    let (d, mut e) = (Dir::new("damaged"), engine());
    let app = d.repo("w/app", "https://github.com/initech/app");
    let id = save(&mut e, "app", "a fact of a repository that is gone", None);
    let since = made(&birth(&app.join(".git")));
    let at = |e: &Engine, t: i64| {
        e.conn().execute("UPDATE memories SET created_at = ?1 WHERE id = ?2", [t, id]).unwrap();
    };
    e.conn().execute_batch(SCHEMA).unwrap();
    let p = locate(&app).unwrap();
    write(e.conn(), &[], &p, "initech/app").unwrap();
    e.conn().execute_batch("UPDATE project_names SET upto = 99; UPDATE project_dirs SET told = 1").unwrap();
    let Some(since) = since else { return };
    at(&e, since - 1000);
    let p = enter(&mut e, &app);
    assert_eq!(sees(&mut e, "initech/app"), NONE);
    let said = take_news(e.conn(), &p).unwrap().unwrap();
    assert!(said.contains("older than this repository") && said.contains("project use app`"), "{said}");
    assert_eq!(take_news(e.conn(), &p).unwrap(), None, "said once");
    // What is younger than it was saved here, before it got another name.
    at(&e, since + 10);
    enter(&mut e, &app);
    assert_eq!(sees(&mut e, "initech/app"), [id]);
}

#[test]
fn a_name_that_was_left_takes_its_memories_along() {
    let (d, mut e) = (Dir::new("left"), engine());
    let p = enter(&mut e, &d.repo("a/app", ""));
    let id = save(&mut e, "app", "a fact", None);
    use_name(e.conn(), p.place.as_ref().unwrap(), "duo").unwrap();
    enter(&mut e, &d.repo("b/app", ""));
    assert_eq!(sees(&mut e, "app"), NONE);
    enter(&mut e, &d.at("a/app"));
    assert_eq!(sees(&mut e, "duo"), [id]);
}

#[test]
fn a_copy_without_a_remote_is_known_by_its_commits() {
    let git = |dir: &Path, args: &[&str]| {
        let out = std::process::Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    };
    if std::process::Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let (d, mut e) = (Dir::new("copy"), engine());
    let app = d.at("w/app");
    fs::create_dir_all(&app).unwrap();
    git(&app, &["init", "-q"]);
    fs::write(app.join("run.sh"), "true\n").unwrap();
    git(&app, &["add", "."]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false"];
    git(&app, &[&who[..], &["commit", "-q", "-m", "a"]].concat());
    enter(&mut e, &app);
    let id = save(&mut e, "app", "A fact: start it with `run.sh`", None);
    // Restored to another disk: nothing of its `.git` is as it was but what is in it.
    fs::create_dir_all(d.at("new")).unwrap();
    git(&d.0, &["clone", "-q", "--bare", "w/app", "kept"]);
    fs::remove_dir_all(&app).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(50));
    for at in ["new/app", "w/app"] {
        git(&d.0, &["clone", "-q", "kept", at]);
        git(&d.at(at), &["remote", "remove", "origin"]);
        assert_eq!(enter(&mut e, &d.at(at)).ns, "app", "{at}");
        assert_eq!(sees(&mut e, "app"), [id]);
        fs::remove_dir_all(d.at(at)).unwrap();
    }
}

/// Windows gives a folder made within 15 seconds the creation time of the one it replaces.
#[test]
fn a_creation_time_taken_over_does_not_join_two() {
    let (d, mut e) = (Dir::new("tunnel"), engine());
    let app = d.repo("w/app", "");
    let log = |c: char| {
        fs::create_dir_all(app.join(".git/logs")).unwrap();
        let (none, sha) = ("0".repeat(40), c.to_string().repeat(40));
        let line = format!("{none} {sha} T <t@example.org> 1766000000 +0100\tcommit (initial): a\n");
        fs::write(app.join(".git/logs/HEAD"), line).unwrap();
    };
    log('a');
    let p = enter(&mut e, &app);
    note(e.conn(), &p).unwrap();
    let id = save(&mut e, "app", "a fact", None);
    log('b');
    let other = enter(&mut e, &app);
    assert_ne!(other.ns, "app");
    assert_eq!(sees(&mut e, &other.ns), NONE);
    note(e.conn(), &other).unwrap();
    assert_eq!(enter(&mut e, &app).ns, other.ns);
    log('a');
    assert_eq!(enter(&mut e, &app).ns, "app");
    assert_eq!(sees(&mut e, "app"), [id]);
}

#[test]
fn a_pause_outlasts_the_name() {
    let (d, mut e) = (Dir::new("paused"), engine());
    let acme = "https://github.com/acme/app";
    enter(&mut e, &d.repo("w/app", acme));
    save(&mut e, "app", "a fact", None);
    crate::pause::pause(e.conn(), "app", None).unwrap();
    let paused =
        |e: &Engine, ns: &str| crate::pause::of_project(e.conn(), &[ns.to_string()]).unwrap().is_some();
    // One that is surely another is not paused.
    let p = enter(&mut e, &d.repo("x/app", "https://github.com/initech/app"));
    assert!(!paused(&e, &p.ns));
    if !replace(&d, "w/app", "") {
        return;
    }
    let p = enter(&mut e, &d.at("w/app"));
    assert!(p.ns != "app" && paused(&e, &p.ns), "{}", p.ns);
    use_name(e.conn(), p.place.as_ref().unwrap(), "duo").unwrap();
    assert!(paused(&e, "duo"));
}

#[test]
fn what_043_was_told_is_told_once_more_if_there_is_more() {
    let (d, mut e) = (Dir::new("again"), engine());
    let notes = d.at("notes");
    fs::create_dir_all(&notes).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    for i in 0..30 {
        save(&mut e, DEFAULT, &format!("fact {i} about plate {i}"), None);
    }
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let p = enter(&mut e, &d.repo("notes", ""));
    if made(&birth(&notes)).is_none() {
        return;
    }
    e.conn().execute("UPDATE project_dirs SET told = 1", []).unwrap();
    let said = take_news(e.conn(), &p).unwrap().unwrap();
    assert!(
        said.contains("30 memories saved outside") && said.contains("`hippo-mem project move --loose`"),
        "{said}"
    );
    assert_eq!(loose_ids(e.conn(), &p).unwrap().len(), 30);
    assert_eq!(take_news(e.conn(), &p).unwrap(), None);
}

#[test]
fn what_was_saved_before_the_folder_was_a_repository_is_told() {
    let (d, mut e) = (Dir::new("becomes"), engine());
    let notes = d.at("notes");
    fs::create_dir_all(&notes).unwrap();
    let id = save(&mut e, DEFAULT, "a fact", None);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let p = enter(&mut e, &d.repo("notes", ""));
    let Some((a, b)) = made(&birth(&notes)).zip(made(&birth(&notes.join(".git")))) else { return };
    if a < b {
        let said = take_news(e.conn(), &p).unwrap().unwrap();
        assert!(said.contains(&format!("`hippo-mem project move {id}`")), "{said}");
    }
    assert_eq!(take_news(e.conn(), &p).unwrap(), None);
}

#[cfg(unix)]
#[test]
fn a_symlink_leads_to_the_same_project() {
    let (d, mut e) = (Dir::new("symlink"), engine());
    let shop = d.repo("src/shop", "");
    fs::create_dir_all(shop.join("api")).unwrap();
    std::os::unix::fs::symlink(&shop, d.at("current")).unwrap();
    std::os::unix::fs::symlink(shop.join("api"), d.at("api")).unwrap();
    // Hooks of older versions saved under the link's name.
    let old = save(&mut e, "current", "a fact", None);
    for dir in ["current", "api", "src/shop"] {
        assert_eq!(enter(&mut e, &d.at(dir)).ns, "shop", "{dir}");
        assert_eq!(sees(&mut e, "shop"), [old], "{dir}");
    }
}

#[cfg(unix)]
#[test]
fn an_old_memory_is_its_projects_by_whatever_path_it_was_saved() {
    let (d, mut e) = (Dir::new("spelling"), engine());
    let (a, b) = (d.repo("a/shop", ""), d.repo("b/shop", ""));
    std::os::unix::fs::symlink(&a, d.at("shop")).unwrap();
    let a1 = save_old(&mut e, &d.at("shop"), "a fact of A, through a link");
    let a2 = save_old(&mut e, &a, "a second fact of A");
    let b1 = save_old(&mut e, &b, "a fact of B");
    assert_eq!(enter(&mut e, &b).ns, "b/shop");
    assert_eq!(sees(&mut e, "b/shop"), [b1]);
    assert_eq!(enter(&mut e, &a).ns, "shop");
    assert_eq!(sees(&mut e, "shop"), [a1, a2]);
}

#[test]
fn an_old_store_of_one_project_stays_as_it_is() {
    let (d, mut e) = (Dir::new("alone"), engine());
    let shop = d.repo("shop", "");
    let ids = [save_old(&mut e, &shop, "a fact"), save(&mut e, "shop", "another fact", None)];
    let p = enter(&mut e, &shop);
    assert_eq!((p.ns.as_str(), &e.view), ("shop", &None));
    assert_eq!(take_news(e.conn(), &p).unwrap(), None);
    assert_eq!(sees(&mut e, "shop"), ids);
}

#[test]
fn an_old_store_that_mixes_two_repositories() {
    let (d, mut e) = (Dir::new("mixed"), engine());
    let (a, b) = (d.repo("a/shop", ""), d.repo("b/shop", ""));
    let a1 = save_old(&mut e, &a, "a fact of A");
    let a2 = save_old(&mut e, &a, "a second fact of A");
    let b1 = save_old(&mut e, &b, "a fact of B");
    let who = save(&mut e, "shop", "a fact of nobody knows whom", None);
    let deploy = save(&mut e, "shop", "the deploy fact", Some("deploy"));

    // B is opened first, yet the name goes to A, which saved more.
    let pb = enter(&mut e, &b);
    assert_eq!(pb.ns, "b/shop");
    assert_eq!(sees(&mut e, "b/shop"), [b1, who, deploy]);
    let said = take_news(e.conn(), &pb).unwrap().unwrap();
    assert!(
        said.contains("3 memories saved earlier under \"shop\"") && said.contains("either project"),
        "{said}"
    );
    let doubts = e.view.as_ref().unwrap().doubts(e.conn(), &[b1, who]);
    assert_eq!(doubts, [(who, "shop".to_string())], "its own is not in doubt");

    let pa = enter(&mut e, &a);
    assert_eq!(pa.ns, "shop");
    assert_eq!(sees(&mut e, "shop"), [a1, a2, who, deploy]);
    let said = take_news(e.conn(), &pa).unwrap().unwrap();
    assert!(said.contains("1 memory under \"shop\" saved from another"), "{said}");
    assert_eq!(elsewhere(e.conn(), "shop").unwrap()[0].2, "b/shop");
    // Merging duplicates never reaches over to B's.
    assert!(e.tidy(&["shop"], GLOBAL).unwrap().iter().all(|g| g.keep.1.id != b1));

    // What either saves from now on is its own, whatever the old name holds.
    let a3 = save(&mut e, "shop", "a new fact of A", None);
    enter(&mut e, &b);
    let b2 = save(&mut e, "b/shop", "a new fact of B", None);
    let b3 = save(&mut e, "b/shop", "the deploy fact of B", Some("deploy"));
    assert_eq!(sees(&mut e, "b/shop"), [b1, who, b2, b3], "its own value under the key");
    // Something replaced from B was about B.
    assert_eq!(e.adopt("b/shop", &[who, a1, a3]).unwrap(), 1);
    assert_eq!(sees(&mut e, "b/shop"), [b1, who, b2, b3]);
    enter(&mut e, &a);
    assert_eq!(sees(&mut e, "shop"), [a1, a2, deploy, a3]);
    // Nothing was lost.
    assert_eq!(e.stats().unwrap(), [("b/shop".to_string(), 3, 0), ("shop".to_string(), 5, 0)]);
}

#[test]
fn what_a_worktree_saved_before_is_still_there() {
    let (d, mut e) = (Dir::new("tree"), engine());
    let shop = d.repo("shop", "");
    let fix = d.worktree(&shop.join(".git"), "fix-1");
    let main = save_old(&mut e, &shop, "a fact");
    let old = save_old(&mut e, &fix, "a fact found in the worktree");
    let p = enter(&mut e, &fix);
    assert_eq!(p.ns, "shop");
    assert_eq!(sees(&mut e, "shop"), [main, old]);
    let said = take_news(e.conn(), &p).unwrap().unwrap();
    assert!(
        said.contains("1 memory saved earlier under \"fix-1\"") && said.contains("--from fix-1"),
        "{said}"
    );
    assert!(e.view.as_ref().unwrap().doubts(e.conn(), &[old]).is_empty(), "nobody else has the name");
    // An unrelated repository called fix-1 comes along: nothing of it here.
    let other = d.repo("x/fix-1", "");
    assert_eq!(enter(&mut e, &other).ns, "fix-1");
    assert_eq!(sees(&mut e, "fix-1"), [] as [i64; 0]);
    save(&mut e, "fix-1", "a fact of the other", None);
    enter(&mut e, &fix);
    assert_eq!(sees(&mut e, "shop"), [main, old]);
    // Moved to the project, the main folder has it too.
    assert_eq!(e.move_to(&[old], "shop").unwrap(), 1);
    enter(&mut e, &shop);
    assert_eq!(sees(&mut e, "shop"), [main, old]);
}

#[test]
fn a_worktree_of_a_namesake_sees_what_its_main_folder_sees() {
    let (d, mut e) = (Dir::new("tree-namesake"), engine());
    let (a, b) = (d.repo("a/shop", ""), d.repo("b/shop", ""));
    let fix = d.worktree(&b.join(".git"), "b/fix");
    let old = save(&mut e, "shop", "a fact from before", None);
    assert_eq!(enter(&mut e, &a).ns, "shop");
    let of_a = save_old(&mut e, &a, "a fact known to be of the other");
    for dir in [&fix, &b] {
        let p = enter(&mut e, dir);
        assert_eq!(p.ns, "b/shop");
        assert_eq!(sees(&mut e, "b/shop"), [old], "{}", dir.display());
        assert_eq!(e.view.as_ref().unwrap().doubts(e.conn(), &[old]).len(), 1);
    }
    // A bare repository had no folder of its name that memories were saved in.
    let tree = d.worktree(&d.git("srv/shop.git", ""), "w/trunk");
    assert_ne!(enter(&mut e, &tree).ns, "shop");
    assert!(e.view.is_none());
    enter(&mut e, &a);
    assert_eq!(sees(&mut e, "shop"), [old, of_a]);
}

#[test]
fn a_name_of_ones_own_choice() {
    let (d, mut e) = (Dir::new("use"), engine());
    let (a, b) = (d.repo("a/shop", ""), d.repo("b/shop", ""));
    let fix = d.worktree(&b.join(".git"), "fix");
    enter(&mut e, &a);
    let p = enter(&mut e, &b);
    enter(&mut e, &fix);
    use_name(e.conn(), p.place.as_ref().unwrap(), "store").unwrap();
    for dir in [&b, &fix] {
        assert_eq!(ns(&e, dir), "store");
    }
    assert_eq!(ns(&e, &a), "shop");
    // Said in one worktree is said.
    let p = resolve(e.conn(), &b);
    assert!(take_news(e.conn(), &p).unwrap().is_some());
    let next = resolve(e.conn(), &d.worktree(&b.join(".git"), "next"));
    assert_eq!(take_news(e.conn(), &next).unwrap(), None);
    // One memory for both, if that is what is wanted.
    use_name(e.conn(), p.place.as_ref().unwrap(), "shop").unwrap();
    let of_a = save(&mut e, "shop", "a fact", Some("k"));
    enter(&mut e, &b);
    assert_eq!(sees(&mut e, "shop"), [of_a]);
    // The only one under a name leaves it: what it saved there stays in sight.
    let pa = enter(&mut e, &d.repo("solo", ""));
    let own = save(&mut e, "solo", "a fact from before", Some("k"));
    use_name(e.conn(), pa.place.as_ref().unwrap(), "duo").unwrap();
    enter(&mut e, &d.at("solo"));
    assert_eq!(sees(&mut e, "duo"), [own]);
    assert_eq!(movable(e.conn(), own, "duo").unwrap(), None);
    assert!(movable(e.conn(), own, "shop").unwrap().unwrap().contains("[k]"));
}

#[test]
fn what_an_agent_calls_its_project() {
    let (d, e) = (Dir::new("named"), engine());
    let shop = d.repo("a/shop", "https://github.com/acme/shop");
    let mine = d.repo("b/shop", "https://github.com/me/shop");
    let fix = d.worktree(&shop.join(".git"), "a/fix");
    let (a, b, f) = (resolve(e.conn(), &shop), resolve(e.conn(), &mine), resolve(e.conn(), &fix));
    let c = e.conn();
    assert_eq!(named(c, &a, "shop"), Named::Here(None));
    assert_eq!(named(c, &f, "fix"), Named::Here(None));
    assert_eq!(named(c, &b, "me/shop"), Named::Here(None));
    // The folder's name is this project, and the other one can be reached.
    assert_eq!(named(c, &b, "shop"), Named::Here(Some("acme/shop".into())));
    assert_eq!(named(c, &b, "acme/shop"), Named::Other("shop".into()));
    assert_eq!(named(c, &a, "me/shop"), Named::Other("me/shop".into()));
    assert_eq!(named(c, &a, "blog"), Named::Other("blog".into()));
    // In other capitals, or with spaces.
    assert_eq!(named(c, &f, " Fix "), Named::Here(None));
    assert_eq!(named(c, &b, "Shop"), Named::Here(Some("acme/shop".into())));
    assert_eq!(named(c, &b, "Acme/Shop"), Named::Other("shop".into()));
    assert_eq!(named(c, &a, "Global"), Named::Other(GLOBAL.into()));
}

/// As on Windows, where a birth is only a time.
#[test]
fn two_folders_made_at_one_moment_are_two_repositories() {
    let d = Dir::new("moment");
    let (a, b) = (d.repo("a/shop", "").join(".git"), d.repo("b/shop", "").join(".git"));
    assert!(!moved((&a, "77-0"), (&b, "77-0")));
    assert!(moved((&a, "77-0"), (&a, "78-0")), "the same place");
    fs::remove_dir_all(&a).unwrap();
    assert!(moved((&a, "77-0"), (&b, "77-0")) && !moved((&a, "76-0"), (&b, "77-0")));
    // With an inode, both paths lead to one folder (a bind mount).
    let (c, e) = (d.git("c", ""), d.git("e", ""));
    assert!(moved((&c, "77-5"), (&e, "77-5")) && !moved((&c, "77-5"), (&e, "77-6")));
    assert!(!moved((&c, ""), (&e, "")));
}
