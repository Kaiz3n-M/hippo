//! `hippo-mem ui`: a local page to browse, search, edit and delete memories.
//!
//! Loopback only. Every API call needs a per-launch token (in the URL hippo
//! prints), so other sites open in the same browser cannot read or change
//! memories, and requests must carry a loopback Host (DNS rebinding).

use crate::about;
use crate::behind;
use crate::engine::{self, Candidate, Engine, Memory, Scorer, TidyGroup, first_stage, score_as};
use crate::links;
use crate::mcp::{GLOBAL, date};
use crate::playbook;
use crate::reach;
use crate::secrets;
use crate::stale;
use crate::team;
use crate::tidy;
use crate::visible;
use crate::waiting;
use anyhow::Result;
use axum::extract::{Query, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};
use std::hash::{BuildHasher, Hasher};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const PAGE: &str = include_str!("../assets/ui.html");

#[derive(Clone)]
struct App {
    engine: Arc<Mutex<Engine>>,
    token: Arc<String>,
    home: Arc<PathBuf>,
}

/// 128 bits from the OS-seeded hasher keys of two RandomStates.
fn token() -> String {
    let mut out = String::new();
    for i in 0..2u8 {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u8(i);
        h.write_u128(
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos(),
        );
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
}

/// The page and its API, behind the token and loopback checks.
/// What the page gets holds nothing that hides or acts (`visible`).
async fn shown(r: Response) -> Response {
    let (mut head, body) = r.into_parts();
    // The answers are made here, in memory: they are read whole.
    let Ok(bytes) = axum::body::to_bytes(body, usize::MAX).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let text = String::from_utf8_lossy(&bytes);
    let text = visible::output(&text).into_owned();
    head.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(head, text.into())
}

fn router(app: App) -> Router {
    let api = Router::new()
        .route("/api/state", get(state))
        .route("/api/list", get(list))
        .route("/api/search", get(search))
        .route("/api/forget", post(forget))
        .route("/api/behind", post(stands_behind))
        .route("/api/about", get(subject))
        .route("/api/about/forget", post(forget_chosen))
        .route("/api/edit", post(edit))
        .route("/api/share", post(share))
        .route("/api/graph", get(graph))
        .route("/api/examples", get(examples))
        .route("/api/tidy", get(tidy))
        .route("/api/tidy/apply", post(tidy_apply))
        .route("/api/stale", get(outdated))
        .route("/api/stale/keep", post(still_true))
        .route("/api/me", get(about_you))
        .route("/api/waiting", get(waits))
        .route("/api/waiting", post(decided))
        .route_layer(middleware::from_fn_with_state(app.clone(), require_token))
        .route_layer(middleware::map_response(shown));
    Router::new()
        .route("/", get(|| async { Html(PAGE) }))
        .merge(api)
        .layer(middleware::from_fn(loopback_host))
        .with_state(app)
}

pub async fn serve(engine: Arc<Mutex<Engine>>, port: u16, open: bool, home: &Path) -> Result<()> {
    let app = App { engine, token: Arc::new(token()), home: Arc::new(home.to_path_buf()) };
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr).await.map_err(|e| match e.kind() {
        std::io::ErrorKind::AddrInUse => anyhow::anyhow!(
            "port {port} is already in use: the page is probably open already, at http://127.0.0.1:{port}/ \
             (use the whole address the first `hippo-mem ui` printed, its key included). For a second one: \
             hippo-mem ui --port {}",
            port.checked_add(1).unwrap_or(7879)
        ),
        _ => anyhow::Error::from(e).context(format!("listening on port {port}")),
    })?;
    let url = format!("http://{}/#{}", listener.local_addr()?, app.token);
    // In one go: whoever reads only the first line may have closed the pipe by the second.
    print!("hippo-mem ui at {url}\n(local only; the part after # is this session's key. Ctrl-C to stop)\n");
    if open {
        let cmd = if cfg!(target_os = "macos") {
            "open"
        } else if cfg!(windows) {
            "explorer"
        } else {
            "xdg-open"
        };
        let _ = std::process::Command::new(cmd).arg(&url).spawn();
    }
    axum::serve(listener, router(app))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

async fn loopback_host(req: Request, next: Next) -> Response {
    let host = req.headers().get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
    let name = host.rsplit_once(':').map_or(host, |(h, _)| h);
    if matches!(name, "127.0.0.1" | "localhost" | "[::1]") {
        next.run(req).await
    } else {
        (StatusCode::FORBIDDEN, "local only").into_response()
    }
}

async fn require_token(State(app): State<App>, req: Request, next: Next) -> Response {
    let ok = req
        .headers()
        .get("x-hippo-token")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|t| t == app.token.as_str());
    if !ok {
        return (StatusCode::UNAUTHORIZED, "missing or wrong key").into_response();
    }
    let lost = engine::lock(&app.engine).lost();
    match lost {
        Some(why) => fail(why),
        None => next.run(req).await,
    }
}

