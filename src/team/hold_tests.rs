//! What holds of lines that replaced each other: against a plain way to work it out, and
//! after an undo.

use super::*;

const NS: &str = "shop";

type File = BTreeMap<String, Entry>;

struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Line `id` and all that it was replaced by, one after the other.
fn way(entries: &File, id: &String) -> BTreeSet<String> {
    let (mut all, mut look) = (BTreeSet::new(), vec![id]);
    while let Some(s) = look.pop() {
        if all.insert(s.clone()) {
            look.extend(entries.get(s).into_iter().flat_map(Entry::by));
        }
    }
    all
}

/// One line for each memory: its latest, which names the latest of the others.
/// And those of which two may be the latest.
fn one_each(entries: &File) -> (File, Vec<String>) {
    let its = |s: &String| -> Vec<&Entry> {
        let first = entries[s].first();
        entries.values().filter(|e| e.first() == first).collect()
    };
    let last = |s: &String| its(s).into_iter().max_by_key(|e| e.nth()).unwrap();
    let (mut one, mut unclear) = (File::new(), Vec::new());
    for id in entries.keys().filter(|id| last(id).id == **id) {
        let mut e = entries[id].clone();
        let to = |s: &String| match entries.contains_key(s) {
            // One more line of the same: no circle.
            true if last(s).id == e.id && *s != e.id => "nowhere".to_string(),
            true => last(s).id.clone(),
            false => s.clone(),
        };
        let old = e.unmarked().map(to);
        let over: BTreeSet<String> = e.over.iter().map(to).collect();
        e.superseded_by = old.or(over.last().cloned());
        e.over = over;
        let plain = |x: &&Entry| !x.deleted && x.over.is_empty() && x.superseded_by.is_none();
        if its(id).iter().any(plain) {
            (e.over, e.superseded_by, e.deleted) = (BTreeSet::new(), None, false);
        } else if its(id).iter().filter(|x| x.nth() == e.nth()).count() > 1 {
            unclear.push(id.clone());
        }
        one.insert(id.clone(), e);
    }
    (one, unclear)
}

/// `hold` and `stuck` without any thrift: the lines that hold, and the circles that none does.
fn plainly(entries: &File) -> (Vec<String>, Vec<Vec<String>>) {
    let (one, unclear) = one_each(entries);
    let round = |id: &String| way(&one, id).iter().all(|s| one.contains_key(s) && way(&one, s).contains(id));
    let marked = |id: &String| {
        let e = &one[id];
        !e.over.is_empty() && entries[id].unmarked().is_none() && !unclear.contains(id)
    };
    let holds = |id: &&String| {
        let all = way(&one, id);
        all.last() == Some(*id) && round(id) && all.iter().all(marked)
    };
    let stuck = |id: &&String| {
        let all = way(&one, id);
        all.first() == Some(*id) && round(id) && all.iter().all(|s| one[s].stage() == 1)
    };
    let held: Vec<String> = one.keys().filter(holds).cloned().collect();
    let live = |s: &String| held.contains(s) || entries[s].live() && entries[s].over.is_empty();
    let said: Vec<_> = entries.keys().filter(|s| live(s)).map(|s| &entries[s].text).collect();
    let none = |v: &Vec<String>| !v.iter().any(|s| held.contains(s) || said.contains(&&entries[s].text));
    let stuck = one.keys().filter(stuck).map(|id| way(&one, id).into_iter().collect()).filter(none).collect();
    (held, stuck)
}

