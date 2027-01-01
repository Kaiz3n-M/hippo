//! What 0.43.0 did about a folder, as it was (`src/project.rs` there): the reference for the
//! rule that no later version joins what it kept apart. Not to be mended.

use super::super::*;

/// Whom 0.43 took the repository at `dir` for.
pub fn resolve(conn: &Connection, dir: &Path) -> Project {
    let place = locate(dir).expect("a repository");
    conn.execute_batch(SCHEMA).unwrap();
    Project { ns: settle(conn, &place).unwrap(), place: Some(place) }
}

fn settle(conn: &Connection, p: &Place) -> Result<String> {
    if let Some((ns, _)) = known(conn, p) {
        return Ok(ns);
    }
    let all = rows(conn)?;
    let ns = choose(conn, &all, p)?;
    write(conn, &all, p, &ns)?;
    Ok(ns)
}

fn choose(conn: &Connection, rows: &[Row], p: &Place) -> Result<String> {
    // The same git directory, wherever it is now.
    if let Some(r) = rows.iter().find(|r| r.birth == p.birth && moved((&r.git, &r.birth), (&p.git, &p.birth)))
    {
        return Ok(r.ns.clone());
    }
    // The same place: `git init` again, or cloned again. With another remote
    // it is another repository that took the place of the first.
    let replaced = |r: &Row| differ(&r.birth, &p.birth) && differ(&r.remote, &p.remote);
    if let Some(r) = rows.iter().find(|r| r.git == p.git && !replaced(r)) {
        return Ok(r.ns.clone());
    }
    // Another clone. Only under the same name: projects started from one
    // template have its remote too.
    let at = Path::new(&p.remote);
    let twin = |r: &&Row| {
        r.base == p.base
            && !p.remote.is_empty()
            && (r.remote == p.remote
                || at.is_absolute() && (r.git == at || r.git == at.join(".git") || r.root == at))
    };
    if let Some(r) = rows.iter().find(twin) {
        return Ok(r.ns.clone());
    }
    for name in names(&p.base, &p.remote, &p.git) {
        let of: Vec<&Row> = rows.iter().filter(|r| r.ns == name).collect();
        let free = if of.is_empty() {
            // A longer name someone already used by hand is not taken.
            name == p.base || !holds(conn, &name)?
        } else {
            // All its folders are gone, and nothing says it was another
            // repository: moved to another disk, say.
            of.iter().all(|r| !r.alive() && !differ(&r.remote, &p.remote))
        };
        if free && name != GLOBAL && name != DEFAULT {
            return Ok(name);
        }
    }
    unreachable!("names never ends")
}