fn fail(e: impl std::fmt::Display) -> Response {
    (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response()
}

fn mem_json(m: &Memory, ns: &str) -> Value {
    let c = secrets::redact_memory(&m.text, m.key.as_deref(), &m.tags);
    json!({"id": m.id, "namespace": ns, "text": c.text, "key": c.key, "tags": c.tags, "date": date(m.created_at)})
}

/// `v` with "only" on each memory that is for some files (`paths::labels`).
fn with_files(e: &Engine, mut v: Value) -> Value {
    fn each(v: &mut Value, f: &mut impl FnMut(i64, &mut Value)) {
        match v {
            Value::Array(a) => a.iter_mut().for_each(|x| each(x, f)),
            Value::Object(o) => {
                o.values_mut().filter(|x| x.is_array() || x.is_object()).for_each(|x| each(x, f));
                if let Some(id) = o.get("id").and_then(Value::as_i64).filter(|_| o.contains_key("text")) {
                    f(id, v);
                }
            }
            _ => {}
        }
    }
    let mut ids = Vec::new();
    each(&mut v, &mut |id, _| ids.push(id));
    let only = crate::paths::labels(e.conn(), &ids);
    if !only.is_empty() {
        each(&mut v, &mut |id, m| {
            if let Some(l) = only.get(&id) {
                m["only"] = json!(l.trim_start_matches('(').strip_suffix(')'));
            }
        });
    }
    v
}

async fn state(State(app): State<App>) -> Response {
    let e = engine::lock(&app.engine);
    let teams = team::repos(&e).unwrap_or_default();
    // The page has a tab for it only then.
    let waiting = waiting::count(e.conn());
    let waiting = (waiting > 0 || waiting::on(e.conn())).then_some(waiting);
    match e.stats() {
        Ok(s) => Json(json!({
            "waiting": waiting,
            "teams": teams,
            "namespaces": s.iter().map(|(n, live, old)| json!({"name": n, "live": live, "superseded": old})).collect::<Vec<_>>(),
            "scorer": format!("{:?}", e.scorer()),
            "threshold": e.threshold(),
            "global": GLOBAL,
            "here": e.code.as_ref().map(|r| r.ns.clone()),
        }))
        .into_response(),
        Err(err) => fail(err),
    }
}

#[derive(Deserialize)]
struct ListQ {
    ns: String,
}

async fn list(State(app): State<App>, Query(q): Query<ListQ>) -> Response {
    let mut e = engine::lock(&app.engine);
    team_sync(&mut e, &q.ns);
    let mut shared = team::shared_ids(&e, &q.ns).unwrap_or_default();
    let not_yet = team::not_yet(&e, &q.ns).unwrap_or_default();
    shared.retain(|i| !not_yet.contains(i));
    match e.list(&q.ns, usize::MAX, None) {
        Ok(v) => {
            let ids: Vec<i64> = v.iter().map(|m| m.id).collect();
            let expiries = e.expiries(&ids).unwrap_or_default();
            Json(
                v.iter()
                    .map(|m| {
                        let mut j = mem_json(m, &q.ns);
                        if let Ok(c) = e.cues_of(m.id)
                            && !c.is_empty()
                        {
                            j["cues"] = json!(c);
                        }
                        j["shared"] = json!(shared.contains(&m.id));
                        if let Some(o) = crate::origin::of(e.conn(), m.id) {
                            j["said"] = json!(crate::origin::line(Some(&o), false));
                        }
                        if let Some(x) = expiries.get(&m.id) {
                            j["expires"] = json!(crate::mcp::expiry_note(x));
                        }
                        j
                    })
                    .collect::<Vec<_>>(),
            )
            .into_response()
        }
        Err(err) => fail(err),
    }
}

/// Catch up with the team file of `ns`, if its repository shares one.
fn team_sync(e: &mut Engine, ns: &str) {
    if let Ok(Some(r)) = team::repo(e, ns)
        && let Err(err) = team::maybe_sync(e, ns, &r.root)
    {
        eprintln!("hippo-mem team: {err:#}");
    }
}

/// The answer to what is asked of memory `id` when the page is out of date and
/// another holds in its place: that one, for the person to choose.
fn changed(e: &Engine, id: i64) -> Option<Response> {
    let (ns, now) = behind::now(e, id).ok()??;
    let said = "This memory has changed since you opened it. Nothing was done.";
    let now = with_files(e, mem_json(&now, &ns));
    Some((StatusCode::CONFLICT, Json(json!({"error": said, "now": now}))).into_response())
}

#[derive(Deserialize)]
struct ShareB {
    id: i64,
    ns: String,
    share: bool,
}

/// Share a project memory with the team, or stop sharing it.
async fn share(State(app): State<App>, Json(b): Json<ShareB>) -> Response {
    let mut e = engine::lock(&app.engine);
    let root = match team::repo(&e, &b.ns) {
        Ok(Some(r)) => r.root,
        Ok(None) => {
            return (
                StatusCode::BAD_REQUEST,
                "this project does not share memories: run `hippo-mem team init` in it",
            )
                .into_response();
        }
        Err(err) => return fail(err),
    };
    if let Some(r) = changed(&e, b.id) {
        return r;
    }
    let marked = if b.share {
        team::share(&mut e, &b.ns, &[b.id]).map(|_| ())
    } else {
        team::unshare(&mut e, &b.ns, &[b.id]).map(|_| ())
    };
    if let Err(err) = marked {
        return (StatusCode::BAD_REQUEST, err.to_string()).into_response();
    }
    match team::sync(&mut e, &b.ns, &root) {
        Ok(r) if b.share && !r.refused.is_empty() => {
            (StatusCode::BAD_REQUEST, "not shared: it looks like it contains a secret").into_response()
        }
        Ok(r) => {
            let _ = team::told(&e, &[b.id]);
            Json(json!({"summary": r.summary()})).into_response()
        }
        Err(err) => fail(err),
    }
}

#[derive(Deserialize)]
struct SearchQ {
    ns: String,
    q: String,
}

/// What the agent would get back, plus the top candidates with their scores,
/// so it is visible why something was or was not returned.
async fn search(State(app): State<App>, Query(q): Query<SearchQ>) -> Response {
    let mut e = engine::lock(&app.engine);
    let scope: Vec<&str> = if q.ns == GLOBAL { vec![GLOBAL] } else { vec![q.ns.as_str(), GLOBAL] };
    let asked = crate::off_record::strip(&q.q);
    let hits = match e.recall(&scope, &asked, 5) {
        Ok(h) => h,
        Err(err) => return fail(err),
    };
    let mut cands = match e.candidates(&scope, &q.q) {
        Ok(c) => c,
        Err(err) => return fail(err),
    };
    // The playbook the agent would get, before the notes.
    let books = match e.playbooks(&scope, &crate::hook::playbook_queries(&q.q)) {
        Ok(b) => b,
        Err(err) => return fail(err),
    };
    let (p, scorer) = (e.params, e.scorer());
    cands.sort_by(|a, b| score_as(&p, scorer, b).total_cmp(&score_as(&p, scorer, a)));
    let mut all: Vec<(Memory, String)> = Vec::new();
    for ns in &scope {
        if let Ok(v) = e.list(ns, usize::MAX, None) {
            all.extend(v.into_iter().map(|m| (m, ns.to_string())));
        }
    }
    let find = |id: i64| all.iter().find(|(m, _)| m.id == id);
    let top: Vec<Value> = cands
        .iter()
        .take(10)
        .filter_map(|c| {
            let (m, ns) = find(c.id)?;
            let score = score_as(&p, scorer, c);
            let mut v = mem_json(m, ns);
            v["score"] = json!(if score.is_finite() { Some(score) } else { None });
            v["first_stage"] = json!(first_stage(&p, c));
            v["returned"] = json!(hits.iter().any(|h| h.memory.id == c.id));
            Some(v)
        })
        .collect();
    let returned: Vec<Value> = books
        .iter()
        .take(1)
        .map(|b| b.memory.id)
        .chain(hits.iter().map(|h| h.memory.id))
        .filter_map(|id| find(id).map(|(m, ns)| mem_json(m, ns)))
        .collect();
    let note = match scorer {
        Scorer::Rerank => "reranked score; returned when the best clears the threshold",
        Scorer::Hybrid => "hybrid score",
        Scorer::Lexical => "keyword coverage",
    };
    let silent = hits.is_empty().then(|| silence(&e, &q.q, &cands));
    Json(json!({
        "returned": returned, "candidates": top, "threshold": e.threshold(), "note": note,
        "silent": silent, "margin": engine::margin_for(&p, scorer), "prompt_max": crate::hook::RECALL_MAX,
    }))
    .into_response()
}

/// Why nothing came back, from candidates sorted best first: the rule that
/// stopped the reply (see `engine::abstains`), and the word it is about.
fn silence(e: &Engine, q: &str, cands: &[Candidate]) -> Value {
    let (p, s) = (e.params, e.scorer());
    let ranked: Vec<(f32, &Candidate)> = cands.iter().map(|c| (score_as(&p, s, c), c)).collect();
    let time = crate::when::parse(q, e.clock()).filter(|(_, rest)| engine::is_generic(rest));
    let why = if ranked.is_empty() {
        "empty"
    } else if p.time_aware && time.is_some() {
        "time"
    } else if ranked.iter().all(|(s, _)| !s.is_finite()) {
        "far"
    } else if ranked[0].0 < e.threshold() {
        "below"
    } else if engine::qualifier_clash(&p, &ranked) {
        "other"
    } else if engine::asked_missing(&p, &ranked) {
        "asked"
    } else {
        "rule"
    };
    let word = (why == "asked").then(|| links::asked_word(q)).flatten();
    json!({"why": why, "word": word})
}

/// Every memory of a project and global memory with what it connects to:
/// what replaced it, what it was drawn from, its key's family and the things
/// its text names (see `links`). Reads only.
async fn graph(State(app): State<App>, Query(q): Query<ListQ>) -> Response {
    let mut e = engine::lock(&app.engine);
    match graph_json(&mut e, &q.ns) {
        Ok(v) => Json(with_files(&e, json!(v))).into_response(),
        Err(err) => fail(err),
    }
}

fn graph_json(e: &mut Engine, ns: &str) -> Result<Vec<Value>> {
    let nss = scope(ns);
    let mut live: Vec<(String, Memory)> = Vec::new();
    for ns in &nss {
        live.extend(e.list(ns, usize::MAX, None)?.into_iter().map(|m| (ns.to_string(), m)));
    }
    let ids: Vec<i64> = live.iter().map(|(_, m)| m.id).collect();
    let old = links::replaced(e.conn(), &nss, &ids.iter().copied().collect())?;
    let derived = links::derived(e.conn())?;
    let sources = e.sources(&ids)?;
    let mut out: Vec<Value> = Vec::with_capacity(live.len() + old.len());
    for (ns, m) in &live {
        let mut v = mem_json(m, ns);
        // From what is shown, so that no name brings back a masked secret.
        let names = links::names(v["text"].as_str().unwrap_or(""));
        v["names"] = names.iter().map(|n| json!({"kind": n.kind, "id": n.id, "label": n.label})).collect();
        v["family"] = json!(v["key"].as_str().and_then(|k| links::family(k, ns)));
        v["source"] = json!(sources.get(&m.id));
        v["from"] = json!(derived.get(&m.id));
        out.push(v);
    }
    for o in &old {
        let mut v = mem_json(&o.memory, &o.ns);
        v["replaced_by"] = json!(o.by);
        v["merged"] = json!(o.merged);
        out.push(v);
    }
    Ok(out)
}

/// Questions this project's memories answer, to try the page with.
async fn examples(State(app): State<App>, Query(q): Query<ListQ>) -> Response {
    let mut e = engine::lock(&app.engine);
    match links::examples(&mut e, &q.ns, &scope(&q.ns), q.ns == GLOBAL, 4) {
        Ok(v) => Json(v).into_response(),
        Err(err) => fail(err),
    }
}

#[derive(Deserialize)]
struct ForgetB {
    id: i64,
    ns: Option<String>,
    /// Only this one: what it had replaced holds again.
    #[serde(default)]
    restore: bool,
}

/// What the question before a deletion says, by the team's file as it is now: the older
/// versions, and which of them can hold again.
async fn stands_behind(State(app): State<App>, Json(b): Json<ForgetB>) -> Response {
    let mut e = engine::lock(&app.engine);
    if let Some(ns) = &b.ns {
        team_sync(&mut e, ns);
    }
    if let Some(r) = changed(&e, b.id) {
        return r;
    }
    let r = || -> anyhow::Result<Option<Value>> {
        if e.stored(b.id)?.is_none() {
            return Ok(None);
        }
        let past = behind::of(&e, &[b.id])?;
        let mut again = None;
        for m in &past {
            // As the deletion itself goes by it.
            if !team::over(e.conn(), m.id)? || team::undone_by(e.conn(), m.id, &[b.id], true)?.is_some() {
                again = Some(mem_json(m, "")["text"].clone());
                break;
            }
        }
        Ok(Some(json!({"older": past.len(), "again": again})))
    };
    match r() {
        Ok(Some(v)) => Json(v).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "It is gone already: a teammate deleted it.").into_response(),
        Err(err) => fail(err),
    }
}