fn some_file(d: &mut Dice) -> File {
    let n = 1 + d.below(9);
    let id = |i: usize| format!("{i:02}");
    let mut file = File::new();
    for i in 0..n {
        let mut e = Entry { id: id(i), at: Some(1), text: Some(format!("Port {i}")), ..Default::default() };
        // Mostly lines that were replaced, some by one that is not there.
        for _ in 0..[0, 1, 1, 1, 1, 2][d.below(6)] {
            let all = n + usize::from(d.below(12) == 0);
            e.end(id(d.below(all)));
        }
        if d.below(12) == 0 {
            e.superseded_by = Some(id(d.below(n)));
        }
        if i > 0 && d.below(3) == 0 {
            let first = id(d.below(i));
            let first = file[&first].first().clone();
            e.nth = (d.below(4) > 0).then(|| Entry::next(&file, &first));
            (e.text, e.again) = (file[&first].text.clone(), Some(first));
        }
        file.insert(e.id.clone(), e);
    }
    for i in 0..n {
        if d.below(5) == 0 {
            let e = file.get_mut(&id(i)).unwrap();
            (e.deleted, e.superseded_by) = (true, None);
        }
    }
    file
}

#[test]
fn what_holds_is_the_same_as_worked_out_plainly() {
    let mut d = Dice(0x9E37_79B9_7F4A_7C15);
    let (mut some, mut none, mut backs) = (0, 0, 0);
    for _ in 0..20_000 {
        let file = some_file(&mut d);
        let mut is = file.clone();
        hold(&mut is);
        let (held, stuck) = plainly(&file);
        let ids = |f: &dyn Fn(&&Entry) -> bool| -> Vec<String> {
            is.values().filter(f).map(|e| e.id.clone()).collect()
        };
        let want: Vec<String> = held.iter().filter(|s| !file[*s].deleted).cloned().collect();
        assert_eq!(ids(&|e| e.held()), want, "{}", render(&file));
        let texts = |v: &Vec<String>| v.iter().map(|s| file[s].text.clone().unwrap()).collect::<Vec<_>>();
        assert_eq!(stuck_in(&is), stuck.iter().map(texts).collect::<Vec<_>>(), "{}", render(&file));
        some += usize::from(!want.is_empty());
        none += usize::from(!stuck.is_empty());
        backs += usize::from(want.iter().any(|s| file[s].again.is_some()));
        // Once more, it is the same.
        let mut again = is.clone();
        hold(&mut again);
        assert_eq!(again, is);
    }
    assert!(some > 1000 && none > 300 && backs > 200, "{some} {none} {backs}");
}

/// A way of many lines into a circle, and many circles: no step for each line at each line.
#[test]
fn many_lines_take_no_long_time() {
    let n = 30_000;
    let id = |i: usize| format!("{i:06}");
    let mut file = File::new();
    for i in 0..n {
        let mut e = Entry { id: id(i), at: Some(1), text: Some(format!("Port {i}")), ..Default::default() };
        e.end(id(match i {
            0..20_000 => i + 1,
            20_000 => 19_999,
            _ => i ^ 1,
        }));
        file.insert(e.id.clone(), e);
    }
    let t = std::time::Instant::now();
    hold(&mut file);
    assert_eq!(file.values().filter(|e| e.live()).count(), 1 + 4_999);
    assert!(stuck_in(&file).is_empty());
    assert!(t.elapsed().as_secs() < 5, "{:?}", t.elapsed());
}

/// An undo gives a memory one more line. What ends that ends the memory: no circle holds
/// one of its lines from before.
#[test]
fn all_lines_of_a_memory_count_as_one() {
    let line = |id: &str, by: &[&str], again: Option<(&str, u32)>, deleted: bool| {
        let mut e = Entry { id: id.into(), at: Some(1), text: Some(id[..1].into()), ..Default::default() };
        by.iter().for_each(|b| e.end((*b).into()));
        if let Some((first, n)) = again {
            (e.again, e.nth) = (Some(first.into()), Some(n));
        }
        (e.id.clone(), if deleted { e.tombstone() } else { e })
    };
    let live = |lines: Vec<(String, Entry)>| -> Vec<String> {
        let text = render(&lines.into_iter().collect());
        parse(&text).0.into_values().filter(Entry::live).map(|e| e.id).collect()
    };
    let b = |gone| line("b1", &["c1"], None, gone);
    let c = || line("c1", &["b1"], None, false);
    assert_eq!(live(vec![b(true), c()]), ["c1"]);
    // Brought back, and live; deleted; replaced from outside; brought back twice, and ended.
    let c2 = |by: &[&str], gone| line("c2", by, Some(("c1", 1)), gone);
    let c0 = |by: &[&str], gone| line("c0", by, Some(("c1", 2)), gone);
    assert_eq!(live(vec![b(true), c(), c2(&[], false)]), ["c2"]);
    assert!(live(vec![b(true), c(), c2(&[], true)]).is_empty());
    assert_eq!(live(vec![b(true), c(), c2(&["d1"], false), line("d1", &[], None, false)]), ["d1"]);
    assert!(live(vec![b(true), c(), c2(&["b1"], false), c0(&[], true)]).is_empty());
    // In a circle again: its last line holds, wherever its id stands.
    assert_eq!(live(vec![b(false), c(), c2(&["b1"], false)]), ["c2"]);
    assert_eq!(live(vec![b(false), c(), c2(&["d1"], false), c0(&["b1"], false)]), ["c0"]);
}