fn write(conn: &Connection, all: &[Row], p: &Place, ns: &str) -> Result<()> {
    let root = path_text(&p.root);
    // Up to here, memories under these names may be anybody's.
    let last: i64 = conn.query_row("SELECT coalesce(max(id), 0) FROM memories", [], |r| r.get(0))?;
    for n in [ns, &p.was, &p.alias].into_iter().filter(|n| !n.is_empty()) {
        conn.execute(
            "INSERT OR IGNORE INTO project_names (namespace, upto) VALUES (?1, ?2)",
            params![n, last],
        )?;
    }
    // What older versions wrote down as they were called: through a link, or
    // on Windows with other slashes. From here on a folder has one spelling.
    let code = conn.prepare("SELECT 1 FROM sqlite_master WHERE name = 'memory_code'")?.exists([])?;
    if code {
        let mut s = conn.prepare("SELECT DISTINCT root FROM memory_code WHERE root != ?1")?;
        let others = s.query_map([&root], |r| r.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;
        for o in others.iter().filter(|o| canonical(Path::new(o)).as_ref() == Some(&p.root)) {
            conn.execute("UPDATE memory_code SET root = ?1 WHERE root = ?2", [&root, o])?;
        }
    }
    // Moved: the place it was at is no longer its.
    for r in
        all.iter().filter(|r| r.root != p.root && r.git != p.git && r.birth == p.birth && !p.birth.is_empty())
    {
        if !r.root.exists() && r.was == p.was {
            conn.execute("DELETE FROM project_dirs WHERE root = ?1", [path_text(&r.root)])?;
        }
    }
    // A further worktree has nothing to tell that its project was not told,
    // but for memories of its own from before.
    let heard = conn
        .prepare("SELECT 1 FROM project_dirs WHERE namespace = ?1 AND git = ?2 AND told = 1")?
        .exists(params![ns, path_text(&p.git)])?;
    let told = heard && (p.was == p.base || !holds(conn, &p.was)?);
    conn.execute(
        "INSERT OR REPLACE INTO project_dirs (root, git, birth, remote, base, was, alias, namespace, told)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![root, path_text(&p.git), p.birth, p.remote, p.base, p.was, p.alias, ns, told],
    )?;
    if let Some(r) = all.iter().find(|r| r.root == p.root) {
        released(conn, &r.ns, last)?;
    }
    // Whoever has the name this folder used to have has something new to hear.
    conn.execute(
        "UPDATE project_dirs SET told = 0 WHERE namespace != ?1 AND namespace IN (?2, ?3)",
        params![ns, p.was, p.alias],
    )?;
    Ok(())
}

pub struct View {
    ns: String,
    pub before: Vec<String>,
    mixed: bool,
}

impl View {
    pub fn of(conn: &Connection, p: &Project) -> Result<Option<View>> {
        let Some(place) = &p.place else { return Ok(None) };
        if !has_tables(conn)? {
            return Ok(None);
        }
        let mixed = conn
            .prepare_cached("SELECT 1 FROM project_dirs WHERE (was = ?1 OR alias = ?1) AND namespace != ?1")?
            .exists([&p.ns])?;
        let mut before = Vec::new();
        // In a worktree, the main folder's too, which has what most sessions
        // saved. A bare repository has no such folder.
        let main = place.git.file_name().is_some_and(|f| f == ".git").then_some(&place.base);
        for n in [Some(&place.was), Some(&place.alias), main].into_iter().flatten() {
            let new = !n.is_empty() && *n != p.ns && !before.contains(n);
            if new && n != GLOBAL && n != DEFAULT && holds(conn, n)? {
                before.push(n.clone());
            }
        }
        Ok((mixed || !before.is_empty()).then(|| View { ns: p.ns.clone(), before, mixed }))
    }

    pub fn apart(&self, conn: &Connection) -> Result<HashSet<i64>> {
        let mut out = HashSet::new();
        if self.mixed {
            out.extend(foreign(conn, &self.ns, &self.ns)?);
        }
        for b in &self.before {
            out.extend(foreign(conn, b, &self.ns)?);
            // Saved by the name's owner since it has one; what this project
            // has its own copy or value of; and facts from manifests.
            let mut s = conn.prepare_cached(
                "SELECT m.id FROM memories m LEFT JOIN memory_code c ON c.id = m.id
                    LEFT JOIN project_dirs d ON d.root = c.root
                 WHERE m.namespace = ?1 AND m.superseded_by IS NULL AND (
                    m.id > (SELECT upto FROM project_names WHERE namespace = ?1) AND d.namespace IS NOT ?2
                    OR m.key >= 'manifest.' AND m.key < 'manifest/'
                    OR EXISTS (SELECT 1 FROM memories o WHERE o.namespace = ?2 AND o.superseded_by IS NULL
                               AND (o.key = m.key OR o.text = m.text)))",
            )?;
            for id in s.query_map([b, &self.ns], |r| r.get(0))? {
                out.insert(id?);
            }
        }
        Ok(out)
    }

    /// Whether memories under `ns` may be another project's.
    fn doubtful(&self, conn: &Connection, ns: &str) -> bool {
        conn.prepare_cached(
            "SELECT 1 FROM project_dirs WHERE namespace != ?2 AND (namespace = ?1 OR was = ?1 OR alias = ?1)",
        )
        .and_then(|mut s| s.exists([ns, &self.ns]))
        .unwrap_or(false)
    }
}

pub fn news(conn: &Connection, p: &Project) -> Result<Option<String>> {
    let Some(place) = &p.place else { return Ok(None) };
    let all = rows(conn)?;
    let mut out: Vec<String> = Vec::new();
    let view = View::of(conn, p)?;
    let apart = match &view {
        Some(v) => v.apart(conn)?,
        None => HashSet::new(),
    };
    let ns = &p.ns;
    let told = crate::shell::told(ns);
    if let Some(r) = all.iter().find(|r| r.ns == place.base && r.ns != *ns) {
        let gone = if r.alive() { "" } else { ", gone now" };
        out.push(format!(
            "this repository's memories are kept under {told}, because {} is another repository ({}{gone})",
            crate::shell::told(&place.base),
            crate::shell::seen(&r.root.display().to_string())
        ));
    }
    for b in view.iter().flat_map(|v| &v.before) {
        let n = live(conn, b)?.iter().filter(|id| !apart.contains(id)).count();
        if n == 0 {
            continue;
        }
        let whose = if view.as_ref().is_some_and(|v| v.doubtful(conn, b)) {
            "they may be about either project"
        } else {
            "an older hippo kept this folder apart"
        };
        let or = crate::shell::option("--from", b).map(|f| format!(" or `hippo-mem project move {f}`"));
        out.push(format!(
            "still shown here: {} saved earlier under {} ({whose}); `hippo-mem project move <id>`{} makes them this \
             project's",
            memories(n),
            crate::shell::told(b),
            or.unwrap_or_default()
        ));
    }
    let from: Vec<i64> = if view.as_ref().is_some_and(|v| v.mixed) { foreign(conn, ns, ns)? } else { vec![] };
    if !from.is_empty() {
        out.push(format!(
            "shown only there from now on: {} under {told} saved from another repository of that name; \
             `hippo-mem project` lists what",
            memories(from.len())
        ));
    }
    let others: Vec<&Row> = all.iter().filter(|r| r.ns == *ns && r.root != place.root).collect();
    let moved = !others.is_empty()
        && !live(conn, ns)?.is_empty()
        && others.iter().all(|r| {
            !r.alive()
                && r.git != place.git
                && r.birth != place.birth
                && (r.remote != place.remote || r.remote.is_empty())
        });
    if moved {
        out.push(format!(
            "this repository was taken for the one that was at {}, which is gone; if it is another, \
             `hippo-mem project use <name>` keeps its memories apart",
            crate::shell::seen(&others[0].root.display().to_string())
        ));
    }
    Ok((!out.is_empty()).then(|| out.join(". ")))
}