async fn forget(State(app): State<App>, Json(b): Json<ForgetB>) -> Response {
    let mut e = engine::lock(&app.engine);
    if let Some(r) = changed(&e, b.id) {
        return r;
    }
    let before = match reach::look(&e, &[b.id]) {
        Ok(b) => b,
        Err(err) => return fail(err),
    };
    let mut back = None;
    let r = if b.restore {
        behind::restore(&mut e, &[b.id]).map(|r| back.insert(r).gone > 0)
    } else {
        e.forget(b.id)
    };
    let left = e.left();
    if let Some(ns) = &b.ns {
        team_sync(&mut e, ns);
    }
    match r {
        Ok(true) => {
            let mut v = json!({"ok": true});
            if let Some(back) = &mut back {
                if let Err(err) = back.look(&e) {
                    return fail(err);
                }
                let texts = |ms: &[Memory]| ms.iter().map(|m| m.text.clone()).collect::<Vec<_>>();
                (v["again"], v["lost"]) = (json!(texts(&back.again)), json!(texts(&back.lost)));
                v["alone"] = json!(back.alone);
            }
            // It is deleted: that is answered also if this can't be told.
            let lines = reach::after(&e, Some(&app.home), before, &[]).lines();
            if !lines.is_empty() {
                v["elsewhere"] = json!(lines);
            }
            Json(with_left(v, left.as_deref())).into_response()
        }
        Ok(false) => (StatusCode::NOT_FOUND, "no such memory").into_response(),
        Err(err) => fail(err),
    }
}