/// Ann says A for B, Bob B for A. One of them undoes that, before or after they have read
/// both, and what holds again is ended, by its writer or, an edit, by another value; at once
/// or after a sync. It is not back for the other, nor in the file.
#[test]
fn what_an_undo_brought_back_and_was_ended_stays_ended() {
    let (a, b, c) =
        ("The till listens on port 7000", "The till listens on port 8003", "The till listens on port 9000");
    for case in 0..2 * 2 * 2 * 2 * 4 {
        let (later, who, read, between, what) =
            ([a, b][case & 1], case >> 1 & 1, case >> 2 & 1, case >> 3 & 1, case >> 4);
        let case = format!("{later}, who {who}, read {read}, between {between}, end {what}");
        let mut t = tests::Two::new(&format!("again{who}{read}{between}{what}{}", later == a));
        for (i, text) in [a, b].into_iter().enumerate() {
            let e = if i == 0 { &mut t.ann } else { &mut t.bob };
            let id = e.remember(NS, text, None, &[], None).unwrap().id;
            e.set_created_at(NS, id, 1_700_000_000 + i64::from(later == text)).unwrap();
            share(e, NS, &[id]).unwrap();
        }
        let mut remote = String::new();
        let mut pull = |t: &mut tests::Two, i: usize| {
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
            e.list(NS, 9, None).unwrap().into_iter().find(|m| m.text == text).map(|m| m.id)
        };
        for (e, new, old) in [(&mut t.ann, a, b), (&mut t.bob, b, a)] {
            let (new, old) = (of(e, new).unwrap(), of(e, old).unwrap());
            e.supersede(NS, old, new).unwrap();
        }
        if read == 1 {
            [0, 1, 0, 1].iter().for_each(|i| drop(pull(&mut t, *i)));
        }
        let e = if who == 0 { &mut t.ann } else { &mut t.bob };
        // What this one has in front, and what stood behind it.
        let front = tests::texts(e).remove(0);
        let back = if front == a { b } else { a };
        let id = of(e, &front).unwrap();
        crate::behind::restore(e, &[id]).unwrap();
        assert_eq!(tests::texts(e), [back], "{case}");
        if between == 1 {
            pull(&mut t, who);
        }
        let e = if who == 0 { &mut t.ann } else { &mut t.bob };
        let Some(id) = of(e, back) else { panic!("{case}: not back") };
        let wrote = (back == a) == (who == 0);
        match what {
            0 => _ = e.forget(id).unwrap(),
            1 => _ = unshare(e, NS, &[id]).unwrap(),
            2 => _ = e.remember(NS, c, None, &[], Some(id)).unwrap(),
            _ => {
                // And undone in turn, and then ended.
                let new = e.remember(NS, c, None, &[], Some(id)).unwrap().id;
                pull(&mut t, who);
                let e = if who == 0 { &mut t.ann } else { &mut t.bob };
                crate::behind::restore(e, &[new]).unwrap();
                e.forget(id).unwrap();
            }
        }
        let mut file = String::new();
        for i in [who, 1 - who, who, 1 - who] {
            file = pull(&mut t, i);
        }
        let live: Vec<String> =
            parse(&file).0.into_values().filter(Entry::live).filter_map(|e| e.text).collect();
        assert!(!live.contains(&back.into()), "{case}\n{file}");
        assert_eq!(live.contains(&c.into()), what == 2, "{case}\n{file}");
        let other = if who == 0 { &mut t.bob } else { &mut t.ann };
        // Whoever wrote it keeps it.
        assert_eq!(tests::texts(other).contains(&back.into()), !wrote && what != 2, "{case}\n{file}");
    }
}

