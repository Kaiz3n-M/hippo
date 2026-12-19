mod bench;
mod embed;
mod engine;
mod mcp;
mod rerank;
mod text;

use anyhow::Result;
use clap::{Parser, Subcommand};
use embed::{DEFAULT_MODEL, Embedder, Model2Vec};
use engine::Engine;
use rerank::{DEFAULT_RERANKER, Reranker};
use rmcp::ServiceExt;
use std::path::PathBuf;
use std::sync::Arc;

/// Local long-term memory for AI agents, served over MCP. CPU only, no LLM calls.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// SQLite file holding the memories.
    #[arg(long, env = "HIPPO_DB", global = true)]
    db: Option<PathBuf>,
    /// Model2Vec model: Hugging Face repo id or local folder.
    #[arg(long, env = "HIPPO_MODEL", default_value = DEFAULT_MODEL, global = true)]
    model: String,
    /// Keywords only: skip the embedding model (no download, less recall).
    #[arg(long, env = "HIPPO_NO_MODEL", global = true, value_parser = clap::builder::BoolishValueParser::new())]
    no_model: bool,
    /// Cross-encoder reranker: Hugging Face repo id or local folder.
    #[arg(long, env = "HIPPO_RERANKER", default_value = DEFAULT_RERANKER, global = true)]
    reranker: String,
    /// Skip the reranker: faster recall, weaker abstention.
    #[arg(long, env = "HIPPO_NO_RERANK", global = true, value_parser = clap::builder::BoolishValueParser::new())]
    no_rerank: bool,
    /// Override the abstention threshold of the active scorer (see README:
    /// lower answers more, higher stays silent more).
    #[arg(long, env = "HIPPO_THRESHOLD", global = true, allow_negative_numbers = true)]
    threshold: Option<f32>,
    /// Project namespace. "auto" (default) uses the name of the enclosing git
    /// repository, or "default" outside one. Recall also searches "global".
    #[arg(long, short, env = "HIPPO_NAMESPACE", default_value = "auto", global = true)]
    namespace: String,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Run the MCP server on stdio.
    Serve,
    /// Store a memory.
    Remember {
        text: String,
        #[arg(long)]
        key: Option<String>,
        /// Store in the global scope (facts about you that hold in every project).
        #[arg(long)]
        global: bool,
        #[arg(long)]
        replaces: Option<i64>,
    },
    /// Search memories.
    Recall {
        query: String,
        #[arg(short, default_value_t = 5)]
        k: usize,
        /// Show scores.
        #[arg(long)]
        scores: bool,
        /// Show the top candidates and their score parts, ignoring the threshold.
        #[arg(long)]
        explain: bool,
    },
    /// Delete a memory by id.
    Forget { id: i64 },
    /// List recent memories.
    List {
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Counts per namespace.
    Stats,
    /// Evaluate retrieval on a labelled dataset (see eval/).
    Bench {
        #[arg(default_value = "eval/dataset.json")]
        dataset: String,
        /// Tune parameters on the dev half, report on the held-out half.
        #[arg(long)]
        sweep: bool,
        /// List the queries hippo gets wrong, with what it saw.
        #[arg(long)]
        failures: bool,
    },
}

fn load_embedder(cli: &Cli) -> Option<Arc<dyn Embedder>> {
    if cli.no_model {
        return None;
    }
    match Model2Vec::load(&cli.model, &home().join("models")) {
        Ok(m) => Some(Arc::new(m)),
        Err(e) => {
            let msg = format!("{e:#}");
            let msg: String = msg.chars().take(300).collect();
            eprintln!("hippo: {msg}\nhippo: falling back to keyword-only recall");
            None
        }
    }
}

fn load_reranker(cli: &Cli) -> Option<Arc<Reranker>> {
    if cli.no_model || cli.no_rerank {
        return None;
    }
    match Reranker::load(&cli.reranker, &home().join("models")) {
        Ok(r) => Some(Arc::new(r)),
        Err(e) => {
            let msg: String = format!("{e:#}").chars().take(300).collect();
            eprintln!("hippo: {msg}\nhippo: continuing without the reranker");
            None
        }
    }
}

/// The project namespace: explicit, or the enclosing git repository's name.
fn resolve_namespace(n: &str) -> String {
    if n != "auto" {
        return n.to_string();
    }
    let cwd = std::env::current_dir().unwrap_or_default();
    cwd.ancestors()
        .find(|d| d.join(".git").exists())
        .and_then(|d| d.file_name())
        .map(|f| f.to_string_lossy().to_lowercase())
        .unwrap_or_else(|| "default".to_string())
}