/// The answer to a deletion, with what is still to be removed, if anything.
fn with_left(mut v: Value, left: Option<&str>) -> Value {
    if let Some(l) = left {
        v["left"] = json!(l);
    }
    v
}

/// What may be about a subject, for the person to choose from. Reads only.
async fn subject(State(app): State<App>, Query(q): Query<SearchQ>) -> Response {
    let mut e = engine::lock(&app.engine);
    let names: Vec<String> = q.q.split(',').map(str::to_string).collect();
    let found = match about::candidates(&mut e, &q.ns, &names) {
        Ok(f) => f,
        Err(err) => return fail(err),
    };
    let found = found.iter().map(|f| {
        let mut v = mem_json(&f.mem, &f.ns);
        v["first"] = json!(f.first);
        v["state"] = json!(f.state);
        v["old"] = f.old.iter().map(|m| mem_json(m, &f.ns)).collect();
        match &f.why {
            about::Why::Names => v["why"] = json!("names"),
            about::Why::Shares { word, with } => {
                (v["why"], v["word"], v["with"]) = (json!("shares"), json!(word), json!(with))
            }
            about::Why::Alike => v["why"] = json!("alike"),
        }
        v
    });
    let found: Vec<Value> = found.collect();
    Json(with_files(&e, json!({"found": found, "beyond": about::BEYOND}))).into_response()
}

#[derive(Deserialize)]
struct ChosenB {
    ns: String,
    ids: Vec<i64>,
    /// What was asked about.
    #[serde(default)]
    names: Vec<String>,
}

async fn forget_chosen(State(app): State<App>, Json(b): Json<ChosenB>) -> Response {
    let mut e = engine::lock(&app.engine);
    let before = match reach::look(&e, &b.ids) {
        Ok(b) => b,
        Err(err) => return fail(err),
    };
    let r = about::delete(&mut e, &app.home, &b.ns, &b.ids);
    let left = e.left();
    team_sync(&mut e, &b.ns);
    match r {
        Ok(kept) => {
            let mut v = json!({"kept": kept});
            if kept.len() < b.ids.len() {
                let named: Vec<i64> = waiting::naming(e.conn(), &b.names)
                    .map(|w| w.iter().map(|w| w.id).collect())
                    .unwrap_or_default();
                v["elsewhere"] = json!(reach::after(&e, Some(&app.home), before, &named).about_lines());
            }
            Json(with_left(v, left.as_deref())).into_response()
        }
        Err(err) => fail(err),
    }
}

#[derive(Deserialize)]
struct EditB {
    id: i64,
    ns: String,
    text: String,
}

/// An edit is a new memory that replaces the old one, keeping key, tags and cues.
async fn edit(State(app): State<App>, Json(b): Json<EditB>) -> Response {
    let mut e = engine::lock(&app.engine);
    let old = match e.list(&b.ns, usize::MAX, None) {
        Ok(v) => v.into_iter().find(|m| m.id == b.id),
        Err(err) => return fail(err),
    };
    let Some(old) = old else {
        return changed(&e, b.id)
            .unwrap_or_else(|| (StatusCode::NOT_FOUND, "no such memory").into_response());
    };
    // Its labels are those it had, from a time without a limit maybe.
    if let Some(why) = crate::limits::refuse(&b.text, None, &[]) {
        return (StatusCode::BAD_REQUEST, why).into_response();
    }
    // An edit keeps when the memory expires.
    let expiry = e.expiry_of(b.id).unwrap_or_default();
    let book = match playbook::handles(&e, &b.ns, &b.text, None, Some(b.id)) {
        Ok(h) => h,
        Err(err) => return fail(err),
    };
    // A playbook passes the checks `remember` makes, and what is known of it
    // stays: the steps it lacks, whose it is.
    let r = if book {
        playbook::save(&mut e, &b.ns, &b.text, old.key.as_deref(), &old.tags, Some(b.id), &expiry, None)
            .map(|s| s.outcome)
    } else {
        e.remember_until(&b.ns, &b.text, old.key.as_deref(), &old.tags, Some(b.id), &expiry)
    };
    if let Ok(o) = &r
        && o.duplicate_of.is_none()
        && e.code.as_ref().is_none_or(|r| r.ns != b.ns)
    {
        // The edit belongs to the code the old memory was saved from.
        let _ = stale::carry(e.conn(), b.id, o.id, &b.text);
        if let Some(p) = e.get(o.id).filter(|_| book).and_then(|m| playbook::parse(&m.text)) {
            playbook::keep_marks(e.conn(), &old, o.id, &p);
        }
    }
    if let Ok(o) = &r
        && o.duplicate_of.is_none()
    {
        let cues = e.cues_of(b.id).unwrap_or_default();
        let _ = e.set_cues(&[(o.id, o.cues(cues))]);
    }
    // An edit of a shared memory is shared too.
    team_sync(&mut e, &b.ns);
    match r {
        Ok(o) => Json(json!({"id": o.duplicate_of.unwrap_or(o.id), "redacted": o.redacted})).into_response(),
        Err(err) => (StatusCode::BAD_REQUEST, err.to_string()).into_response(),
    }
}

async fn about_you(State(app): State<App>) -> Response {
    match crate::me::json(&mut engine::lock(&app.engine)) {
        Ok(v) => Json(v).into_response(),
        Err(err) => fail(err),
    }
}

/// What the agent saved and the user has not looked at yet (`waiting`).
async fn waits(State(app): State<App>) -> Response {
    let e = engine::lock(&app.engine);
    match waiting::listed(&e) {
        Ok(v) => Json(json!({"on": waiting::on(e.conn()), "waiting": v})).into_response(),
        Err(err) => fail(err),
    }
}

#[derive(Deserialize)]
struct DecidedB {
    #[serde(default)]
    accept: Vec<String>,
    #[serde(default)]
    drop: Vec<String>,
}

async fn decided(State(app): State<App>, Json(b): Json<DecidedB>) -> Response {
    let mut e = engine::lock(&app.engine);
    let ids = |e: &Engine, v: &[String]| waiting::chosen(e.conn(), v);
    let done = (|| -> Result<Vec<String>> {
        let (yes, no) = (ids(&e, &b.accept)?, ids(&e, &b.drop)?);
        waiting::drop_them(&mut e, &no)?;
        // One that cannot be saved keeps none of the others.
        Ok(yes
            .into_iter()
            .filter_map(|id| match waiting::accept(&mut e, id) {
                Ok(waiting::Accepted { id, shared: Some(Err(x)), .. }) => {
                    Some(format!("#{id} is saved, but not shared with the team: {x:#}"))
                }
                Ok(_) => None,
                Err(x) => Some(format!("w{id}: {x:#}")),
            })
            .collect())
    })();
    match done {
        Ok(failed) if failed.is_empty() => {
            Json(with_left(json!({"ok": true}), e.left().as_deref())).into_response()
        }
        Ok(failed) => (StatusCode::CONFLICT, failed.join("\n")).into_response(),
        Err(err) => (StatusCode::BAD_REQUEST, err.to_string()).into_response(),
    }
}