/// Of a circle that an older hippo-mem left, Ann chooses hers by saying it again: Bob's goes
/// behind it in his store too, whether or not he has hers behind his.
#[test]
fn what_is_chosen_from_a_circle_holds_for_both_writers() {
    let (a, b) = ("The till listens on port 7000", "The till listens on port 8003");
    for behind in [false, true] {
        let mut t = tests::Two::new(&format!("chosen{behind}"));
        let mut mine = [0, 0];
        for (i, (e, text)) in [(&mut t.ann, a), (&mut t.bob, b)].into_iter().enumerate() {
            mine[i] = e.remember(NS, text, None, &[], None).unwrap().id;
            e.set_created_at(NS, mine[i], 1_700_000_000).unwrap();
            share(e, NS, &[mine[i]]).unwrap();
            sync(e, NS, &t.dir.join(["ann", "bob"][i])).unwrap();
        }
        let read = |who: &str| std::fs::read_to_string(file_in(&t.dir.join(who))).unwrap();
        let write = |file: &File| {
            for who in ["ann", "bob"] {
                std::fs::write(file_in(&t.dir.join(who)), render(file)).unwrap();
            }
        };
        let mut lines = lines(&(read("ann") + &read("bob"))).0;
        if behind {
            write(&lines);
            for (e, who, text) in [(&mut t.ann, "ann", b), (&mut t.bob, "bob", a)] {
                sync(e, NS, &t.dir.join(who)).unwrap();
                let id = e.list(NS, 9, None).unwrap().into_iter().find(|m| m.text == text).unwrap().id;
                e.supersede(NS, id, mine[usize::from(who == "bob")]).unwrap();
            }
        }
        let ids: Vec<String> = lines.keys().cloned().collect();
        for (i, e) in lines.values_mut().enumerate() {
            e.superseded_by = Some(ids[1 - i].clone());
        }
        write(&lines);
        t.sync(true);
        assert_eq!((tests::texts(&mut t.ann), tests::texts(&mut t.bob)), (vec![a.into()], vec![b.into()]));
        assert_eq!(stuck(&t.dir.join("bob")).unwrap().len(), 1);
        share(&mut t.ann, NS, &[mine[0]]).unwrap();
        for ann in [true, false, true] {
            t.sync(ann);
            let is = (tests::texts(&mut t.ann), tests::texts(&mut t.bob));
            assert_eq!(is, (vec![a.into()], vec![a.into()]), "{behind}");
        }
        assert!(stuck(&t.dir.join("bob")).unwrap().is_empty());
        // It ends like any other.
        t.ann.forget(mine[0]).unwrap();
        t.sync(true);
        assert!(tests::texts(&mut t.ann).is_empty() && !tests::texts(&mut t.bob).contains(&a.into()));
    }
}

/// Three with one team's file, each with a store of their own.
struct Three {
    dir: std::path::PathBuf,
    e: Vec<Engine>,
    file: String,
}

impl Three {
    fn new(name: &str) -> Three {
        let dir = super::tests::scratch(name);
        let open = |i: usize| {
            let root = dir.join(i.to_string());
            std::fs::create_dir_all(root.join(".git")).unwrap();
            let mut e = Engine::open(&root.join("db"), None).unwrap();
            init(&mut e, NS, &root, false).unwrap();
            e
        };
        Three { e: (0..3).map(open).collect(), dir, file: String::new() }
    }