/// ~/.hippo, or $HIPPO_HOME.
fn home() -> PathBuf {
    std::env::var_os("HIPPO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".hippo"))
}

fn db_path(cli: &Cli) -> PathBuf {
    cli.db.clone().unwrap_or_else(|| home().join("memory.db"))
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    // A first `serve` must not download models before answering the MCP
    // handshake: clients give up on slow servers. Start on keyword search
    // and switch to the models once they are on disk.
    let cache = home().join("models");
    let defer = matches!(cli.cmd, Cmd::Serve)
        && !cli.no_model
        && !(embed::is_available(&cli.model, &cache)
            && (cli.no_rerank || embed::is_available(&cli.reranker, &cache)));
    let (embedder, reranker) = if defer { (None, None) } else { (load_embedder(&cli), load_reranker(&cli)) };
    if let Cmd::Bench { dataset, sweep, failures } = &cli.cmd {
        let engine = Engine::in_memory(embedder)?.with_reranker(reranker).with_threshold(cli.threshold);
        return bench::run(dataset, engine, *sweep, *failures);
    }
    let mut engine =
        Engine::open(&db_path(&cli), embedder)?.with_reranker(reranker).with_threshold(cli.threshold);
    let ns = resolve_namespace(&cli.namespace);
    let scope: Vec<&str> = if ns == mcp::GLOBAL { vec![mcp::GLOBAL] } else { vec![ns.as_str(), mcp::GLOBAL] };
    match cli.cmd {
        Cmd::Serve => {
            let hippo = mcp::Hippo::new(engine, ns);
            if defer {
                let shared = hippo.engine();
                std::thread::spawn(move || {
                    let (e, r) = (load_embedder(&cli), load_reranker(&cli));
                    if let Ok(mut engine) = shared.lock() {
                        engine.set_models(e, r);
                        eprintln!("hippo: models ready");
                    }
                });
            }
            let service = hippo.serve(rmcp::transport::stdio()).await?;
            service.waiting().await?;
        }
        Cmd::Remember { text, key, global, replaces } => {
            let target = if global { mcp::GLOBAL } else { ns.as_str() };
            let o = engine.remember(target, &text, key.as_deref(), &[], replaces)?;
            match o.duplicate_of {
                Some(d) => println!("already known as #{d}"),
                None => println!(
                    "saved #{} {}",
                    o.id,
                    if o.superseded.is_empty() {
                        String::new()
                    } else {
                        format!("(replaced {:?})", o.superseded)
                    }
                ),
            }
            for (id, t, s) in o.similar {
                println!("similar #{id} ({s:.2}): {t}");
            }
        }
        Cmd::Recall { query, k, scores, explain } => {
            if explain {
                let mut c = engine.candidates(&scope, &query)?;
                let p = engine.params;
                let sc = engine.scorer();
                c.sort_by(|a, b| engine::score_as(&p, sc, b).total_cmp(&engine::score_as(&p, sc, a)));
                println!("scorer {sc:?}, threshold {:.2}", engine.threshold());
                let mems = engine.list(&ns, usize::MAX, None)?;
                for x in c.iter().take(k) {
                    let text =
                        mems.iter().find(|m| m.id == x.id).map(|m| m.text.as_str()).unwrap_or_default();
                    let rr = x.rr.map(|r| format!(" rr {r:.2}")).unwrap_or_default();
                    println!(
                        "{:.3}  cos {:.2} soft {:.2} weak {:.2} cov {:.2}{rr}  #{} {text}",
                        engine::score_as(&p, sc, x),
                        x.cos,
                        x.soft,
                        x.weakest,
                        x.cov,
                        x.id
                    );
                }
                return Ok(());
            }
            let hits = engine.recall(&scope, &query, k)?;
            if hits.is_empty() {
                println!("no memory");
            }
            for h in hits {
                if scores {
                    println!("{:.3}  {}", h.score, mcp::line(&h.memory));
                } else {
                    println!("{}", mcp::line(&h.memory));
                }
            }
        }
        Cmd::Forget { id } => println!("{}", if engine.forget(id)? { "forgot" } else { "not found" }),
        Cmd::List { limit } => {
            for m in engine.list(&ns, limit, None)? {
                println!("{}", mcp::line(&m));
            }
        }
        Cmd::Stats => {
            println!(
                "db: {}\nembeddings: {}\nreranker: {}",
                db_path(&cli).display(),
                engine.model_id().unwrap_or("none"),
                engine.reranker_id().unwrap_or("none")
            );
            for (n, live, old) in engine.stats()? {
                println!("{n}: {live} live, {old} superseded");
            }
        }
        Cmd::Bench { .. } => unreachable!(),
    }
    Ok(())
}