fn scope(ns: &str) -> Vec<&str> {
    if ns == GLOBAL { vec![GLOBAL] } else { vec![ns, GLOBAL] }
}

/// Proposed merges for a project and global memory, as `hippo-mem tidy` shows them.
async fn tidy(State(app): State<App>, Query(q): Query<ListQ>) -> Response {
    let mut e = engine::lock(&app.engine);
    let groups = match e.tidy(&scope(&q.ns), GLOBAL) {
        Ok(g) => g,
        Err(err) => return fail(err),
    };
    // A card for what is surely the same, and one for each proposal: each is its
    // own question.
    let cards = groups.iter().flat_map(|g| {
        let n = if g.drop.iter().all(|d| d.2 == tidy::Kind::Same) { g.drop.len() } else { 1 };
        g.drop.chunks(n).map(move |drop| (&g.keep, drop))
    });
    let out: Vec<Value> = cards
        .map(|((keep_ns, keep), drop)| {
            let ids: Vec<i64> = drop.iter().map(|d| d.1.id).collect();
            let leaves = team::leaves(&e, keep.id, &ids).unwrap_or_default();
            let drop: Vec<Value> = drop
                .iter()
                .map(|(ns, m, k)| {
                    let mut v = mem_json(m, ns);
                    v["kind"] = json!(k.label());
                    v
                })
                .collect();
            json!({"keep": mem_json(keep, keep_ns), "drop": drop, "leaves": leaves.len()})
        })
        .collect();
    Json(with_files(&e, json!(out))).into_response()
}

#[derive(Deserialize)]
struct TidyB {
    ns: String,
    keep: i64,
    drop: Vec<i64>,
}

/// Apply one proposed merge. Only what tidy proposes right now is accepted,
/// so the page cannot be used to supersede arbitrary memories.
async fn tidy_apply(State(app): State<App>, Json(b): Json<TidyB>) -> Response {
    let mut e = engine::lock(&app.engine);
    let groups: Vec<TidyGroup> = match e.tidy(&scope(&b.ns), GLOBAL) {
        Ok(g) => g,
        Err(err) => return fail(err),
    };
    // Several at once only where they are surely the same.
    let proposed = groups.iter().any(|g| {
        let found = |id: &i64| {
            g.drop.iter().any(|(_, m, k)| m.id == *id && (b.drop.len() == 1 || *k == tidy::Kind::Same))
        };
        g.keep.1.id == b.keep && !b.drop.is_empty() && b.drop.iter().all(found)
    });
    if !proposed {
        return (StatusCode::CONFLICT, "that merge is no longer proposed; reload").into_response();
    }
    match e.merge(b.keep, &b.drop) {
        Ok(n) => Json(json!({"merged": n})).into_response(),
        Err(err) => fail(err),
    }
}

/// Memories that name code which changed since they were saved (see `stale`),
/// with a suggested update when every change is a rename.
async fn outdated(State(app): State<App>, Query(q): Query<ListQ>) -> Response {
    let e = engine::lock(&app.engine);
    let found = match stale::scan(e.conn(), &scope(&q.ns), e.code.as_ref()) {
        Ok(f) => f,
        Err(err) => return fail(err),
    };
    let mut out: Vec<Value> = Vec::new();
    for f in found {
        let m = match e.conn().query_row(
            "SELECT id, text, key, tags, created_at FROM memories WHERE id = ?1",
            [f.id],
            |r| {
                Ok(Memory {
                    id: r.get(0)?,
                    text: r.get(1)?,
                    key: r.get(2)?,
                    tags: r
                        .get::<_, String>(3)?
                        .split(',')
                        .filter(|t| !t.is_empty())
                        .map(str::to_string)
                        .collect(),
                    created_at: r.get(4)?,
                })
            },
        ) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let mut v = mem_json(&m, &f.ns);
        v["reasons"] = json!(f.reasons.iter().map(|r| r.text.clone()).collect::<Vec<_>>());
        v["fix"] = json!(f.fix.map(|t| secrets::redact(&t).0));
        out.push(v);
    }
    Json(with_files(&e, json!(out))).into_response()
}

#[derive(Deserialize)]
struct KeepB {
    id: i64,
}

