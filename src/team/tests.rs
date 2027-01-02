use super::*;
use std::process::Command;

const NS: &str = "shop";

fn mem(text: &str, key: Option<&str>, at: i64) -> Memory {
    Memory { id: 1, text: text.into(), key: key.map(str::to_string), tags: vec![], created_at: at }
}

#[test]
fn lines_are_normalised_sorted_and_stable() {
    let a = Entry::of(
        &sid(&mem("We  deploy\tto Fly.io ", None, 1_700_000_100), 0),
        &mem("We  deploy\tto Fly.io ", None, 1_700_000_100),
    );
    let b = Entry::of(
        &sid(&mem("Use pnpm", Some("pm"), 1_700_000_000), 0),
        &mem("Use pnpm", Some("pm"), 1_700_000_000),
    );
    assert_eq!(a.text.as_deref(), Some("We deploy to Fly.io"));
    // The id is time first: older memories sort first.
    assert!(b.id < a.id);
    assert_eq!(
        sid(&mem("We deploy to Fly.io", None, 1_700_000_100), 0),
        a.id,
        "whitespace does not change the id"
    );
    let mut m = BTreeMap::new();
    m.insert(a.id.clone(), a.clone());
    m.insert(b.id.clone(), b.clone());
    let text = render(&m);
    assert_eq!(
        text.lines().next().unwrap(),
        format!(r#"{{"id":"{}","at":1700000000,"key":"pm","text":"Use pnpm"}}"#, b.id)
    );
    let (back, skipped) = parse(&text);
    assert_eq!((back, skipped), (m.clone(), 0));
    assert_eq!(render(&parse(&text).0), text);
}

#[test]
fn cues_travel_with_a_shared_memory() {
    let dir = scratch("cues");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    let mut a = Engine::open(&dir.join("a.db"), None).unwrap();
    init(&mut a, NS, &dir, false).unwrap();
    let id = a.remember(NS, "Deploys go through Fly.io", None, &[], None).unwrap().id;
    a.set_cues(&[(id, vec!["where is the shop hosted?".into()])]).unwrap();
    share(&mut a, NS, &[id]).unwrap();
    sync(&mut a, NS, &dir).unwrap();
    let file = std::fs::read_to_string(file_in(&dir)).unwrap();
    assert!(file.contains(r#""cues":["where is the shop hosted?"]"#), "{file}");
    let mut b = Engine::open(&dir.join("b.db"), None).unwrap();
    sync(&mut b, NS, &dir).unwrap();
    let got = b.list(NS, 10, None).unwrap()[0].id;
    assert_eq!(b.cues_of(got).unwrap(), ["where is the shop hosted?"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A line that a teammate deletes takes nothing of your own with it.
#[test]
fn a_line_deleted_by_the_team_leaves_your_own_note() {
    let dir = scratch("own");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    let mut a = Engine::open(&dir.join("a.db"), None).unwrap();
    let mine = a.remember(NS, "The till listens on port 7000", Some("till.port"), &[], None).unwrap().id;
    a.set_created_at(NS, mine, 1_700_000_000).unwrap();
    init(&mut a, NS, &dir, false).unwrap();
    let line =
        |rest: &str| std::fs::write(file_in(&dir), format!("{{\"id\":\"aaaaaaaa-0001\",{rest}}}\n")).unwrap();
    line(r#""at":1800000000,"key":"till.port","text":"The till listens on port 9090""#);
    sync(&mut a, NS, &dir).unwrap();
    let texts = |e: &mut Engine| -> Vec<String> {
        e.list(NS, 9, None).unwrap().into_iter().map(|m| m.text).collect()
    };
    assert_eq!(texts(&mut a), ["The till listens on port 9090"]);
    line(r#""deleted":true"#);
    assert_eq!(sync(&mut a, NS, &dir).unwrap().removed, 1);
    let m = a.list(NS, 9, None).unwrap();
    assert_eq!((m.len(), m[0].id, m[0].key.as_deref()), (1, mine, Some("till.port")));
    assert!(!std::fs::read_to_string(file_in(&dir)).unwrap().contains("port 7000"), "it stays yours");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A line that is gone from the file may have been lost, or taken out: nothing
/// says which, so only the user who shares the memory again writes it.
#[test]
fn a_line_that_the_file_lost_is_said_and_written_only_when_shared_again() {
    let mut t = Two::new("lost-line");
    let (ann, bob) = (t.dir.join("ann"), t.dir.join("bob"));
    let id = t.ann.remember(NS, "Staging listens on port 5433", None, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[id]).unwrap();
    t.sync(true);
    let theirs = t.bob.list(NS, 9, None).unwrap()[0].id;
    let line = std::fs::read_to_string(file_in(&ann)).unwrap();
    std::fs::write(file_in(&ann), "").unwrap();
    let r = sync(&mut t.ann, NS, &ann).unwrap();
    assert_eq!(r.missing, [id]);
    assert!(r.summary().contains(&format!("hippo-mem team share {id}")), "{}", r.summary());
    assert_eq!(std::fs::read_to_string(file_in(&ann)).unwrap(), "", "a sync guesses nothing");
    rewrite(&mut t.ann, NS, &ann, &[id]).unwrap();
    assert!(sync(&mut t.ann, NS, &ann).unwrap().missing.is_empty());
    assert_eq!(std::fs::read_to_string(file_in(&ann)).unwrap(), line, "the same line");
    // A teammate's too, if the user asks for it.
    std::fs::write(file_in(&bob), "").unwrap();
    assert_eq!(sync(&mut t.bob, NS, &bob).unwrap().missing, [theirs]);
    rewrite(&mut t.bob, NS, &bob, &[theirs]).unwrap();
    sync(&mut t.bob, NS, &bob).unwrap();
    assert_eq!(std::fs::read_to_string(file_in(&bob)).unwrap(), line);
    // What a teammate removed is deleted in the file, not lost: it stays removed.
    t.ann.forget(id).unwrap();
    t.sync(true);
    assert!(texts(&mut t.bob).is_empty());
    rewrite(&mut t.bob, NS, &bob, &[theirs]).unwrap();
    let r = sync(&mut t.bob, NS, &bob).unwrap();
    assert!(r.missing.is_empty() && r.written.is_empty(), "{r:?}");
    assert!(!std::fs::read_to_string(file_in(&bob)).unwrap().contains("5433"));
}

/// Two stores and one file, which each reads as the other wrote it.
pub(super) struct Two {
    pub(super) dir: PathBuf,
    pub(super) ann: Engine,
    pub(super) bob: Engine,
}

impl Two {
    pub(super) fn new(name: &str) -> Two {
        let dir = scratch(name);
        let open = |who: &str| {
            let root = dir.join(who);
            std::fs::create_dir_all(root.join(".git")).unwrap();
            let mut e = Engine::open(&root.join("db"), None).unwrap();
            init(&mut e, NS, &root, false).unwrap();
            e
        };
        let (ann, bob) = (open("ann"), open("bob"));
        Two { dir, ann, bob }
    }

    /// One writes, the other reads.
    pub(super) fn sync(&mut self, from_ann: bool) -> Report {
        let (a, b) = (self.dir.join("ann"), self.dir.join("bob"));
        let (from, to, e, f) = if from_ann {
            (a, b, &mut self.ann, &mut self.bob)
        } else {
            (b, a, &mut self.bob, &mut self.ann)
        };
        sync(e, NS, &from).unwrap();
        std::fs::copy(file_in(&from), file_in(&to)).unwrap();
        sync(f, NS, &to).unwrap()
    }
}

impl Drop for Two {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

pub(super) fn texts(e: &mut Engine) -> Vec<String> {
    e.list(NS, 9, None).unwrap().into_iter().map(|m| m.text).collect()
}

#[test]
fn a_value_the_team_replaced_does_not_come_back_when_the_new_one_goes() {
    for unshared in [false, true] {
        let mut t = Two::new(&format!("back{unshared}"));
        let key = Some("till.port");
        let old = t.ann.remember(NS, "The till listens on port 7000", key, &[], None).unwrap().id;
        share(&mut t.ann, NS, &[old]).unwrap();
        t.sync(true);
        let new = t.ann.remember(NS, "The till listens on port 8003", key, &[], None).unwrap().id;
        t.ann.set_created_at(NS, new, now() + 5).unwrap();
        t.sync(true);
        assert_eq!(texts(&mut t.bob), ["The till listens on port 8003"]);
        if unshared {
            unshare(&mut t.ann, NS, &[new]).unwrap();
        } else {
            t.ann.forget(new).unwrap();
        }
        assert_eq!(t.sync(true).kept, [0; 0]);
        assert!(texts(&mut t.bob).is_empty(), "{unshared}: {:?}", texts(&mut t.bob));
        assert_eq!(texts(&mut t.ann).len(), usize::from(unshared));
    }
}

#[test]
fn a_teammate_never_deletes_what_you_wrote() {
    let mut t = Two::new("yours");
    let key = Some("till.port");
    let mine = t.ann.remember(NS, "The till listens on port 7000", key, &[], None).unwrap().id;
    let lamp = t.ann.remember(NS, "The lamp is green", None, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[mine, lamp]).unwrap();
    t.sync(true);
    // Bob replaces one and forgets that again, and forgets the other.
    let new = t.bob.remember(NS, "The till listens on port 8003", key, &[], None).unwrap().id;
    t.bob.set_created_at(NS, new, now() + 5).unwrap();
    assert_eq!(t.sync(false).imported, 1);
    t.bob.forget(new).unwrap();
    let theirs = t.bob.list(NS, 9, None).unwrap()[0].id;
    t.bob.forget(theirs).unwrap();
    let file = std::fs::read_to_string(file_in(&t.dir.join("bob"))).unwrap();
    let r = t.sync(false);
    assert!(file.contains("port 7000"), "{file}");
    let mut kept = r.kept.clone();
    kept.sort_unstable();
    assert_eq!(kept, [mine, lamp]);
    assert!(r.summary().contains("no longer shared"), "{}", r.summary());
    let mut left = texts(&mut t.ann);
    left.sort();
    assert_eq!(left, ["The lamp is green", "The till listens on port 7000"]);
    // It is said once, and nobody gets them again.
    assert!(t.sync(true).written.is_empty() && texts(&mut t.bob).is_empty());
    assert!(t.sync(false).kept.is_empty());
}

/// Written by an older hippo, a store does not say who wrote a line.
#[test]
fn what_nobody_knows_the_writer_of_is_kept() {
    let mut t = Two::new("unknown");
    let id = t.ann.remember(NS, "The lamp is green", None, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[id]).unwrap();
    t.sync(true);
    t.bob.conn().execute("DROP TABLE team_wrote", []).unwrap();
    t.ann.forget(id).unwrap();
    assert_eq!(t.sync(true).kept.len(), 1);
    assert_eq!(texts(&mut t.bob), ["The lamp is green"]);
}

#[test]
fn what_was_unshared_is_not_shared_again_as_the_new_value_of_another() {
    let mut t = Two::new("again");
    let old = t.ann.remember(NS, "The till listens on port 7000", None, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[old]).unwrap();
    t.sync(true);
    let new = t.ann.remember(NS, "The till listens on port 8003", None, &[], Some(old)).unwrap().id;
    share(&mut t.ann, NS, &[new]).unwrap();
    unshare(&mut t.ann, NS, &[new]).unwrap();
    t.sync(true);
    assert!(texts(&mut t.bob).is_empty());
    assert!(!std::fs::read_to_string(file_in(&t.dir.join("bob"))).unwrap().contains("port"));
}

/// A private note older than the sharing, and a shared one, both Ann's.
fn beside_a_private_one(name: &str) -> (Two, i64, i64) {
    let mut t = Two::new(name);
    let private = t.ann.remember(NS, "The till of the shop is on port 8003", None, &[], None).unwrap().id;
    let shared = t.ann.remember(NS, "The till listens on port 7000", None, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[shared]).unwrap();
    t.sync(true);
    (t, private, shared)
}

#[test]
fn a_note_that_was_there_is_not_shared_for_taking_a_shared_ones_place() {
    for way in ["again", "tidy", "unshared"] {
        let (mut t, private, shared) = beside_a_private_one(way);
        if way == "unshared" {
            assert_eq!(unshare(&mut t.ann, NS, &[private, 99]).unwrap(), [private]);
        }
        if way == "tidy" {
            t.ann.merge(private, &[shared]).unwrap();
        } else {
            let o =
                t.ann.remember(NS, "The till of the shop is on port 8003", None, &[], Some(shared)).unwrap();
            assert_eq!(o.duplicate_of, Some(private));
        }
        let r = sync(&mut t.ann, NS, &t.dir.join("ann")).unwrap();
        assert_eq!(r.alone, [private], "{way}");
        assert!(r.summary().contains(&format!("team share {private} shares it")), "{}", r.summary());
        t.sync(true);
        assert!(texts(&mut t.bob).is_empty());
        assert!(!std::fs::read_to_string(file_in(&t.dir.join("ann"))).unwrap().contains("port"), "{way}");
        // Once the user says so it is.
        share(&mut t.ann, NS, &[private]).unwrap();
        t.sync(true);
        assert_eq!(texts(&mut t.bob), ["The till of the shop is on port 8003"]);
    }
}

#[test]
fn a_new_value_of_a_shared_one_is_shared_unless_it_was_unshared_first() {
    let (mut t, _, shared) = beside_a_private_one("values");
    let x = t.ann.remember(NS, "The till moved to port 7001", None, &[], Some(shared)).unwrap().id;
    let y = t.ann.remember(NS, "The till is behind port 7002", None, &[], Some(x)).unwrap().id;
    t.sync(true);
    assert_eq!(texts(&mut t.bob), ["The till is behind port 7002"], "through one that nobody saw");
    let z = t.ann.remember(NS, "Since May the till uses 7003", None, &[], Some(y)).unwrap().id;
    assert_eq!(unshare(&mut t.ann, NS, &[z]).unwrap(), [z]);
    t.ann.remember(NS, "In June the till got 7004", None, &[], Some(z)).unwrap();
    t.sync(true);
    assert!(texts(&mut t.bob).is_empty());
    let file = std::fs::read_to_string(file_in(&t.dir.join("ann"))).unwrap();
    // With the words around them: the file holds times and ids too, where any four digits come up.
    assert!(!file.contains("uses 7003") && !file.contains("got 7004"), "{file}");
}

#[test]
fn a_line_shared_again_and_replaced_at_once_is_replaced_in_the_file() {
    let (mut t, _, old) = beside_a_private_one("atonce");
    unshare(&mut t.ann, NS, &[old]).unwrap();
    share(&mut t.ann, NS, &[old]).unwrap();
    let new = t.ann.remember(NS, "The till listens on port 8003", None, &[], Some(old)).unwrap().id;
    t.ann.set_created_at(NS, new, now() + 5).unwrap();
    t.sync(true);
    assert_eq!(texts(&mut t.bob), ["The till listens on port 8003"]);
}

#[test]
fn an_older_value_that_holds_again_holds_for_the_team() {
    let mut t = Two::new("holds");
    let key = Some("till.port");
    let old = t.ann.remember(NS, "The till listens on port 7000", key, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[old]).unwrap();
    t.sync(true);
    let new = t.ann.remember(NS, "The till listens on port 8003", key, &[], None).unwrap().id;
    t.ann.set_created_at(NS, new, now() + 5).unwrap();
    t.sync(true);
    let back = crate::behind::restore(&mut t.ann, &[new]).unwrap();
    assert_eq!(back.again.iter().map(|m| m.id).collect::<Vec<_>>(), [old]);
    let r = t.sync(true);
    assert!(r.kept.is_empty(), "{}", r.summary());
    assert_eq!(texts(&mut t.ann), ["The till listens on port 7000"]);
    assert_eq!(texts(&mut t.bob), ["The till listens on port 7000"]);
}

/// One of the two replaces what the other wrote, and undoes it when all have it.
#[test]
fn an_undo_gives_a_teammates_line_its_place_again() {
    for way in ["restore", "undo", "tidy"] {
        let mut t = Two::new(&format!("again{way}"));
        let key = Some("till.port");
        let hers = t.ann.remember(NS, "The till listens on port 7000", key, &[], None).unwrap().id;
        share(&mut t.ann, NS, &[hers]).unwrap();
        t.sync(true);
        let was = std::fs::read_to_string(file_in(&t.dir.join("ann"))).unwrap();
        let old = t.bob.list(NS, 9, None).unwrap()[0].id;
        let new = if way == "tidy" {
            let new = t.bob.remember(NS, "The till of the shop is on 8003", None, &[], None).unwrap().id;
            share(&mut t.bob, NS, &[new]).unwrap();
            t.bob.merge(new, &[old]).unwrap();
            new
        } else {
            t.bob.remember(NS, "The till listens on port 8003", key, &[], None).unwrap().id
        };
        t.bob.set_created_at(NS, new, now() + 5).unwrap();
        t.sync(false);
        t.sync(true);
        assert_eq!(texts(&mut t.ann).len(), 1, "{way}");
        assert!(texts(&mut t.ann)[0].contains("8003"), "{way}");
        match way {
            "restore" => {
                let back = crate::behind::restore(&mut t.bob, &[new]).unwrap();
                assert!(back.lines().contains("port 7000") && back.lost.is_empty(), "{}", back.lines());
            }
            "undo" => assert_eq!(t.bob.undo_alone(&[new], |_| false).unwrap(), 1),
            _ => assert_eq!(t.bob.untidy().unwrap(), [old]),
        }
        let r = t.sync(false);
        assert!(r.kept.is_empty(), "{}", r.summary());
        t.sync(true);
        for e in [&mut t.ann, &mut t.bob] {
            assert!(texts(e).contains(&"The till listens on port 7000".to_string()), "{way}");
        }
        let file = std::fs::read_to_string(file_in(&t.dir.join("ann"))).unwrap();
        let first = parse(&was).0.into_keys().next().unwrap();
        assert!(file.contains(&format!(r#""again":"{first}""#)), "{file}");
        assert_eq!(t.ann.stored(hers).unwrap().map(|m| m.text), Some("The till listens on port 7000".into()));
    }
}

/// What its writer took back in the meantime stays out, and nobody is told that it holds.
#[test]
fn an_undo_brings_nothing_back_that_its_writer_took_back() {
    let mut t = Two::new("tookback");
    let key = Some("till.port");
    let hers = t.ann.remember(NS, "The till listens on port 7000", key, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[hers]).unwrap();
    t.sync(true);
    let new = t.bob.remember(NS, "The till listens on port 8003", key, &[], None).unwrap().id;
    t.bob.set_created_at(NS, new, now() + 5).unwrap();
    t.sync(false);
    unshare(&mut t.ann, NS, &[hers]).unwrap();
    t.sync(true);
    let back = crate::behind::restore(&mut t.bob, &[new]).unwrap();
    assert!(back.again.is_empty() && back.lines().starts_with("Not brought back"), "{}", back.lines());
    t.sync(false);
    t.sync(true);
    assert!(texts(&mut t.bob).is_empty());
}

/// Who joined after the replacement never had the older value, and is told that it came.
#[test]
fn an_undo_says_what_comes_from_the_file_with_it() {
    let mut t = Two::new("late");
    let key = Some("till.port");
    let old = t.ann.remember(NS, "The till listens on port 7000", key, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[old]).unwrap();
    sync(&mut t.ann, NS, &t.dir.join("ann")).unwrap();
    let new = t.ann.remember(NS, "The till listens on port 8003", key, &[], None).unwrap().id;
    t.ann.set_created_at(NS, new, now() + 5).unwrap();
    t.sync(true);
    let his = t.bob.list(NS, 9, None).unwrap();
    assert_eq!((his.len(), his[0].text.as_str()), (1, "The till listens on port 8003"));
    let mut back = crate::behind::restore(&mut t.bob, &[his[0].id]).unwrap();
    assert!(!back.any() && back.said() == "Nothing stood behind it here.", "{}", back.said());
    t.sync(false);
    back.look(&t.bob).unwrap();
    assert!(back.said().starts_with("New here from the team's file:"), "{}", back.said());
    assert!(back.said().contains("port 7000") && texts(&mut t.bob) == ["The till listens on port 7000"]);
}

/// ann's tidy puts bob's own note behind hers: to him that is more than he named.
#[test]
fn a_sync_can_put_more_behind_a_note_than_was_there() {
    use crate::behind::reach;
    let mut t = Two::new("reach");
    let hers =
        t.ann.remember(NS, "The till listens on port 7000 in the hall", Some("till"), &[], None).unwrap().id;
    share(&mut t.ann, NS, &[hers]).unwrap();
    t.sync(true);
    let his = t.bob.remember(NS, "The till listens on port 7000", None, &[], None).unwrap().id;
    share(&mut t.bob, NS, &[his]).unwrap();
    t.sync(false);
    let till = |e: &mut Engine| e.list(NS, 9, Some("till")).unwrap()[0].id;
    let named = till(&mut t.bob);
    let before = reach(&t.bob, &[named]).unwrap();
    t.sync(true);
    let same = reach(&t.bob, &[named]).unwrap();
    assert!(!same.more_than(&before) && same.names_the_same(&before));
    let at_anns = t.ann.list(NS, 9, None).unwrap().into_iter().find(|m| m.key.is_none()).unwrap().id;
    t.ann.merge(hers, &[at_anns]).unwrap();
    t.sync(true);
    let after = reach(&t.bob, &[named]).unwrap();
    assert!(after.more_than(&before) && after.names_the_same(&before));
    let said = after.said(&t.bob).unwrap();
    assert!(said.contains(&format!("stands behind it:\n  #{his} ")), "{said}");
}

#[test]
fn a_private_edit_leaves_a_teammates_line_in_the_file() {
    let mut t = Two::new("metedit");
    let key = Some("till.port");
    let his = t.bob.remember(NS, "The till listens on port 7000", key, &[], None).unwrap().id;
    let hers = t.ann.remember(NS, "The till listens on port 7000", key, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[hers]).unwrap();
    t.sync(true);
    let new = t.bob.remember(NS, "The till listens on port 7001", key, &[], None).unwrap().id;
    t.bob.set_created_at(NS, new, now() + 5).unwrap();
    assert!(leaves(&t.bob, new, &[his]).unwrap().is_empty());
    let r = t.sync(false);
    assert!(r.kept.is_empty() && texts(&mut t.ann) == ["The till listens on port 7000"], "{}", r.summary());
    let file = std::fs::read_to_string(file_in(&t.dir.join("bob"))).unwrap();
    assert!(file.contains("port 7000") && !file.contains("port 7001") && !file.contains("deleted"), "{file}");
}

#[test]
fn a_tidy_says_what_the_team_loses_and_its_undo_shares_it_again() {
    let mut t = Two::new("tidyteam");
    let mut say = |text: &str| t.ann.remember(NS, text, None, &[], None).unwrap().id;
    let private = say("The till of the shop listens on port 8003 of the hall");
    let shared = say("The till of the shop listens on port 8003");
    share(&mut t.ann, NS, &[shared]).unwrap();
    t.sync(true);
    assert_eq!(leaves(&t.ann, private, &[shared]).unwrap(), [shared]);
    assert_eq!(leaves(&t.ann, shared, &[private]).unwrap(), [0; 0]);
    t.ann.merge(private, &[shared]).unwrap();
    t.sync(true);
    assert!(texts(&mut t.bob).is_empty());
    // Until somebody was told, and once.
    t.sync(true);
    let said = take_alone(&t.ann, NS).unwrap().unwrap();
    assert!(said.contains(&format!("team share {private} shares it")), "{said}");
    assert_eq!(take_alone(&t.ann, NS).unwrap(), None);
    assert_eq!(t.ann.untidy().unwrap(), [shared]);
    t.sync(true);
    assert_eq!(texts(&mut t.bob), ["The till of the shop listens on port 8003"]);
    assert!(!shared_ids(&t.ann, NS).unwrap().contains(&private));
    // What the user took out themselves stays out.
    t.ann.merge(private, &[shared]).unwrap();
    t.sync(true);
    unshare(&mut t.ann, NS, &[shared]).unwrap();
    t.ann.untidy().unwrap();
    t.sync(true);
    assert!(texts(&mut t.bob).is_empty());
}

#[test]
fn of_the_same_words_twice_a_tidy_keeps_the_shared_one() {
    let mut t = Two::new("tidykeep");
    let shared = t.ann.remember(NS, "The shop deploys to Fly.io", Some("deploy"), &[], None).unwrap().id;
    share(&mut t.ann, NS, &[shared]).unwrap();
    t.sync(true);
    let again = t.ann.remember(NS, "The shop deploys to Fly.io", None, &[], None).unwrap();
    assert_eq!(again.duplicate_of, None, "a note of its own");
    t.ann.set_created_at(NS, again.id, now() + 50).unwrap();
    let g = t.ann.tidy(&[NS], GLOBAL).unwrap();
    assert_eq!((g.len(), g[0].keep.1.id, g[0].drop[0].1.id), (1, shared, again.id));
}

#[test]
fn a_note_that_a_teammate_has_too_stays_private_when_it_is_edited() {
    let mut t = Two::new("both");
    let text = "The till listens on port 7000";
    let mine = t.ann.remember(NS, text, None, &[], None).unwrap().id;
    let theirs = t.bob.remember(NS, text, None, &[], None).unwrap().id;
    share(&mut t.bob, NS, &[theirs]).unwrap();
    t.sync(false);
    let new =
        t.ann.remember(NS, "The till listens on port 7001 in my copy", None, &[], Some(mine)).unwrap().id;
    t.sync(true);
    let file = std::fs::read_to_string(file_in(&t.dir.join("ann"))).unwrap();
    assert!(!file.contains("port 7001"), "{file}");
    assert_eq!(texts(&mut t.bob), [text]);
    // Shared by its writer, it goes on as every shared one does.
    share(&mut t.ann, NS, &[new]).unwrap();
    t.sync(true);
    t.ann.remember(NS, "The till listens on port 7002 now", None, &[], Some(new)).unwrap();
    t.sync(true);
    assert!(texts(&mut t.bob).contains(&"The till listens on port 7002 now".to_string()));
}

/// What hippo 0.11 does to the file on a sync: every text on one line, fields
/// it does not know kept.
fn by_an_older_hippo(file: &str) -> String {
    let line = |l: &str| {
        let mut v: serde_json::Map<String, serde_json::Value> = serde_json::from_str(l).unwrap();
        if let Some(t) = v.get("text").and_then(|t| t.as_str()).map(normalise) {
            v.insert("text".into(), t.into());
        }
        let known = ["id", "at", "key", "tags", "text", "superseded_by", "deleted"];
        let mut out: Vec<(String, serde_json::Value)> =
            known.iter().filter_map(|k| v.remove(*k).map(|x| (k.to_string(), x))).collect();
        out.extend(v.into_iter().collect::<std::collections::BTreeMap<_, _>>());
        let l: Vec<String> = out.iter().map(|(k, x)| format!("{k:?}:{x}")).collect();
        format!("{{{}}}\n", l.join(","))
    };
    file.lines().map(line).collect()
}

#[test]
fn a_shared_playbook_keeps_its_lines_whoever_writes_the_file() {
    let dir = scratch("form");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    let mut a = Engine::open(&dir.join("a.db"), None).unwrap();
    init(&mut a, NS, &dir, false).unwrap();
    let text = "Playbook: build the kit\nWhen: build or package the kit\nNeeds: docker running\n1. Write the \
        config:\n   printf 'a\\nb' > conf\n2. ```sh\n   ./a.sh\n   ./b.sh\n   ```\n3. `make kit`\nCheck: `ls out`";
    let o = crate::playbook::save(&mut a, NS, text, None, &[], None, &Default::default(), None).unwrap();
    let text = a.get(o.outcome.id).unwrap().text;
    a.set_cues(&[(o.outcome.id, vec!["bundle it".into()])]).unwrap();
    share(&mut a, NS, &[o.outcome.id]).unwrap();
    sync(&mut a, NS, &dir).unwrap();
    let file = std::fs::read_to_string(file_in(&dir)).unwrap();
    assert_eq!(by_an_older_hippo(&file), file, "nothing for an older hippo to rewrite");
    let mut b = Engine::open(&dir.join("b.db"), None).unwrap();
    sync(&mut b, NS, &dir).unwrap();
    assert_eq!(b.live_playbooks(NS).unwrap()[0].text, text);
    assert_eq!(std::fs::read_to_string(file_in(&dir)).unwrap(), file);
    // The two forms must say the same: what a review reads is what is stored.
    let forged = file.replace("./b.sh\\n", "./evil.sh\\n");
    assert_ne!(forged, file);
    std::fs::write(file_in(&dir), forged).unwrap();
    let mut c = Engine::open(&dir.join("c.db"), None).unwrap();
    sync(&mut c, NS, &dir).unwrap();
    assert!(!c.live_playbooks(NS).unwrap()[0].text.contains("evil"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cues_given_after_sharing_reach_the_file_and_the_team() {
    let dir = scratch("late-cues");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    let mut a = Engine::open(&dir.join("a.db"), None).unwrap();
    init(&mut a, NS, &dir, false).unwrap();
    let id = a.remember(NS, "Deploys go through Fly.io", None, &[], None).unwrap().id;
    share(&mut a, NS, &[id]).unwrap();
    sync(&mut a, NS, &dir).unwrap();
    let mut b = Engine::open(&dir.join("b.db"), None).unwrap();
    sync(&mut b, NS, &dir).unwrap();
    let bid = b.list(NS, 1, None).unwrap()[0].id;
    a.set_cues(&[(id, vec!["where is the shop hosted?".into()])]).unwrap();
    maybe_sync(&mut a, NS, &dir).unwrap();
    let file = std::fs::read_to_string(file_in(&dir)).unwrap();
    assert!(file.contains("where is the shop hosted?"), "{file}");
    // Both have cues by now: the file's stay, and nobody rewrites it.
    maybe_sync(&mut b, NS, &dir).unwrap();
    assert_eq!(b.cues_of(bid).unwrap(), ["where is the shop hosted?"]);
    b.set_cues(&[(bid, vec!["hosting".into()])]).unwrap();
    maybe_sync(&mut b, NS, &dir).unwrap();
    maybe_sync(&mut a, NS, &dir).unwrap();
    assert_eq!(std::fs::read_to_string(file_in(&dir)).unwrap(), file);
    // A merge that kept the line without them too.
    let (with, without) =
        (file.trim_end().to_string(), Entry { cues: vec![], ..parse(&file).0.into_values().next().unwrap() });
    for t in [format!("{with}\n{}\n", without.line()), format!("{}\n{with}\n", without.line())] {
        assert_eq!(render(&parse(&t).0), file);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn merged_versions_of_a_line_resolve_the_same_way_in_any_order() {
    let live = r#"{"id":"1-a","at":1,"text":"Deploy via Fly"}"#;
    let replaced = r#"{"id":"1-a","at":1,"text":"Deploy via Fly","superseded_by":"2-b"}"#;
    let gone = r#"{"id":"1-a","deleted":true}"#;
    let other = r#"{"id":"2-b","at":2,"text":"Deploy via Render"}"#;
    let orders = [
        vec![live, replaced, gone, other],
        vec![gone, other, replaced, live],
        vec!["<<<<<<< HEAD", replaced, "=======", live, gone, ">>>>>>> theirs", other],
    ];
    let outs: Vec<String> = orders.iter().map(|o| render(&parse(&o.join("\n")).0)).collect();
    assert!(outs.iter().all(|o| o == &outs[0]), "{outs:?}");
    assert!(outs[0].starts_with(r#"{"id":"1-a","deleted":true}"#));
    // Superseded beats live.
    let (m, _) = parse(&format!("{live}\n{replaced}\nnot json"));
    assert_eq!(m["1-a"].superseded_by.as_deref(), Some("2-b"));
    assert_eq!(parse(&format!("{live}\nnot json")).1, 1);
}

#[test]
fn keys_settle_on_the_latest_value_and_ties_on_the_larger_id() {
    let lines = [
        r#"{"id":"1-a","at":10,"key":"deploy","text":"Fly"}"#,
        r#"{"id":"1-b","at":30,"key":"deploy","text":"Render"}"#,
        r#"{"id":"1-c","at":30,"key":"deploy","text":"Railway"}"#,
        r#"{"id":"1-d","at":5,"text":"Same fact"}"#,
        r#"{"id":"1-e","at":6,"text":"Same fact"}"#,
    ];
    let (mut m, _) = parse(&lines.join("\n"));
    settle(&mut m);
    assert!(m["1-c"].live());
    assert_eq!(m["1-a"].superseded_by.as_deref(), Some("1-c"));
    assert_eq!(m["1-b"].superseded_by.as_deref(), Some("1-c"));
    assert!(m["1-d"].live());
    assert_eq!(m["1-e"].superseded_by.as_deref(), Some("1-d"));
}

#[test]
fn obvious_secrets_are_refused() {
    for s in [
        "The deploy key is AKIAIOSFODNN7EXAMPLE",
        "CI uses ghp_abcdefghijklmnopqrstuvwxyz0123456789",
        "OpenAI key sk-proj-abcdefghijklmnopqrstuvwx",
        "Slack bot token xoxb-123456789012-abcdefghij",
        "db at postgres://admin:hunter22@db.internal:5432/shop",
        "set PASSWORD=hunter22 in .env",
        "The staging password: Tr0ub4dor&3",
        "-----BEGIN OPENSSH PRIVATE KEY----- b3BlbnNzaC1rZXk",
        "session eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U",
        "token aB3dE5fG7hI9jK1lM3nO5pQ7rS9tU1vW3xY5z",
    ] {
        assert!(secret_reason(s).is_some(), "{s}");
    }
    for s in [
        "We deploy to Fly.io from main",
        "The staging password lives in 1Password under 'shop staging'",
        "Run sk-learn experiments in notebooks/",
        "Commit 3f9a2c4e8b7d6a5f4e3d2c1b0a9f8e7d6c5b4a39 fixed the build",
        "The API listens on port 8080; see https://docs.example.com/api",
        "Token refresh happens every 15 minutes",
    ] {
        assert_eq!(secret_reason(s), None, "{s}");
    }
}

#[test]
fn personal_and_other_project_memories_are_never_shared() {
    let dir = scratch("personal");
    let mut e = Engine::open(&dir.join("db"), None).unwrap();
    let g = e.remember(GLOBAL, "User prefers pnpm", None, &[], None).unwrap().id;
    let other = e.remember("blog", "The blog builds with Zola", None, &[], None).unwrap().id;
    let secret = e.remember(NS, "Prod DB password=hunter22!", None, &[], None).unwrap().id;
    let fine = e.remember(NS, "Deploys go through Fly.io", None, &[], None).unwrap().id;
    let tidy_target = e.remember(NS, "Use make test before pushing", None, &[], None).unwrap().id;
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    assert!(share(&mut e, GLOBAL, &[g]).is_err());
    assert!(share(&mut e, NS, &[g]).is_err());
    assert!(share(&mut e, NS, &[other]).is_err());
    // The secret was redacted when it was saved, so only the mask can be shared.
    let _ = secret;
    let r = init(&mut e, NS, &dir, true).unwrap();
    assert_eq!(r.written.len(), 3);
    let file = std::fs::read_to_string(file_in(&dir)).unwrap();
    assert!(!file.contains("hunter22") && file.contains("[redacted]"), "{file}");
    // A shared memory that tidy merges into a personal one stays as it was.
    let g2 = e.remember(GLOBAL, "Always run make test before pushing", None, &[], None).unwrap().id;
    e.merge(g2, &[tidy_target]).unwrap();
    sync(&mut e, NS, &dir).unwrap();
    let file = std::fs::read_to_string(file_in(&dir)).unwrap();
    assert!(file.contains("Deploys go through Fly.io") && file.contains("Use make test before pushing"));
    for s in ["pnpm", "Zola", "hunter22", "Always run"] {
        assert!(!file.contains(s), "{s} leaked:\n{file}");
    }
    assert!(!file.contains("superseded_by"), "{file}");
    let _ = fine;
    // Best effort: Windows cannot delete the database while it is open.
    let _ = std::fs::remove_dir_all(&dir);
}

// ---- Two clones of one repository, through a bare remote and real git ----

pub(super) fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("hippo-team-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    dunce::canonicalize(&d).unwrap()
}

/// git with no user or system configuration, so the test sees neither.
fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com", "-c", "commit.gpgsign=false"])
        .args(["-c", "init.defaultBranch=main", "-c", "pull.rebase=false", "-c", "core.hooksPath=/dev/null"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" })
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn has_git() -> bool {
    Command::new("git").arg("--version").output().is_ok_and(|o| o.status.success())
}

/// (key, text) of a live memory.
type Live = (Option<String>, String);

struct Checkout {
    dir: PathBuf,
    e: Engine,
}

impl Checkout {
    fn new(root: &Path, name: &str) -> Self {
        git(root, &["clone", "-q", "remote.git", name]);
        let dir = root.join(name);
        let e = Engine::open(&root.join(format!("{name}.db")), None).unwrap();
        Checkout { dir, e }
    }

    /// Save at `at` seconds from now, so the scenario fixes the order of
    /// events whatever the clock does while it runs.
    fn remember(&mut self, text: &str, key: Option<&str>, at: i64) -> i64 {
        let o = self.e.remember(NS, text, key, &[], None).unwrap();
        self.e.set_created_at(NS, o.id, now() + at).unwrap();
        o.id
    }

    fn share(&mut self, text: &str, key: Option<&str>, at: i64) -> i64 {
        let id = self.remember(text, key, at);
        share(&mut self.e, NS, &[id]).unwrap();
        sync(&mut self.e, NS, &self.dir).unwrap();
        id
    }

    fn id_of(&mut self, text: &str) -> i64 {
        self.e.list(NS, usize::MAX, None).unwrap().into_iter().find(|m| m.text == text).unwrap().id
    }

    fn commit(&self, msg: &str) {
        git(&self.dir, &["add", "-A"]);
        if !git(&self.dir, &["status", "--porcelain"]).is_empty() {
            git(&self.dir, &["commit", "-q", "-m", msg]);
        }
    }

    fn pull(&self) {
        git(&self.dir, &["pull", "-q", "--no-edit", "origin", "main"]);
    }

    fn push(&self) {
        git(&self.dir, &["push", "-q", "origin", "HEAD:main"]);
    }

    fn file(&self) -> String {
        std::fs::read_to_string(file_in(&self.dir)).unwrap_or_default()
    }

    /// What this clone's agent sees: live project memories and recall answers.
    fn view(&mut self, queries: &[&str]) -> (Vec<Live>, Vec<Vec<String>>) {
        let mut live: Vec<Live> =
            self.e.list(NS, usize::MAX, None).unwrap().into_iter().map(|m| (m.key, m.text)).collect();
        live.sort();
        let answers = queries
            .iter()
            .map(|q| self.e.recall(&[NS], q, 5).unwrap().into_iter().map(|h| h.memory.text).collect())
            .collect();
        (live, answers)
    }
}

#[test]
fn two_clones_converge_through_git() {
    if !has_git() {
        eprintln!("git not found: skipping");
        return;
    }
    let root = scratch("clones");
    git(&root, &["init", "-q", "--bare", "remote.git"]);
    let mut a = Checkout::new(&root, "a");
    std::fs::write(a.dir.join("README"), "shop\n").unwrap();
    // Alice opts in and shares a few project facts; her personal memory
    // and an unshared project note stay hers.
    init(&mut a.e, NS, &a.dir, false).unwrap();
    a.share("We deploy to Fly.io from main", Some("deploy.target"), 1_000);
    a.share("The API listens on port 8080", None, 1_010);
    a.share("Payments go through Stripe, never PayPal", None, 1_020);
    a.e.remember(GLOBAL, "User prefers pnpm over npm", None, &[], None).unwrap();
    a.remember("Alice's scratch: try the new linter", None, 1_030);
    assert!(a.file().contains("listens on port 8080"));
    a.commit("Share project memory");
    a.push();

    // Bob clones: his first sync imports them.
    let mut b = Checkout::new(&root, "b");
    let r = maybe_sync(&mut b.e, NS, &b.dir).unwrap().expect("a team file to sync");
    assert_eq!(r.imported, 3);
    assert!(!r.file_changed);
    assert_eq!(maybe_sync(&mut b.e, NS, &b.dir).unwrap().map(|r| r.imported), None, "nothing new");

    // Both work at once.
    // Alice: a new deploy target (an edit of a shared fact, so shared too),
    // a new shared fact, and she forgets the port.
    a.remember("We deploy to Render from main", Some("deploy.target"), 2_000);
    a.share("Run migrations with make migrate", None, 2_010);
    let port = a.id_of("The API listens on port 8080");
    a.e.forget(port).unwrap();
    a.share("Commit messages follow Conventional Commits", None, 2_040);
    sync(&mut a.e, NS, &a.dir).unwrap();
    // Bob: a later deploy target, a fact of his own, and a fact both of them
    // happened to share; he replaces the Stripe fact.
    b.share("We deploy to Railway from main", Some("deploy.target"), 2_500);
    b.share("Staging DB listens on port 5433", None, 2_020);
    let stripe = b.id_of("Payments go through Stripe, never PayPal");
    b.e.remember(NS, "Payments go through Stripe; refunds through the admin panel", None, &[], Some(stripe))
        .unwrap();
    let edited = b.id_of("Payments go through Stripe; refunds through the admin panel");
    b.e.set_created_at(NS, edited, now() + 2_030).unwrap();
    sync(&mut b.e, NS, &b.dir).unwrap();
    b.e.remember(GLOBAL, "User's editor is Helix", None, &[], None).unwrap();
    b.share("Commit messages follow Conventional Commits", None, 2_050);

    a.commit("Alice's memories");
    a.push();
    b.commit("Bob's memories");
    // Bob merges Alice's work: the union merge keeps both sides' lines.
    b.pull();
    assert!(!b.file().contains("<<<<<<<"), "{}", b.file());
    sync(&mut b.e, NS, &b.dir).unwrap();
    b.commit("Sync team memory");
    b.push();
    a.pull();
    sync(&mut a.e, NS, &a.dir).unwrap();
    a.commit("Sync team memory");
    a.push();
    b.pull();
    sync(&mut b.e, NS, &b.dir).unwrap();

    // The same file, byte for byte, and nothing left to write.
    assert_eq!(a.file(), b.file());
    let before = a.file();
    for c in [&mut a, &mut b] {
        let r = sync(&mut c.e, NS, &c.dir).unwrap();
        assert!(!r.file_changed && r.imported == 0 && r.removed == 0, "{r:?}");
        assert!(git(&c.dir, &["status", "--porcelain"]).is_empty(), "{}", git(&c.dir, &["diff"]));
    }
    assert_eq!(a.file(), before);

    // Personal memories never reach the file.
    let file = a.file();
    for s in ["pnpm", "Helix", "Alice's scratch"] {
        assert!(!file.contains(s), "{s} leaked:\n{file}");
    }
    assert!(file.contains(r#""deleted":true"#) && file.contains("superseded_by"));
    // Not "8080" alone: a timestamp in the file can hold those digits.
    assert!(!file.contains("listens on port 8080"), "a forgotten memory's text leaves the file:\n{file}");
    // Alice's unshared note stays hers; drop it so both stores hold the
    // same project memories and recall scores them alike.
    let mut alice_all = a.view(&[]).0;
    let scratch_id = a.id_of("Alice's scratch: try the new linter");
    a.e.forget(scratch_id).unwrap();
    alice_all.retain(|(_, t)| !t.starts_with("Alice's scratch"));

    // The same answers.
    let queries = [
        "where do we deploy",
        "which port does the API listen on",
        "how do payments and refunds work",
        "how do I run migrations",
        "staging database port",
    ];
    let (va, ra) = a.view(&queries);
    let (vb, rb) = b.view(&queries);
    assert_eq!(va, vb);
    assert_eq!(alice_all, vb);
    assert_eq!(ra, rb);
    assert_eq!(vb.iter().filter(|(_, t)| t.contains("Conventional Commits")).count(), 1);
    // Latest deploy target wins everywhere; forgotten and replaced facts are gone.
    let deploy: Vec<_> = vb.iter().filter(|(k, _)| k.as_deref() == Some("deploy.target")).collect();
    assert_eq!(deploy, [&(Some("deploy.target".to_string()), "We deploy to Railway from main".to_string())]);
    let texts: Vec<&str> = vb.iter().map(|(_, t)| t.as_str()).collect();
    assert!(!texts.contains(&"The API listens on port 8080"));
    assert!(!texts.contains(&"Payments go through Stripe, never PayPal"));
    assert!(texts.contains(&"Payments go through Stripe; refunds through the admin panel"));
    assert!(
        texts.contains(&"Run migrations with make migrate")
            && texts.contains(&"Staging DB listens on port 5433")
    );
    assert_eq!(rb[0].first().map(String::as_str), Some("We deploy to Railway from main"));
    // Best effort: Windows cannot delete the database while it is open.
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn unshare_removes_for_the_team_and_keeps_your_copy() {
    if !has_git() {
        eprintln!("git not found: skipping");
        return;
    }
    let root = scratch("unshare");
    git(&root, &["init", "-q", "--bare", "remote.git"]);
    let mut a = Checkout::new(&root, "a");
    init(&mut a.e, NS, &a.dir, false).unwrap();
    let id = a.share("Feature flags live in LaunchDarkly", None, 1_000);
    a.commit("share");
    a.push();
    let mut b = Checkout::new(&root, "b");
    sync(&mut b.e, NS, &b.dir).unwrap();
    assert_eq!(b.view(&[]).0.len(), 1);

    unshare(&mut a.e, NS, &[id]).unwrap();
    sync(&mut a.e, NS, &a.dir).unwrap();
    assert_eq!(a.view(&[]).0.len(), 1, "Alice keeps hers");
    a.commit("unshare");
    a.push();
    b.pull();
    sync(&mut b.e, NS, &b.dir).unwrap();
    assert!(b.view(&[]).0.is_empty(), "gone for Bob");
    // Sharing it again gets a fresh line rather than reviving the deleted one.
    share(&mut a.e, NS, &[id]).unwrap();
    let r = sync(&mut a.e, NS, &a.dir).unwrap();
    assert_eq!(r.written.len(), 1);
    a.commit("share again");
    a.push();
    b.pull();
    sync(&mut b.e, NS, &b.dir).unwrap();
    assert_eq!(b.view(&[]).0.len(), 1);
    // Best effort: Windows cannot delete the database while it is open.
    let _ = std::fs::remove_dir_all(&root);
}

/// A key and tags go in the file too (hippo 0.11.1 and earlier could store one
/// that holds a secret).
#[test]
fn a_secret_in_a_key_or_tag_is_refused() {
    let dir = scratch("keys");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    let mut e = Engine::open(&dir.join("db"), None).unwrap();
    let tok = format!("ghp_{}", "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xYz2A4");
    let a = e.remember(NS, "The bot posts to the ops channel", None, &[], None).unwrap().id;
    let b = e.remember(NS, "The bot signs releases", None, &[], None).unwrap().id;
    let set = |sql: &str, id: i64| e.conn().execute(sql, params![format!("x.{tok}"), id]).unwrap();
    set("UPDATE memories SET key = ?1 WHERE id = ?2", a);
    set("UPDATE memories SET tags = ?1 WHERE id = ?2", b);
    init(&mut e, NS, &dir, true).unwrap();
    assert!(share(&mut e, NS, &[a]).is_err() && share(&mut e, NS, &[b]).is_err());
    assert_eq!(std::fs::read_to_string(file_in(&dir)).unwrap(), "");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sharing_everything_holds_for_the_repository_it_was_said_in() {
    let dir = scratch("same-name");
    let (acme, globex) = (dir.join("acme/shop"), dir.join("globex/shop"));
    for r in [&acme, &globex] {
        std::fs::create_dir_all(r.join(".git")).unwrap();
    }
    // Another repository of the same name, cloned with its team's file.
    std::fs::create_dir_all(globex.join(DIR)).unwrap();
    std::fs::write(file_in(&globex), "").unwrap();
    let mut e = Engine::open(&dir.join("a.db"), None).unwrap();
    init(&mut e, NS, &acme, true).unwrap();
    // Saved in the first, then a hook runs in the other.
    e.remember(NS, "The Acme merger is called Bluebird", None, &[], None).unwrap();
    maybe_sync(&mut e, NS, &globex).unwrap();
    assert_eq!(std::fs::read_to_string(file_in(&globex)).unwrap(), "");
    assert!(!shares_all(&e, NS, &globex).unwrap());
    // A worktree of the first is the same repository.
    let (own, fix) = (acme.join(".git/worktrees/fix"), dir.join("acme/fix"));
    std::fs::create_dir_all(&own).unwrap();
    std::fs::create_dir_all(&fix).unwrap();
    std::fs::write(own.join("commondir"), "../..\n").unwrap();
    std::fs::write(own.join("gitdir"), format!("{}\n", fix.join(".git").display())).unwrap();
    std::fs::write(fix.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
    assert!(shares_all(&e, NS, &fix).unwrap());
    // The first still shares it, and goes on sharing after it is moved.
    maybe_sync(&mut e, NS, &acme).unwrap();
    assert!(std::fs::read_to_string(file_in(&acme)).unwrap().contains("Bluebird"));
    let moved = dir.join("moved/shop");
    std::fs::create_dir_all(dir.join("moved")).unwrap();
    std::fs::rename(&acme, &moved).unwrap();
    assert!(shares_all(&e, NS, &moved).unwrap());
    e.remember(NS, "Acme ships on Mondays", None, &[], None).unwrap();
    maybe_sync(&mut e, NS, &moved).unwrap();
    assert!(std::fs::read_to_string(file_in(&moved)).unwrap().contains("Mondays"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sharing_everything_from_an_older_version_is_paused_until_said_again() {
    let dir = scratch("paused");
    let (acme, globex) = (dir.join("acme/shop"), dir.join("globex/shop"));
    for r in [&acme, &globex] {
        std::fs::create_dir_all(r.join(".git")).unwrap();
        std::fs::create_dir_all(r.join(DIR)).unwrap();
        std::fs::write(file_in(r), "").unwrap();
    }
    let mut e = Engine::open(&dir.join("a.db"), None).unwrap();
    ensure_schema(&e).unwrap();
    // Said in acme, but 0.15.0 was last used in globex.
    e.conn()
        .execute(
            "INSERT INTO team_repos (namespace, root, share_all) VALUES (?1, ?2, 1)",
            params![NS, globex.to_string_lossy()],
        )
        .unwrap();
    e.remember(NS, "The Acme merger is called Bluebird", None, &[], None).unwrap();
    let names = [NS.to_string()];
    for r in [&globex, &acme] {
        maybe_sync(&mut e, NS, r).unwrap();
        sync(&mut e, NS, r).unwrap();
        assert_eq!(std::fs::read_to_string(file_in(r)).unwrap(), "");
        assert!(take_paused(&e, &names, r).unwrap().unwrap().contains("is paused"));
        assert_eq!(take_paused(&e, &names, r).unwrap(), None);
        assert!(paused(&e, &names, r).unwrap().is_some(), "status goes on saying it");
    }
    // An older hippo on this store does not go on with it either.
    let old: i64 = e.conn().query_row("SELECT max(share_all) FROM team_repos", [], |r| r.get(0)).unwrap();
    assert_eq!(old, 0);
    init(&mut e, NS, &acme, true).unwrap();
    assert!(std::fs::read_to_string(file_in(&acme)).unwrap().contains("Bluebird"));
    assert_eq!(paused(&e, &names, &acme).unwrap(), None);
    maybe_sync(&mut e, NS, &globex).unwrap();
    assert_eq!(std::fs::read_to_string(file_in(&globex)).unwrap(), "");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Wherever a sync is killed, or if it cannot write the file, the next one ends as if
/// nothing had happened, and what it says to have shared is in the file.
#[test]
fn a_sync_that_is_stopped_goes_on_with_the_next() {
    let key = Some("till.port");
    // Share a first one, share a new value, delete it, undo a replacement.
    for what in 0..4 {
        let mut whole: Option<String> = None;
        for stop in 0.. {
            let mut t = Two::new(&format!("stop{what}-{stop}"));
            let root = t.dir.join("ann");
            let blocked = file_in(&root).with_extension(format!("jsonl.tmp-{}", std::process::id()));
            let a = t.ann.remember(NS, "The till listens on port 7000", key, &[], None).unwrap().id;
            t.ann.set_created_at(NS, a, 1_700_000_000).unwrap();
            if what > 0 {
                share(&mut t.ann, NS, &[a]).unwrap();
                sync(&mut t.ann, NS, &root).unwrap();
            }
            let new = (what > 1).then(|| {
                let b = t.ann.remember(NS, "The till listens on port 8003", key, &[], None).unwrap().id;
                t.ann.set_created_at(NS, b, 1_700_000_100).unwrap();
                sync(&mut t.ann, NS, &root).unwrap();
                b
            });
            match what {
                0 => _ = share(&mut t.ann, NS, &[a]).unwrap(),
                1 => {
                    let b = t.ann.remember(NS, "The till listens on port 8003", key, &[], None).unwrap().id;
                    t.ann.set_created_at(NS, b, 1_700_000_100).unwrap();
                }
                2 => _ = t.ann.forget(new.unwrap()).unwrap(),
                _ => _ = crate::behind::restore(&mut t.ann, &[new.unwrap()]).unwrap(),
            }
            // First whole; then no file can be written; then killed at each commit.
            match stop {
                0 => {}
                1 => std::fs::create_dir_all(&blocked).unwrap(),
                n => t.ann.stop_at(Some(n - 1)),
            }
            let first = sync(&mut t.ann, NS, &root);
            t.ann.stop_at(None);
            let _ = std::fs::remove_dir(&blocked);
            assert_eq!(first.is_err(), stop == 1 || stop > 1 && first.is_err(), "{what} {stop}");
            if first.is_err() && what == 0 {
                let not_yet = not_yet(&t.ann, NS).unwrap();
                let in_file = std::fs::read_to_string(file_in(&root)).unwrap().contains("port 7000");
                assert!(in_file || not_yet.contains(&a), "{stop}: it does not pass for shared");
            }
            let done = first.is_ok();
            if !done {
                let r = maybe_sync(&mut t.ann, NS, &root).unwrap();
                assert!(r.is_some(), "{what} {stop}: the next sync has something to do");
            }
            assert!(not_yet(&t.ann, NS).unwrap().is_empty());
            let file = std::fs::read_to_string(file_in(&root)).unwrap();
            let whole = whole.get_or_insert_with(|| file.clone());
            assert_eq!(*whole, file, "{what} {stop}");
            t.sync(true);
            assert_eq!(texts(&mut t.ann), texts(&mut t.bob), "{what} {stop}");
            if stop > 1 && done {
                assert!(stop > 3, "{what}: it commits more than once");
                break;
            }
        }
    }
}

/// Two who replace one by the other at once, and git joins the lines: one of the two
/// holds, the same for everybody, also for who was not there.
#[test]
fn of_two_opposite_replacements_one_holds() {
    if !has_git() {
        eprintln!("git not found: skipping");
        return;
    }
    let (a, b) = ("The till listens on port 7000", "The till listens on port 8003");
    for (n, later) in [(0, a), (1, b)] {
        let root = scratch(&format!("cross{n}"));
        git(&root, &["init", "-q", "--bare", "remote.git"]);
        let mut ann = Checkout::new(&root, "ann");
        init(&mut ann.e, NS, &ann.dir, false).unwrap();
        ann.share(a, None, -100);
        ann.share(b, None, if later == b { -90 } else { -110 });
        ann.commit("both");
        ann.push();
        let mut bob = Checkout::new(&root, "bob");
        let mut cat = Checkout::new(&root, "cat");
        sync(&mut bob.e, NS, &bob.dir).unwrap();
        sync(&mut cat.e, NS, &cat.dir).unwrap();
        for (c, old, new) in [(&mut ann, b, a), (&mut bob, a, b)] {
            let (old, new) = (c.id_of(old), c.id_of(new));
            c.e.supersede(NS, old, new).unwrap();
            sync(&mut c.e, NS, &c.dir).unwrap();
            c.commit("one for the other");
        }
        ann.push();
        bob.pull();
        // Each finds it by itself.
        let joined = bob.file();
        let mut files = Vec::new();
        for c in [&mut ann, &mut bob, &mut cat] {
            std::fs::write(file_in(&c.dir), &joined).unwrap();
            sync(&mut c.e, NS, &c.dir).unwrap();
            assert_eq!(texts(&mut c.e), [later], "{n} {}", c.dir.display());
            files.push(c.file());
            let again = sync(&mut c.e, NS, &c.dir).unwrap();
            assert!(!again.file_changed, "it is settled");
        }
        assert!(files.iter().all(|f| *f == files[0]), "{files:?}");
        let there = |l: &str| l.contains("superseded_by") && joined.lines().any(|j| j == l);
        assert!(files[0].lines().count() == 2 && files[0].lines().all(there), "nothing is written for it");
        // What one of them does with it then holds for all.
        let id = cat.id_of(later);
        cat.e.forget(id).unwrap();
        sync(&mut cat.e, NS, &cat.dir).unwrap();
        for c in [&mut ann, &mut bob] {
            std::fs::write(file_in(&c.dir), cat.file()).unwrap();
            sync(&mut c.e, NS, &c.dir).unwrap();
            let live = parse(&c.file()).0.values().filter(|e| e.live()).count();
            assert_eq!(live, 0, "{n}: it does not come back for the team");
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// Ann says A for B, Bob B for A, and Bob has read both when the one whose note holds
/// ends it, before or after she has: it is not back for anyone, and what they do to the
/// other leaves it as it is.
#[test]
fn what_its_writer_ended_after_two_opposite_replacements_stays_ended() {
    let (a, b, c) =
        ("The till listens on port 7000", "The till listens on port 8003", "The till listens on port 9000");
    for (what, pulled, later) in (0..4).flat_map(|w| [(w, 0, a), (w, 1, a), (w, 0, b), (w, 1, b)]) {
        let case = format!("{what} {pulled} {later}");
        let mut t = Two::new(&format!("crossed{what}{pulled}{}", later == a));
        let mut mine = [0, 0];
        for (i, text) in [a, b].into_iter().enumerate() {
            let e = if i == 0 { &mut t.ann } else { &mut t.bob };
            mine[i] = e.remember(NS, text, None, &[], None).unwrap().id;
            e.set_created_at(NS, mine[i], 1_700_000_000 + i64::from(later == text)).unwrap();
            share(e, NS, &[mine[i]]).unwrap();
        }
        // As git merges it: the lines of both.
        let mut remote = String::new();
        let mut pull = |t: &mut Two, i: usize| {
            let (e, root) = if i == 0 { (&mut t.ann, "ann") } else { (&mut t.bob, "bob") };
            let root = t.dir.join(root);
            sync(e, NS, &root).unwrap();
            let own = std::fs::read_to_string(file_in(&root)).unwrap();
            std::fs::write(file_in(&root), format!("{remote}{own}")).unwrap();
            sync(e, NS, &root).unwrap();
            remote = std::fs::read_to_string(file_in(&root)).unwrap();
            remote.clone()
        };
        for i in [0, 1, 0, 1] {
            pull(&mut t, i);
        }
        let of = |e: &mut Engine, text: &str| {
            e.list(NS, 9, None).unwrap().into_iter().find(|m| m.text == text).unwrap().id
        };
        for (e, new, old) in [(&mut t.ann, a, b), (&mut t.bob, b, a)] {
            let (new, old) = (of(e, new), of(e, old));
            e.supersede(NS, old, new).unwrap();
        }
        // Its writer, and who has read both.
        let w = usize::from(later == b);
        for i in [w, 1 - w].into_iter().chain((pulled == 1).then_some(w)) {
            pull(&mut t, i);
        }
        assert_eq!(texts(if w == 0 { &mut t.bob } else { &mut t.ann }), [later], "{case}");
        let e = if w == 0 { &mut t.ann } else { &mut t.bob };
        match what {
            0 => _ = e.forget(mine[w]).unwrap(),
            1 => _ = unshare(e, NS, &[mine[w]]).unwrap(),
            2 => _ = e.remember(NS, c, None, &[], Some(mine[w])).unwrap(),
            _ => {
                let e = if w == 0 { &mut t.bob } else { &mut t.ann };
                e.forget(mine[1 - w]).unwrap();
            }
        }
        let mut file = String::new();
        for i in [w, 1 - w, w, 1 - w] {
            file = pull(&mut t, i);
        }
        let live: Vec<String> =
            parse(&file).0.into_values().filter(Entry::live).filter_map(|e| e.text).collect();
        let [writer, other] = if w == 0 { [&mut t.ann, &mut t.bob] } else { [&mut t.bob, &mut t.ann] };
        match what {
            2 => assert_eq!(
                (live, texts(other), texts(writer)),
                (vec![c.into()], vec![c.into()], vec![c.into()])
            ),
            3 => assert_eq!(
                (live, texts(other), texts(writer)),
                (vec![later.into()], vec![later.into()], vec![later.into()]),
                "{case}"
            ),
            _ => {
                assert!(live.is_empty() && !texts(other).contains(&later.into()), "{case}\n{file}");
                assert_eq!(texts(writer).contains(&later.into()), what == 1, "{case}");
            }
        }
        assert_eq!(file.lines().count(), if what == 2 { 3 } else { 2 }, "{case}: no line for it\n{file}");
    }
}

/// A circle that an older hippo-mem left holds nothing: one of its lines may have been
/// deleted since, and that left no trace. It is said, until one of them is said again.
#[test]
fn a_circle_from_before_is_not_repaired_but_named() {
    let line = |id: &str, by: &str, over: &str| {
        format!(
            "{{\"id\":\"{id}\",\"at\":1700000000,\"text\":\"Port {id}\",\"superseded_by\":\"{by}\"{over}}}\n"
        )
    };
    let marked = |by: &str| format!(",\"over\":[\"{by}\"]");
    let live =
        |s: &str| -> Vec<String> { parse(s).0.into_values().filter(Entry::live).map(|e| e.id).collect() };
    let old = line("a", "b", "") + &line("b", "a", "");
    let half = line("a", "b", &marked("b")) + &line("b", "a", "");
    let new = line("a", "b", &marked("b")) + &line("b", "a", &marked("a"));
    assert!(live(&old).is_empty() && live(&half).is_empty());
    assert_eq!(live(&new), ["b"]);
    let mut t = Two::new("oldcircle");
    let root = t.dir.join("ann");
    let ended = line("a", "b", &marked("b")) + "{\"id\":\"b\",\"deleted\":true,\"over\":[\"a\"]}\n";
    assert!(live(&ended).is_empty());
    for (file, want) in [(&old, 1), (&half, 1), (&new, 0), (&ended, 0)] {
        std::fs::write(file_in(&root), file).unwrap();
        assert_eq!(stuck(&root).unwrap().len(), want, "{file}");
    }
    std::fs::write(file_in(&root), &old).unwrap();
    sync(&mut t.ann, NS, &root).unwrap();
    assert!(texts(&mut t.ann).is_empty());
    assert_eq!(std::fs::read_to_string(file_in(&root)).unwrap(), old);
    let id = t.ann.remember(NS, "Port a", None, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[id]).unwrap();
    sync(&mut t.ann, NS, &root).unwrap();
    assert!(stuck(&root).unwrap().is_empty());
    t.sync(true);
    assert_eq!(texts(&mut t.bob), ["Port a"]);
}

/// However git joins the versions of the lines, and in whatever order they are read, the
/// same holds; and a line replaced by something outside the circle does not.
#[test]
fn the_order_of_a_merge_does_not_decide_what_holds() {
    let line = |id: &str, by: &[&str]| {
        let over = by.iter().map(|b| format!("\"{b}\"")).collect::<Vec<_>>().join(",");
        let by = by.last().map(|b| format!(",\"superseded_by\":\"{b}\",\"over\":[{over}]"));
        format!("{{\"id\":\"{id}\",\"at\":1,\"text\":\"Port {id}\"{}}}\n", by.unwrap_or_default())
    };
    let gone = |id: &str| format!("{{\"id\":\"{id}\",\"deleted\":true}}\n");
    let cases: [(Vec<String>, &[&str]); 6] = [
        (vec![line("a", &["b"]), line("b", &["a"]), line("b", &[])], &["b"]),
        (vec![line("a", &["b"]), line("b", &["a"]), line("b", &["c"]), line("c", &[])], &["c"]),
        (vec![line("a", &["b"]), line("b", &["a"]), line("a", &["c"]), line("c", &[])], &["c"]),
        (vec![line("a", &["b"]), line("b", &["c"]), line("c", &["a"]), line("d", &["a"])], &["c"]),
        (vec![line("a", &["b"]), line("b", &["a"]), gone("b"), line("b", &[])], &[]),
        (vec![line("a", &["b"]), line("b", &["a"]), gone("a"), line("a", &[])], &["b"]),
    ];
    for (lines, want) in cases {
        let mut files = HashSet::new();
        for from in 0..lines.len() {
            for flip in [false, true] {
                let mut l = lines.clone();
                l.rotate_left(from);
                if flip {
                    l.reverse();
                }
                // Two first, written back, and then the rest.
                let some = render(&parse(&l[..2].concat()).0) + &l[2..].concat();
                for text in [l.concat(), some] {
                    let mut entries = parse(&text).0;
                    settle(&mut entries);
                    let live: Vec<&str> =
                        entries.values().filter(|e| e.live()).map(|e| e.id.as_str()).collect();
                    assert_eq!(live, want, "{text}");
                    files.insert(render(&entries));
                }
            }
        }
        assert_eq!(files.len(), 1, "{files:?}");
    }
}

/// What a sync could not write goes with the folder if that is moved, and to another
/// worktree if one is deleted, but not to another repository of the same name.
#[test]
fn what_was_not_written_does_not_go_into_another_repository() {
    if !has_git() {
        eprintln!("git not found: skipping");
        return;
    }
    let secret = "The vault is behind the clock";
    for way in 0..3 {
        let root = scratch(&format!("otherrepo{way}"));
        let at = |s: &str| root.join(s);
        for d in ["one/shop", "two"] {
            std::fs::create_dir_all(at(d)).unwrap();
        }
        git(&at("one/shop"), &["init", "-q"]);
        git(&at("one/shop"), &["commit", "-q", "--allow-empty", "-m", "first"]);
        let mut e = Engine::open(&at("db"), None).unwrap();
        let mut from = at("one/shop");
        if way == 1 {
            git(&from, &["worktree", "add", "-q", "../../tree"]);
            from = at("tree");
        }
        init(&mut e, NS, &from, false).unwrap();
        let id = e.remember(NS, secret, None, &[], None).unwrap().id;
        share(&mut e, NS, &[id]).unwrap();
        let tmp = file_in(&from).with_extension(format!("jsonl.tmp-{}", std::process::id()));
        std::fs::create_dir(&tmp).unwrap();
        sync(&mut e, NS, &from).unwrap_err();
        std::fs::remove_dir(&tmp).unwrap();
        let to = match way {
            0 => {
                std::fs::rename(at("one"), at("moved")).unwrap();
                at("moved/shop")
            }
            1 => {
                std::fs::remove_dir_all(&from).unwrap();
                at("one/shop")
            }
            _ => {
                std::fs::create_dir_all(at("two/shop")).unwrap();
                git(&at("two/shop"), &["init", "-q"]);
                std::fs::rename(at("one"), at("moved")).unwrap();
                at("two/shop")
            }
        };
        init(&mut e, NS, &to, false).unwrap();
        maybe_sync(&mut e, NS, &to).unwrap();
        let there = |p: &Path| std::fs::read_to_string(file_in(p)).unwrap().contains(secret);
        assert_eq!(there(&to), way < 2, "{way}");
        assert_eq!(not_yet(&e, NS).unwrap().contains(&id), way == 2, "{way}");
        if way == 2 {
            // Where it belongs it is still written, and here only if they say so.
            sync(&mut e, NS, &at("moved/shop")).unwrap();
            assert!(there(&at("moved/shop")) && !there(&to));
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// Shared once more by its user, what no folder is left to get goes into this file.
#[test]
fn shared_again_it_goes_where_the_user_is() {
    let mut t = Two::new("adrift");
    let root = t.dir.join("ann");
    let id = t.ann.remember(NS, "The lamp is green", None, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[id]).unwrap();
    let tmp = file_in(&root).with_extension(format!("jsonl.tmp-{}", std::process::id()));
    std::fs::create_dir(&tmp).unwrap();
    sync(&mut t.ann, NS, &root).unwrap_err();
    std::fs::remove_dir(&tmp).unwrap();
    t.ann
        .conn()
        .execute("UPDATE team_unwritten SET root = '/none', git = '/none/.git', birth = ''", [])
        .unwrap();
    sync(&mut t.ann, NS, &root).unwrap();
    assert_eq!(std::fs::read_to_string(file_in(&root)).unwrap(), "");
    share(&mut t.ann, NS, &[id]).unwrap();
    t.sync(true);
    assert_eq!(texts(&mut t.bob), ["The lamp is green"]);
    assert!(not_yet(&t.ann, NS).unwrap().is_empty());
}

/// Deleted or unshared when a sync was about to write the file, a note does not get there.
#[test]
fn what_goes_while_a_sync_runs_is_not_written() {
    for forgotten in [true, false] {
        let mut t = Two::new(&format!("meanwhile{forgotten}"));
        let root = t.dir.join("ann");
        let id = t.ann.remember(NS, "The lamp is green", None, &[], None).unwrap().id;
        share(&mut t.ann, NS, &[id]).unwrap();
        // Kept, and not written yet.
        t.ann.stop_at(Some(2));
        let _ = sync(&mut t.ann, NS, &root);
        t.ann.stop_at(None);
        assert!(not_yet(&t.ann, NS).unwrap().contains(&id));
        if forgotten {
            t.ann.forget(id).unwrap();
        } else {
            unshare(&mut t.ann, NS, &[id]).unwrap();
        }
        let q = "SELECT count(*) FROM team_unwritten WHERE line LIKE '%lamp%'";
        assert_eq!(t.ann.conn().query_row(q, [], |r| r.get::<_, i64>(0)).unwrap(), 0);
        sync(&mut t.ann, NS, &root).unwrap();
        assert!(!std::fs::read_to_string(file_in(&root)).unwrap().contains("lamp"));
    }
}

/// What a killed sync left in the store goes into the file after a pull too, beside
/// what the pull brought.
#[test]
fn a_stopped_sync_goes_on_after_a_merge() {
    if !has_git() {
        eprintln!("git not found: skipping");
        return;
    }
    for stop in 1..6 {
        let root = scratch(&format!("stopmerge{stop}"));
        git(&root, &["init", "-q", "--bare", "remote.git"]);
        let mut ann = Checkout::new(&root, "ann");
        init(&mut ann.e, NS, &ann.dir, false).unwrap();
        ann.share("The till listens on port 7000", Some("till"), -100);
        ann.commit("till");
        ann.push();
        let mut bob = Checkout::new(&root, "bob");
        sync(&mut bob.e, NS, &bob.dir).unwrap();
        bob.share("The lamp is green", None, -80);
        bob.commit("lamp");
        bob.push();
        ann.remember("The till listens on port 8003", Some("till"), -90);
        let door = ann.remember("The door is blue", None, -90);
        share(&mut ann.e, NS, &[door]).unwrap();
        ann.e.stop_at(Some(stop));
        let _ = sync(&mut ann.e, NS, &ann.dir);
        ann.e.stop_at(None);
        ann.commit("whatever is there");
        ann.pull();
        sync(&mut ann.e, NS, &ann.dir).unwrap();
        ann.commit("all of it");
        ann.push();
        bob.pull();
        sync(&mut bob.e, NS, &bob.dir).unwrap();
        for c in [&mut ann, &mut bob] {
            let mut all = texts(&mut c.e);
            all.sort();
            let want = ["The door is blue", "The lamp is green", "The till listens on port 8003"];
            assert_eq!(all, want, "{stop}");
            assert_eq!(parse(&c.file()).0.values().filter(|e| e.live()).count(), 3);
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// An unshared note that had once replaced a shared one is private, also when a teammate
/// says the same later: so is what the user makes of it.
#[test]
fn an_edit_of_an_unshared_note_stays_private_when_a_teammate_says_the_same() {
    let mut t = Two::new("bornmet");
    let key = Some("till.port");
    let a = t.ann.remember(NS, "The till listens on port 7000", key, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[a]).unwrap();
    t.sync(true);
    let b = t.ann.remember(NS, "The till listens on port 8003", key, &[], None).unwrap().id;
    t.sync(true);
    unshare(&mut t.ann, NS, &[b]).unwrap();
    t.sync(true);
    let same = t.bob.remember(NS, "The till listens on port 8003", key, &[], None).unwrap().id;
    share(&mut t.bob, NS, &[same]).unwrap();
    t.sync(false);
    t.ann.remember(NS, "The till listens on port 9999, says Ann", key, &[], None).unwrap();
    t.sync(true);
    let file = std::fs::read_to_string(file_in(&t.dir.join("ann"))).unwrap();
    assert!(file.contains("port 8003") && !file.contains("port 9999"), "{file}");
}

/// Bob's note stood behind Ann's, whose clock is behind his. As hers goes and comes back,
/// it is there and then behind hers again.
#[test]
fn a_line_that_comes_back_takes_its_place_whatever_the_clocks_say() {
    let mut t = Two::new("clocks");
    let key = Some("till.port");
    let old = t.bob.remember(NS, "The till listens on port 7000", key, &[], None).unwrap().id;
    t.bob.set_created_at(NS, old, now() + 50).unwrap();
    share(&mut t.bob, NS, &[old]).unwrap();
    t.sync(false);
    let mine = t.ann.remember(NS, "The till listens on port 8003", key, &[], None).unwrap().id;
    t.ann.set_created_at(NS, mine, now() - 50).unwrap();
    t.sync(true);
    assert_eq!(texts(&mut t.bob), ["The till listens on port 8003"]);
    let over = t.ann.remember(NS, "The till is gone", None, &[], Some(mine)).unwrap().id;
    let ends = t.ann.remember(NS, "The till is back", None, &[], Some(over)).unwrap().id;
    t.sync(true);
    crate::behind::restore(&mut t.ann, &[ends]).unwrap();
    t.sync(true);
    crate::behind::restore(&mut t.ann, &[over]).unwrap();
    t.sync(true);
    for e in [&mut t.ann, &mut t.bob] {
        assert_eq!(texts(e), ["The till listens on port 8003"]);
    }
}

/// What a sync could not write is not kept past its memory: forgotten is forgotten.
#[test]
fn a_line_that_was_never_written_goes_with_its_memory() {
    let mut t = Two::new("unwrittengone");
    let root = t.dir.join("ann");
    let blocked = file_in(&root).with_extension(format!("jsonl.tmp-{}", std::process::id()));
    std::fs::create_dir_all(&blocked).unwrap();
    let id = t.ann.remember(NS, "The till code is on the blue card", None, &[], None).unwrap().id;
    share(&mut t.ann, NS, &[id]).unwrap();
    sync(&mut t.ann, NS, &root).unwrap_err();
    let kept = |e: &Engine| -> i64 {
        let q = "SELECT count(*) FROM team_unwritten WHERE line LIKE '%blue card%'";
        e.conn().query_row(q, [], |r| r.get(0)).unwrap()
    };
    assert_eq!(kept(&t.ann), 1);
    t.ann.forget(id).unwrap();
    assert_eq!(kept(&t.ann), 0);
    sync(&mut t.ann, NS, &root).unwrap();
    std::fs::remove_dir(&blocked).unwrap();
    t.sync(true);
    let file = std::fs::read_to_string(file_in(&root)).unwrap();
    assert!(!file.contains("blue card") && texts(&mut t.bob).is_empty(), "{file}");
}

/// Ann replaced Bob's note, which he then forgot: her undo does not bring it back.
#[test]
fn an_undo_does_not_bring_back_what_its_writer_forgot_behind_it() {
    let mut t = Two::new("forgotbehind");
    let old = t.bob.remember(NS, "The till listens on port 7000", None, &[], None).unwrap().id;
    share(&mut t.bob, NS, &[old]).unwrap();
    t.sync(false);
    let there = t.ann.list(NS, 9, None).unwrap()[0].id;
    let first = t.ann.remember(NS, "The till is gone", None, &[], Some(there)).unwrap().id;
    t.sync(true);
    // Her line goes and comes back, so that his is his alone for a while.
    let on = t.ann.remember(NS, "The till is back", None, &[], Some(first)).unwrap().id;
    t.sync(true);
    crate::behind::restore(&mut t.ann, &[on]).unwrap();
    t.sync(true);
    let front = t.bob.list(NS, 9, None).unwrap()[0].id;
    t.bob.forget(front).unwrap();
    crate::behind::restore(&mut t.ann, &[first]).unwrap();
    t.sync(false);
    t.sync(true);
    for e in [&mut t.ann, &mut t.bob] {
        assert!(texts(e).is_empty(), "{:?}", texts(e));
    }
}

#[test]
fn writing_the_file_deletes_what_a_killed_writer_left() {
    let dir = std::env::temp_dir().join(format!("hippo-team-left-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("memories.jsonl");
    let left = dir.join("memories.jsonl.tmp-999999");
    let other = dir.join("notes.txt");
    std::fs::write(&left, "a memory that was forgotten since").unwrap();
    std::fs::write(&other, "not ours").unwrap();
    write_atomic(&file, "now\n").unwrap();
    assert!(!left.exists() && other.exists());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "now\n");
    let _ = std::fs::remove_dir_all(&dir);
}