    /// As git merges it: the lines of both.
    fn sync(&mut self, who: &[usize]) {
        for i in who {
            let root = self.dir.join(i.to_string());
            let file = file_in(&root);
            self.file += &std::fs::read_to_string(&file).unwrap();
            std::fs::write(&file, &self.file).unwrap();
            sync(&mut self.e[*i], NS, &root).unwrap();
            self.file = std::fs::read_to_string(&file).unwrap();
        }
    }

    fn id(&mut self, who: usize, port: u32) -> i64 {
        let all = self.e[who].list(NS, 9, None).unwrap();
        all.iter().find(|m| m.text.ends_with(&port.to_string())).unwrap().id
    }

    fn says(&mut self, who: usize, port: u32, key: Option<&str>, old: Option<u32>) {
        let old = old.filter(|_| key.is_none()).map(|o| self.id(who, o));
        let text = format!("The till listens on port {port}");
        let id = self.e[who].remember(NS, &text, key, &[], old).unwrap().id;
        self.e[who].set_created_at(NS, id, 1_700_000_000 + i64::from(port)).unwrap();
        share(&mut self.e[who], NS, &[id]).unwrap();
        sync(&mut self.e[who], NS, &self.dir.join(who.to_string())).unwrap();
    }

    fn undoes(&mut self, who: usize, port: u32) {
        let id = self.id(who, port);
        crate::behind::restore(&mut self.e[who], &[id]).unwrap();
        sync(&mut self.e[who], NS, &self.dir.join(who.to_string())).unwrap();
    }

    /// The ports in the file, once all have synced, and that all of them have these.
    fn holds(&mut self) -> Vec<String> {
        self.sync(&[0, 1, 2, 0, 1, 2]);
        let port = |t: String| t.rsplit(' ').next().unwrap().to_string();
        let live = parse(&self.file).0.into_values().filter(Entry::live);
        let mut file: Vec<String> = live.map(|e| port(e.text.unwrap())).collect();
        file.sort();
        for e in &mut self.e {
            let has: Vec<String> = e.list(NS, 9, None).unwrap().into_iter().map(|m| port(m.text)).collect();
            assert!(file.iter().all(|p| has.contains(p)), "{has:?} for {file:?}");
        }
        file
    }
}

impl Drop for Three {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Ann's own value, which the team took back while something else held, stood in front of
/// the older one with her: when that held again, her sync took it from everybody.
#[test]
fn what_the_team_took_back_does_not_end_what_it_has_again() {
    for key in [None, Some("till.port")] {
        for both in [false, true] {
            let mut t = Three::new(&format!("twoundos{}{both}", key.is_some()));
            t.says(0, 7001, key, None);
            t.sync(&[0, 1, 2]);
            t.says(0, 7002, key, Some(7001));
            t.sync(&[0, 1, 2]);
            t.undoes(1, 7002);
            if both {
                // Cyd replaces it before she has read that, and undoes that later.
                t.says(2, 7007, key, Some(7002));
                t.sync(&[1, 2, 0, 1, 2]);
                t.undoes(2, 7007);
            } else {
                t.says(1, 7005, key, Some(7001));
                t.sync(&[1, 0, 2]);
                t.undoes(1, 7005);
            }
            assert_eq!(t.holds(), ["7001"], "{key:?} {both}");
        }
    }
}

/// Bob undoes Ann's value, and has not read that it had replaced Cyd's: once he has, Cyd's
/// holds again. Not if Cyd has forgotten it since, and not a second time.
#[test]
fn an_undo_also_brings_back_what_is_read_only_later() {
    for forgets in [false, true] {
        let (mut t, key) = (Three::new(&format!("readlater{forgets}")), Some("till.port"));
        t.says(0, 7002, key, None);
        t.sync(&[0, 1]);
        t.says(2, 7001, key, None);
        t.undoes(1, 7002);
        t.sync(&[2]);
        if forgets {
            let id = t.id(2, 7002);
            t.e[2].forget(id).unwrap();
        }
        assert_eq!(t.holds(), if forgets { vec![] } else { vec!["7001"] });
        if !forgets {
            let id = t.id(2, 7001);
            t.e[2].forget(id).unwrap();
            assert!(t.holds().is_empty());
        }
    }
}