/// "Still true": check the memory against the code as it is now from here on.
async fn still_true(State(app): State<App>, Json(b): Json<KeepB>) -> Response {
    let e = engine::lock(&app.engine);
    if let Some(r) = changed(&e, b.id) {
        return r;
    }
    match stale::reanchor(e.conn(), b.id) {
        Ok(true) => Json(json!({"ok": true})).into_response(),
        Ok(false) => (StatusCode::NOT_FOUND, "no such memory, or its repository is gone").into_response(),
        Err(err) => fail(err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    const KEY: &str = "test-key";
    /// In two parts, so that scanners of this repository don't report it.
    const SECRET: &str = concat!("ghp", "_a8Kd92mLx7Qw3Zr5Tv1Yb6Nc4Hj0PfGsUeRi");

    async fn start(e: Engine) -> (SocketAddr, Arc<Mutex<Engine>>) {
        let engine = Arc::new(Mutex::new(e));
        let app = App {
            engine: engine.clone(),
            token: Arc::new(KEY.to_string()),
            home: Arc::new("/nonexistent".into()),
        };
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(l, router(app)).await });
        (addr, engine)
    }

    async fn ask(at: SocketAddr, method: &str, path: &str, host: &str, key: Option<&str>) -> (u16, String) {
        ask_with(at, method, path, host, key, "").await
    }

    async fn ask_with(
        at: SocketAddr,
        method: &str,
        path: &str,
        host: &str,
        key: Option<&str>,
        body: &str,
    ) -> (u16, String) {
        let mut s = tokio::net::TcpStream::connect(at).await.unwrap();
        let key = key.map(|k| format!("x-hippo-token: {k}\r\n")).unwrap_or_default();
        let sent = format!("Content-Type: application/json\r\nContent-Length: {}\r\n", body.len());
        let sent = if body.is_empty() { String::new() } else { sent };
        let req =
            format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\n{key}{sent}Connection: close\r\n\r\n{body}");
        s.write_all(req.as_bytes()).await.unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).await.unwrap();
        let (head, body) = out.split_once("\r\n\r\n").unwrap();
        (head.split(' ').nth(1).unwrap().parse().unwrap(), body.to_string())
    }

    async fn read(at: SocketAddr, path: &str) -> (Value, String) {
        let (code, body) = ask(at, "GET", path, "127.0.0.1", Some(KEY)).await;
        assert_eq!(code, 200, "{path}: {body}");
        (serde_json::from_str(&body).unwrap(), body)
    }

    fn store() -> Engine {
        let mut e = Engine::in_memory(None).unwrap();
        for t in ["Production runs on Heroku", "Production runs on Fly.io"] {
            e.remember("p", t, Some("deploy.target"), &[], None).unwrap();
        }
        e.remember("p", "Bookings live in Postgres", Some("p.database.main"), &[], None).unwrap();
        e
    }

    #[tokio::test]
    async fn every_endpoint_needs_the_key_and_a_loopback_host() {
        let (at, _) = start(store()).await;
        for (method, path) in [
            ("GET", "/api/state"),
            ("GET", "/api/list?ns=p"),
            ("GET", "/api/search?ns=p&q=production"),
            ("GET", "/api/graph?ns=p"),
            ("GET", "/api/examples?ns=p"),
            ("GET", "/api/tidy?ns=p"),
            ("GET", "/api/stale?ns=p"),
            ("GET", "/api/about?ns=p&q=production"),
            ("GET", "/api/me"),
            ("GET", "/api/waiting"),
            ("POST", "/api/waiting"),
            ("POST", "/api/forget"),
            ("POST", "/api/behind"),
            ("POST", "/api/about/forget"),
            ("POST", "/api/edit"),
            ("POST", "/api/share"),
            ("POST", "/api/tidy/apply"),
            ("POST", "/api/stale/keep"),
        ] {
            for key in [None, Some("wrong")] {
                let (code, body) = ask(at, method, path, "127.0.0.1", key).await;
                assert_eq!((code, body.contains("Fly.io")), (401, false), "{path} {key:?}");
            }
            let (code, body) = ask(at, method, path, "evil.example", Some(KEY)).await;
            assert_eq!((code, body.contains("Fly.io")), (403, false), "{path}");
        }
        assert_eq!(ask(at, "GET", "/", "localhost:1", None).await.0, 200);
        assert_eq!(ask(at, "GET", "/", "evil.example", None).await.0, 403);
    }

    #[tokio::test]
    async fn only_what_is_surely_the_same_is_merged_together() {
        let mut e = Engine::in_memory(None).unwrap();
        let mut save = |t: &str| e.remember("p", t, None, &[], None).unwrap().id;
        let a = save("We deploy the shop to Fly.io");
        let b = save("We deploy the shop to Fly.io from main");
        let c = save("We deploy the shop to Fly.io from the main branch");
        let (at, engine) = start(e).await;
        let cards = read(at, "/api/tidy?ns=p").await.0;
        let keep = cards[0]["keep"]["id"].as_i64().unwrap();
        let drop: Vec<i64> = [a, b, c].into_iter().filter(|&i| i != keep).collect();
        let b = json!({"ns": "p", "keep": keep, "drop": drop}).to_string();
        let (code, said) = ask_with(at, "POST", "/api/tidy/apply", "127.0.0.1", Some(KEY), &b).await;
        assert_eq!(code, 409, "{said}");
        assert_eq!(engine.lock().unwrap().list("p", 9, None).unwrap().len(), 3);
        let b = json!({"ns": "p", "keep": keep, "drop": [cards[0]["drop"][0]["id"]]}).to_string();
        let (code, said) = ask_with(at, "POST", "/api/tidy/apply", "127.0.0.1", Some(KEY), &b).await;
        assert_eq!(code, 200, "{said}");
    }

    #[tokio::test]
    async fn what_waits_has_a_tab_only_when_there_is_something() {
        let mut e = store();
        e.remember(GLOBAL, "User prefers pnpm", None, &[], None).unwrap();
        let (at, engine) = start(e).await;
        assert!(read(at, "/api/state").await.0["waiting"].is_null());
        {
            let mut e = engine.lock().unwrap();
            waiting::turn(e.conn(), true).unwrap();
            let s =
                waiting::Save { ns: "p".into(), text: "Carts live in Redis".into(), ..Default::default() };
            waiting::put(&mut e, s, None).unwrap();
        }
        assert_eq!(read(at, "/api/state").await.0["waiting"], 1);
        let v = read(at, "/api/waiting").await.0;
        assert_eq!((&v["on"], &v["waiting"][0]["id"]), (&json!(true), &json!("w1")));
        let me = read(at, "/api/me").await.0;
        assert_eq!(me["groups"][0]["memories"][0]["text"], "User prefers pnpm");
        assert!(!me.to_string().contains("Postgres"), "a project's memory is not about the user: {me}");
    }

    #[tokio::test]
    async fn the_graph_shows_links_and_the_past_and_changes_nothing() {
        let (at, engine) = start(store()).await;
        let before = engine.lock().unwrap().conn().total_changes();
        let (v, _) = read(at, "/api/graph?ns=p").await;
        let find = |t: &str| v.as_array().unwrap().iter().find(|m| m["text"] == t).unwrap().clone();
        let (now, old) = (find("Production runs on Fly.io"), find("Production runs on Heroku"));
        assert_eq!(now["names"][0], json!({"kind": "tool", "id": "flyio", "label": "Fly.io"}));
        assert_eq!((&now["family"], &now["replaced_by"]), (&json!("deploy"), &Value::Null));
        assert_eq!((&old["replaced_by"], &old["merged"]), (&now["id"], &json!(false)));
        assert_eq!(find("Bookings live in Postgres")["family"], "database");
        assert_eq!(read(at, "/api/graph?ns=other").await.0, json!([]));
        assert_eq!(engine.lock().unwrap().conn().total_changes(), before);
    }

    #[tokio::test]
    async fn a_subject_is_listed_with_reasons_and_nothing_goes_by_looking() {
        let (at, engine) = start(store()).await;
        let (v, body) = read(at, "/api/about?ns=p&q=Fly.io").await;
        let first = &v["found"][0];
        assert!(first["why"] == "names" && first["text"] == "Production runs on Fly.io", "{body}");
        assert!(first["first"] == true && first["old"][0]["text"] == "Production runs on Heroku", "{body}");
        assert!(v["beyond"].as_str().unwrap().contains("backups"));
        assert_eq!(engine::lock(&engine).list("p", 9, None).unwrap().len(), 2);
    }

    /// Two windows, or an agent beside the page: what it shows was edited since.
    #[tokio::test]
    async fn a_page_that_is_out_of_date_is_told_what_holds_now() {
        let mut e = Engine::in_memory(None).unwrap();
        let old = e.remember("p", "The gate opens at nine", None, &[], None).unwrap().id;
        let now = e.remember("p", "The gate opens at ten", None, &[], Some(old)).unwrap().id;
        let (at, engine) = start(e).await;
        let post = async |path: &str, b: Value| {
            ask_with(at, "POST", path, "127.0.0.1", Some(KEY), &b.to_string()).await
        };
        for (path, b) in [
            ("/api/behind", json!({"id": old, "ns": "p"})),
            ("/api/forget", json!({"id": old, "ns": "p"})),
            ("/api/forget", json!({"id": old, "ns": "p", "restore": true})),
            ("/api/edit", json!({"id": old, "ns": "p", "text": "The gate opens at eight"})),
            ("/api/stale/keep", json!({"id": old})),
        ] {
            let (code, said) = post(path, b).await;
            assert_eq!(code, 409, "{path}: {said}");
            let v: Value = serde_json::from_str(&said).unwrap();
            assert_eq!((&v["now"]["id"], &v["now"]["text"]), (&json!(now), &json!("The gate opens at ten")));
            assert!(
                v["now"]["namespace"] == "p" && v["error"].as_str().unwrap().contains("Nothing was done")
            );
        }
        assert!(engine::lock(&engine).stored(old).unwrap().is_some());
        // Chosen: the present one.
        let (code, said) = post("/api/forget", json!({"id": now, "ns": "p"})).await;
        assert_eq!(code, 200, "{said}");
        assert!(engine::lock(&engine).list("p", 9, None).unwrap().is_empty());
        assert_eq!(post("/api/forget", json!({"id": now, "ns": "p"})).await.0, 404);
    }

    #[tokio::test]
    async fn an_edit_takes_no_more_than_remember_does() {
        let (at, engine) = start(store()).await;
        let id = engine::lock(&engine).list("p", 9, None).unwrap()[0].id;
        for (n, want) in [(30_000, 400), (crate::limits::TEXT + 1, 400), (crate::limits::TEXT, 200)] {
            let body = json!({"ns": "p", "id": id, "text": "x".repeat(n)}).to_string();
            let (code, said) = ask_with(at, "POST", "/api/edit", "127.0.0.1", Some(KEY), &body).await;
            assert_eq!((code, said.contains("at most 20000")), (want, want == 400), "{n}: {said:.200}");
        }
    }

    #[tokio::test]
    async fn an_edit_by_a_full_stop_is_saved() {
        let (at, engine) = start(store()).await;
        let old = engine::lock(&engine).list("p", 9, None).unwrap()[0].clone();
        let body = json!({"ns": "p", "id": old.id, "text": format!("{}.", old.text)}).to_string();
        let (code, said) = ask_with(at, "POST", "/api/edit", "127.0.0.1", Some(KEY), &body).await;
        assert_eq!(code, 200, "{said}");
        let now = engine::lock(&engine).list("p", 9, None).unwrap();
        assert!(now.iter().any(|m| m.text == format!("{}.", old.text)), "{said}");
        assert!(now.iter().all(|m| m.text != old.text), "{said}");
    }

    #[tokio::test]
    async fn what_older_versions_stored_reaches_the_page_clean() {
        let (at, engine) = start(store()).await;
        let q = "UPDATE memories SET text = ?1 WHERE key = 'p.database.main'";
        engine::lock(&engine).conn().execute(q, ["Bookings \u{1b}[2J\u{202e}live in Postgres"]).unwrap();
        let (_, body) = read(at, "/api/list?ns=p").await;
        assert!(body.contains("Bookings [2Jlive"), "{body}");
    }

    #[tokio::test]
    async fn stored_secrets_are_masked() {
        let e = store();
        // Saved before hippo knew this kind of secret: masked when shown.
        let n = e.conn().execute(
            "UPDATE memories SET text = text || ' with token ' || ?1, tags = ?1, key = key || '.' || ?1",
            [SECRET],
        );
        assert_eq!(n.unwrap(), 3);
        let (at, _) = start(e).await;
        for path in ["/api/graph?ns=p", "/api/list?ns=p", "/api/examples?ns=p"] {
            let (_, body) = read(at, path).await;
            assert!(!body.contains(SECRET), "{path}: {body}");
        }
        let (v, body) = read(at, "/api/search?ns=p&q=where+does+production+run").await;
        assert!(!body.contains(SECRET) && !v["candidates"].as_array().unwrap().is_empty(), "{body}");
    }

    #[tokio::test]
    async fn search_says_why_it_is_silent() {
        let (at, _) = start(store()).await;
        let (v, _) = read(at, "/api/search?ns=p&q=production+runs+on").await;
        assert_eq!(
            (&v["returned"][0]["text"], &v["silent"]),
            (&json!("Production runs on Fly.io"), &Value::Null)
        );
        assert_eq!(v["prompt_max"], crate::hook::RECALL_MAX);
        let (v, _) = read(at, "/api/search?ns=p&q=zebra").await;
        assert_eq!((&v["returned"], &v["silent"]["why"]), (&json!([]), &json!("empty")));
    }

    #[tokio::test]
    async fn examples_are_questions_the_store_answers() {
        let (at, _) = start(store()).await;
        let (v, _) = read(at, "/api/examples?ns=p").await;
        let qs = v.as_array().unwrap();
        assert!(!qs.is_empty() && qs.len() <= 4, "{v}");
        for q in qs {
            let path = format!("/api/search?ns=p&q={}", q.as_str().unwrap().replace(' ', "+"));
            assert!(!read(at, &path).await.0["returned"].as_array().unwrap().is_empty(), "{q}");
        }
    }

    /// The page has the list from before a pull: the question goes by the file.
    #[tokio::test]
    async fn the_question_before_a_deletion_promises_only_what_comes_back() {
        let dir = std::env::temp_dir().join(format!("hippo-ui-behind-{}", std::process::id()));
        for (n, share) in [(0, false), (1, false), (2, false), (3, true), (4, true)] {
            let _ = std::fs::remove_dir_all(&dir);
            let roots = ["ann", "bob"].map(|w| dir.join(w));
            let pull = |to: usize| {
                std::fs::copy(team::file_in(&roots[1 - to]), team::file_in(&roots[to])).unwrap();
            };
            let mut ann = Engine::in_memory(None).unwrap();
            let mut bob = Engine::in_memory(None).unwrap();
            for (e, r) in [&mut ann, &mut bob].into_iter().zip(&roots) {
                std::fs::create_dir_all(r).unwrap();
                team::init(e, "p", r, false).unwrap();
            }
            let say = |e: &mut Engine, port: u32| {
                e.remember("p", &format!("The till is on port {port}"), Some("till"), &[], None).unwrap().id
            };
            let a = say(&mut ann, 7000);
            team::share(&mut ann, "p", &[a]).unwrap();
            team::sync(&mut ann, "p", &roots[0]).unwrap();
            pull(1);
            team::sync(&mut bob, "p", &roots[1]).unwrap();
            let b = say(&mut bob, 8000);
            if share {
                team::share(&mut bob, "p", &[b]).unwrap();
                team::sync(&mut bob, "p", &roots[1]).unwrap();
                pull(0);
                team::sync(&mut ann, "p", &roots[0]).unwrap();
            }
            match n {
                1 | 3 => _ = ann.forget(a).unwrap(),
                2 => _ = say(&mut ann, 9000),
                _ => {}
            }
            team::sync(&mut ann, "p", &roots[0]).unwrap();
            pull(1);
            let app = App { engine: Arc::new(Mutex::new(bob)), token: Arc::default(), home: Arc::default() };
            let body = |restore| Json(ForgetB { id: b, ns: Some("p".into()), restore });
            let of = async |r: Response| {
                assert_eq!(r.status(), StatusCode::OK, "{n}");
                let b = axum::body::to_bytes(r.into_body(), usize::MAX).await.unwrap();
                serde_json::from_slice::<Value>(&b).unwrap()
            };
            if n == 2 {
                // Ann's 9000 took its place: the page learns that, and nothing goes.
                let asked = stands_behind(State(app.clone()), body(false)).await;
                let done = forget(State(app.clone()), body(true)).await;
                for r in [asked, done] {
                    assert_eq!(r.status(), StatusCode::CONFLICT);
                    let b = axum::body::to_bytes(r.into_body(), usize::MAX).await.unwrap();
                    assert!(String::from_utf8_lossy(&b).contains("port 9000"));
                }
                continue;
            }
            let asked = of(stands_behind(State(app.clone()), body(false)).await).await;
            let done = of(forget(State(app.clone()), body(true)).await).await;
            let old = json!("The till is on port 7000");
            assert_eq!(asked["again"] == old, matches!(n, 0 | 4), "{n}: {asked}");
            let back = done["again"].as_array().unwrap().contains(&old);
            assert_eq!(asked["again"] == old, back, "{n}: {asked} {done}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Ann's 8000 was taken back by Bob, so 7000 holds; she takes that back in turn.
    #[tokio::test]
    async fn a_value_back_that_only_its_writer_has_can_be_shared_from_the_page() {
        let dir = std::env::temp_dir().join(format!("hippo-ui-alone-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let roots = ["ann", "bob"].map(|w| dir.join(w));
        let mut both = [(); 2].map(|_| Engine::in_memory(None).unwrap());
        for (e, r) in both.iter_mut().zip(&roots) {
            std::fs::create_dir_all(r).unwrap();
            team::init(e, "p", r, false).unwrap();
        }
        let pull = |both: &mut [Engine; 2], to: usize| {
            std::fs::copy(team::file_in(&roots[1 - to]), team::file_in(&roots[to])).unwrap();
            team::sync(&mut both[to], "p", &roots[to]).unwrap();
        };
        let mut ids = [0; 2];
        for (i, port) in [7000, 8000].into_iter().enumerate() {
            let text = format!("The till is on port {port}");
            ids[i] = both[0].remember("p", &text, Some("till"), &[], None).unwrap().id;
            both[0].set_created_at("p", ids[i], 1_700_000_000 + i as i64).unwrap();
            if i == 0 {
                team::share(&mut both[0], "p", &[ids[0]]).unwrap();
            }
            team::sync(&mut both[0], "p", &roots[0]).unwrap();
            pull(&mut both, 1);
        }
        let theirs = both[1].list("p", 9, None).unwrap()[0].id;
        behind::restore(&mut both[1], &[theirs]).unwrap();
        team::sync(&mut both[1], "p", &roots[1]).unwrap();
        pull(&mut both, 0);
        let [ann, _] = both;
        let app = App { engine: Arc::new(Mutex::new(ann)), token: Arc::default(), home: Arc::default() };
        let body = Json(ForgetB { id: ids[0], ns: Some("p".into()), restore: true });
        let r = forget(State(app.clone()), body).await;
        let b = axum::body::to_bytes(r.into_body(), usize::MAX).await.unwrap();
        let v: Value = serde_json::from_slice(&b).unwrap();
        assert_eq!(
            (&v["again"][0], &v["alone"]),
            (&json!("The till is on port 8000"), &json!([ids[1]])),
            "{v}"
        );
        let mut e = app.engine.lock().unwrap();
        let held = e.stored(ids[1]).unwrap().unwrap();
        team::share(&mut e, "p", &[ids[1]]).unwrap();
        assert!(team::taken_back(&e, &[held]).unwrap().is_empty());
        drop(e);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn an_edited_playbook_is_checked_and_stays_unfinished() {
        let app = App {
            engine: Arc::new(Mutex::new(Engine::in_memory(None).unwrap())),
            token: Arc::default(),
            home: Arc::default(),
        };
        let text = "Playbook: ship beta\nWhen: ship the beta\n1. `relctl hold beta`\n2. `relctl bump X`";
        let id = {
            let mut e = app.engine.lock().unwrap();
            let id = playbook::save(&mut e, "p", text, None, &[], None, &Default::default(), None)
                .unwrap()
                .outcome
                .id;
            let steps = ["relctl publish 2", "relctl tag 2"].map(str::to_string);
            playbook::set_went_on(&e, id, &steps, true).unwrap();
            e.set_cues(&[(id, vec!["out to testers".into()])]).unwrap();
            id
        };
        let change = async |id: i64, text: String| {
            let r = edit(State(app.clone()), Json(EditB { id, ns: "p".into(), text })).await;
            let e = app.engine.lock().unwrap();
            let m = e.live_playbooks("p").unwrap().remove(0);
            (r.status(), m.id, playbook::went_on(e.conn(), m.id), e.cues_of(m.id).unwrap())
        };
        for bad in ["Playbook: ship beta, ask Ann", "We ship on Fridays", "Playbook: x\nWhen: ship\n1. `a b`"]
        {
            let (status, live, ..) = change(id, bad.into()).await;
            assert_eq!((status, live), (StatusCode::BAD_REQUEST, id), "{bad}");
        }
        let (status, id, left, cues) = change(id, text.replace("the beta", "the beta build")).await;
        assert_eq!((status, left.len(), cues.len()), (StatusCode::OK, 2, 1));
        let (_, _, left, _) = change(id, format!("{text}\n3. `relctl publish X`")).await;
        assert_eq!(left, ["relctl tag 2"]);
    }
}
