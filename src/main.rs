// First: its macros stand in for the standard ones in every module after it.
#[macro_use]
mod visible;

mod about;
mod asked;
mod behind;
mod bench;
mod brief;
mod busy;
mod capture;
mod change;
mod cli;
mod coming;
mod confirmed;
#[cfg(test)]
mod contention;
mod correct;
mod cues;
mod day;
mod demo;
mod dialog;
mod embed;
mod engine;
mod everywhere;
mod fields;
mod first;
mod general;
mod glossary;
mod goon;
mod guard;
mod heard;
mod history;
mod hook;
mod http;
mod import;
mod inject;
mod json;
mod jsonc;
mod lang;
mod last;
mod limits;
mod links;
mod lint;
mod look;
mod many;
mod markdown;
mod mcp;
mod me;
mod model;
mod named;
mod namesake;
mod never;
mod newer;
mod notes;
mod off_record;
mod onboard;
mod origin;
mod outdated;
mod owner;
mod pairs;
mod past;
mod paths;
mod pause;
mod playbook;
mod playbook_eval;
mod plugin;
mod private;
mod process;
mod project;
mod reach;
mod rerank;
mod reread;
mod review;
mod routine;
mod rules;
mod scan;
mod scrub;
mod secrets;
mod sentence;
mod session;
mod setup;
mod shell;
mod show;
mod since;
mod slip;
mod snapshot;
mod stack;
mod stale;
mod team;
mod text;
mod tidy;
mod transcripts;
mod transfer;
mod ui;
mod values;
mod versions;
mod waiting;
mod when;
mod whole;
mod wide;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use embed::{DEFAULT_MODEL, Embedder, Model2Vec};
use engine::Engine;
use rerank::{DEFAULT_RERANKER, Reranker};
use rmcp::ServiceExt;
use sentence::{DEFAULT_ENCODER, Place};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Local long-term memory for AI agents, served over MCP. CPU only, no LLM calls.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// SQLite file holding the memories.
    #[arg(long, env = "HIPPO_DB", global = true)]
    db: Option<PathBuf>,
    /// Model2Vec model: Hugging Face repo id or local folder.
    #[arg(hide_short_help = true, long, env = "HIPPO_MODEL", default_value = DEFAULT_MODEL, global = true)]
    model: String,
    /// Keywords only: skip the embedding model (no download, less recall).
    #[arg(hide_short_help = true, long, env = "HIPPO_NO_MODEL", global = true, value_parser = clap::builder::BoolishValueParser::new())]
    no_model: bool,
    /// Cross-encoder reranker: Hugging Face repo id or local folder.
    #[arg(hide_short_help = true, long, env = "HIPPO_RERANKER", default_value = DEFAULT_RERANKER, global = true)]
    reranker: String,
    /// Skip the reranker: faster recall, weaker abstention.
    #[arg(hide_short_help = true, long, env = "HIPPO_NO_RERANK", global = true, value_parser = clap::builder::BoolishValueParser::new())]
    no_rerank: bool,
    /// Sentence encoder that orders the closest memories `recall` adds after
    /// what matches: Hugging Face repo id or local folder.
    #[arg(hide_short_help = true, long, env = "HIPPO_ENCODER", default_value = DEFAULT_ENCODER, global = true)]
    encoder: String,
    /// Skip the sentence encoder (no download, no vectors of it stored): the
    /// closest memories come in the reranker's order.
    #[arg(hide_short_help = true, long, env = "HIPPO_NO_ENCODER", global = true, value_parser = clap::builder::BoolishValueParser::new())]
    no_encoder: bool,
    /// Override the abstention threshold of the active scorer (see README:
    /// lower answers more, higher stays silent more).
    #[arg(
        hide_short_help = true,
        long,
        env = "HIPPO_THRESHOLD",
        global = true,
        allow_negative_numbers = true
    )]
    threshold: Option<f32>,
    /// How many first-stage candidates the reranker scores (default: 20; 10 is faster and slightly less accurate).
    #[arg(hide_short_help = true, long, env = "HIPPO_RERANK_TOP", global = true)]
    rerank_top: Option<usize>,
    /// Don't add developer-tool hints ("pnpm" -> package manager) to what is indexed.
    #[arg(hide_short_help = true, long, env = "HIPPO_NO_GLOSSARY", value_parser = clap::builder::BoolishValueParser::new(), global = true)]
    no_glossary: bool,
    /// Stay silent when a name in the question ("Copilot") appears in no
    /// candidate memory. Off by default: a little more silence, a little less recall.
    #[arg(hide_short_help = true, long, env = "HIPPO_NAME_CHECK", value_parser = clap::builder::BoolishValueParser::new(), global = true)]
    name_check: bool,
    /// Don't stay silent when a question asks for an attribute ("who is
    /// Miso's vet?") that the best match neither names nor holds a value of.
    #[arg(hide_short_help = true, long, env = "HIPPO_NO_ATTRIBUTE_CHECK", value_parser = clap::builder::BoolishValueParser::new(), global = true)]
    no_attribute_check: bool,
    /// Don't stay silent when the best match holds what a question asks for,
    /// but for another qualifier ("payments service" for "search service").
    #[arg(hide_short_help = true, long, env = "HIPPO_NO_QUALIFIER_CHECK", value_parser = clap::builder::BoolishValueParser::new(), global = true)]
    no_qualifier_check: bool,
    /// `recall` answers an agent only with what passes the threshold, else
    /// "no memory", instead of adding the closest memories.
    #[arg(hide_short_help = true, long, env = "HIPPO_STRICT", value_parser = clap::builder::BoolishValueParser::new(), global = true)]
    strict: bool,
    /// Stop a command or an edit that a memory's `avoid` describes, once per
    /// session, and ask about mistakes when the agent stops (Claude Code).
    #[arg(
        hide_short_help = true,
        long,
        env = "HIPPO_STOP_MISTAKES",
        value_name = "BOOL",
        num_args = 0..=1,
        require_equals = true,
        default_value_t = guard::ON_BY_DEFAULT,
        default_missing_value = "true",
        value_parser = clap::builder::BoolishValueParser::new(),
        action = clap::ArgAction::Set,
        global = true
    )]
    stop_mistakes: bool,
    /// Tell a stored note that bears on what the agent just ran or edited, or
    /// on an error it got, while it works (Claude Code).
    #[arg(
        hide_short_help = true,
        long,
        env = "HIPPO_SECOND_LOOK",
        value_name = "BOOL",
        num_args = 0..=1,
        require_equals = true,
        default_value_t = true,
        default_missing_value = "true",
        value_parser = clap::builder::BoolishValueParser::new(),
        action = clap::ArgAction::Set,
        global = true
    )]
    second_look: bool,
    /// Ask the running server which notes a message brings in: it finds them by
    /// what they say and by their conversation too (Claude Code; off by default).
    /// `hippo-mem setup claude-code --first-note` sets it up; see docs/configuration.md#first-note.
    #[arg(
        hide_short_help = true,
        long,
        env = "HIPPO_FIRST_NOTE",
        value_name = "BOOL",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
        value_parser = clap::builder::BoolishValueParser::new(),
        action = clap::ArgAction::Set,
        global = true
    )]
    first_note: Option<bool>,
    /// `recall` for more than ten notes: use the question's other wordings too, and
    /// bring more of the conversation most of the notes are from (off by default).
    #[arg(
        hide_short_help = true,
        long,
        global = true,
        env = "HIPPO_WIDE_RECALL",
        value_name = "on|off",
        default_value = "off",
        value_parser = wide::Setting::or_off
    )]
    wide_recall: wide::Setting,
    /// Do not have the agent look back, every few prompts, for facts it did not save.
    #[arg(hide_short_help = true, long, global = true, env = "HIPPO_NO_LOOK_BACK", value_parser = clap::builder::BoolishValueParser::new())]
    no_look_back: bool,
    /// Claude Code: give the agent all notes of the project at the session start
    /// while they fit this many tokens (0: off). `hippo-mem setup claude-code`
    /// sets up 4000, or the number given here; see docs/configuration.md#all-notes.
    #[arg(hide_short_help = true, long, global = true, env = "HIPPO_ALL_NOTES", value_name = "TOKENS")]
    all_notes: Option<usize>,
    /// Claude Code: where a project's notes do not fit `--all-notes`, but twice as much would
    /// hold them, start with the newest conversations instead of the brief. Off by default.
    /// `hippo-mem setup claude-code --newest-notes` sets it up; see docs/configuration.md#newest-notes.
    #[arg(
        hide_short_help = true,
        long,
        env = "HIPPO_NEWEST_NOTES",
        value_name = "BOOL",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
        value_parser = clap::builder::BoolishValueParser::new(),
        action = clap::ArgAction::Set,
        global = true
    )]
    newest_notes: Option<bool>,
    /// Project namespace. "auto" (default) is the enclosing git repository
    /// (see `hippo-mem project`), or "default" outside one. Recall also searches
    /// "global".
    #[arg(long, short, env = "HIPPO_NAMESPACE", default_value = "auto", global = true, value_parser = not_blank)]
    namespace: String,
    /// Model mode (opt-in; CPU by default): see docs/configuration.md#model-mode.
    #[command(flatten)]
    llm: model::Args,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum OnOff {
    On,
    Off,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum ExportAs {
    Jsonl,
    Markdown,
    Skills,
}

/// Whether our server starts with these arguments.
fn serves(args: &[&str]) -> bool {
    let all = std::iter::once("hippo-mem").chain(args.iter().copied());
    Cli::try_parse_from(all).is_ok_and(|c| matches!(c.cmd, Cmd::Serve { .. }))
}

#[derive(Subcommand)]
enum Cmd {
    /// See what hippo does, on a throwaway store: nothing of yours is read.
    Demo,
    /// Run the MCP server: on stdio, or over HTTP with --http.
    Serve {
        /// Serve MCP over streamable HTTP at this address (e.g. 127.0.0.1:7878)
        /// instead of stdio. Other than loopback requires a token.
        #[arg(long, value_name = "ADDR")]
        http: Option<std::net::SocketAddr>,
        /// Bearer token HTTP clients must send.
        #[arg(long, env = "HIPPO_TOKEN", hide_env_values = true)]
        token: Option<String>,
    },
    /// Store a memory.
    Remember {
        /// The fact, best in quotes. Without them the words are joined, and
        /// options go before the first one.
        #[arg(required = true)]
        text: Vec<String>,
        #[arg(long)]
        key: Option<String>,
        /// Store in the global scope (facts about you that hold in every project).
        #[arg(long)]
        global: bool,
        #[arg(long)]
        replaces: Option<i64>,
        /// Also share it with the team through the repository's
        /// .hippo/memories.jsonl (see `hippo-mem team`).
        #[arg(long, conflicts_with = "global")]
        share: bool,
        /// Stop recalling it after a while: a duration (30m, 12h, 7d, 2w) or
        /// a date (2026-12-31). Default: never.
        #[arg(long, value_name = "WHEN", conflicts_with = "share")]
        expires: Option<String>,
        /// Another way you may ask for it later ("what car do I own?"), up to
        /// four times. Only used to find the memory, never shown as its text.
        #[arg(long = "cue", value_name = "WORDS")]
        cues: Vec<String>,
        /// Tie it to files of this project, such as "src/api/**": it is also
        /// offered when the agent edits one. May be repeated.
        #[arg(long = "path", value_name = "GLOB", conflicts_with = "global")]
        paths: Vec<String>,
        /// One JSON object instead of text (docs/cli.md).
        #[arg(long)]
        json: bool,
    },
    /// What the latest session in this project got from hippo, when and how;
    /// with a rule or a memory's number, whether it was shown, or why not.
    Last {
        /// A memory's number ("#12"), or the rule the agent went against in
        /// your words ("use pnpm"): the five closest memories, of which you
        /// pick the one you mean.
        rule: Option<String>,
        #[arg(long, hide = true)]
        scores: bool,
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
        /// Search every project's memories and yours, each with its project.
        #[arg(long, conflicts_with = "explain")]
        all_projects: bool,
        /// Search what hippo-mem held as true at the end of this day (2026-03-01):
        /// when it learnt things, not when they became true.
        #[arg(long, value_name = "DAY", conflicts_with = "explain")]
        as_of: Option<String>,
        /// One JSON object instead of text (docs/cli.md).
        #[arg(long, conflicts_with_all = ["explain", "scores"])]
        json: bool,
    },
    /// Words and phrases hippo-mem must not store: add one, list them, or
    /// --remove one. Matches whole words, not meanings.
    ///
    /// `never add <word>`, `never remove <word>` and `never list` do what they say. A
    /// phrase that begins like that goes in quotes, such a word alone after `--`.
    Never {
        term: Vec<String>,
        #[arg(long, requires = "term")]
        remove: bool,
        // What the command does anyway. Unknown, clap would say to put `--` before it,
        // and the word itself would be on the list.
        #[arg(long, hide = true, requires = "term", conflicts_with = "remove")]
        add: bool,
        #[arg(long, hide = true, conflicts_with_all = ["term", "remove", "add"])]
        list: bool,
        /// For every project, not just this one.
        #[arg(long)]
        global: bool,
    },
    /// Store nothing in this project until `hippo-mem resume`. Recall goes on.
    ///
    /// For one session only, type `hippo-mem pause` as a message of its own in
    /// it (agents with hippo's hooks). What was said before stays stored:
    /// `hippo-mem list`, `hippo-mem forget <id>`.
    Pause,
    /// Store again in this project, and in its sessions that were paused.
    Resume,
    /// Delete memories by id or key, or list those that may be about a subject and
    /// choose which go.
    Forget {
        #[arg(value_name = "ID|KEY", required_unless_present = "about", conflicts_with = "about")]
        ids: Vec<String>,
        /// List what may be about this subject; more names of it can be given.
        /// In a terminal you then choose, and nothing goes before you confirm.
        #[arg(long, value_name = "NAME", num_args = 1..)]
        about: Vec<String>,
        /// With --about, show this many, closest first, instead of a selection.
        #[arg(long, requires = "about")]
        limit: Option<usize>,
        /// Delete the older values behind it too, without asking.
        #[arg(long, conflicts_with_all = ["about", "restore"])]
        with_older: bool,
        /// Delete only this one: the value before it holds again.
        #[arg(long, conflicts_with = "about")]
        restore: bool,
    },
    /// The rules every session here starts with: go through what may be one
    /// and confirm yours.
    Rules {
        /// Mark these memories as rules (their numbers, with commas between).
        #[arg(long, value_delimiter = ',', value_name = "IDS")]
        add: Vec<i64>,
        /// Take these for rules no longer, confirmed or not. They stay stored.
        #[arg(long, value_delimiter = ',', value_name = "IDS")]
        remove: Vec<i64>,
        /// Show the other memories too, to find rules that are missing.
        #[arg(long)]
        all: bool,
        /// For an agent: every note not reviewed yet (with --all, every note),
        /// page by page, and how to say which are rules.
        #[arg(long, value_name = "PAGE", num_args = 0..=1, default_missing_value = "1")]
        review: Option<usize>,
        /// What an agent found with --review: these read like rules (3 8-11 40).
        #[arg(long, num_args = 0.., value_delimiter = ',', value_name = "NUMBERS")]
        suggest: Option<Vec<String>>,
        /// Its last step: the pairs that cannot both hold (8:40, the older first), or none.
        #[arg(long, num_args = 0.., value_delimiter = ',', value_name = "OLDER:NEWER")]
        outdated: Vec<String>,
        /// Whether a session's start says how many notes may be rules.
        #[arg(long, value_enum, value_name = "ON|OFF")]
        hint: Option<OnOff>,
    },
    /// List recent memories.
    List {
        #[arg(long, default_value_t = 20)]
        limit: usize,
        /// List what hippo-mem held as true at the end of this day (2026-03-01).
        #[arg(long, value_name = "DAY")]
        as_of: Option<String>,
        /// One JSON object instead of text (docs/cli.md).
        #[arg(long)]
        json: bool,
    },
    /// One memory with everything known about it.
    Show {
        id: String,
        /// One JSON object instead of text (docs/cli.md).
        #[arg(long)]
        json: bool,
    },
    /// What hippo knows about you, in groups: the memories that every project
    /// gets.
    Me {
        /// One JSON object instead of text (docs/cli.md).
        #[arg(long)]
        json: bool,
    },
    /// Look at what your agent saves before it is stored (off by default).
    /// Without a word: what waits for your yes.
    Review {
        #[command(subcommand)]
        cmd: Option<ReviewCmd>,
        /// One JSON object instead of text (docs/cli.md).
        #[arg(long)]
        json: bool,
    },
    /// The values a fact had, oldest first: by memory number, key or words.
    History {
        #[arg(required = true)]
        what: Vec<String>,
        /// One JSON object instead of text (docs/cli.md).
        #[arg(long)]
        json: bool,
    },
    /// Find near-duplicate and outdated memories and propose merging them
    /// (a dry run unless --apply).
    Tidy {
        /// Merge notes with the same text (but for white space at the very end; in a
        /// single line with no backtick, tab or leading space also for runs of spaces
        /// and one final full stop), reversible with --undo, and delete what has
        /// expired. In a terminal, then ask about each proposal.
        #[arg(long, conflicts_with = "undo")]
        apply: bool,
        /// Merge these proposals, by the numbers of the notes to replace.
        #[arg(long, value_delimiter = ',', value_name = "ID", conflicts_with_all = ["apply", "undo"])]
        merge: Vec<i64>,
        /// List what tidy has merged away, and into what.
        #[arg(long, conflicts_with_all = ["apply", "undo", "merge"])]
        merged: bool,
        /// Every namespace, not just this project and global.
        #[arg(long)]
        all: bool,
        /// Bring back every memory a tidy merged away.
        #[arg(long)]
        undo: bool,
    },
    /// Report what tidy proposes on eval datasets and labelled pairs.
    #[command(hide = true)]
    TidyEval { files: Vec<PathBuf> },
    /// Share project memories with your team through a file in the
    /// repository (.hippo/memories.jsonl) that git carries.
    Team {
        #[command(subcommand)]
        cmd: TeamCmd,
    },
    /// Search past Claude Code sessions word for word, on this computer.
    ///
    /// Without a command, lists this project's sessions. Nothing is read or
    /// indexed until you run this.
    Sessions {
        #[command(subcommand)]
        cmd: Option<SessionsCmd>,
        /// Every project's sessions, not only this one's.
        #[arg(long, global = true)]
        all: bool,
        /// For scripts.
        #[arg(long, global = true)]
        json: bool,
        /// List this many sessions.
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Counts per namespace, and model calls made in model mode.
    Stats {
        /// One JSON object instead of text (docs/cli.md).
        #[arg(long)]
        json: bool,
    },
    /// Have a model of your choice read each Claude Code session when it is
    /// over, and save the lasting facts from it. Off by default.
    Capture {
        #[command(subcommand)]
        cmd: CaptureCmd,
    },
    /// Model mode: save the atomic facts long memories hold as separate,
    /// keyed memories (the Stop hook runs this in the background).
    Consolidate {
        /// Most memories to read in this run.
        #[arg(long, default_value_t = 200)]
        limit: usize,
        /// Only memories at least this long.
        #[arg(long, default_value_t = model::consolidate::MIN_CHARS)]
        min_chars: usize,
        /// Every namespace, not just this project and global.
        #[arg(long)]
        all: bool,
        /// Print nothing (for the background run).
        #[arg(long)]
        quiet: bool,
        /// The run that the Stop hook starts.
        #[arg(long, hide = true)]
        background: bool,
        /// Only the memory ids in this file, one per line (benchmark aid).
        #[arg(long, hide = true)]
        ids: Option<PathBuf>,
        /// Model calls in flight at once, across namespaces.
        #[arg(long, hide = true, default_value_t = 1)]
        jobs: usize,
    },
    /// Find stored memories that hold a secret or read as instructions to
    /// the agent, in every namespace (secrets are masked with --apply), and
    /// read this project's manifests into stack facts (see HIPPO_NO_MANIFEST).
    Scan {
        /// Replace each secret value with [redacted], in place, history included.
        #[arg(long)]
        apply: bool,
    },
    /// Category questions about small repositories, with and without facts
    /// from their manifests (eval/manifests).
    #[command(hide = true)]
    StackEval {
        #[arg(default_value = "eval/manifests")]
        dir: PathBuf,
        /// The questions file in that folder.
        #[arg(long, default_value = "questions.json")]
        questions: String,
        /// Print every fact and every miss.
        #[arg(long)]
        failures: bool,
        /// Let facts answer every question (measures the rule in stack::asks).
        #[arg(long)]
        no_gate: bool,
    },
    /// Which requests bring back which playbook (eval/playbooks).
    #[command(hide = true)]
    PlaybookEval {
        #[arg(default_value = "eval/playbooks/dev.json")]
        file: PathBuf,
        /// The file holds sessions (taught-*.json).
        #[arg(long)]
        sessions: bool,
        /// The file holds playbooks and later notes (conflicts-*.json).
        #[arg(long)]
        conflicts: bool,
        /// Print every miss.
        #[arg(long)]
        failures: bool,
        /// Print the best score of every question, below the threshold too.
        #[arg(long)]
        scores: bool,
    },
    /// Check the install: database, models, project detection, agent setup.
    Doctor {
        /// One JSON object instead of text (docs/cli.md).
        #[arg(long)]
        json: bool,
    },
    /// Check CLAUDE.md, AGENTS.md and rules of this project, where they are:
    /// committed lines that name a file or folder, or a script (npm, make,
    /// just), that has gone since the line was written; and a MEMORY.md longer
    /// than Claude Code loads. Finds some of them. Reads only; changes nothing.
    Lint {
        /// For CI and commit hooks: exit with 1 if there are lines to look at,
        /// with 2 if lines could not be checked (a shallow clone, no git) or
        /// the command failed, with 0 otherwise.
        #[arg(long)]
        check: bool,
        /// One JSON object instead of text (docs/cli.md).
        #[arg(long)]
        json: bool,
    },
    /// Which project this folder belongs to, by what name, and what else has
    /// that name.
    Project {
        #[command(subcommand)]
        cmd: Option<ProjectCmd>,
    },
    /// Browse, search, edit and delete memories in a local web page.
    Ui {
        #[arg(long, default_value_t = 7879)]
        port: u16,
        /// Open it in the default browser.
        #[arg(long)]
        open: bool,
    },
    /// Write memories as JSON Lines to stdout (every namespace by default),
    /// as Markdown, or playbooks as skills.
    Export {
        /// Only this namespace.
        #[arg(long)]
        only: Option<String>,
        #[arg(long, value_enum, default_value = "jsonl")]
        format: ExportAs,
        /// Write files in this folder: one per project (markdown), or
        /// <name>/SKILL.md per playbook (skills).
        #[arg(long, value_name = "DIR", required_if_eq("format", "skills"))]
        to: Option<PathBuf>,
        /// Also where each memory came from: the session, and the words it
        /// rests on. Your own words are then in the file.
        #[arg(long)]
        with_sources: bool,
    },
    /// Save notes you already have as memories.
    ///
    /// Reads Markdown (CLAUDE.md, AGENTS.md, Cursor and Copilot rules, Claude
    /// Code's memory folder, any .md file), the databases of
    /// mcp-memory-service and claude-mem, JSON exports of those and of mem0,
    /// the reference MCP memory server's memory.jsonl, and `hippo-mem export`.
    /// The files are only read. Importing again adds what is new, and what
    /// changed in a Markdown file takes the place of what it said before.
    ///
    /// Without a path: finds what agents keep for this project and for you,
    /// shows what would be saved, and saves it with --yes.
    Import {
        /// Files or folders, or - for JSON on stdin.
        paths: Vec<PathBuf>,
        /// Put everything in this namespace (default: a project's files in
        /// that project, your own in global; stores shared by all projects,
        /// and knowledge graphs, in global; an export as exported).
        #[arg(long)]
        into: Option<String>,
        /// Show what would be saved, and save nothing.
        #[arg(long)]
        dry_run: bool,
        /// Save what was found when no path is given.
        #[arg(long, conflicts_with = "dry_run")]
        yes: bool,
        /// List every memory a dry run would save, not the first 40 of each source.
        #[arg(long)]
        full: bool,
        /// Also save what an earlier import saved and is gone since.
        #[arg(long)]
        again: bool,
        /// Remove for good what the files it was imported from no longer say
        /// (without this it is listed, and a person at a terminal is asked).
        #[arg(long)]
        prune: bool,
        /// From claude-mem, take every observation, not only decisions and discoveries.
        /// In a folder, read every Markdown file, also at the root of a code repository.
        #[arg(long)]
        all: bool,
    },
    /// Run as an agent hook (reads the hook's JSON on stdin).
    Hook {
        #[arg(value_enum)]
        event: HookEvent,
        /// What the agent expects on stdout.
        #[arg(long, value_enum, default_value = "claude")]
        format: hook::Format,
        /// Session start: which part of the notes to print (`--all-notes`).
        #[arg(long, hide = true)]
        part: Option<usize>,
    },
    /// Print what automatic capture would keep from each JSON-string line on
    /// stdin; with --signals, also what would count toward a save nudge.
    #[command(hide = true)]
    Extract {
        #[arg(long)]
        signals: bool,
    },
    /// Time loading this namespace's index and recalling each query in a
    /// file (one per line), against the real database.
    #[command(hide = true)]
    ScaleBench { queries: PathBuf },
    /// Connect hippo to an agent: register the MCP server, hooks and models.
    /// Without an agent: find those on this computer and ask once.
    Setup {
        #[arg(value_enum)]
        agent: Option<Agent>,
        /// Without an agent: go ahead without asking.
        #[arg(long)]
        yes: bool,
        /// Show what would change without changing anything.
        #[arg(long)]
        dry_run: bool,
        /// Register the MCP server only, without the automatic hooks.
        #[arg(long)]
        no_hooks: bool,
        /// Undo a previous setup.
        #[arg(long, requires = "agent")]
        remove: bool,
    },
    /// Take hippo out of every agent it was set up in. Your memories stay.
    Uninstall {
        /// Delete the memories and models too, after you type yes.
        #[arg(long, conflicts_with = "dry_run")]
        data: bool,
        /// Show what would change without changing anything.
        #[arg(long)]
        dry_run: bool,
    },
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
        /// Do not read time in questions, to measure what it adds.
        #[arg(long, hide = true)]
        no_time: bool,
        /// Write what recall returns for each query (JSON lines, for eval/qa) and stop.
        #[arg(long, value_name = "FILE")]
        dump: Option<String>,
    },
}

#[derive(Subcommand)]
enum ProjectCmd {
    /// Keep this repository's memories under another name from now on: a new
    /// one, or another project's, to share one memory with it.
    Use { name: String },
    /// Make memories saved under another name this project's.
    Move {
        /// Their ids.
        #[arg(required_unless_present = "from")]
        ids: Vec<i64>,
        /// All those shown here that were saved under this name.
        #[arg(long, value_name = "NAME", conflicts_with = "ids")]
        from: Option<String>,
    },
}

#[derive(Subcommand)]
enum TeamCmd {
    /// Start sharing in this repository: creates .hippo/memories.jsonl and
    /// imports what teammates already shared.
    Init {
        /// Share every memory of this project, now and later, not only the
        /// ones you mark (shows them first; confirm with --yes).
        #[arg(long)]
        all: bool,
        /// Confirm sharing what --all lists.
        #[arg(long)]
        yes: bool,
    },
    /// Share project memories by id.
    Share {
        #[arg(required = true)]
        ids: Vec<i64>,
    },
    /// Remove memories from the team file; your copy stays, as yours only.
    Unshare {
        #[arg(required = true)]
        ids: Vec<i64>,
    },
    /// Write what changed here to the team file, and read what teammates
    /// added, replaced or forgot (hooks and the MCP server also do this).
    Sync,
    /// What this repository shares.
    Status,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum HookEvent {
    /// SessionStart: a short brief of what hippo knows.
    SessionStart,
    /// UserPromptSubmit: keep what the user states, recall what applies.
    Prompt,
    /// Stop: once in a session that taught something and saved nothing,
    /// ask the agent to save what is durable.
    Stop,
    /// PreToolUse: stop a call that looks like a mistake a memory is about,
    /// once per session.
    PreTool,
    /// PostToolUse: after a question dialog, ask the agent to save what the
    /// user decided there for good.
    PostTool,
    /// PreCompact: have the summary keep facts not yet saved.
    PreCompact,
    /// SessionEnd, with `hippo-mem capture` on: have the session read.
    SessionEnd,
}

#[derive(Subcommand)]
enum ReviewCmd {
    /// What your agent or `capture` saves by itself waits for your yes. What
    /// you state yourself is saved at once.
    On,
    /// Everything is saved at once again. What waits goes on waiting.
    Off,
    /// Save what waits: its numbers (w3), or all.
    Accept {
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// Delete what waits, for good: its numbers (w3), or all.
    Drop {
        #[arg(required = true)]
        ids: Vec<String>,
    },
}

#[derive(Subcommand)]
enum SessionsCmd {
    /// The exchanges that fit these words best.
    Search {
        #[arg(required = true)]
        words: Vec<String>,
        /// How many to show.
        #[arg(short, default_value_t = 5)]
        k: usize,
    },
    /// Print one session, by the start of its id.
    Show { id: String },
    /// Delete the index. The transcripts stay.
    Forget,
    /// Never read this project's sessions, and take them out of the index.
    Ignore,
    /// Read this project's sessions again.
    Unignore,
}

#[derive(Subcommand)]
enum CaptureCmd {
    /// Turn it on, with your own Claude plan (`claude -p`, Haiku) unless
    /// --llm-provider and --llm-model say otherwise. Says what leaves this
    /// machine and what it costs.
    On,
    /// Turn it off. What was saved stays.
    Off,
    /// Whether it is on, and what the latest readings saved.
    Status,
    /// Take back what a reading saved, and bring back what that replaced.
    Undo {
        /// Its number in `hippo-mem capture status` (default: the latest).
        reading: Option<i64>,
    },
    /// Read the sessions you had before too: this project's last 30, the oldest
    /// first. Says first how many, what is sent and what it costs, and asks.
    Past {
        /// Only sessions from this day on (2026-03-01).
        #[arg(long, value_name = "DAY")]
        since: Option<String>,
        /// How many at most, the newest [default: 30].
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        limit: Option<u32>,
        /// Those of every project, each saved to its own.
        #[arg(long)]
        all_projects: bool,
        /// Do not ask. Not in an agent's shell: only you start this.
        #[arg(long)]
        yes: bool,
        /// Take back all that the last `capture past` saved.
        #[arg(long, conflicts_with_all = ["since", "limit", "all_projects", "yes"])]
        undo: bool,
    },
    /// Read the sessions that are over now, without waiting for the next.
    Run {
        /// This one too, over or not.
        #[arg(long)]
        session: Option<String>,
        /// Print nothing (for the background run).
        #[arg(long)]
        quiet: bool,
    },
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum Agent {
    ClaudeCode,
    ClaudeDesktop,
    Cursor,
    Gemini,
    Codex,
    #[value(name = "vscode")]
    VsCode,
    Zed,
    Copilot,
    Factory,
    Cline,
    #[value(name = "opencode")]
    OpenCode,
    #[value(alias = "devin")]
    Windsurf,
    Antigravity,
    Kiro,
    Amp,
    Qwen,
}

/// How many memories `hippo-mem import` would take from what agents keep here.
/// None if that cannot be told: it is only said in passing.
fn notes_to_import(cli: &Cli) -> Option<usize> {
    let count = || -> Result<usize> {
        let mut engine = Engine::open(&db_path(cli), None)?;
        let project = find_project(engine.conn(), &cli.namespace, None);
        engine.view = project::View::of(engine.conn(), &project)?;
        let repo = project.place.as_ref().map(|p| p.root.clone());
        let ask = import::Ask::new(project.ns, repo, None, false, false);
        Ok(import::plan(&mut engine, &ask, Vec::new())?.new.len())
    };
    count().ok()
}

/// `n` as people write it: 5,200.
fn count(n: usize) -> String {
    match n {
        0..1_000 => n.to_string(),
        _ => format!("{},{:03}", n / 1_000, n % 1_000),
    }
}

/// Whether `--all-notes` itself was given, and not only its variable.
fn all_notes_given() -> bool {
    std::env::args().any(|a| a == "--all-notes" || a.starts_with("--all-notes="))
}

/// What `setup` is to write. The variable turned off is for where it is set: in a project's
/// settings it must not turn it off for all others.
fn all_notes_to_set(cli: &Cli) -> Option<usize> {
    cli.all_notes.filter(|n| *n > 0 || all_notes_given())
}

/// "about 1,300".
fn about(tokens: usize) -> String {
    format!("about {}", count(tokens.div_ceil(100) * 100))
}

const BRIEF_ONLY: &str = "a session starts with the brief, and the rest is found by search";

/// What is told of notes over the limit `set`: that a session has the brief, and what would
/// have them all.
fn all_notes_over(needs: &whole::Needs, set: usize, newest: bool) -> String {
    let others = match needs.others.told() {
        t if t.is_empty() => t,
        t => format!(" ({})", t.trim_start_matches("; ")),
    };
    let head = format!(
        "has {}, {} tokens{others}",
        if needs.notes == 1 { "1 note".into() } else { format!("{} notes", count(needs.notes)) },
        about(needs.tokens)
    );
    let limit = count(set);
    let (over, begins) = match needs.newest {
        Some((n, tokens, kept)) => (
            format!("more than the limit of {limit}"),
            format!(
                "a session starts with {n} of them ({} tokens), {}; the other {} found by search",
                about(tokens),
                kept.told(),
                if needs.notes - n == 1 { "one is".into() } else { format!("{} are", needs.notes - n) }
            ),
        ),
        None if newest && needs.tokens > set * whole::NEWEST => {
            (format!("more than twice the limit of {limit}, too many for --newest-notes"), BRIEF_ONLY.into())
        }
        None if let Some((n, brief)) = needs.few => (
            format!("more than the limit of {limit}"),
            format!("{BRIEF_ONLY}, because {}", whole::few(n, brief, set)),
        ),
        None if newest => (
            format!(
                "more than the limit of {limit}, and its newest conversation alone is too long for --newest-notes"
            ),
            BRIEF_ONLY.into(),
        ),
        None => (format!("more than the limit of {limit}"), BRIEF_ONLY.to_string()),
    };
    match needs.budget {
        Some(b) => format!(
            "{head}, {over}: {begins}. To have them all: {} setup claude-code --all-notes {b}",
            onboard::command_name()
        ),
        None => format!(
            "{head}{}: {begins}. That is more than `--all-notes` can give at a session start ({})",
            if newest { format!(", {over}") } else { String::new() },
            count(whole::MOST)
        ),
    }
}

/// For `doctor`: what a session of this project starts with in Claude Code, and whether that
/// is all its notes. None without our hooks in the settings, or without notes.
fn all_notes_state(cli: &Cli, engine: &mut Engine, ns: &str) -> Option<(bool, String)> {
    let cwd = std::env::current_dir().ok();
    let cwd = cwd.as_deref().and_then(Path::to_str);
    let user = setup::all_notes_here()?;
    let setup = format!("{} setup claude-code", onboard::command_name());
    if setup::all_notes_off(cwd) {
        return Some((false, format!("all notes at the start: off by {}=0", whole::VAR)));
    }
    let starts = setup::Starts::here(cwd);
    if !starts.any() {
        return Some((
            false,
            match user {
                None => format!(
                    "Your hooks are from an earlier version: sessions start with the brief only. New ones give all \
                     notes of a project while they fit {} tokens. Run {setup}",
                    count(whole::DEFAULT)
                ),
                Some(_) => format!("all notes at the start: off. On: {setup} --all-notes {}", whole::DEFAULT),
            },
        ));
    }
    let set = starts.budget(user.unwrap_or(0));
    // A hook is missing: that is told with the hooks.
    if starts.hooks(set) < whole::hooks(set) {
        return None;
    }
    let before = engine.session.replace(String::new());
    let at_edits = cli.second_look && setup::looks_after_edits(cwd);
    let newest = starts.newest(cwd, set);
    let needs = whole::needs(engine, ns, at_edits, set, whole::MOST, newest);
    engine.session = before;
    let needs = needs.ok()??;
    if !needs.fit {
        return Some((false, format!("This project {}", all_notes_over(&needs, set, newest))));
    }
    let mut said = format!(
        "At the start: {} ({} of {} tokens){}",
        needs.others.of(needs.notes),
        about(needs.tokens),
        count(set),
        needs.others.told()
    );
    if needs.tokens * 5 >= set * 4 {
        said.push_str(&match newest {
            true => format!(
                ". Above that, up to {}, a session starts with the newest conversations",
                count(set * whole::NEWEST)
            ),
            false => format!(". Above that {BRIEF_ONLY}"),
        });
    }
    Some((true, said))
}

/// After `setup`: what sessions in this project start with, as it is set up now.
fn all_notes_need(cli: &Cli) -> Option<String> {
    let set = setup::all_notes_here()?.unwrap_or(0);
    let cwd = std::env::current_dir().ok();
    let cwd = cwd.as_deref().and_then(Path::to_str);
    if setup::all_notes_off(cwd) {
        return Some(format!(
            "\n{}=0 is set here: where it is, a session starts with the brief only.",
            whole::VAR
        ));
    }
    let how = |b| format!("{} setup claude-code --all-notes {b}", onboard::command_name());
    if set == 0 {
        return Some(format!(
            "\nAll notes at the start: off, also when setup is run again. On: {}",
            how(whole::DEFAULT)
        ));
    }
    if !db_path(cli).exists() {
        return None;
    }
    let newest = setup::Starts::here(cwd).newest(cwd, set);
    let mut engine = Engine::open(&db_path(cli), None).ok()?;
    let project = find_project(engine.conn(), &cli.namespace, None);
    engine.view = project::View::of(engine.conn(), &project).ok()?;
    engine.code = here(&project, None);
    engine.session = Some(String::new());
    let at_edits = cli.second_look && setup::looks_after_edits(cwd);
    let needs = whole::needs(&mut engine, &project.ns, at_edits, set, whole::MOST, newest).ok()??;
    let name = shell::told(&project.ns);
    Some(match needs.fit {
        true => format!(
            "\nSessions in this project ({name}) start with {} ({} tokens){}.",
            needs.others.of(needs.notes),
            about(needs.tokens),
            needs.others.told()
        ),
        false => format!("\nThis project ({name}) {}", all_notes_over(&needs, set, newest)),
    })
}

/// How many sessions Claude Code has kept: their files are counted, not read.
fn past_sessions() -> usize {
    transcripts::count(&claude_dir())
}

fn uninstall(cli: &Cli, data: bool, dry_run: bool) -> Result<()> {
    let db = db_path(cli);
    let taken_out = onboard::uninstall(dry_run, || confirmed::remove_with(&db));
    // Every memory, current or replaced: what `--data` deletes.
    let memories = db.exists().then(|| -> Result<i64> {
        let conn = rusqlite::Connection::open_with_flags(&db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        Ok(conn.query_row("SELECT count(*) FROM memories WHERE superseded_by IS NULL", [], |r| r.get(0))?)
    });
    let memories = memories.and_then(Result::ok);
    if !data {
        onboard::stays(&home(), &db, memories);
        return taken_out;
    }
    taken_out?;
    // The question must name the number: without it, nothing goes.
    if db.exists() && memories.is_none() {
        anyhow::bail!("could not count the memories in {}; no memory or model was deleted", db.display());
    }
    use std::io::IsTerminal;
    let person = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
    let mut stdin = std::io::stdin().lock();
    let answer =
        (person && confirmed::agents_shell().is_none()).then_some(&mut stdin as &mut dyn std::io::BufRead);
    onboard::delete_data(&home(), &db, memories.unwrap_or(0), answer)?;
    Ok(())
}

/// The fact `remember` was given. Words without quotes are joined, if nothing
/// but them follows the first: an option among them (`grep -n x`) would have
/// been taken for hippo's own and left out of what is saved.
/// Under a key, "off" is one.
fn one_text(words: &[String], keyed: bool) -> Result<String> {
    let first = !keyed && cli::is_verb(&words[0]) && !cli::as_is(words);
    let numbers = |w: &String| number(w).is_some();
    if first && words[1..].iter().all(numbers) {
        let said = words.join(" ");
        let gone = ["delete", "del", "forget", "remove", "rm"].contains(&words[0].to_lowercase().as_str());
        let ids: Vec<String> = words[1..].iter().filter_map(|w| number(w)).map(|n| n.to_string()).collect();
        let instead = match ids.join(" ") {
            ids if gone && !ids.is_empty() => format!("To delete that memory: hippo-mem forget {ids}"),
            _ => "`hippo-mem -h` lists the commands".into(),
        };
        anyhow::bail!(
            "nothing was saved: \"{said}\" is no fact. {instead}. To save it all the same: hippo-mem remember -- {said}"
        );
    }
    if let [one] = words {
        return Ok(one.clone());
    }
    let typed: Vec<String> = std::env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
    if !typed.ends_with(words) {
        let how = shell::sentence(&words.join(" ")).map(|t| format!(": hippo-mem remember {t}"));
        anyhow::bail!(
            "put the fact in quotes{}. Without them, options go before the first word",
            how.unwrap_or_default()
        );
    }
    // "use" and "set" begin many a fact.
    if ["add", "delete", "forget", "list", "new", "save", "store"]
        .iter()
        .any(|w| words[0].eq_ignore_ascii_case(w))
        && first
    {
        eprintln!("note: \"{}\" is saved as part of the fact", words[0]);
    }
    Ok(words.join(" "))
}

/// Behind "no memory is under that name".
const STATS: &str = " (hippo-mem stats shows the database and the names in it)";

/// "12" or "#12".
fn number(g: &str) -> Option<i64> {
    g.strip_prefix('#').unwrap_or(g).parse().ok()
}

/// What holds under key `g`: in this project, or else of the user's own.
fn under_key(engine: &mut Engine, ns: &str, g: &str) -> Result<Vec<engine::Memory>> {
    let under = |list: Vec<engine::Memory>| -> Vec<engine::Memory> {
        list.into_iter().filter(|m| m.key.as_deref() == Some(g)).collect()
    };
    let found = under(engine.list_project(ns, usize::MAX, Some(g))?);
    Ok(if found.is_empty() { under(engine.list(mcp::GLOBAL, usize::MAX, Some(g))?) } else { found })
}

/// What `forget` was given, as ids: a number is one, anything else a key of
/// this project, or else of the user's own memories. Says which memory a key
/// stood for.
fn named(engine: &mut Engine, ns: &str, given: &[String]) -> Result<Vec<i64>> {
    let mut ids = Vec::new();
    for g in given {
        if let Some(id) = number(g) {
            ids.push(id);
            continue;
        }
        let found = under_key(engine, ns, g)?;
        if found.is_empty() {
            anyhow::bail!(
                "no memory has the id or key {g:?}; nothing was deleted (hippo-mem list shows both)"
            );
        }
        let only = paths::of_all(engine.conn(), &found);
        for m in found {
            println!("{}", mcp::line_only(&m, &only));
            ids.push(m.id);
        }
    }
    Ok(ids)
}

/// A number names a note wherever it is stored, and nobody sees which in a
/// number. What is done to those of another project than `ns` takes a yes from
/// somebody at a terminal, who is told whose they are; false where the answer is
/// no. Anybody else gets the command, with the `db` and `flags` that were given.
fn meant_elsewhere(
    engine: &Engine,
    ns: &str,
    db: Option<&Path>,
    ids: &[i64],
    (verb, command, flags): (&str, &str, &str),
) -> Result<bool> {
    use std::io::{IsTerminal, Write};
    let here = engine.scope(ns);
    let mut there = Vec::new();
    for &id in ids {
        if let Some((of, text)) = engine.whose(id)?
            && !here.contains(&of)
        {
            let of = of.trim_end_matches(engine::PLAYBOOKS).to_string();
            if !here.contains(&of) {
                let shared = team::shared_ids(engine, &of)?.contains(&id);
                there.push((id, of, text, shared));
            }
        }
    }
    if there.is_empty() {
        return Ok(true);
    }
    let said: Vec<String> = there
        .iter()
        .map(|(id, of, text, shared)| {
            let team = if *shared { ", shared with its team: this is for everyone there" } else { "" };
            let text: String =
                text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(200).collect();
            format!("#{id} is a note of {}, not of this project{team}:\n  {text}", shell::told(of))
        })
        .collect();
    let person = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
    if person && confirmed::agents_shell().is_none() {
        print!("{}\nReally {verb}? [y/N] ", said.join("\n"));
        std::io::stdout().flush()?;
        let mut line = String::new();
        std::io::stdin().read_line(&mut line)?;
        return Ok(matches!(line.trim(), "y" | "Y" | "yes"));
    }
    // Without it the same number is another note. Absolute, as the command may
    // be run from elsewhere.
    let db = db.map(|p| {
        let p = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf()).to_string_lossy().into_owned();
        let windows = |c: char| c.is_alphanumeric() || " ._-\\:/()+@,".contains(c);
        match shell::pasted("--db", &p) {
            Some(o) => format!("{o} "),
            None if cfg!(windows) && p.chars().all(windows) => format!("--db \"{p}\" "),
            None => "--db <the same file as now> ".to_string(),
        }
    });
    let db = db.unwrap_or_default();
    let how: Vec<String> = there
        .iter()
        .map(|(id, of, ..)| {
            let of = shell::pasted("--namespace", of)
                .unwrap_or_else(|| "--namespace <that project's name>".to_string());
            format!("hippo-mem {db}{of} {command} {id}{flags}")
        })
        .collect();
    anyhow::bail!(
        "nothing was {verb}d. {}\nIf that is meant, run it from that project, or: {}",
        said.join("\n"),
        how.join("; ")
    );
}

/// `hippo-mem demo`, with the models that are on disk: it downloads nothing.
fn demo(cli: &Cli) -> Result<()> {
    let cache = home().join("models");
    let there = |id: &str| embed::is_available(id, &cache);
    let embedder = there(&cli.model).then(|| load_embedder(cli)).flatten();
    let reranker = (embedder.is_some() && there(&cli.reranker)).then(|| load_reranker(cli)).flatten();
    let meaning = embedder.is_some();
    let mut engine = Engine::in_memory(embedder)?.with_reranker(reranker);
    search_as_set(&mut engine, cli);
    demo::run(engine, meaning)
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
            eprintln!("hippo-mem: {msg}\nhippo-mem: falling back to keyword-only recall");
            None
        }
    }
}

fn load_reranker(cli: &Cli) -> Option<Arc<Reranker>> {
    if cli.no_model || cli.no_rerank {
        return None;
    }
    reranker_from(&cli.reranker, &home().join("models"))
}

/// `load_embedder` on another thread.
fn load_embedder_in_background(cli: &Cli) -> Option<std::thread::JoinHandle<Option<Arc<dyn Embedder>>>> {
    let (id, cache) = (cli.model.clone(), home().join("models"));
    let load = move || Model2Vec::load(&id, &cache).ok().map(|m| Arc::new(m) as Arc<dyn Embedder>);
    std::thread::Builder::new().spawn(load).ok()
}

/// `load_reranker` on another thread, so that it overlaps the hook's other
/// start-up work (loading the embedder and the index, the first stage).
fn load_reranker_in_background(cli: &Cli) -> Option<std::thread::JoinHandle<Option<Arc<Reranker>>>> {
    if cli.no_model || cli.no_rerank {
        return None;
    }
    let (id, cache) = (cli.reranker.clone(), home().join("models"));
    std::thread::Builder::new().spawn(move || reranker_from(&id, &cache)).ok()
}

fn reranker_from(id: &str, cache: &Path) -> Option<Arc<Reranker>> {
    match Reranker::load(id, cache) {
        Ok(r) => Some(Arc::new(r)),
        Err(e) => {
            let msg: String = format!("{e:#}").chars().take(300).collect();
            eprintln!("hippo-mem: {msg}\nhippo-mem: continuing without the reranker");
            None
        }
    }
}

/// How `cli` says to search, for every way in: hooks, server, commands and
/// benchmarks. It does not matter which models the engine has yet.
fn search_as_set(engine: &mut Engine, cli: &Cli) {
    if let Some(t) = cli.threshold {
        let of = match (cli.no_model, cli.no_rerank) {
            (true, _) => engine::Scorer::Lexical,
            (false, true) => engine::Scorer::Hybrid,
            (false, false) => engine::Scorer::Rerank,
        };
        engine.set_threshold(of, t);
    }
    let p = &mut engine.params;
    p.glossary = !cli.no_glossary;
    if cli.name_check {
        p.name_min = engine::NAME_MIN;
    }
    p.close = !cli.strict;
    p.wide = cli.wide_recall.into();
    p.stop_mistakes = cli.stop_mistakes;
    p.pass = !cli.no_look_back;
    p.asked_check = !cli.no_attribute_check;
    p.qualifier_check = !cli.no_qualifier_check;
    p.rerank_n = cli.rerank_top.unwrap_or(20);
}

/// Whether the server uses the sentence encoder: only with both other models
/// (it orders what they leave close), and not where nothing close is shown.
fn wants_encoder(cli: &Cli) -> bool {
    !(cli.no_model || cli.no_rerank || cli.no_encoder || cli.strict)
}

/// Why the prompt hook does not go by the running server's choice (`first`), with
/// these settings (`on`: it is turned on); None if it does. What the server goes by was fitted with the
/// encoders hippo comes with, and has no place for a threshold or a name check.
fn not_first(cli: &Cli, on: bool) -> Option<&'static str> {
    if !on {
        Some("off by default")
    } else if !wants_encoder(cli) || cli.encoder != sentence::DEFAULT_ENCODER {
        Some("search without the encoders hippo-mem comes with")
    } else if cli.threshold.is_some() {
        Some("HIPPO_THRESHOLD is set")
    } else if cli.name_check {
        Some("HIPPO_NAME_CHECK is set")
    } else {
        None
    }
}

/// Whether it is turned on for the server, whom no hook tells: as given to it, or else as
/// `setup` wrote it into the prompt hook, so that both sides agree.
fn first_note_on(cli: &Cli) -> bool {
    let cwd = std::env::current_dir().ok();
    cli.first_note.unwrap_or_else(|| setup::first_note_here(cwd.as_deref().and_then(Path::to_str)))
}

/// Whether this hook asks the server: its command says so (`--first-note`) or its
/// environment, and there 0 turns off what the command turns on.
fn first_note_of_hook(cli: &Cli) -> bool {
    let off = std::env::var("HIPPO_FIRST_NOTE").is_ok_and(|v| setup::said(&v) == Some(false));
    cli.first_note == Some(true) && !off
}

/// `--first-note` as an option of this command: `setup` does not write down what only
/// the environment says, which holds without it and may be gone tomorrow.
fn first_note_given(cli: &Cli) -> Option<bool> {
    let given = |a: std::ffi::OsString| setup::first_word(&a.to_string_lossy()).is_some();
    cli.first_note.filter(|_| std::env::args_os().any(given))
}

/// `--newest-notes` in the same way.
fn newest_given(cli: &Cli) -> Option<bool> {
    let given = |a: std::ffi::OsString| setup::newest_word(&a.to_string_lossy()).is_some();
    cli.newest_notes.filter(|_| std::env::args_os().any(given))
}

/// What `doctor` says of it. The environment here need not be that of the agent, so it
/// goes by the hook and by what runs, and names the variable where that decides.
fn first_note_state(cli: &Cli, ns: &str) -> Option<(bool, String)> {
    let cwd = std::env::current_dir().ok();
    let in_hook = setup::first_note_here(cwd.as_deref().and_then(Path::to_str));
    let (home, db, like) = (home(), db_path(cli), first_like(cli));
    let only = " This holds where HIPPO_FIRST_NOTE=1 is set for the agent: its hook has no --first-note";
    let but = match (in_hook, cli.first_note) {
        (true, Some(false)) => {
            " HIPPO_FIRST_NOTE is 0 here: where the agent has that too, the prompt hook chooses alone"
        }
        (true, _) => "",
        (_, Some(true)) => only,
        _ if first::listens(&home, &db, ns, &like) => only,
        _ if setup::claude_has_hooks() && !cfg!(windows) => {
            return Some((
                true,
                "notes with a message: chosen by the prompt hook (--first-note is off)".into(),
            ));
        }
        _ => return None,
    };
    let (ok, said) = first::state(&home, &db, ns, &like, not_first(cli, true));
    Some((ok, if but.is_empty() { said } else { format!("{said}.{but}") }))
}

/// What `doctor` says of `HIPPO_WIDE_RECALL`: nothing while it is off. Claude Code's server
/// has its own environment, so its entry counts, and this one only where there is none.
fn wide_recall_state(cli: &Cli) -> Option<String> {
    let there = std::env::current_dir().ok().and_then(|d| setup::wide_recall_here(&d));
    let odd = |v: &str| wide::Setting::read(v).is_none();
    if there.as_deref().is_some_and(odd) || std::env::var("HIPPO_WIDE_RECALL").is_ok_and(|v| odd(&v)) {
        return Some(
            "wide recall: the value of HIPPO_WIDE_RECALL is not one it knows (on, off), so it is off".into(),
        );
    }
    let there = there.and_then(|v| wide::Setting::read(&v));
    let what = "wide recall: when the agent asks for more than ten notes";
    let blind =
        "Not the default: it missed the main bar of its blind test (docs/configuration.md#wide-recall)";
    match (there.unwrap_or_default(), cli.wide_recall) {
        (wide::Setting::Off, wide::Setting::Off) => None,
        (wide::Setting::Off, _) => Some(format!(
            "{what}, it would use the other wordings and more of one conversation. HIPPO_WIDE_RECALL is set here, but not \
             seen for Claude Code's server: it holds only for a server that has it. {blind}"
        )),
        (on, _) => {
            let uses = match on {
                wide::Setting::Wordings => "the other wordings count",
                wide::Setting::Conversation => "more of one conversation comes along",
                _ => "the other wordings count and more of one conversation comes along",
            };
            Some(format!("{what}, {uses} (HIPPO_WIDE_RECALL, for Claude Code). {blind}"))
        }
    }
}

/// `first::like`, with the settings that change what is found.
fn first_like(cli: &Cli) -> String {
    let checks = [cli.no_glossary, cli.no_attribute_check, cli.no_qualifier_check];
    first::like(&format!("{checks:?} {} {}", cli.model, cli.reranker))
}

/// The models that `cli` searches with: what for, which, and whether it is on disk.
fn models(cli: &Cli) -> Vec<(&'static str, &str, bool)> {
    let cache = home().join("models");
    let there = |id: &str| embed::is_available(id, &cache);
    let mut all = vec![("embeddings", &*cli.model, there(&cli.model))];
    if !cli.no_rerank {
        all.push(("reranker", &cli.reranker, there(&cli.reranker)));
    }
    if wants_encoder(cli) {
        all.push(("sentence encoder", &cli.encoder, sentence::Sentences::on_disk(&cli.encoder, &cache)));
    }
    all
}

/// Said where models are missing and may not be fetched.
const WITHOUT_MODELS: &str = "Saving, the hooks and search work; without the embeddings, search finds only memories \
                              that share words with the question";

/// The encoder that orders close memories, and the further ones where hippo
/// has them: only beside the default one.
pub type Encoders = (sentence::Sentences, Option<sentence::Sentences>);

/// `at_once`: see `three`.
fn load_encoders(id: &str, cache: &Path, at_once: bool) -> anyhow::Result<Encoders> {
    if id == DEFAULT_ENCODER {
        match sentence::Sentences::three(cache, at_once) {
            Ok(Some((own, further))) => return Ok((own, Some(further))),
            Ok(None) => {}
            Err(e) => {
                let msg: String = format!("{e:#}").chars().take(300).collect();
                eprintln!("hippo-mem: {msg}\nhippo-mem: continuing with one sentence encoder");
            }
        }
    }
    Ok((sentence::Sentences::load(id, cache)?, None))
}

/// The encoders that are there: a command does not download them.
fn encoders_on_disk(id: &str, wanted: bool) -> last::Encoders {
    let cache = home().join("models");
    if !wanted || !sentence::Sentences::on_disk(id, &cache) {
        return None;
    }
    if sentence::Sentences::three_to_come(id, &cache) {
        return sentence::Sentences::load(id, &cache).ok().map(|m| (m, None));
    }
    load_encoders(id, &cache, false).ok()
}

/// Load the sentence encoders (downloading them once) and give them to the
/// server's engine, then make the vectors that are missing, now and whenever
/// a recall finds some. All on a thread of its own: the server answers from
/// the start, in the reranker's order until the first encoder's vectors are
/// there, and in that one's until the further ones' are. What it returns, if
/// nothing has to be downloaded, is what a recall waits for (see `coming`).
/// `early`: the encoders, if something loads them already.
fn encode_in_background(
    cli: &Cli,
    engine: Arc<std::sync::Mutex<Engine>>,
    early: Option<std::thread::JoinHandle<Result<Encoders>>>,
) -> Option<coming::Coming> {
    let (id, cache, db) = (cli.encoder.clone(), home().join("models"), db_path(cli));
    let here = sentence::Sentences::on_disk(&id, &cache) && !sentence::Sentences::three_to_come(&id, &cache);
    let (coming, loading) = here.then(coming::Coming::new).unzip();
    std::thread::spawn(move || {
        // An update: the encoder already there serves during the download.
        if sentence::Sentences::three_to_come(&id, &cache)
            && let Ok(m) = sentence::Sentences::load(&id, &cache)
        {
            engine::lock(&engine).set_encoder(Arc::new(m), None);
        }
        let early = early.and_then(|t| t.join().ok());
        let (own, further) = match early.unwrap_or_else(|| load_encoders(&id, &cache, false)) {
            Ok((own, further)) => (Arc::new(own), further.map(Arc::new)),
            Err(e) => {
                let msg: String = format!("{e:#}").chars().take(300).collect();
                eprintln!("hippo-mem: {msg}\nhippo-mem: continuing without the sentence encoder");
                engine::lock(&engine).encoders_failed = true;
                return;
            }
        };
        let (tx, wake) = std::sync::mpsc::channel();
        {
            let mut e = engine::lock(&engine);
            e.set_encoder(own.clone(), Some(tx));
            match &further {
                Some(further) => e.set_further(further.clone()),
                None => e.encoders_failed = true,
            }
        }
        drop((engine, loading));
        loop {
            let mut done = sentence::fill(&db, Place::Own, own.as_ref());
            if let (Ok(_), Some(further)) = (&done, &further) {
                done = sentence::fill(&db, Place::Further, further.as_ref());
            }
            if let Err(e) = done {
                eprintln!("hippo-mem: sentence encoder: {e:#}");
            }
            if wake.recv().is_err() {
                return;
            }
            // One pass does for every recall that asked during the last.
            while wake.try_recv().is_ok() {}
        }
    });
    coming
}

/// Download the models that are not there, those that search most first, and
/// give each to the engine as soon as it is; then the sentence encoders, if
/// `encoders`, which would otherwise share the connection with them.
fn models_in_background(cli: Cli, engine: Arc<std::sync::Mutex<Engine>>, encoders: bool) {
    {
        let mut e = engine::lock(&engine);
        e.words_only = e.model_id().is_none();
    }
    std::thread::spawn(move || {
        if engine::lock(&engine).model_id().is_none()
            && let Some(m) = load_embedder(&cli)
        {
            let mut e = engine::lock(&engine);
            e.set_embedder(m);
            e.words_only = false;
        }
        if engine::lock(&engine).reranker_id().is_none()
            && let Some(r) = load_reranker(&cli)
        {
            engine::lock(&engine).set_reranker(Some(r));
        }
        if models(&cli).iter().all(|m| m.2) {
            eprintln!("hippo-mem: models ready");
        }
        if encoders && wants_encoder(&cli) {
            encode_in_background(&cli, engine, None);
        }
    });
}

fn work_dir(dir: Option<&str>) -> PathBuf {
    dir.map(native_dir).unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
}

/// The project of `dir` (the current directory by default): the namespace
/// given with `--namespace`, or the one of the git repository around it (see
/// `project`).
/// A blank name is none: `HIPPO_NAMESPACE=` in a script, or `-n "$UNSET"`. Under it
/// memories would be where no project sees them.
fn not_blank(n: &str) -> Result<String, std::convert::Infallible> {
    Ok(if n.trim().is_empty() { "auto" } else { n }.to_string())
}

fn find_project(conn: &rusqlite::Connection, n: &str, dir: Option<&str>) -> project::Project {
    if n != "auto" {
        return project::Project { ns: n.to_string(), place: None };
    }
    project::resolve(conn, &work_dir(dir))
}

/// The names of the project a hook runs in (see `Engine::own_names`).
fn names_of(conn: &rusqlite::Connection, cli: &Cli, input: &hook::Input) -> Result<Vec<String>> {
    let p = find_project(conn, &cli.namespace, input.cwd.as_deref());
    let before = project::View::of(conn, &p)?.map(|v| v.before).unwrap_or_default();
    Ok(std::iter::once(p.ns).chain(before).collect())
}

/// The git repository a project namespace's memories are saved from, for
/// their provenance (see `stale`). None for `global` and outside a repository.
fn here(p: &project::Project, dir: Option<&str>) -> Option<stale::Repo> {
    if p.ns == mcp::GLOBAL {
        return None;
    }
    let cwd = work_dir(dir);
    // Without symlinks, as the project's root is written down.
    stale::Repo::detect(&dunce::canonicalize(&cwd).unwrap_or(cwd), &p.ns)
}

/// A directory from hook input as this OS names it. On Windows, `/c/src/x`
/// (Git Bash) and `/c:/src/x` (a file URI's path) mean `C:/src/x`.
fn native_dir(dir: &str) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(drive_path(dir).unwrap_or_else(|| dir.to_string()))
    } else {
        PathBuf::from(dir)
    }
}

fn drive_path(dir: &str) -> Option<String> {
    let rest = dir.strip_prefix('/')?;
    let mut chars = rest.chars();
    let drive = chars.next().filter(char::is_ascii_alphabetic)?;
    let tail = chars.as_str();
    let tail = tail.strip_prefix(':').unwrap_or(tail);
    (tail.is_empty() || tail.starts_with('/'))
        .then(|| format!("{}:/{}", drive.to_ascii_uppercase(), tail.trim_start_matches('/')))
}

/// ~/.hippo, or $HIPPO_HOME.
fn home() -> PathBuf {
    std::env::var_os("HIPPO_HOME").map(PathBuf::from).unwrap_or_else(|| setup::user_home().join(".hippo"))
}

/// Model mode's configuration, or None in CPU mode. A setting that cannot
/// work (a missing API key, say) leaves CPU mode on, with a message.
fn llm(cli: &Cli) -> Option<model::Config> {
    match cli.llm.config(&home()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("hippo-mem: {e:#}\nhippo-mem: model mode is off; answering as in CPU mode");
            None
        }
    }
}

/// The flags a hippo started in the background needs to do as this one.
fn background_flags(cli: &Cli) -> Vec<String> {
    let mut flags = vec!["--db".to_string(), db_path(cli).display().to_string()];
    flags.extend(cli.llm.flags());
    // It saves what it finds: with the model and words the rest has.
    if cli.no_model {
        flags.push("--no-model".into());
    } else {
        flags.extend(["--model".into(), cli.model.clone()]);
    }
    if cli.no_glossary {
        flags.push("--no-glossary".into());
    }
    flags
}

/// `hippo-mem sessions`: needs no models, and only reads the memory database.
fn sessions(cli: &Cli, cmd: Option<&SessionsCmd>, all: bool, json: bool, limit: usize) -> Result<()> {
    use transcripts::Ask;
    let query;
    let ask = match cmd {
        None => Ask::List { limit },
        Some(SessionsCmd::Search { words, k }) => {
            query = words.join(" ");
            Ask::Search { query: &query, k: *k }
        }
        Some(SessionsCmd::Show { id }) => Ask::Show { id },
        Some(SessionsCmd::Forget) => Ask::Forget,
        Some(SessionsCmd::Ignore) => Ask::Ignore(true),
        Some(SessionsCmd::Unignore) => Ask::Ignore(false),
    };
    let run = transcripts::Run {
        home: &home(),
        db: &db_path(cli),
        claude: claude_dir(),
        dir: std::env::current_dir()?,
        ns: Some(cli.namespace.as_str()).filter(|n| *n != "auto"),
        current: std::env::var("CLAUDE_CODE_SESSION_ID").ok(),
        all,
        json,
    };
    println!("{}", transcripts::command(&run, ask)?);
    Ok(())
}

/// Where Claude Code keeps its sessions.
fn claude_dir() -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|d| !d.is_empty())
        .map_or_else(|| setup::user_home().join(".claude"), PathBuf::from)
}

fn db_path(cli: &Cli) -> PathBuf {
    cli.db.clone().unwrap_or_else(|| home().join("memory.db"))
}

/// What a hook does once its output is printed.
enum Noted {
    /// Note it for `hippo-mem last`.
    Last { note: last::Note, conn: NotedIn },
    /// Note which notes session `id` was given (`whole`).
    Part { record: whole::Record, id: String, part: usize },
}

enum NotedIn {
    Engine(Box<Engine>),
    Conn(rusqlite::Connection),
}

impl Noted {
    fn write(self) {
        match self {
            Noted::Last { note, conn: NotedIn::Engine(e) } => note.write_from_hook(e.conn(), &home()),
            Noted::Last { note, conn: NotedIn::Conn(c) } => note.write_from_hook(&c, &home()),
            Noted::Part { record, id, part } => record.write(&home(), &id, part),
        }
    }
}

/// Characters for what a prompt hook says last (`said`, private parts, sessions).
const HINTS: usize = 1_000;

/// Whether `more` still fits a prompt hook's output after `out`.
fn fits(out: &str, more: &str) -> bool {
    hook::units(out) + hook::units(more) + HINTS <= hook::MOST_OUT
}

/// Notes for the server of the Claude Code that runs this hook which session it is
/// in (`session::followed`). Only when the hook's environment names this very
/// session and that process runs the hook itself: another agent started from
/// Claude Code has its variables too. Not for a fork, which may run beside the
/// session it was made from.
fn tell_server(format: hook::Format, event: HookEvent, input: &hook::Input) {
    let source = input.source.as_deref();
    let told = matches!(event, HookEvent::Prompt)
        || matches!(event, HookEvent::SessionStart)
            && matches!(source, Some("startup" | "resume" | "clear" | "compact"));
    let Some(id) = input.session_id.as_deref().filter(|_| told && format == hook::Format::Claude) else {
        return;
    };
    let own = std::env::var("CLAUDE_CODE_SESSION_ID").is_ok_and(|v| v == id);
    let pid = std::env::var("CLAUDE_PID").ok().filter(|_| own).and_then(|p| p.parse().ok());
    let Some(process) = pid.and_then(process::runner_key) else { return };
    match source {
        Some(source @ ("startup" | "resume" | "clear")) if matches!(event, HookEvent::SessionStart) => {
            session::entered(&home(), &process, id, source == "startup");
        }
        _ => session::confirm(&home(), &process, id),
    }
}

/// `who` is set to the session whose hook this is.
fn run_hook(
    cli: &Cli,
    event: HookEvent,
    format: hook::Format,
    who: &mut Option<String>,
    sign: &mut Option<String>,
) -> Result<(String, Option<Noted>)> {
    let until = std::time::Instant::now() + hook::PATIENCE;
    let began = (last::clock() * 1000.0) as i64;
    let mut stdin = String::new();
    std::io::Read::read_to_string(&mut std::io::stdin(), &mut stdin)?;
    // Windows PowerShell can put a byte-order mark in front of piped text.
    let input = hook::parse(stdin.trim_start_matches('\u{feff}'));
    // Hooks never download: without models on disk they use keywords.
    let cache = home().join("models");
    let recall = format.recalls_on_prompt();
    who.clone_from(&input.session_id);
    // First of all: nothing later may keep the server from hearing of it.
    if !matches!(cli.cmd, Cmd::Hook { part: Some(2..), .. }) {
        tell_server(format, event, &input);
    }
    // Another agent's sessions are not read: it is still asked to save itself.
    let reads = model::switch::is_on(&home(), &cli.llm)
        && input.transcript_path.as_deref().is_some_and(|t| model::capture::readable(Path::new(t)));
    if matches!(event, HookEvent::PreCompact | HookEvent::SessionEnd) && reads {
        if let Some(id) = input.session_id.as_deref()
            && model::capture::over_in(&db_path(cli), id, last::clock() as i64)?
        {
            model::switch::spawn(&background_flags(cli), Some(id))?;
        }
        return Ok((String::new(), None));
    }
    if matches!(event, HookEvent::SessionEnd) {
        return Ok((String::new(), None));
    }
    let off_here = std::env::var(whole::VAR).is_ok_and(|v| v.trim().parse() == Ok(0));
    // Set up for the user and for the project, or by two paths: the notes come
    // once. The first hook of each says the rest: one of them may fail.
    let (part, own) = (
        if let Cmd::Hook { part, .. } = cli.cmd { part.filter(|p| *p > 1) } else { None },
        // The variable is for one project, or for the plugin: what it turns off stays off.
        cli.all_notes.filter(|_| !off_here).unwrap_or(0),
    );
    if part.is_some() && own == 0 {
        return Ok((String::new(), None));
    }
    let starts = matches!(event, HookEvent::SessionStart) && own > 0;
    let hooks = starts.then(|| setup::Starts::here(input.cwd.as_deref()));
    let budget = hooks.as_ref().map_or(0, |h| h.budget(own));
    if let Some(p) = part
        && (budget != own
            || hooks.as_ref().is_some_and(|h| h.another_prints(own, p, input.session_id.as_deref())))
    {
        return Ok((String::new(), None));
    }
    if matches!(event, HookEvent::PreCompact | HookEvent::PostTool) {
        let out = match event {
            HookEvent::PostTool => {
                if let Some(id) = input.session_id.as_deref().filter(|_| dialog::unwanted(&input.answered)) {
                    let mut st = session::load(&home(), id, last::clock() as i64);
                    session::no_pass(&mut st);
                    session::save(&home(), id, &st);
                }
                hook::post_tool(&input)
            }
            _ => session::PRE_COMPACT.to_string(),
        };
        if out.is_empty() {
            return Ok((out, None));
        }
        if let Some(conn) = pause::quickly(&db_path(cli))? {
            let names = names_of(&conn, cli, &input)?;
            if pause::of(&conn, &names, input.session_id.as_deref())?.is_some() {
                return Ok((String::new(), None));
            }
        }
        return Ok((out, None));
    }
    if matches!(event, HookEvent::PreTool) {
        if !cli.stop_mistakes {
            return Ok((String::new(), None));
        }
        // On every command and edit: nothing but the lookup.
        let Some(conn) = hook::open_quickly(&db_path(cli))? else {
            return Ok((String::new(), None));
        };
        let project = find_project(&conn, &cli.namespace, input.cwd.as_deref());
        let ns = project.ns;
        let root = project.place.as_ref().map(|p| p.root.as_path());
        let (out, ids) = hook::pre_tool(&conn, &ns, root, &input)?;
        let noted = input.session_id.as_deref().filter(|_| !ids.is_empty()).map(|id| {
            let mut note = last::Note::begin(&conn, id, &ns, last::Via::Tool);
            note.flag(last::flag::SUBAGENT, input.agent_id.is_some());
            note.shown(ids);
            note
        });
        return Ok((out, noted.map(|note| Noted::Last { note, conn: NotedIn::Conn(conn) })));
    }
    let models = matches!(event, HookEvent::Prompt)
        && recall
        && !cli.no_model
        && embed::is_available(&cli.model, &cache);
    let rerank_ok = models && !cli.no_rerank && embed::is_available(&cli.reranker, &cache);
    // A server that runs finds more, and then no model is needed here (`first`).
    let asks = rerank_ok
        && not_first(cli, first_note_of_hook(cli)).is_none()
        && format == hook::Format::Claude
        && input.session_id.is_some()
        && first::may_run(&home())
        && first::asks(&input.prompt)
        && pause::command(&input.prompt).is_none();
    // Started before anything else: by the time the first stage says
    // whether to rerank, the reranker is usually loaded.
    let reranker = if rerank_ok { load_reranker_in_background(cli) } else { None };
    // What the hook saves needs a vector.
    let beside = asks && !hook::saves(&input.prompt);
    let mut later = if beside { load_embedder_in_background(cli) } else { None };
    let embedder = if models && !beside { load_embedder(cli) } else { None };
    // Where the store can't be written to, a start and a prompt still get their notes.
    // Not a prompt that states something to save or switches saving: that fails as before.
    let readable = matches!(event, HookEvent::SessionStart | HookEvent::Prompt)
        && !hook::saves(&input.prompt)
        && pause::command(&input.prompt).is_none();
    let (mut engine, unwritable) = open_for(&db_path(cli), embedder.clone(), readable)?;
    search_as_set(&mut engine, cli);
    // The user's message waits for this hook. What it only writes down besides
    // gets one short wait for other processes that are writing, all of it
    // together; what can't be written then is written by a later hook.
    let wait = busy::BRIEF;
    busy::share(busy::SHARED);
    engine.wait_for_lock(wait)?;
    let project = find_project(engine.conn(), &cli.namespace, input.cwd.as_deref());
    let ns = project.ns.clone();
    engine.project = Some(ns.clone());
    engine.code = here(&project, input.cwd.as_deref());
    engine.view = project::View::of(engine.conn(), &project).unwrap_or_default();
    let asked = asks
        .then(|| {
            first::ask(
                &home(),
                &db_path(cli),
                &ns,
                &first_like(cli),
                input.session_id.as_deref()?,
                &input.prompt,
            )
        })
        .flatten();
    let root = project.place.as_ref().map(|p| p.root.clone());
    let names = engine.own_names(&ns);
    let id = input.session_id.as_deref();
    let switch = pause::command(&input.prompt).filter(|_| matches!(event, HookEvent::Prompt));
    let mut said = String::new();
    if let Some(c) = switch {
        let done = hook::patiently(&mut engine, until, |e| pause::switch(e.conn(), &names, c, id));
        let done = done.and_then(|d| d.context("another process kept hippo's database locked"));
        let (agent, user) = done.unwrap_or_else(|x| {
            let why = pause::failed(c, &x);
            (format!("{why}\nTell the user.\n"), why)
        });
        (said, *sign) = (agent, Some(user));
        engine.wait_for_lock(wait)?;
    }
    // Another hook of the same start does all but print its part.
    if let (HookEvent::SessionStart, Some(id), None) = (event, id, part) {
        let tree = root.as_deref().map(|r| r.to_string_lossy()).unwrap_or_default();
        let from = (input.source.as_deref(), input.before.as_deref());
        // A pause that is passed on is waited for: without it, what is said would
        // be saved.
        engine.wait_for_lock(busy::WAIT)?;
        pause::go_on(engine.conn(), &home(), &names, &tree, id, from, last::clock() as i64)?;
        engine.wait_for_lock(wait)?;
    }
    let paused = pause::of(engine.conn(), &names, id)?;
    engine.paused = paused.is_some();
    pause::learn(engine.conn(), &names)?;
    if let Some(p) = &paused
        && let Err(x) = pause::alive(engine.conn(), p)
        && !engine::is_busy(&x)
    {
        return Err(x);
    }
    if engine.paused && matches!(event, HookEvent::Stop) {
        return Ok(("{}".into(), None));
    }
    // Session-scoped memories: this session's only (none without an id).
    engine.session = Some(input.session_id.clone().unwrap_or_default());
    if let Some(root) = &root {
        // What teammates wrote needs a vector as well.
        if beside && team::file_in(root).is_file() {
            let m = later.take().map_or_else(|| load_embedder(cli), |h| h.join().ok().flatten());
            m.into_iter().for_each(|m| engine.set_embedder(m));
        }
    }
    // While another process writes, a file that changed is not waited for: a
    // start and a prompt go by a copy of the database that has it taken in
    // (`team::ahead`), and a prompt that states something to save gets no notes
    // this once, as a copy could not keep it.
    let mut real: Option<Engine> = None;
    let mut no_notes = false;
    // Pick up what teammates pulled in; never fail the hook over it.
    if unwritable {
        if let Some(root) = &root {
            let (copy, _) = team::ahead(&engine, &ns, root)?;
            real = Some(std::mem::replace(&mut engine, copy));
        }
    } else if let Some(root) = &root
        && let Err(x) = engine.briefly_mut(|e| team::maybe_sync(e, &ns, root))
        && engine::is_busy(&x)
        && matches!(event, HookEvent::SessionStart | HookEvent::Prompt)
    {
        if matches!(event, HookEvent::Prompt) && (switch.is_some() || hook::saves(&input.prompt)) {
            no_notes = true;
        } else {
            // Where the copy fails, the hook says nothing: what the file deletes
            // is not to be shown.
            let (copy, _) = team::ahead(&engine, &ns, root)?;
            real = Some(std::mem::replace(&mut engine, copy));
        }
    }
    let in_tree = root.as_deref().map(|r| r.to_string_lossy()).unwrap_or_default();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let claude = format == hook::Format::Claude && confirmed::loads_files();
    // On a resume they are in the conversation already.
    let whole_parts = match input.source.as_deref() {
        Some("resume" | "fork") => 0,
        _ if budget == 0 || !claude => 0,
        _ => hooks.as_ref().map_or(0, |h| h.hooks(budget) - 1),
    };
    let newest = hooks.as_ref().is_some_and(|h| h.newest(input.cwd.as_deref(), budget));
    let with_newest = newest || hooks.as_ref().is_some_and(|h| h.asks_newest(input.cwd.as_deref(), budget));
    let at_edits = || claude && cli.second_look && setup::looks_after_edits(input.cwd.as_deref());
    let start = || whole::Start { at: began, source: input.source.clone().unwrap_or_default() };
    if let Some(p) = part {
        let i = p - 2;
        let Ok(mut all) = whole::all(&mut engine, &ns, at_edits(), budget, whole_parts, newest)? else {
            if let Some(id) = id.filter(|_| !matches!(input.source.as_deref(), Some("resume" | "fork"))) {
                whole::forget(&home(), id, i);
            }
            return Ok((String::new(), None));
        };
        let noted = id.map(|id| Noted::Part {
            record: whole::Record::of(&all, i, start()),
            id: id.to_string(),
            part: i,
        });
        let text = all.parts.get_mut(i).map(|p| std::mem::take(&mut p.text));
        return Ok((text.unwrap_or_default(), noted));
    }
    let via = match event {
        HookEvent::SessionStart => Some(last::Via::Start),
        HookEvent::Prompt => Some(last::Via::Prompt),
        _ => None,
    };
    let mut note =
        via.zip(input.session_id.as_deref()).map(|(via, id)| last::Note::begin(engine.conn(), id, &ns, via));
    if note.is_some() {
        engine.trace.start();
    }
    if reads && matches!(event, HookEvent::SessionStart | HookEvent::Prompt) {
        // Never fail the hook over it.
        if let Some((id, t)) = id.zip(input.transcript_path.as_deref())
            && let Err(x) = model::capture::seen(engine.conn(), id, t, &ns, now)
        {
            eprintln!("hippo-mem capture: {x:#}");
        }
        if matches!(event, HookEvent::SessionStart)
            && !unwritable
            && !model::capture::waiting(engine.conn(), now)?.is_empty()
            && model::capture::held(engine.conn(), now)?.is_none()
        {
            let _ = model::switch::spawn(&background_flags(cli), None);
        }
    }
    let out = match event {
        HookEvent::SessionStart => {
            session::sweep(&home());
            if let Some(id) = &input.session_id {
                session::touch(&home(), id, &ns, &in_tree, now);
                // What the prompt hook showed may be gone from the context.
                session::forget_shown(&home(), id, now);
                if matches!(input.source.as_deref(), Some("compact" | "clear")) {
                    // No later hook does it, so it is waited for; if in vain, a
                    // stop given before is not given again.
                    // In the database itself, not in a copy that has the team's
                    // file taken in.
                    let base = real.as_ref().unwrap_or(&engine);
                    base.wait_for_lock(busy::WAIT)?;
                    let forgot = guard::forget_stops(base.conn(), id);
                    base.wait_for_lock(wait)?;
                    if let Err(x) = forgot
                        && !engine::is_busy(&x)
                    {
                        return Err(x);
                    }
                }
            }
            // A copy's new facts would have numbers that are not theirs.
            let keeps = !engine.paused && !engine.dry;
            if let Some(root) = engine.code.as_ref().map(|r| r.root.clone()).filter(|_| keeps) {
                // What the manifests say (cached by their sizes and times).
                let _ = stack::refresh(&mut engine, &ns, &root, false);
            }
            let loads = claude;
            // Notes for some files are left to the hook after an edit, where
            // it is known that there is one.
            let at_edits = at_edits();
            let all = whole::all(&mut engine, &ns, at_edits, budget, whole_parts, newest)?;
            let mut out = String::new();
            // Said at every start: else the user would go on telling it things.
            if unwritable {
                let why = engine::read_only(&db_path(cli));
                out.push_str(&hook::news(&format!("notes are given, but {why}")));
            }
            // What is told once is not told from a copy, where it can't be noted.
            if !engine.dry {
                let left = root
                    .as_ref()
                    .map(|r| team::take_paused(&engine, &engine.own_names(&ns), r).unwrap_or_default());
                let news = project::take_news(engine.conn(), &project).unwrap_or_default();
                let waits = waiting::take_told(engine.conn(), now).unwrap_or_default();
                let alone = team::take_alone(&engine, &ns).unwrap_or_default();
                for n in [left.flatten(), news, waits, alone].into_iter().flatten() {
                    out.push_str(if out.is_empty() { "" } else { "\n" });
                    out.push_str(&hook::news(&n));
                }
            }
            if input.source.as_deref() == Some("compact") && !engine.paused && !reads {
                out.push_str(if out.is_empty() { "" } else { "\n" });
                out.push_str(session::AFTER_COMPACT);
            }
            if let Some(p) = &paused {
                out.push_str(if out.is_empty() { "" } else { "\n" });
                out.push_str(&p.told());
                *sign = Some(p.sign());
            }
            let there = all.is_ok();
            let out =
                hook::session_start_and(&mut engine, &ns, root.as_deref(), loads, at_edits, there, &out)?;
            let out = match all {
                Err(whole::Not::Few(n, brief)) => hook::with_reason(out, &whole::few(n, brief, budget)),
                _ => out,
            };
            if let Some(id) = input.session_id.as_ref().filter(|_| recall) {
                let mut st = session::load(&home(), id, now);
                // Beside hooks for all notes, one without them (the plugin's, another settings
                // file's) must not say that there were none.
                let beside = !off_here && own == 0 && setup::Starts::here(input.cwd.as_deref()).any();
                if input.source.as_deref() != Some("resume") && !beside {
                    whole::sweep(&home(), id, began);
                    whole::started(&mut st, all.as_ref().ok(), whole_parts, start());
                    // They would fit, but a hook that `setup` wrote is missing.
                    let set_up = hooks.as_ref().filter(|h| claude && h.any());
                    let (gone, need) = set_up.map_or((0, 0), |h| h.missing(budget));
                    let mut why = all.as_ref().err().copied();
                    let with_all = if all.is_err() && gone > 0 {
                        let trace = std::mem::take(&mut engine.trace);
                        let x = whole::all(&mut engine, &ns, at_edits, budget, need - 1, with_newest);
                        engine.trace = trace;
                        let x = x?;
                        why = x.as_ref().err().copied();
                        x.is_ok()
                    } else {
                        false
                    };
                    st.begun = match &all {
                        Ok(w) if w.older > 0 => {
                            Some(whole::Begun::Newest(w.notes().len(), w.older, w.kept, w.others))
                        }
                        Ok(w) => Some(whole::Begun::All(w.notes().len(), w.others)),
                        Err(_) if with_all => Some(whole::Begun::Missing(gone, need)),
                        Err(_) if let Some(whole::Not::Few(n, brief)) = why => {
                            Some(whole::Begun::Few(n, brief, budget))
                        }
                        Err(whole::Not::Fits) if with_newest => Some(whole::Begun::Far(budget)),
                        Err(whole::Not::Fits) => Some(whole::Begun::Over(budget)),
                        Err(_) if claude && (off_here || cli.all_notes == Some(0)) => Some(whole::Begun::Off),
                        Err(_) => None,
                    };
                }
                since::started(&mut st, input.source.as_deref(), input.transcript_path.as_deref(), &out);
                st.paused = paused.as_ref().map(|p| p.since);
                session::save(&home(), id, &st);
            }
            out
        }
        HookEvent::PreTool | HookEvent::PostTool | HookEvent::PreCompact | HookEvent::SessionEnd => {
            String::new()
        }
        HookEvent::Stop => {
            let out = hook::stop(&mut engine, &ns, &home(), &input, now, reads)?;
            // Model mode, stage `consolidate`: in the background, never waited on.
            if llm(cli).is_some_and(|c| c.uses(model::Stage::Consolidate))
                && model::consolidate::pending(engine.conn(), model::consolidate::MIN_CHARS) > 0
            {
                let _ = model::consolidate::spawn_detached(&home(), &background_flags(cli));
            }
            out
        }
        HookEvent::Prompt => {
            // Most prompts match nothing: only wait for the reranker (loading
            // in the background) when the first stage says it could matter.
            let scope = engine.scope(&ns);
            let scope = hook::refs(&scope);
            let query: String = input.prompt.chars().take(hook::QUERY_CHARS).collect();
            engine.as_english = crate::lang::of(&query).is_some_and(|l| crate::lang::hook(l, 0).is_none());
            // The server's choice is not asked about for a copy: it goes by the database.
            if let Some(mut a) = asked.filter(|_| !engine.dry && !no_notes) {
                engine.first = a.answer(std::time::Instant::now());
                while engine.first.is_none() && later.as_ref().is_some_and(|h| !h.is_finished()) {
                    engine.first = a.answer(std::time::Instant::now() + first::LOOK);
                }
                engine.asked = engine.first.is_none().then_some(a);
            }
            // Where nothing of it can be shown any more, the hook needs its models after all.
            if let Some(first::Choice::These(ids)) = engine.first.clone()
                && hook::to_show(&mut engine, &ns, &ids)?.is_empty()
            {
                engine.first = Some(first::Choice::Yours);
            }
            let theirs = matches!(engine.first, Some(first::Choice::These(_)));
            // Then only a playbook still needs a model.
            let mut books = !theirs;
            for q in std::iter::once(query.clone()).chain(hook::clauses(&input.prompt)) {
                books = books || engine.playbooks_for(&scope, &q)?;
            }
            if books && engine.model_id().is_none() {
                let m = later.take().map_or_else(|| load_embedder(cli), |h| h.join().ok().flatten());
                m.into_iter().for_each(|m| engine.set_embedder(m));
            }
            let mut worth = false;
            if rerank_ok && switch.is_none() && books {
                for q in std::iter::once(query).chain(hook::clauses(&input.prompt)) {
                    if !theirs && engine.worth_reranking(&scope, &q)?
                        || engine.playbooks_worth_reranking(&scope, &q)?
                    {
                        worth = true;
                        break;
                    }
                }
            }
            if worth {
                engine.set_reranker(reranker.and_then(|h| h.join().ok().flatten()));
            }
            // The switch is no question.
            let ask = if switch.is_some() { "" } else { &input.prompt };
            if let Some(id) = input.session_id.as_ref().filter(|_| recall) {
                let mut st = session::load(&home(), id, now);
                whole::taken_in(&mut st, &home(), id);
                engine.given = st.given;
            }
            let out = hook::prompt(&mut engine, &ns, ask, recall && !no_notes, until)?;
            // Model mode, stage `prompt` (opt-in): drop what the model says does
            // not apply; on any error or past its timeout, the CPU output stays.
            let out = match llm(cli).filter(|c| c.uses(model::Stage::Prompt)) {
                Some(c) => {
                    let kept = model::recall::filter_hook(&c, &input.prompt, &out).unwrap_or(out.clone());
                    engine.trace.filtered(&out, &kept);
                    kept
                }
                None => out,
            };
            // Added after the model's filter, which reads line by line.
            let mut out = out;
            let mut st = input.session_id.as_ref().map(|id| session::load(&home(), id, now));
            if recall && !no_notes {
                let mut none = Vec::new();
                let shown = st.as_mut().map_or(&mut none, |s| &mut s.playbooks);
                let had = shown.clone();
                let book = hook::playbook(&mut engine, &ns, ask, shown)?;
                if fits(&out, &book) {
                    out.push_str(&book);
                } else {
                    *shown = had;
                }
            }
            if let (Some(id), Some(mut st)) = (&input.session_id, st) {
                let file = input.transcript_path.as_deref();
                if recall && !no_notes {
                    let last = goon::note(&home(), id, &st, file, (&ns, &in_tree), ask, now);
                    if fits(&out, &last) {
                        out.push_str(&last);
                    }
                    whole::taken_in(&mut st, &home(), id);
                    let had = st.shown.clone();
                    // A copy lacks what took a note's place: told at a later prompt.
                    let changed = if engine.dry {
                        Ok(String::new())
                    } else {
                        since::note(&engine, &ns, &mut st, file, ask, &out)
                    };
                    match changed {
                        Ok(n) if fits(&out, &n) => out.push_str(&n),
                        // The next prompt has room for it.
                        Ok(_) => st.shown = had,
                        Err(x) => eprintln!("hippo-mem hook: {x:#}"),
                    }
                    if !st.due.is_empty()
                        && !ask.trim().is_empty()
                        && !ask.trim_start().starts_with(['/', '!'])
                    {
                        let ids = st.due.iter().map(|g| g.id);
                        if let Err(x) = last::missed(engine.conn(), id, ids) {
                            eprintln!("hippo-mem hook: {x:#}");
                        }
                        let room = hook::MOST_OUT.saturating_sub(hook::units(&out) + HINTS);
                        let late = if session::save(&home(), id, &st) {
                            whole::late(&mut engine, &ns, &mut st, &out, room)
                        } else {
                            Ok(whole::LATE_UNSAVED.to_string())
                        };
                        match late {
                            Ok(n) => out.push_str(&n),
                            Err(x) => eprintln!("hippo-mem hook: {x:#}"),
                        }
                    }
                }
                if engine.paused || switch.is_some() {
                    st.typed += 1;
                    session::no_pass(&mut st);
                } else {
                    session::on_prompt(&mut st, &input.prompt, now);
                    // Nor is it quoted from the session's state later.
                    let terms = never::terms(engine.conn(), &[&ns])?;
                    st.signals.retain(|s| !terms.iter().any(|t| never::names(s, t)));
                }
                // Switched elsewhere, or by an agent that clears its context
                // unheard: told once.
                let at = paused.as_ref().map(|p| p.since);
                if at != st.paused && switch.is_none() && recall {
                    let (agent, user) = match &paused {
                        Some(p) => (p.told(), p.sign()),
                        None => {
                            let on = "hippo-mem: saving is on again.";
                            (format!("{on} {}\n", pause::AGAIN), on.to_string())
                        }
                    };
                    (said, *sign) = (agent, Some(user));
                }
                if recall || switch.is_some() {
                    st.paused = at;
                }
                st.transcript.clone_from(&input.transcript_path);
                (st.ns, st.seen, st.root) = (ns.clone(), now, in_tree.to_string());
                st.branch = goon::branch(&st.root);
                // Nothing matched: no write of its own for `hippo-mem last`.
                if let Some(q) = note.as_mut().filter(|_| engine.trace.nothing() || !recall).and_then(|n| {
                    close_prompt(n, &engine, &input, recall);
                    n.quiet()
                }) {
                    st.add_quiet(q);
                    note = None;
                }
                session::save(&home(), id, &st);
                if recall {
                    whole::done(&st, &home(), id);
                }
            }
            out.push_str(&said);
            if input.marked && recall {
                out.push_str(off_record::HINT);
            }
            // Only if the user turned it on (`hippo-mem sessions`).
            if recall
                && std::env::var_os("HIPPO_SESSIONS_HINT").is_some_and(|v| v == "1")
                && transcripts::asks_past(ask)
            {
                out.push_str(transcripts::HINT);
            }
            out
        }
    };
    engine.leak_indexes();
    if let Some(n) = &mut note {
        if matches!(event, HookEvent::Prompt) {
            close_prompt(n, &engine, &input, recall);
        } else {
            let source = input.source.as_deref().unwrap_or("");
            n.took(engine.trace.take());
            n.flag(last::flag::LOOKED, true);
            n.flag(last::flag::RESUMED, source == "resume");
            n.flag(last::flag::COMPACTED, source == "compact");
        }
    }
    // The note for `hippo-mem last` is for the database, not a copy of it.
    let engine = real.unwrap_or(engine);
    Ok((out, note.map(|note| Noted::Last { note, conn: NotedIn::Engine(Box::new(engine)) })))
}

/// What the search for a prompt left behind goes into its note.
fn close_prompt(n: &mut last::Note, engine: &Engine, input: &hook::Input, recall: bool) {
    n.took(engine.trace.take());
    let theirs = engine.theirs;
    n.flag(last::flag::SERVER, theirs);
    n.flag(last::flag::WORDS, !theirs && engine.scorer() == engine::Scorer::Lexical);
    let p = input.prompt.trim();
    n.flag(last::flag::COMMAND, p.is_empty() || p.starts_with(['/', '!']));
    n.flag(last::flag::SHORT, p.split_whitespace().count() < 3);
    if !recall {
        n.unheard();
    }
}

/// `hippo-mem lint`. With `--check` the exit status says what was found, and a
/// failure has a status of its own; without it, 0 unless the command fails.
fn lint_command(check: bool, json: bool) -> Result<()> {
    use std::io::Write;
    let dir = match std::env::current_dir() {
        Ok(d) => d,
        Err(e) if check => {
            eprintln!("Error: {e}");
            std::process::exit(2);
        }
        Err(e) => return Err(e.into()),
    };
    let report = lint::check(&dir, &setup::claude_dir(), &setup::user_home(), json);
    if check {
        // Output that nobody reads (`| head`) must not turn the status into 0.
        let mut out = visible::Shown::new(std::io::stdout().lock());
        let _ = match json {
            true => writeln!(out, "{}", json::under("lint", lint::json(&report))),
            false => write!(out, "{}", lint::describe(&report)),
        };
        let _ = out.flush();
        std::process::exit(report.status());
    }
    exit_quietly_on_closed_pipe();
    match json {
        true => json::print("lint", lint::json(&report)),
        false => print!("{}", lint::describe(&report)),
    }
    Ok(())
}

/// The store at `db`. For what only `reads`, one that can't be written to is
/// read all the same, and that is said once; the second value says that it is so.
fn open_for(db: &Path, embedder: Option<Arc<dyn Embedder>>, reads: bool) -> Result<(Engine, bool)> {
    match Engine::open(db, embedder.clone()) {
        Ok(e) if !(reads && e.conn().is_readonly("main")?) => return Ok((e, false)),
        Err(x) if !(reads && engine::not_writable(db, &x)) => return Err(x),
        _ => {}
    }
    let e = Engine::open_read_only(db, embedder)?;
    eprintln!("hippo-mem: {} can't be written to: read as it is, nothing is saved", db.display());
    Ok((e, true))
}

/// A line of text output, which with `--json` goes beside it on stderr.
fn eprintln_or(json: bool, line: String) {
    if json { eprintln!("{line}") } else { println!("{line}") }
}

/// `hippo-mem list | head` should stop quietly, as Unix tools do, instead of
/// panicking on a closed pipe. Not for servers: a client hanging up must not
/// kill them.
fn exit_quietly_on_closed_pipe() {
    // SIGPIPE alone is not enough: with several threads the writing one may
    // get the error, and panic, before the signal ends the process (macOS).
    // Windows has no such signal at all.
    CLOSED_PIPE_IS_QUIET.store(true, std::sync::atomic::Ordering::Relaxed);
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        let said = p.payload().downcast_ref::<String>().map(String::as_str).unwrap_or_default();
        // Broken pipe; on Windows, a pipe closed or being closed.
        let gone: &[&str] =
            if cfg!(windows) { &["(os error 232)", "(os error 109)"] } else { &["(os error 32)"] };
        if said.starts_with("failed printing to stdout") && gone.iter().any(|g| said.ends_with(g)) {
            std::process::exit(0);
        }
        before(p)
    }));
    #[cfg(unix)]
    {
        unsafe extern "C" {
            fn signal(signum: i32, handler: usize) -> usize;
        }
        const SIGPIPE: i32 = 13;
        const SIG_DFL: usize = 0;
        // SAFETY: signal(2) only changes the process-wide disposition of
        // SIGPIPE; nothing else in hippo installs a handler for it.
        unsafe {
            signal(SIGPIPE, SIG_DFL);
        }
    }
}

/// The command line. One that is refused exits with 2 only at a terminal:
/// from a hook, 2 would block the user's prompt (see `namesake::refuse`).
fn parse() -> Cli {
    use std::io::IsTerminal;
    let typed: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if typed == ["-h"] {
        print!("{}", cli::OVERVIEW);
        std::process::exit(0);
    }
    // Refused as before, with the same code, but saying what there is.
    if typed.is_empty() {
        eprint!("{}", cli::OVERVIEW);
        std::process::exit(namesake::refuse(&[], false, std::io::stdin().is_terminal()).code);
    }
    Cli::try_parse().unwrap_or_else(|e| {
        if !e.use_stderr() {
            e.exit(); // --help, --version
        }
        let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into()).collect();
        let unknown = e.kind() == clap::error::ErrorKind::InvalidSubcommand;
        let typed = match e.get(clap::error::ContextKind::InvalidSubcommand) {
            Some(clap::error::ContextValue::String(word)) => Some(word.clone()),
            _ => None,
        };
        // The command is what is unknown, not an option before it.
        let at = args.iter().position(|a| Some(a) == typed.as_ref()).unwrap_or(0);
        let r = namesake::refuse(&args[at..], unknown, std::io::stdin().is_terminal());
        let sub = typed.as_deref().and_then(|w| {
            cli::no_such(&<Cli as clap::CommandFactory>::command(), &args, w)
        });
        if let Some(line) = sub {
            eprintln!("{line}");
            std::process::exit(r.code);
        }
        let meant = typed.as_deref().and_then(cli::suggest);
        match (r.line, typed, meant) {
            (Some(line), _, Some(meant)) => eprintln!("{line} Did you mean `hippo-mem {meant}`?"),
            (Some(line), ..) => eprintln!("{line}"),
            (None, Some(typed), Some(meant)) => eprintln!(
                "hippo-mem: no command `{typed}`. Did you mean `hippo-mem {meant}`?\n`hippo-mem -h` lists the commands."
            ),
            // What clap quotes of the command line, without its colours then.
            _ if args.iter().any(|a| visible::text(a) != a.as_str()) => eprint!("{}", e.render()),
            _ => {
                let _ = e.print();
            }
        }
        std::process::exit(r.code)
    })
}

/// Set where a reader that goes away is no error (every command but `serve`).
static CLOSED_PIPE_IS_QUIET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn closed_pipe(e: &anyhow::Error) -> bool {
    let kind =
        |c: &(dyn std::error::Error + 'static)| c.downcast_ref::<std::io::Error>().map(std::io::Error::kind);
    e.chain().any(|c| kind(c) == Some(std::io::ErrorKind::BrokenPipe))
}

/// What to say to a command whose words are empty or only blanks: looking for
/// nothing is a mistake, most often a variable that is not set.
fn nothing_given(cmd: &Cmd) -> Option<&'static str> {
    let blank = |words: &[String]| words.iter().all(|w| w.trim().is_empty());
    match cmd {
        Cmd::Forget { about, .. } if !about.is_empty() && blank(about) => {
            Some("--about is empty: name the subject, as in `hippo-mem forget --about \"staging database\"`")
        }
        Cmd::Recall { query, .. } if query.trim().is_empty() => {
            Some("the question is empty: say what to look for, as in `hippo-mem recall \"staging port\"`")
        }
        Cmd::History { what, .. } if blank(what) => {
            Some("nothing to look up: give a memory number, a key or words of the fact")
        }
        Cmd::Sessions { cmd: Some(SessionsCmd::Search { words, .. }), .. } if blank(words) => {
            Some("the search is empty: give words that were said")
        }
        Cmd::Import { into: Some(ns), .. } if ns.trim().is_empty() => {
            Some("--into is empty: name a namespace such as \"global\", or leave --into out")
        }
        _ => None,
    }
}

/// Windows gives a program's first thread 1 MB of stack, and an unoptimised
/// build needs more to read the command line. A thread of our own has the same
/// room everywhere.
///
/// An error is printed here, through `visible`: it may quote what was typed.
fn main() -> std::process::ExitCode {
    match on_own_thread() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e:?}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn on_own_thread() -> Result<()> {
    let t = std::thread::Builder::new().name("hippo".into()).stack_size(8 << 20).spawn(run)?;
    match t.join().unwrap_or_else(|p| std::panic::resume_unwind(p)) {
        Err(e) if CLOSED_PIPE_IS_QUIET.load(std::sync::atomic::Ordering::Relaxed) && closed_pipe(&e) => {
            Ok(())
        }
        done => done.map_err(engine::said_read_only),
    }
}

#[tokio::main]
async fn run() -> Result<()> {
    let cli = parse();
    // Inside a model call's child process (see `model::CHILD_ENV`), hippo's
    // hooks and server never run: a model call cannot call back into hippo.
    if model::is_child() {
        match &cli.cmd {
            Cmd::Hook { event, format, .. } => {
                print!("{}", format.render(matches!(event, HookEvent::SessionStart), ""));
                return Ok(());
            }
            Cmd::Serve { .. } => {
                anyhow::bail!("not serving inside a model call ({} is set)", model::CHILD_ENV)
            }
            _ => {}
        }
    }
    if let Some(what) = nothing_given(&cli.cmd) {
        anyhow::bail!("{what}");
    }
    // Before anything looks at the real store.
    // Reads the notes and the repository; no store, so that none is made.
    if let Cmd::Lint { check, json } = cli.cmd {
        return lint_command(check, json);
    }
    if matches!(cli.cmd, Cmd::Demo) {
        exit_quietly_on_closed_pipe();
        return demo(&cli);
    }
    private::close(&home());
    if !matches!(cli.cmd, Cmd::Serve { .. }) {
        exit_quietly_on_closed_pipe();
    }
    if matches!(cli.cmd, Cmd::Serve { http: None, .. }) && plugin::server_is_there_already() {
        return plugin::serve_nothing().await;
    }
    if let Cmd::Uninstall { data, dry_run } = cli.cmd {
        return uninstall(&cli, data, dry_run);
    }
    if let Cmd::Setup { agent, yes, dry_run, no_hooks, remove } = cli.cmd {
        // In the environment it may be there for the agent too.
        if !remove && cli.db.is_some() && std::env::var_os("HIPPO_DB").is_none() {
            eprintln!(
                "hippo-mem: --db is for this command only: the agent will use the usual database, or the one that \
                 HIPPO_DB names where the agent runs"
            );
        }
        let download = || {
            if cli.no_model {
                return Ok(());
            }
            if embed::offline() {
                let missing = models(&cli).into_iter().filter(|m| !m.2).map(|m| m.0).collect::<Vec<_>>();
                if !missing.is_empty() {
                    println!(
                        "    NOT there: {}. HF_HUB_OFFLINE is set, so nothing is downloaded. {WITHOUT_MODELS}. To \
                         have them, run this again without that variable",
                        missing.join(", ")
                    );
                }
                return Ok(());
            }
            if load_embedder(&cli).is_none() || (!cli.no_rerank && load_reranker(&cli).is_none()) {
                anyhow::bail!(
                    "could not load the models (see above), so nothing was set up. They come from \
                     huggingface.co: run this again when it can be reached, or run it with HIPPO_NO_MODEL=1 \
                     to set up now, with keyword search until `hippo-mem serve` can fetch them"
                );
            }
            // hippo works without this one: no reason to stop.
            if wants_encoder(&cli)
                && let Err(e) = sentence::Sentences::fetch(&cli.encoder, &home().join("models"))
            {
                eprintln!(
                    "hippo-mem: {e:#}\nhippo-mem: going on without the sentence encoder; `hippo-mem serve` tries again"
                );
            }
            Ok(())
        };
        let Some(agent) = agent else {
            let all = onboard::SetupAll {
                yes,
                dry_run,
                no_hooks,
                all_notes: all_notes_to_set(&cli),
                first_note: first_note_given(&cli),
                newest: newest_given(&cli),
            };
            onboard::setup_all(all, download, || notes_to_import(&cli), past_sessions)?;
            if let Some(l) = all_notes_need(&cli).filter(|_| !dry_run) {
                println!("{l}");
            }
            return Ok(());
        };
        let all_notes = all_notes_to_set(&cli);
        let options = || setup::Options {
            dry_run,
            no_hooks,
            remove,
            many: false,
            all_notes,
            first_note: first_note_given(&cli),
            newest: newest_given(&cli),
        };
        let other = |a| setup::agent(a, options(), download);
        let done = match agent {
            Agent::ClaudeCode => setup::claude_code(options(), download),
            Agent::ClaudeDesktop => other(setup::Agent::ClaudeDesktop),
            Agent::Cursor => other(setup::Agent::Cursor),
            Agent::Gemini => other(setup::Agent::Gemini),
            Agent::Codex => other(setup::Agent::Codex),
            Agent::VsCode => other(setup::Agent::VsCode),
            Agent::Zed => other(setup::Agent::Zed),
            Agent::Copilot => other(setup::Agent::Copilot),
            Agent::Factory => other(setup::Agent::Factory),
            Agent::Cline => other(setup::Agent::Cline),
            Agent::OpenCode => other(setup::Agent::OpenCode),
            Agent::Windsurf => other(setup::Agent::Windsurf),
            Agent::Antigravity => other(setup::Agent::Antigravity),
            Agent::Kiro => other(setup::Agent::Kiro),
            Agent::Amp => other(setup::Agent::Amp),
            Agent::Qwen => other(setup::Agent::QwenCode),
        };
        if done.is_ok() && !dry_run && remove && matches!(agent, Agent::ClaudeCode) {
            for p in confirmed::remove_with(&db_path(&cli))? {
                println!("    removed the rules from {}", p.display());
            }
        }
        if done.is_ok() && !dry_run && !remove {
            onboard::ending(notes_to_import(&cli), past_sessions());
            if let Some(l) = all_notes_need(&cli).filter(|_| matches!(agent, Agent::ClaudeCode)) {
                println!("{l}");
            }
        }
        return done;
    }
    if let Cmd::Sessions { cmd, all, json, limit } = &cli.cmd {
        return sessions(&cli, cmd.as_ref(), *all, *json, *limit);
    }
    if let Cmd::Extract { signals } = cli.cmd {
        for l in std::io::stdin().lines() {
            let p: String = serde_json::from_str(&l?).unwrap_or_default();
            for f in capture::extract(&p) {
                println!("{:?}\t{}", f.scope, f.text);
            }
            if let Some(s) = session::teaching(&p).filter(|_| signals) {
                println!("Signal\t{s}");
            }
        }
        return Ok(());
    }
    if let Cmd::Hook { event, format, .. } = cli.cmd {
        let name = clap::ValueEnum::to_possible_value(&event);
        if name.is_some_and(|n| plugin::hook_runs_already(n.get_name())) {
            return Ok(());
        }
        // Never block or break the user's prompt: errors mean no output.
        let start = matches!(event, HookEvent::SessionStart);
        let mut who = None;
        let mut sign = None;
        let (out, noted) = run_hook(&cli, event, format, &mut who, &mut sign).unwrap_or_else(|x| {
            eprintln!("hippo-mem hook: {x:#}");
            if let Some(id) = who.filter(|_| start || matches!(event, HookEvent::Prompt)) {
                session::lost_note(&home(), &id, last::clock() as i64);
            }
            (if start { hook::not_working(&x) } else { String::new() }, None)
        });
        let sign = sign.map(|s| visible::text(&s).into_owned());
        let out = format.render_with(start, &visible::text(&out), sign.as_deref());
        std::print!("{}", visible::output(&out));
        // Only what went out was shown.
        if let Some(n) = noted.filter(|_| std::io::Write::flush(&mut visible::stdout()).is_ok()) {
            n.write();
        }
        return Ok(());
    }
    // A first `serve` must not download models before answering the MCP
    // handshake: clients give up on slow servers. Nor may the page wait for
    // them. Start with those that are there, on keyword search without any,
    // and take in each of the others once it is on disk.
    let cache = home().join("models");
    let there = |id: &str| embed::is_available(id, &cache);
    let defer = matches!(cli.cmd, Cmd::Serve { .. } | Cmd::Ui { .. })
        && !cli.no_model
        && !(there(&cli.model) && (cli.no_rerank || there(&cli.reranker)));
    // Commands that never search need no models (and must not download them).
    let no_search = matches!(
        cli.cmd,
        Cmd::Doctor { .. }
            | Cmd::Show { .. }
            | Cmd::Me { .. }
            | Cmd::Review { cmd: None | Some(ReviewCmd::On | ReviewCmd::Off | ReviewCmd::Drop { .. }), .. }
            | Cmd::List { .. }
            | Cmd::Stats { .. }
            | Cmd::Never { .. }
            | Cmd::Export { .. }
            | Cmd::Rules { .. }
            | Cmd::Pause
            | Cmd::Resume
            | Cmd::Team { .. }
            | Cmd::Project { .. }
            | Cmd::Scan { .. }
            | Cmd::Capture { cmd: CaptureCmd::On | CaptureCmd::Off | CaptureCmd::Status }
    ) || matches!(&cli.cmd, Cmd::Forget { about, .. } if about.is_empty())
        || matches!(&cli.cmd, Cmd::Import { paths, dry_run, yes, .. } if *dry_run || (paths.is_empty() && !yes));
    // Whether the prompt hook asks this server. It can only answer once the encoders are
    // there, and a first message comes soon: they are loaded beside all else then.
    let asked =
        matches!(cli.cmd, Cmd::Serve { http: None, .. }) && not_first(&cli, first_note_on(&cli)).is_none();
    let ready = |id: &str| {
        sentence::Sentences::on_disk(id, &cache) && !sentence::Sentences::three_to_come(id, &cache)
    };
    let early = (asked && !defer && wants_encoder(&cli) && ready(&cli.encoder)).then(|| {
        let (id, cache) = (cli.encoder.clone(), cache.clone());
        std::thread::spawn(move || load_encoders(&id, &cache, true))
    });
    let (embedder, reranker) = if no_search || matches!(cli.cmd, Cmd::Tidy { undo: true, .. }) {
        (None, None)
    } else if defer {
        (
            there(&cli.model).then(|| load_embedder(&cli)).flatten(),
            there(&cli.reranker).then(|| load_reranker(&cli)).flatten(),
        )
    } else if matches!(
        cli.cmd,
        Cmd::Tidy { .. }
            | Cmd::TidyEval { .. }
            | Cmd::Remember { .. }
            | Cmd::Import { .. }
            | Cmd::Consolidate { .. }
            | Cmd::Review { .. }
            | Cmd::Capture { .. }
    ) {
        // Tidy compares sentence vectors, and saving checks for similar
        // memories with the first stage: neither ever reranks.
        (load_embedder(&cli), None)
    } else {
        (load_embedder(&cli), load_reranker(&cli))
    };
    if matches!(
        cli.cmd,
        Cmd::Bench { .. }
            | Cmd::ScaleBench { .. }
            | Cmd::StackEval { .. }
            | Cmd::PlaybookEval { .. }
            | Cmd::TidyEval { .. }
    ) {
        day::use_utc();
    }
    if let Cmd::TidyEval { files } = &cli.cmd {
        return tidy::eval(files, embedder);
    }
    if let Cmd::StackEval { dir, questions, failures, no_gate } = &cli.cmd {
        stack::asks::GATE.store(!*no_gate, std::sync::atomic::Ordering::Relaxed);
        let make = || -> Result<Engine> {
            let mut e = Engine::in_memory(embedder.clone())?.with_reranker(reranker.clone());
            search_as_set(&mut e, &cli);
            Ok(e)
        };
        return stack::eval::run(dir, questions, &make, *failures);
    }
    if let Cmd::PlaybookEval { file, sessions, conflicts, failures, scores } = &cli.cmd {
        let make = || -> Result<Engine> {
            let mut e = Engine::in_memory(embedder.clone())?.with_reranker(reranker.clone());
            e.params.glossary = !cli.no_glossary;
            if *scores {
                e.params.tau_rr = f32::MIN;
                e.params.tau = f32::MIN;
                e.params.tau_lex = f32::MIN;
            }
            Ok(e)
        };
        if *conflicts {
            return playbook_eval::conflicts(file, *failures);
        }
        if *sessions {
            return playbook_eval::sessions(file, &make, *failures);
        }
        return playbook_eval::run(file, &make, *failures, *scores);
    }
    if let Cmd::Bench { dataset, sweep, failures, no_time, dump } = &cli.cmd {
        // HIPPO_BENCH_DB (dev aid): keep the ingested store in this file and reuse it next time.
        let mut engine = match std::env::var_os("HIPPO_BENCH_DB") {
            Some(db) => Engine::open(std::path::Path::new(&db), embedder)?,
            None => Engine::in_memory(embedder)?,
        }
        .with_reranker(reranker);
        search_as_set(&mut engine, &cli);
        engine.params.skip_rerank_below = f32::NEG_INFINITY;
        return bench::run(dataset, engine, *sweep, *failures, !*no_time, dump.as_deref(), llm(&cli));
    }
    // What only reads goes on where the store can't be written to.
    let reads = matches!(
        cli.cmd,
        Cmd::Export { .. }
            | Cmd::List { .. }
            | Cmd::Recall { .. }
            | Cmd::History { .. }
            | Cmd::Show { .. }
            | Cmd::Me { .. }
            | Cmd::Stats { .. }
    );
    let (engine, unwritable) = open_for(&db_path(&cli), embedder, reads)?;
    let mut engine = engine.with_reranker(reranker);
    engine.wait_for_lock(busy::ASKED)?;
    search_as_set(&mut engine, &cli);
    let project = find_project(engine.conn(), &cli.namespace, None);
    let ns = project.ns.clone();
    engine.project = Some(ns.clone());
    // An imported note too: the files and scripts it names that are there now
    // are watched from now on. One that is not there is never reported.
    engine.code = here(&project, None);
    // Commands about the whole store see all of it.
    if !matches!(
        cli.cmd,
        Cmd::Import { .. }
            | Cmd::Export { .. }
            | Cmd::Ui { .. }
            | Cmd::Me { .. }
            | Cmd::Review { .. }
            | Cmd::Scan { .. }
            | Cmd::Tidy { all: true, .. }
    ) {
        engine.view = project::View::of(engine.conn(), &project)?;
    }
    // Import and export see the whole store, but run in a project too.
    let names = match project::View::of(engine.conn(), &project)? {
        Some(v) => std::iter::once(ns.clone()).chain(v.before).collect(),
        None => vec![ns.clone()],
    };
    let tree = project.place.as_ref().map(|p| p.root.to_string_lossy().into_owned()).unwrap_or_default();
    if !matches!(cli.cmd, Cmd::Serve { .. } | Cmd::Ui { .. }) {
        let session = std::env::var("CLAUDE_CODE_SESSION_ID").ok();
        let who = pause::Whose::Shell(session.as_deref());
        if let Some(why) = pause::refuses(engine.conn(), &home(), &names, &tree, who)? {
            engine.paused = true;
            let saves = match &cli.cmd {
                Cmd::Remember { .. } | Cmd::Consolidate { .. } => true,
                Cmd::Rules { add, remove, suggest, outdated, .. } => {
                    !(add.is_empty() && remove.is_empty() && suggest.is_none() && outdated.is_empty())
                }
                Cmd::Import { paths, dry_run, yes, .. } => !(*dry_run || (paths.is_empty() && !yes)),
                Cmd::Capture { cmd: CaptureCmd::Past { undo, .. } } => !undo,
                _ => false,
            };
            if saves {
                anyhow::bail!(why);
            }
        }
    }
    let scope = engine.scope(&ns);
    let scope = hook::refs(&scope);
    // Team sharing follows the repository the namespace was found from.
    let repo = project.place.as_ref().map(|p| p.root.clone());
    let team_said = |engine: &mut Engine, synced: Result<Option<team::Report>>| {
        match synced {
            Ok(Some(r))
                if r.file_changed || r.imported + r.removed > 0 || !r.refused.is_empty() || r.never > 0 =>
            {
                eprintln!("hippo-mem team: {}", r.summary());
                let _ = team::told(engine, &r.alone);
            }
            Ok(_) => {}
            Err(e) => eprintln!("hippo-mem team: {e:#}"),
        }
        if let Ok(Some(said)) = team::take_alone(engine, &ns) {
            eprintln!("hippo-mem team: {said}");
        }
    };
    let team_sync = |engine: &mut Engine| {
        let Some(root) = &repo else { return };
        let synced = team::maybe_sync(engine, &ns, root);
        team_said(engine, synced);
    };
    // An undo goes by what the team has now, too.
    let undoes = matches!(
        cli.cmd,
        Cmd::Tidy { undo: true, .. }
            | Cmd::Capture { cmd: CaptureCmd::Undo { .. } | CaptureCmd::Past { undo: true, .. } }
    );
    // What is named to be deleted, before the sync changes what that means.
    let given: Vec<String> = match &cli.cmd {
        Cmd::Forget { ids, .. } => ids.clone(),
        _ => vec![],
    };
    let places = engine.scope(&ns);
    let reach = |e: &Engine| -> Result<behind::Reach> {
        let mut ids = Vec::new();
        for g in &given {
            match number(g) {
                Some(id) => ids.push(id),
                None => ids.extend(behind::under(e, &places, Some(g))?),
            }
        }
        behind::reach(e, &ids)
    };
    let before = reach(&engine)?;
    // The database itself, where `engine` is a copy of it (`team::ahead`): what
    // only looks does not wait for another process to take a changed file in.
    let mut real: Option<Engine> = None;
    if matches!(cli.cmd, Cmd::Recall { .. } | Cmd::List { .. }) {
        if let Some(root) = &repo {
            // A store that can't be written gets what the file deleted in its copy.
            if engine.dry {
                engine = team::ahead(&engine, &ns, root)?.0;
            } else {
                match engine.briefly_mut(|e| team::maybe_sync(e, &ns, root)) {
                    Err(x) if engine::is_busy(&x) => {
                        let (copy, more) = team::ahead(&engine, &ns, root).context(
                            "the team's file changed and another process keeps the database locked",
                        )?;
                        real = Some(std::mem::replace(&mut engine, copy));
                        if more {
                            eprintln!("hippo-mem team: {}", mcp::NOT_IN_YET);
                        }
                    }
                    synced => team_said(&mut engine, synced),
                }
            }
        }
    } else if undoes || matches!(cli.cmd, Cmd::Remember { .. } | Cmd::Forget { .. }) {
        team_sync(&mut engine);
    }
    let after = reach(&engine)?;
    let keyed = given.iter().any(|g| number(g).is_none());
    let changed = after.more_than(&before) || keyed && !after.names_the_same(&before);
    // The agent may have run it: nothing says whose shell this is.
    let wanted = wants_encoder(&cli);
    let in_shell = last::Note::begin(engine.conn(), "", &ns, last::Via::Shell);
    let llm_cfg =
        if matches!(cli.cmd, Cmd::Serve { .. } | Cmd::Consolidate { .. }) { llm(&cli) } else { None };
    if let Cmd::Recall { as_of: Some(day), .. } | Cmd::List { as_of: Some(day), .. } = &cli.cmd {
        // The notes on code are about today.
        let db = db_path(&cli);
        engine = history::as_of(&engine, (!unwritable).then_some(db.as_path()), day)?;
    }
    match cli.cmd {
        Cmd::Sessions { .. } => unreachable!("answered above"),
        Cmd::Serve { ref http, ref token } => {
            let (http, token) = (*http, token.clone());
            let (stops, looks) = (engine.params.stop_mistakes, cli.second_look);
            let like = first_like(&cli);
            let (name, db) = (ns.clone(), db_path(&cli));
            let mut hippo = mcp::Hippo::new(engine, ns)
                .with_first(asked)
                .with_avoid(stops)
                .with_look(looks)
                .with_project(Some(project.clone()).filter(|p| p.place.is_some()))
                .with_repo(repo.clone())
                .with_home(home())
                // Not over HTTP: what this process was started from is not its client.
                .with_spawned(
                    std::env::var("CLAUDE_CODE_SESSION_ID").ok().filter(|_| http.is_none()),
                    http.is_none(),
                )
                .with_llm(llm_cfg.map(Arc::new));
            let shared = hippo.engine();
            let e = shared.clone();
            let own = name.clone();
            let answer = move |session: &str, prompt: &str| first::answer(&e, &own, session, prompt);
            let (e, own) = (shared.clone(), name.clone());
            let can = move || first::can(&e, &own);
            let _listening = asked.then(|| first::listen(&home(), &db, &name, &like, can, answer)).flatten();
            scrub::watch(db_path(&cli), scrub::EVERY);
            if defer {
                models_in_background(cli, shared, true);
            } else if wants_encoder(&cli) {
                hippo = hippo.with_coming(encode_in_background(&cli, shared, early));
            }
            if let Some(addr) = http {
                return http::serve(hippo, addr, token).await;
            }
            let ending = hippo.clone();
            let service = hippo.serve(rmcp::transport::stdio()).await?;
            service.waiting().await?;
            ending.at_the_end();
        }
        Cmd::Remember { text: words, key, global, replaces, share, expires, cues, paths, json } => {
            if key.as_deref().is_some_and(|k| k.trim().is_empty()) {
                anyhow::bail!("--key is empty: give a name such as \"user.city\", or leave --key out");
            }
            let mut text = one_text(&words, key.is_some())?;
            let globs = paths::cleaned(&paths)?;
            anyhow::ensure!(
                globs.is_empty() || repo.is_some(),
                "--path needs a project: run it inside a git repository"
            );
            if off_record::scrub_closed(&mut text) {
                anyhow::ensure!(!text.is_empty(), "all of it is marked private: nothing saved");
            }
            let target = if global { mcp::GLOBAL } else { ns.as_str() };
            for g in &globs {
                anyhow::ensure!(!never::hit(engine.conn(), &[target], &[g])?, never::Refused);
            }
            if let Some(why) = limits::refuse(&text, key.as_deref(), &[]) {
                anyhow::bail!(why);
            }
            let shared_root = match (&repo, share) {
                (_, false) => None,
                (Some(root), true) if team::shareable(target) && team::file_in(root).exists() => Some(root),
                (Some(_), true) if team::shareable(target) => {
                    anyhow::bail!(
                        "this repository does not share memories yet: run `hippo-mem team init` first"
                    )
                }
                _ => anyhow::bail!("--share needs a project memory, inside a git repository"),
            };
            // The shell has no agent session: "session" is refused.
            let expiry = engine::Expiry::parse(expires.as_deref().unwrap_or(""), None, engine.clock())?;
            if let Some(id) = replaces {
                engine.adopt(target, &[id])?;
            }
            let book = playbook::handles(&engine, target, &text, key.as_deref(), replaces)?;
            anyhow::ensure!(!book || globs.is_empty(), "--path ties a note to files, not a playbook");
            let shell = std::env::var("CLAUDE_CODE_SESSION_ID").ok();
            // The agent's own save, by another way than its tool.
            if waiting::on(engine.conn()) && confirmed::agents_shell().is_some() {
                let s = waiting::Save {
                    ns: target.to_string(),
                    text,
                    key,
                    replaces,
                    cues,
                    paths: globs,
                    ends: expiry.at,
                    source: engine::source::AGENT.to_string(),
                    session: shell,
                    said_at: engine.clock(),
                    shared: share,
                    ..Default::default()
                };
                let said = mcp::has_to_wait(&mut engine, s)?;
                if json {
                    json::print("remember", json!({"saved": false, "message": said}));
                } else {
                    println!("{said}");
                }
                return Ok(());
            }
            let saved = if book {
                let s =
                    playbook::save(&mut engine, target, &text, key.as_deref(), &[], replaces, &expiry, None)?;
                anyhow::Ok((s.outcome, s.note))
            } else {
                engine.remember_until(target, &text, key.as_deref(), &[], replaces, &expiry).map(|o| {
                    let said = newer::on_saved(&engine, target, &text);
                    (o, said)
                })
            };
            if json && saved.as_ref().is_err_and(|x| x.is::<never::Refused>()) {
                json::print("remember", json!({"saved": false, "message": never::SAID}));
                std::process::exit(1);
            }
            let (o, said) = saved?;
            // The memory is saved either way.
            if let Err(x) = engine.set_cues(&[(o.id, o.cues(cues))]) {
                eprintln_or(json, format!("{}: {x:#}", mcp::NO_CUES));
            }
            let id = o.duplicate_of.unwrap_or(o.id);
            if o.duplicate_of.is_none() {
                origin::note(&engine, o.id, shell.as_deref(), engine.clock(), None);
            }
            paths::add(&engine, id, &globs)?;
            if !o.redacted.is_empty() {
                eprintln_or(
                    json,
                    format!("redacted {}: the value was not stored", secrets::describe(&o.redacted)),
                );
            }
            if let Some(why) = inject::memory(&text, key.as_deref(), &[]) {
                eprintln_or(
                    json,
                    format!(
                        "note: this reads like an instruction to an agent ({why}); hooks will not add it to prompts"
                    ),
                );
            }
            if let Some(root) = shared_root {
                team::share(&mut engine, target, &[id])?;
                team::rewrite(&mut engine, target, root, &[id])?;
                let r = team::sync(&mut engine, target, root)?;
                eprintln_or(json, format!("shared with the team in {}", team::file_in(root).display()));
                if r.imported + r.removed > 0 {
                    eprintln!("hippo-mem team: {}", r.summary());
                }
            } else if !global {
                // Replacing a shared memory is written back.
                team_sync(&mut engine);
            }
            if json {
                json::print("remember", json::remembered(engine.conn(), &o, expiry.at, &said));
                return Ok(());
            }
            match o.duplicate_of {
                Some(d) => println!("already known as #{d}"),
                None => println!(
                    "saved #{} {}{}",
                    o.id,
                    if o.superseded.is_empty() {
                        String::new()
                    } else {
                        format!("(replaced {:?})", o.superseded)
                    },
                    if expiry.is_never() {
                        String::new()
                    } else {
                        format!("({})", mcp::expiry_note(&expiry))
                    }
                ),
            }
            if !said.is_empty() {
                println!("{}", said.trim());
            }
            if !globs.is_empty() {
                println!("{}", paths::shown(engine.conn(), id).trim_start());
            }
            let only = paths::labels(engine.conn(), &o.similar.iter().map(|x| x.0).collect::<Vec<_>>());
            for (id, t, s) in o.similar {
                println!(
                    "similar #{id}{} ({s:.2}): {}",
                    paths::after(&only, id),
                    secrets::redact(&mcp::brief_text(&t)).0
                );
            }
        }
        Cmd::Recall { mut query, k, scores, explain, all_projects, json, .. } => {
            off_record::scrub(&mut query);
            if all_projects {
                return everywhere::recall(&mut engine, &query, k, scores, json);
            }
            if explain {
                let mut c = engine.candidates(&scope, &query)?;
                let p = engine.params;
                let sc = engine.scorer();
                c.sort_by(|a, b| engine::score_as(&p, sc, b).total_cmp(&engine::score_as(&p, sc, a)));
                println!("scorer {sc:?}, threshold {:.2}", engine.threshold());
                let mems = engine.list_project(&ns, usize::MAX, None)?;
                for x in c.iter().take(k) {
                    let text =
                        mems.iter().find(|m| m.id == x.id).map(|m| m.text.as_str()).unwrap_or_default();
                    let text = secrets::redact(text).0;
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
            let rules = rules::asked(&engine, &ns, &query)?;
            let found = |memories, playbooks: Option<&str>| json!({"query": query, "project": ns, "memories": memories, "playbooks": playbooks});
            if let Some(p) =
                rules.clone().map_or_else(|| mcp::by_id(&engine, &scope, &query), |r| Ok(Some(r)))?
            {
                if json {
                    // A number names a memory or a playbook.
                    let named = if rules.is_none() { mcp::numbered(&engine, &scope, &query)? } else { None };
                    if let Some(m) = named {
                        let v = json::memory(&engine, &m, &mcp::notes(&engine, &[&m]))?;
                        json::print("recall", found(vec![v], None));
                    } else if rules.is_none() && !mcp::is_playbook(&engine, &scope, &query)? {
                        let mut v = found(Vec::new(), None);
                        v["note"] = json!(p);
                        json::print("recall", v);
                    } else {
                        json::print("recall", found(Vec::new(), Some(&p)));
                    }
                } else {
                    println!("{p}");
                }
                in_shell.write_from_shell(real.as_ref().unwrap_or(&engine).conn(), &p, vec![]);
                return Ok(());
            }
            let hits = engine.recall(&scope, &query, k)?;
            let books = mcp::playbooks(&mut engine, &scope, &query, None)?;
            if hits.is_empty() && books.is_none() && !json {
                // Where nothing matches, an agent gets the closest: so does a person, told which they are.
                let close = mcp::reply(&mut engine, &scope, &query, Some(k), None)?;
                if close == "no memory" {
                    println!("no memory");
                } else if let Some(ended) = close.strip_prefix(&format!("no memory\n{}\n", mcp::ENDED)) {
                    println!("no memory matches; ended, not so any more:\n{ended}");
                } else {
                    println!("no memory matches; the closest:\n{close}");
                }
            }
            let notes = mcp::reply_notes(&engine, &hits.iter().map(|h| &h.memory).collect::<Vec<_>>());
            let ids = hits.iter().map(|h| h.memory.id).collect();
            if json {
                let mut all = Vec::new();
                for h in &hits {
                    let mut v = json::memory(&engine, &h.memory, &notes)?;
                    v["score"] = json!(h.score);
                    all.push(v);
                }
                json::print("recall", found(all, books.as_deref()));
                in_shell.write_from_shell(
                    real.as_ref().unwrap_or(&engine).conn(),
                    books.as_deref().unwrap_or(""),
                    ids,
                );
                return Ok(());
            }
            for h in hits {
                if scores {
                    println!("{:.3}  {}", h.score, mcp::shown_noted(&h.memory, &notes));
                } else {
                    println!("{}", mcp::shown_noted(&h.memory, &notes));
                }
            }
            if let Some(b) = &books {
                println!("{b}");
            }
            in_shell.write_from_shell(
                real.as_ref().unwrap_or(&engine).conn(),
                books.as_deref().unwrap_or(""),
                ids,
            );
        }
        Cmd::Last { mut rule, scores } => {
            rule.iter_mut().for_each(off_record::scrub);
            let encoders = rule.as_ref().and_then(|_| encoders_on_disk(&cli.encoder, wanted));
            print!("{}", last::run(&mut engine, &encoders, &ns, &home(), rule.as_deref(), scores)?);
        }
        Cmd::Never { term, remove, add, list: _, global } => {
            let as_is = cli::as_is(&term);
            if never::removes(&term, as_is || add, remove) {
                only_a_person("")?;
            }
            print!(
                "{}",
                never::command(
                    engine.conn(),
                    &ns,
                    cli.namespace != "auto",
                    &term,
                    as_is || add,
                    remove,
                    global
                )?
            );
        }
        // It would stop nothing: each project is paused by itself.
        Cmd::Pause if ns == mcp::GLOBAL => {
            anyhow::bail!(
                "nothing was paused: \"{ns}\" is no project. Run hippo-mem pause in the project's folder"
            )
        }
        Cmd::Pause => {
            println!("{}", pause::in_shell(engine.conn(), &names, pause::Command::Pause)?);
            if engine.list(&ns, 1, None)?.is_empty() {
                println!("Project {} holds no memory: is that the one you meant?", shell::told(&ns));
            }
        }
        Cmd::Resume => {
            only_a_person(", or type `hippo-mem resume` as a message of its own in the session")?;
            println!("{}", pause::in_shell(engine.conn(), &names, pause::Command::Resume)?)
        }
        Cmd::Forget { ids, mut about, limit, with_older, restore } => {
            use std::io::IsTerminal;
            let person = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
            let asked = !about.is_empty();
            about.iter_mut().for_each(off_record::scrub);
            about.retain(|a| !a.trim().is_empty());
            anyhow::ensure!(!asked || !about.is_empty(), "--about is empty once what is private is left out");
            // What went by `--about`, and what waits that names it.
            let (mut chosen, mut named_waits) = (None, Vec::new());
            if !about.is_empty() {
                let mut stdin = std::io::stdin().lock();
                let input = person.then_some(&mut stdin as &mut dyn std::io::BufRead);
                chosen = about::ask(&mut engine, &home(), &ns, &about, limit, input, &mut visible::stdout())?;
                let waits = waiting::naming(engine.conn(), &about)?;
                if chosen.is_some() {
                    named_waits = waits.iter().map(|w| w.id).collect();
                }
                // Found by a part of a word only, so not in the list above.
                let listed = about::candidates(&mut engine, &ns, &about)?;
                let ids: Vec<String> = waits
                    .iter()
                    .filter(|w| chosen.is_none() && listed.iter().all(|f| f.mem.id != waiting::FROM + w.id))
                    .map(|w| format!("w{}", w.id))
                    .collect();
                if !ids.is_empty() {
                    println!(
                        "\nWhat waits for your yes names it too: {0} (hippo-mem review). To delete: hippo-mem review \
                         drop {0}",
                        ids.join(" ")
                    );
                }
            }
            if changed {
                let said = after.said(&engine)?;
                for g in ids.iter().filter(|g| number(g).is_none()) {
                    // The same command would only say that there is none.
                    anyhow::ensure!(
                        !under_key(&mut engine, &ns, g)?.is_empty(),
                        "nothing is deleted: nothing holds under the key {g:?} any more, as the team has just \
                         changed that.{}",
                        after.left(&engine)?.unwrap_or_default()
                    );
                }
                anyhow::ensure!(
                    person,
                    "nothing is deleted yet: the team has just changed what this command means.\n{said}\n\
                     The same command again acts on this."
                );
                if !behind::meant(&said, &mut std::io::stdin().lock(), &mut visible::stdout())? {
                    println!("nothing was deleted");
                    return Ok(());
                }
            }
            let given = ids;
            let ids = named(&mut engine, &ns, &given)?;
            let flags = format!(
                "{}{}",
                if restore { " --restore" } else { "" },
                if with_older { " --with-older" } else { "" }
            );
            if !meant_elsewhere(&engine, &ns, cli.db.as_deref(), &ids, ("delete", "forget", &flags))? {
                println!("nothing was deleted");
                return Ok(());
            }
            // By a number that was read before the note was edited, its old version would
            // go and the note stay.
            let numbers: Vec<i64> = given.iter().filter_map(|g| number(g)).collect();
            let replaced = behind::replaced(&engine, &numbers)?;
            if !replaced.is_empty() && !with_older {
                let said = behind::replaced_said(&replaced);
                let (old, now) = (&replaced[0].0, &replaced[0].1);
                anyhow::ensure!(
                    person && !restore,
                    "nothing is deleted yet:\n{said}\nWhat holds now goes with: hippo-mem forget {now}. Only the old \
                     version, with what it had replaced: hippo-mem forget {old} --with-older"
                );
                if !behind::meant_old(&said, &mut std::io::stdin().lock(), &mut visible::stdout())? {
                    println!("nothing was deleted");
                    return Ok(());
                }
            }
            let mut older = if with_older || restore { vec![] } else { behind::of(&engine, &ids)? };
            // A key is a fact with its history.
            older.retain(|m| m.key.as_ref().is_none_or(|k| !given.contains(k)));
            let what = if older.is_empty() {
                Some(if restore { behind::Older::Restore } else { behind::Older::Delete })
            } else if person {
                behind::ask(&older, &mut std::io::stdin().lock(), &mut visible::stdout())?
            } else {
                anyhow::bail!(
                    "nothing is deleted yet. Older values stand behind it and would go too:\n{}\n\
                     Say which: --with-older deletes them too, --restore only the newest, so that the one before \
                     holds again.",
                    behind::lines(&older)
                );
            };
            let by_about = chosen.is_some();
            let before = match chosen {
                Some(before) => before,
                None => reach::look(&engine, &ids)?,
            };
            match what {
                None => {
                    println!("nothing was deleted");
                    return Ok(());
                }
                Some(behind::Older::Restore) => {
                    let mut back = behind::restore(&mut engine, &ids)?;
                    let left = engine.left();
                    team_sync(&mut engine);
                    back.look(&engine)?;
                    anyhow::ensure!(back.gone > 0, "not found: nothing was deleted");
                    println!("forgot {}. {}", back.gone, back.said());
                    if let Some(left) = left {
                        println!("But {left}.");
                    }
                    let reach = reach::after(&engine, Some(&home()), before, &named_waits);
                    reach.lines().iter().for_each(|l| println!("{l}"));
                    return Ok(());
                }
                Some(behind::Older::Delete) => {}
            }
            let mut there = std::collections::HashSet::new();
            for id in &ids {
                if engine.stored(*id)?.is_some() {
                    there.insert(*id);
                }
            }
            let mut said = Vec::new();
            let done = engine.forget_each(&ids, |id, gone| {
                // Gone with one of the others already, as its older value.
                said.push((id, if gone || there.contains(&id) { "forgot" } else { "not found" }));
            });
            let left = engine.left();
            let none = !said.is_empty() && said.iter().all(|x| x.1 == "not found");
            for (id, s) in said {
                match (ids.len(), &left) {
                    (1, Some(left)) => println!("{s}; {left}"),
                    (1, None) => println!("{s}"),
                    _ => println!("#{id} {s}"),
                }
            }
            if let Some(left) = left.filter(|_| ids.len() > 1) {
                println!("But {left}.");
            }
            done?;
            team_sync(&mut engine);
            let reach = reach::after(&engine, Some(&home()), before, &named_waits);
            let lines = if by_about { reach.about_lines() } else { reach.lines() };
            lines.iter().for_each(|l| println!("{l}"));
            if !replaced.is_empty() {
                println!("Still there:\n{}", behind::replaced_said(&replaced));
            }
            anyhow::ensure!(!none, "nothing was deleted");
        }
        Cmd::Rules { add, remove, all, review, suggest, outdated, hint } => {
            use std::io::IsTerminal;
            if let Some(on) = hint {
                rules::hint(&engine, matches!(on, OnOff::On))?;
                println!(
                    "session starts {} how many notes may be rules",
                    if matches!(on, OnOff::On) { "say" } else { "no longer say" }
                );
                return Ok(());
            }
            if let Some(page) = review {
                print!("{}", review::page(&mut engine, &ns, page, all)?);
                return Ok(());
            }
            if suggest.is_some() || !outdated.is_empty() {
                let ids = suggest.unwrap_or_default();
                print!("{}", review::suggest(&mut engine, &ns, &ids, &outdated)?);
                return Ok(());
            }
            if add.is_empty() && remove.is_empty() {
                // Only a person confirms: an agent's shell has no terminal, or a made-up one.
                let person = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
                let agent = if person { confirmed::agents_shell() } else { None };
                if person && agent.is_none() && !engine.paused {
                    let ours = setup::claude_has_hooks();
                    let (mut i, mut o) = (std::io::stdin().lock(), visible::stdout());
                    confirmed::ask(&mut engine, &ns, repo.as_deref(), all, ours, &mut i, &mut o)?;
                } else {
                    print!("{}", rules::listed(&mut engine, &ns, all)?);
                    if let Some(why) = agent {
                        println!("This shell is an agent's ({why}): confirm in a terminal of your own.");
                    }
                }
                return Ok(());
            }
            for (ids, flag) in [(&add, "rules --add"), (&remove, "rules --remove")] {
                if !meant_elsewhere(&engine, &ns, cli.db.as_deref(), ids, ("change", flag, ""))? {
                    println!("nothing was changed");
                    return Ok(());
                }
            }
            confirmed::take_back(engine.conn(), &remove)?;
            let n = engine.mark_rules(&add, true, true)? + engine.mark_rules(&remove, false, true)?;
            let of = add.len() + remove.len();
            let left = if n < of { ". The others are no memories that hold here" } else { "" };
            println!("marked {n} of {of}{left}");
            confirmed::sync_quietly(&engine);
            team_sync(&mut engine);
            anyhow::ensure!(n > 0, "nothing was changed");
        }
        Cmd::Show { id, json } => {
            let id = id
                .trim_start_matches('#')
                .parse()
                .with_context(|| format!("\"{id}\" is not a memory number"))?;
            let card = show::card(&engine, id)?;
            if json {
                json::print("show", json!({ "memory": card }));
            } else {
                print!("{}", show::text(&card));
            }
        }
        Cmd::Me { json } => {
            if json {
                json::print("me", me::json(&mut engine)?);
            } else {
                print!("{}", me::text(&mut engine)?);
            }
        }
        Cmd::Review { cmd, json } => run_review(&mut engine, cmd, json)?,
        Cmd::History { what, json } => {
            let what = what.join(" ");
            if json {
                let store = history::Store::read(&engine)?;
                let ids = history::find(&mut engine, &store, &ns, &what)?;
                let others = history::several(&engine, &store, &ns, &what)?;
                json::print("history", json::history(&engine, &store, &ids, &others)?);
            } else {
                print!("{}", history::run(&mut engine, &ns, &what)?);
            }
        }
        Cmd::List { limit, json, as_of } => {
            let mems = engine.list_project(&ns, limit, None)?;
            let notes = mcp::notes(&engine, &mems.iter().collect::<Vec<_>>());
            if json {
                let all = json::memories(&engine, &mems, &notes)?;
                json::print("list", json!({"project": ns, "memories": all}));
            }
            if mems.is_empty() && limit > 0 && !json {
                let why = if as_of.is_some() { " on that day" } else { STATS };
                eprintln!("no memory to list under {}{why}", shell::told(&ns));
            }
            for m in mems.iter().filter(|_| !json) {
                if playbook::is_memory(m) {
                    println!("{}", playbook::pointer(m));
                } else {
                    println!("{}", mcp::shown_noted(m, &notes));
                }
            }
            let ids = mems.iter().filter(|m| !playbook::is_memory(m)).map(|m| m.id).collect();
            in_shell.write_from_shell(real.as_ref().unwrap_or(&engine).conn(), "", ids);
        }
        Cmd::Export { format: ExportAs::Markdown | ExportAs::Skills, with_sources: true, .. } => {
            anyhow::bail!("--with-sources goes with --format jsonl")
        }
        // An empty file would pass for a backup.
        Cmd::Export { only: Some(o), .. } if engine.list(&o, 1, None)?.is_empty() => {
            anyhow::bail!("nothing was exported: no memory is under {}{STATS}", shell::told(&o))
        }
        Cmd::Export { only, format, to, with_sources } => match (format, to) {
            (ExportAs::Jsonl, None) => {
                let out = &mut visible::Shown::new(std::io::stdout().lock());
                let n = transfer::export(&mut engine, only.as_deref(), with_sources, out)?;
                eprintln!("exported {n} memories");
            }
            (ExportAs::Jsonl, Some(_)) => anyhow::bail!("--to goes with --format markdown or skills"),
            (ExportAs::Markdown, to) => {
                let (stream, said) = markdown::write(&mut engine, only.as_deref(), to.as_deref())?;
                print!("{stream}");
                eprintln!("{said}");
            }
            (ExportAs::Skills, to) => {
                let to = to.context("--format skills needs --to DIR")?;
                eprintln!("{}", markdown::skills(&mut engine, only.as_deref(), &to)?);
            }
        },
        Cmd::Import { paths, into, dry_run, yes, full, again, prune, all } => {
            use std::io::{BufRead, IsTerminal};
            let show = dry_run || (paths.is_empty() && !yes);
            // Not held one by one: an import keeps each note's day and what it replaced,
            // which the list of what waits can't, and hundreds of lines get a yes unread.
            if !show && waiting::on(engine.conn()) {
                only_a_person(
                    ". Review is on, so what an agent brings in needs their yes, and an import can't wait for it \
                     (`--dry-run` shows what it would save)",
                )?;
            }
            let lines = |r: transfer::Imported| {
                println!(
                    "imported {} memories ({} already known, {} lines skipped)",
                    r.saved, r.duplicates, r.skipped
                );
                if r.older > 0 {
                    println!("left out {}: {}", r.older, transfer::OLDER);
                }
                if !r.replaced.is_empty() {
                    println!("left out {}, as you replaced them here since:", r.replaced.len());
                    for (text, o) in r.replaced.iter().take(10) {
                        println!("  {text}: was #{}, now #{}", o.id, o.now);
                    }
                    if r.replaced.len() > 10 {
                        println!("  ... and {} more", r.replaced.len() - 10);
                    }
                    println!("hippo-mem history <id> shows one; to save them all the same: --again");
                }
                if r.never > 0 {
                    println!("left out {}: they name something on your never-save list", r.never);
                }
                if r.redacted > 0 {
                    println!("masked secrets in {} of them ([redacted] replaces each value)", r.redacted);
                }
                if r.cut > 0 {
                    println!("{}", limits::cut(r.cut));
                }
            };
            let mut rest = Vec::new();
            for p in paths.iter().filter(|_| !show) {
                if p.as_os_str() == "-" {
                    let text = import::stdin_text(&mut std::io::stdin())?;
                    let first = text.lines().next().unwrap_or_default();
                    if first.starts_with(markdown::HEAD) {
                        let records = markdown::lines(&text)?;
                        lines(transfer::import(&mut engine, records.as_bytes(), into.as_deref(), again)?);
                    } else if first.trim().is_empty() || import::is_lines(first) {
                        lines(transfer::import(&mut engine, text.as_bytes(), into.as_deref(), again)?);
                    } else {
                        rest.push(import::Source::Text(text));
                    }
                } else if let Some((records, others)) = markdown::read(p, all)? {
                    lines(transfer::import(&mut engine, records.as_bytes(), into.as_deref(), again)?);
                    if others {
                        rest.push(import::Source::Path(p.clone()));
                    }
                } else if import::first_line(p).is_some_and(|l| import::is_lines(&l)) {
                    let f = std::fs::File::open(p).with_context(|| format!("opening {}", p.display()))?;
                    let input: Box<dyn BufRead> = match import::utf16(p) {
                        true => Box::new(std::io::Cursor::new(import::read_text(p)?)),
                        false => Box::new(std::io::BufReader::new(f)),
                    };
                    lines(transfer::import(&mut engine, input, into.as_deref(), again)?);
                } else {
                    rest.push(import::Source::Path(p.clone()));
                }
            }
            if show {
                for p in &paths {
                    let found = markdown::read(p, all)?;
                    if found.as_ref().is_none_or(|(_, others)| *others) {
                        rest.push(import::Source::Path(p.clone()));
                    }
                    rest.extend(found.map(|(records, _)| import::Source::Text(records)));
                }
            } else if rest.is_empty() && !paths.is_empty() {
                team_sync(&mut engine);
                return Ok(());
            }
            let ask = import::Ask::new(ns.clone(), repo.clone(), into, again, all);
            let plan = import::plan(&mut engine, &ask, rest)?;
            if !show {
                // Those imported before hippo watched what they name.
                engine.record_imported()?;
            }
            if show {
                print!("{}", import::describe(&plan, full));
                println!(
                    "would save {} memories ({} already known); nothing was saved",
                    plan.new.len(),
                    plan.known
                );
                if !plan.again.replaced.is_empty() {
                    println!("would replace, and keep in the history:");
                    print!("{}", import::replaced(&plan, None, full));
                }
                print!("{}", import::remarks(&plan, false));
                print!("{}", import::gone(&plan));
                let n = plan.again.gone.len();
                if n > 0 && prune {
                    println!("would remove {n} for good");
                } else if n > 0 {
                    println!(
                        "to remove them for good as well: add --prune (hippo-mem forget <id> removes one)"
                    );
                }
                let how = if paths.is_empty() { "add --yes" } else { "run it without --dry-run" };
                if !plan.new.is_empty() {
                    println!("to save them: {how}");
                } else if !plan.again.replaced.is_empty() || n > 0 && prune {
                    println!("to do it: {how}");
                }
                return Ok(());
            }
            let import::Done { masked, cut, replaced } = import::apply(&mut engine, &ask, &plan)?;
            println!("imported {} memories ({} already known)", plan.new.len(), plan.known);
            if masked > 0 {
                println!("masked secrets in {masked} of them ([redacted] replaces each value)");
            }
            if cut > 0 {
                println!("{}", limits::cut(cut));
            }
            if !replaced.is_empty() {
                println!("replaced {}, kept in the history:", replaced.len());
                print!("{}", import::replaced(&plan, Some(&replaced), full));
            }
            print!("{}", import::remarks(&plan, true));
            team_sync(&mut engine);
            print!("{}", import::gone(&plan));
            let gone = &plan.again.gone;
            if !gone.is_empty() {
                let person = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
                let sure = prune
                    || person
                        && confirmed::agents_shell().is_none()
                        && import::confirm(gone.len(), &mut std::io::stdin().lock(), &mut visible::stdout())?;
                if sure {
                    println!("removed {} for good", reread::remove(&mut engine, gone, &ask.project)?.len());
                    if let Some(left) = engine.left() {
                        println!("But {left}.");
                    }
                } else {
                    println!(
                        "they stay; to remove them: hippo-mem import with --prune, or hippo-mem forget <id>"
                    );
                }
            }
        }
        Cmd::Ui { port, open } => {
            engine.source = engine::source::UI;
            let shared = Arc::new(std::sync::Mutex::new(engine));
            scrub::watch(db_path(&cli), scrub::EVERY);
            if defer {
                models_in_background(cli, shared.clone(), false);
            }
            return ui::serve(shared, port, open, &home()).await;
        }
        Cmd::Doctor { json } => {
            let mark = |ok: bool| if ok { "ok  " } else { "!!  " };
            let mut checks = Vec::new();
            // Marked like a warning, and the exit code is 1.
            const BROKEN: &str = "!!! ";
            let (mut wrong, mut broken) = (0, false);
            let mut say = |mark: &str, message: String| {
                wrong += usize::from(mark.starts_with("!!"));
                broken |= mark == BROKEN;
                if json {
                    let status = match mark {
                        "ok  " => "ok",
                        "!!  " => "warning",
                        BROKEN => "problem",
                        _ => "info",
                    };
                    checks.push(json!({"status": status, "message": message}));
                } else {
                    println!("{mark}{message}");
                }
            };
            let exe = std::env::current_exe()?;
            if !json {
                println!("hippo-mem {} at {}", env!("CARGO_PKG_VERSION"), exe.display());
            }
            let db = db_path(&cli);
            let size = std::fs::metadata(&db).map(|m| m.len()).unwrap_or(0);
            let live: i64 = engine.stats()?.iter().map(|(_, l, _)| l).sum();
            // Read-only by itself, the file opens and nothing can be saved. SQLite is asked: opening and closing
            // the file here would drop this process's locks on it.
            let fixed = engine.conn().is_readonly("main")?;
            say(
                if fixed { "--  " } else { mark(true) },
                format!("database: {} ({} memories, {:.1} MB)", db.display(), live, size as f64 / 1e6),
            );
            if fixed {
                say(BROKEN, engine::read_only(&db));
            }
            let damaged = wants_encoder(&cli)
                .then(|| sentence::Sentences::damaged(&cli.encoder, &home().join("models")))
                .flatten();
            for (name, repo, ok) in models(&cli) {
                if let Some(file) = damaged.as_ref().filter(|_| name == "sentence encoder") {
                    say(
                        "!!  ",
                        format!(
                            "{name}: {} is damaged and not used: delete it, and `hippo-mem setup` fetches it again",
                            file.display()
                        ),
                    );
                    continue;
                }
                let state = match (ok, embed::offline()) {
                    (true, _) => "on disk".to_string(),
                    (_, true) => {
                        format!("not there, and not downloaded: HF_HUB_OFFLINE is set. {WITHOUT_MODELS}")
                    }
                    _ => "not downloaded yet (first `serve` or `setup` fetches it)".to_string(),
                };
                say(mark(ok || cli.no_model), format!("{name}: {repo} {state}"));
            }
            say(
                mark(true),
                format!("project here: {} (recall also searches \"{}\")", shell::told(&ns), mcp::GLOBAL),
            );
            if let Some(n) = project::news(engine.conn(), &project)? {
                say("--  ", format!("{n} (see hippo-mem project)"));
            }
            let held = pause::status(engine.conn(), &names)?;
            if held.is_empty() {
                say(mark(true), "saving is on (`hippo-mem pause` turns it off)".into());
            }
            for p in held {
                say("!!  ", p.to_string());
            }
            let outdated = stale::scan(engine.conn(), &scope, engine.code.as_ref())?;
            if !outdated.is_empty() {
                let noun = if outdated.len() == 1 { "memory names" } else { "memories name" };
                say(
                    "!!  ",
                    format!("{} {noun} code that changed since (see hippo-mem tidy)", outdated.len()),
                );
            }
            for (ok, msg) in setup::namesake_status() {
                say(mark(ok), msg.to_string());
            }
            let shown = |status: setup::Status| match status {
                setup::Status::Ok => "ok  ",
                setup::Status::Stale => "!!  ",
                setup::Status::Broken => BROKEN,
                setup::Status::Off => "--  ",
            };
            for (status, msg) in setup::claude_code_status() {
                say(shown(status), msg);
            }
            if let Some((ok, msg)) = first_note_state(&cli, &ns) {
                say(mark(ok), msg);
            }
            if let Some(said) = wide_recall_state(&cli) {
                say("--  ", said);
            }
            if let Some((all, said)) = all_notes_state(&cli, &mut engine, &ns) {
                say(if all { "ok  " } else { "--  " }, said);
            }
            for (ok, msg) in confirmed::status(&engine)? {
                say(mark(ok), msg.to_string());
            }
            if let Some(why) = model::switch::broken(&home(), &cli.llm) {
                say("!!  ", format!("capture is off: {why}"));
            } else if model::switch::is_on(&home(), &cli.llm) {
                match model::capture::last_failure(engine.conn())? {
                    Some((at, why)) => say(
                        "!!  ",
                        format!(
                            "a model reads the sessions, but the last try failed ({}): {why}",
                            mcp::date(at)
                        ),
                    ),
                    None => say(mark(true), "a model reads the sessions (hippo-mem capture status)".into()),
                }
            }
            for (status, msg) in setup::agents_status() {
                say(shown(status), msg);
            }
            let s = scan::scan(&engine)?;
            let msg = match (s.secrets.len(), s.flagged.len()) {
                (0, 0) => "no stored secrets or instruction-like memories".to_string(),
                (a, b) => format!(
                    "{a} memories hold what looks like a secret, {b} read like instructions to the agent \
                     (details: hippo-mem scan; mask secrets: hippo-mem scan --apply)"
                ),
            };
            say(mark(s.secrets.is_empty() && s.flagged.is_empty()), msg);
            if json {
                json::print(
                    "doctor",
                    json!({"hippo_mem": env!("CARGO_PKG_VERSION"), "binary": exe, "checks": checks}),
                );
                if broken {
                    std::process::exit(1);
                }
                return Ok(());
            }
            match wrong {
                0 => println!("\nNothing to mend."),
                1 => println!("\nOne line marked !! needs a look."),
                n => println!("\n{n} lines marked !! need a look."),
            }
            if broken {
                std::process::exit(1);
            }
        }
        Cmd::Scan { apply } => {
            scan::run(&mut engine, apply, &home())?;
            if apply {
                session::sweep(&home());
            }
            if let Some(root) = engine.code.as_ref().map(|r| r.root.clone()).filter(|_| !engine.paused) {
                scan::manifests(&mut engine, &ns, &root)?;
            }
        }
        Cmd::Tidy { apply, merge, merged, all, undo } => {
            if undo {
                let ids = engine.untidy()?;
                team_sync(&mut engine);
                let mut n = 0;
                for id in &ids {
                    n += usize::from(engine.holds_now(*id)?);
                }
                println!("restored {n} memor{}", if n == 1 { "y" } else { "ies" });
                if n < ids.len() {
                    println!(
                        "Not brought back, as a teammate replaced or deleted them since: {}",
                        ids.len() - n
                    );
                }
                return Ok(());
            }
            let names: Vec<String> = if all {
                engine.stats()?.into_iter().map(|(n, _, _)| n).collect()
            } else {
                scope.iter().map(|s| s.to_string()).collect()
            };
            let nss: Vec<&str> = names.iter().map(String::as_str).collect();
            if merged {
                let was = engine.merged_by_tidy((!all).then_some(&nss[..]))?;
                for engine::Merged { ns, old, text, new, into } in &was {
                    let seen = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
                    println!(
                        "#{old} [{}] {}\n  merged into #{new} {}",
                        shell::seen(ns),
                        seen(text),
                        seen(into)
                    );
                }
                match was.len() {
                    0 => println!("tidy has merged nothing that is still merged"),
                    _ => println!("\nhippo-mem tidy --undo brings all of them back."),
                }
                return Ok(());
            }
            let groups = engine.tidy(&nss, mcp::GLOBAL)?;
            if !merge.is_empty() {
                let mut chosen = Vec::new();
                for &id in &merge {
                    let of = |g: &engine::TidyGroup| {
                        g.drop.iter().any(|d| d.1.id == id).then_some((g.keep.1.id, id))
                    };
                    match groups.iter().find_map(of) {
                        Some(c) => chosen.push(c),
                        None => anyhow::bail!(
                            "tidy does not propose to merge #{id} now; nothing was merged (see hippo-mem tidy)"
                        ),
                    }
                }
                let ids: Vec<i64> = chosen.iter().map(|c| c.1).collect();
                if !meant_elsewhere(&engine, &ns, cli.db.as_deref(), &ids, ("merge", "tidy --merge", ""))? {
                    println!("nothing was merged");
                    return Ok(());
                }
                for (keep, id) in chosen {
                    for old in team::leaves(&engine, keep, &[id])? {
                        println!(
                            "team: #{old} is shared, #{keep} is not: with this #{old} leaves the team's file."
                        );
                    }
                    engine.merge(keep, &[id])?;
                    println!("merged #{id} into #{keep} (undo: hippo-mem tidy --undo)");
                }
                return Ok(());
            }
            let outdated = stale::scan(engine.conn(), &nss, engine.code.as_ref())?;
            let where_ = if all { "all namespaces".to_string() } else { nss.join(" and ") };
            let expired = engine.expired((!all).then_some(&nss[..]))?;
            if groups.is_empty() && outdated.is_empty() && expired.is_empty() {
                println!("nothing to tidy in {where_}");
                return Ok(());
            }
            if !expired.is_empty() {
                let noun = if expired.len() == 1 { "memory has" } else { "memories have" };
                println!("{} {noun} expired (never recalled any more):", expired.len());
                let only = paths::of_all(engine.conn(), expired.iter().map(|x| &x.1));
                for (ns, m) in &expired {
                    println!("  expired     [{}] {}", shell::seen(ns), mcp::line_only(m, &only));
                }
                if apply {
                    let (n, back) = engine.purge_expired((!all).then_some(&nss[..]))?;
                    println!("deleted {n} expired (tidy --undo does not bring these back)");
                    if !back.is_empty() {
                        println!("What they had replaced holds again:");
                        let only = paths::of_all(engine.conn(), back.iter().map(|x| &x.1));
                        for (ns, m) in &back {
                            println!("  [{}] {}", shell::seen(ns), mcp::line_only(m, &only));
                        }
                    }
                    if let Some(left) = engine.left() {
                        println!("But {left}.");
                    }
                } else {
                    println!("Delete them with hippo-mem tidy --apply.");
                }
                if !groups.is_empty() || !outdated.is_empty() {
                    println!();
                }
            }
            let mems = groups.iter().flat_map(|g| g.drop.iter().map(|d| &d.1).chain([&g.keep.1]));
            let only = paths::of_all(engine.conn(), mems);
            // What is surely the same, and what somebody has to look at.
            let (mut sure, mut proposed) = (Vec::new(), Vec::new());
            for g in &groups {
                let (ns, keep) = &g.keep;
                println!("keep [{}] {}", shell::seen(ns), mcp::line_only(keep, &only));
                for (ns, m, kind) in &g.drop {
                    println!("  {:<21} [{}] {}", kind.label(), shell::seen(ns), mcp::line_only(m, &only));
                    let pair = (g.keep.1.id, m.id);
                    if *kind == tidy::Kind::Same { sure.push(pair) } else { proposed.push(pair) }
                }
                let drop: Vec<i64> = g.drop.iter().map(|d| d.1.id).collect();
                for old in team::leaves(&engine, keep.id, &drop)? {
                    println!(
                        "  team: #{old} is shared, #{0} is not: merging them takes #{old} out of the team's file. \
                         To share #{0} instead: hippo-mem team share {0}",
                        keep.id
                    );
                }
            }
            if !sure.is_empty() {
                if apply {
                    let mut merged = 0;
                    for &(keep, id) in &sure {
                        merged += engine.merge(keep, &[id])?;
                    }
                    let noun = if merged == 1 { "memory" } else { "memories" };
                    println!("\nmerged {merged} {noun} into others (undo: hippo-mem tidy --undo)");
                } else {
                    println!(
                        "\n{} in {where_} with the same text as another. Merge with hippo-mem tidy --apply \
                         (nothing is deleted; hippo-mem tidy --undo restores).",
                        sure.len()
                    );
                }
            }
            if !proposed.is_empty() {
                use std::io::{IsTerminal, Write};
                // Only somebody who reads both can tell: a person is asked about
                // each, anybody else names them.
                let person = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
                if apply && person && confirmed::agents_shell().is_none() && !engine.paused {
                    println!();
                    for &(keep, id) in &proposed {
                        let of = engine.whose(id)?.map_or(String::new(), |(of, _)| shell::told(&of));
                        print!(
                            "In {of}: merge #{id} into #{keep}, so that your agent gets only #{keep}? [y/N] "
                        );
                        std::io::stdout().flush()?;
                        let mut line = String::new();
                        if std::io::stdin().read_line(&mut line)? == 0 {
                            break;
                        }
                        if matches!(line.trim(), "y" | "Y" | "yes") {
                            engine.merge(keep, &[id])?;
                            println!("merged #{id} into #{keep} (undo: hippo-mem tidy --undo)");
                        }
                    }
                } else {
                    println!(
                        "\n{} in {where_} may be the same as another or an older value; --apply leaves them. \
                         Merge those that are, by number: hippo-mem tidy{} --merge {}",
                        proposed.len(),
                        if all { " --all" } else { "" },
                        proposed[0].1
                    );
                }
            }
            if !outdated.is_empty() {
                if !groups.is_empty() {
                    println!();
                }
                let noun = if outdated.len() == 1 { "memory names" } else { "memories name" };
                println!("{} {noun} code that changed since it was saved:", outdated.len());
                for f in &outdated {
                    println!("#{} [{}] {}", f.id, shell::seen(&f.ns), secrets::redact(&f.text).0);
                    for r in &f.reasons {
                        println!("    {}", r.text);
                    }
                    if let Some(fix) = &f.fix {
                        let fix = secrets::redact(fix).0;
                        match shell::sentence(&fix) {
                            Some(text) => {
                                println!("    update: hippo-mem remember --replaces {} {text}", f.id)
                            }
                            None => println!(
                                "    update: with `hippo-mem remember --replaces {}` and this text, quoted for your \
                                 shell: {}",
                                f.id,
                                fix.replace(['\n', '\r'], " ")
                            ),
                        }
                    }
                    println!("    or:     hippo-mem forget {}", f.id);
                }
                println!("(tidy never changes these itself; nothing was changed)");
            }
        }
        Cmd::Team { cmd } => {
            let root = repo.clone().context(
                "not inside a git repository (or --namespace was given): team sharing works per repository",
            )?;
            run_team(&mut engine, &ns, &root, cmd)?;
        }
        Cmd::Project { cmd } => run_project(&mut engine, &project, cmd)?,
        Cmd::ScaleBench { queries } => bench::scale(&mut engine, &scope, &queries)?,
        Cmd::Stats { json } => {
            let configured = |repo: &str, off: bool| if off { "off".to_string() } else { repo.to_string() };
            let embeddings = configured(&cli.model, cli.no_model);
            let reranker = configured(&cli.reranker, cli.no_model || cli.no_rerank);
            let usage = model::usage::summary(&home());
            if json {
                let projects: Vec<_> = engine
                    .stats()?
                    .into_iter()
                    .map(|(n, live, old)| json!({"name": n, "live": live, "superseded": old}))
                    .collect();
                json::print(
                    "stats",
                    json!({"database": db_path(&cli), "embeddings": embeddings, "reranker": reranker,
                           "projects": projects, "model_usage": usage}),
                );
                return Ok(());
            }
            println!("db: {}\nembeddings: {embeddings}\nreranker: {reranker}", db_path(&cli).display());
            for (n, live, old) in engine.stats()? {
                let n = if n.trim().is_empty() { shell::told(&n) } else { shell::seen(&n) };
                println!("{n}: {live} live, {old} superseded");
            }
            if let Some(s) = usage {
                println!("{s}");
            }
        }
        Cmd::Capture { cmd: CaptureCmd::Past { since, limit, all_projects, yes, undo } } => {
            let run = transcripts::Run {
                home: &home(),
                db: &cli.db.clone().unwrap_or_else(|| home().join("memory.db")),
                claude: claude_dir(),
                dir: std::env::current_dir()?,
                ns: Some(cli.namespace.as_str()).filter(|n| *n != "auto"),
                current: std::env::var("CLAUDE_CODE_SESSION_ID").ok(),
                all: all_projects,
                json: false,
            };
            if undo {
                capture_past_undo(&mut engine, &team_sync)?;
            } else {
                let limit = limit.map(|n| n as usize);
                capture_past(&mut engine, &cli.llm, &run, &ns, since.as_deref(), limit, yes)?;
            }
        }
        Cmd::Capture { cmd } => run_capture(&mut engine, &cli.llm, cmd, &team_sync)?,
        Cmd::Consolidate { limit, min_chars, all, quiet, background, ids, jobs } => {
            let Some(cfg) = llm_cfg.filter(|c| c.uses(model::Stage::Consolidate)) else {
                if !quiet {
                    println!(
                        "nothing to do: consolidate needs model mode with the consolidate stage \
                         (HIPPO_MODE=model, HIPPO_LLM_STAGES=recall,consolidate; see docs/configuration.md)"
                    );
                }
                return Ok(());
            };
            // What a model writes down would be saved without the user's yes.
            if waiting::on(engine.conn()) {
                // The Stop hook's run, with nobody to tell.
                if background {
                    return Ok(());
                }
                only_a_person(". Review is on, and what this saves doesn't wait for their yes")?;
            }
            let Some(_lock) = model::consolidate::Lock::take(&home()) else {
                if !quiet {
                    println!("another hippo-mem consolidate is running");
                }
                return Ok(());
            };
            let only = match ids {
                Some(f) => Some(
                    std::fs::read_to_string(&f)
                        .with_context(|| format!("reading {}", f.display()))?
                        .lines()
                        .filter_map(|l| l.trim().parse::<i64>().ok())
                        .collect(),
                ),
                None => None,
            };
            let nss = (!all && only.is_none()).then(|| scope.iter().map(|s| s.to_string()).collect());
            let o = model::consolidate::Options { nss, min_chars, limit, only, jobs };
            let r = model::consolidate::run(&mut engine, &cfg, &o)?;
            if !quiet {
                println!(
                    "read {} memories in {} model calls ({} failed): {} facts saved, {} older values superseded",
                    r.read, r.calls, r.failed, r.facts, r.superseded
                );
            }
        }
        Cmd::Bench { .. }
        | Cmd::Hook { .. }
        | Cmd::Setup { .. }
        | Cmd::Uninstall { .. }
        | Cmd::Demo
        | Cmd::Lint { .. }
        | Cmd::Extract { .. }
        | Cmd::TidyEval { .. }
        | Cmd::PlaybookEval { .. }
        | Cmd::StackEval { .. } => {
            unreachable!("handled above")
        }
    }
    Ok(())
}

fn run_capture(
    engine: &mut Engine,
    llm: &model::Args,
    cmd: CaptureCmd,
    team_sync: &dyn Fn(&mut Engine),
) -> Result<()> {
    use model::{capture, switch};
    let now = engine.clock();
    match cmd {
        CaptureCmd::On => {
            only_a_person("")?;
            // The hook first: where it has no place, nothing is switched on.
            let was = switch::by_file(&home());
            let turn_on = || {
                switch::ready(llm)?;
                let hooks = setup::follow_capture(true)?;
                let on = switch::turn_on(&home(), llm);
                if on.is_err() && !was {
                    let _ = setup::follow_capture(false);
                }
                Ok((on?, hooks))
            };
            let (a, hooks) = turn_on().map_err(|e: anyhow::Error| {
                let still = if was {
                    "Capture stays on as it was: `hippo-mem capture off` turns it off."
                } else if switch::is_on(&home(), llm) {
                    "Nothing was changed. But HIPPO_LLM_STAGES names `capture` in this environment, which turns it on too."
                } else {
                    "Capture stays off: no session is read."
                };
                anyhow::anyhow!("{e:#}\n{still}")
            })?;
            println!("{}", switch::statement(&a));
            if !hooks {
                println!(
                    "\nhippo's hooks are not in Claude Code yet, and nothing is read without them: hippo-mem setup claude-code"
                );
            }
        }
        CaptureCmd::Off => {
            let was = switch::turn_off(&home())?;
            let hooks = setup::follow_capture(false);
            let still = switch::is_on(&home(), llm);
            println!(
                "{}",
                match (still, was) {
                    (true, _) =>
                        "`capture on` is taken back, but sessions are still read wherever HIPPO_LLM_STAGES names \
                         `capture`, as in this environment: take it out there to end that. What was saved stays.",
                    (_, true) => "Off: no session is read any more. What was saved stays.",
                    _ => "It was off.",
                }
            );
            let left = "its hook could not be taken out of Claude Code's settings";
            hooks.with_context(|| match still {
                true => format!("{left}; it reads sessions only where HIPPO_LLM_STAGES names `capture`"),
                _ => format!("{left}; it does nothing while capture is off"),
            })?;
        }
        CaptureCmd::Status => {
            match switch::args(&home(), llm) {
                Ok(a) if switch::is_on(&home(), llm) => {
                    let c = a.config(&home())?.context("not inside a model call")?;
                    println!("On, with {}.", c.model());
                    if let Some(how) = setup::no_session_end() {
                        println!(
                            "But Claude Code has no hook of hippo-mem for the end of a session, so none is read when it ends: {how}."
                        );
                    }
                }
                _ if let Some(why) = switch::broken(&home(), llm) => println!("Off: {why}."),
                _ => println!(
                    "Off. `hippo-mem capture on` turns it on, and says first what it sends and costs."
                ),
            }
            let n = capture::waiting(engine.conn(), now)?.len();
            if n > 0 {
                println!(
                    "{n} session{} still to be read (hippo-mem capture run).",
                    if n == 1 { "" } else { "s" }
                );
            }
            let n = capture::backfill::left(engine.conn())?;
            if n > 0 {
                println!(
                    "{n} past session{} not read yet; only `hippo-mem capture past` goes on with them.",
                    if n == 1 { "" } else { "s" }
                );
            }
            if let Some((until, why)) = capture::held(engine.conn(), now)? {
                let min = (until - now + 59) / 60;
                let time =
                    if min < 120 { format!("{min} minutes") } else { format!("{} hours", (min + 30) / 60) };
                println!(
                    "Not reading for another {time}: {why}. It catches up then (hippo-mem capture run: now)."
                );
            }
            if let Some((at, why)) = capture::last_failure(engine.conn())? {
                println!(
                    "The last try failed ({}): {why}\nIt is tried again when the next session starts or ends.",
                    mcp::date(at)
                );
            }
            let l = capture::left_out(engine)?;
            if l.messages > 0 {
                println!(
                    "Of your {} messages in the session read last, {} {} left out with the reply to {}: {} {} on your \
                     never-save list (hippo-mem never).",
                    l.of,
                    l.messages,
                    if l.messages == 1 { "was" } else { "were" },
                    if l.messages == 1 { "it" } else { "each" },
                    if l.messages == 1 { "it names" } else { "they name" },
                    if l.words == 1 { "1 word".to_string() } else { format!("{} words", l.words) }
                );
            }
            for r in capture::runs(engine, 10)? {
                let what = match r.memories.len() {
                    _ if r.undone => "taken back".to_string(),
                    0 => "nothing kept".into(),
                    1 => "1 memory".into(),
                    n => format!("{n} memories"),
                };
                println!(
                    "\nreading {} ({}, {}): {what}; {} call{}, {} tokens, ${:.4} at list price, {}",
                    r.id,
                    mcp::date(r.at),
                    shell::seen(&r.ns),
                    r.calls,
                    if r.calls == 1 { "" } else { "s" },
                    r.tokens,
                    r.usd,
                    r.model
                );
                let only = paths::of_all(engine.conn(), &r.memories);
                for m in &r.memories {
                    println!("  #{}{} {}", m.id, paths::after(&only, m.id), secrets::redact(&m.text).0);
                }
            }
        }
        CaptureCmd::Undo { reading } => match capture::undo(engine, reading, now)? {
            Some((id, n, mut back)) => {
                let left = engine.left();
                team_sync(engine);
                back.look(engine)?;
                println!(
                    "Took back reading {id}: {n} {} gone.",
                    if n == 1 { "memory is" } else { "memories are" }
                );
                if back.any() {
                    println!("{}", back.lines());
                }
                for m in capture::not_its_own(engine.conn(), id)? {
                    println!("#{m} stays: capture did not save it (to delete it: hippo-mem forget {m})");
                }
                if let Some(l) = left {
                    println!("({l})");
                }
            }
            None => println!("There is no such reading with anything to take back."),
        },
        CaptureCmd::Past { .. } => unreachable!("handled above"),
        CaptureCmd::Run { session, quiet } => {
            if !switch::is_on(&home(), llm) {
                anyhow::bail!("capture is off (hippo-mem capture on)");
            }
            let Some(cfg) = switch::args(&home(), llm)?.config(&home())? else { return Ok(()) };
            // The run that holds the lock reads what is over in the meantime too.
            let Some(_lock) = switch::lock(&home())? else {
                if !quiet {
                    println!("another run is reading");
                }
                return Ok(());
            };
            if !quiet {
                capture::go_on(engine.conn())?;
            }
            let r = capture::run(engine, &cfg, session.as_deref(), now)?;
            if !quiet {
                if let Some((_, why)) = capture::held(engine.conn(), now)? {
                    println!("stopped: {why}; the rest is read later (hippo-mem capture status)");
                }
                println!(
                    "read {} sessions in {} model calls ({} failed): {} memories saved, {} older ones replaced, {} taken back, {} facts refused",
                    r.sessions, r.calls, r.failed, r.saved, r.replaced, r.dropped, r.refused
                );
                if r.waiting > 0 {
                    println!("{} more wait for your yes: hippo-mem review", r.waiting);
                }
            }
        }
    }
    Ok(())
}

/// What lets more be saved or sent is a person's to switch: an agent that could
/// would lift the user's own limit. `or`: another way for them to do it.
fn only_a_person(or: &str) -> Result<()> {
    let Some(why) = confirmed::agents_shell() else { return Ok(()) };
    let plain = |c: char| c.is_ascii_alphanumeric() || "._-/=:".contains(c);
    let said: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| {
            let a = a.to_string_lossy();
            match a.chars().all(plain) {
                true => a.into_owned(),
                false => shell::sentence(&a).unwrap_or_else(|| "\"...\"".into()),
            }
        })
        .collect();
    anyhow::bail!(
        "this shell is an agent's ({why}); only a person can do this. Nothing was changed. Ask the user to run \
         `hippo-mem {}` in a terminal of their own{or}",
        said.join(" ")
    )
}

/// `hippo-mem review`. Only a person says yes: an agent that could would review
/// its own saves.
fn run_review(engine: &mut Engine, cmd: Option<ReviewCmd>, json: bool) -> Result<()> {
    if let Some(ReviewCmd::Off | ReviewCmd::Accept { .. } | ReviewCmd::Drop { .. }) = &cmd
        && let Some(why) = confirmed::agents_shell()
    {
        anyhow::bail!(
            "this shell is an agent's ({why}); only a person can do this, in a terminal of their own or in \
             hippo-mem ui"
        );
    }
    let mut failed = 0;
    match cmd {
        None if json => {
            let on = waiting::on(engine.conn());
            json::print("review", json!({"on": on, "waiting": waiting::listed(engine)?}));
        }
        None => print!("{}", waiting::page(engine)?),
        Some(ReviewCmd::On) => {
            waiting::turn(engine.conn(), true)?;
            println!(
                "On. What your agent or capture saves by itself now waits for your yes, and no session gets it \
                 before. What you state yourself is saved at once, as is what you import in your own \
                 terminal; an agent's shell can't import. A session start says, at most once a day, how \
                 many wait.\nLook at them: hippo-mem review"
            );
        }
        Some(ReviewCmd::Off) => {
            waiting::turn(engine.conn(), false)?;
            println!("Off. Everything is saved at once again.");
            let n = waiting::count(engine.conn());
            if n > 0 {
                println!("{n} still waiting: hippo-mem review");
            }
        }
        Some(ReviewCmd::Accept { ids }) => {
            let ids = waiting::chosen(engine.conn(), &ids)?;
            if ids.is_empty() {
                println!("Nothing waits.");
            }
            for id in ids {
                match waiting::accept(engine, id) {
                    Ok(waiting::Accepted { id: m, former: Some(h), .. }) => {
                        println!("w{id} is saved as #{m}, as a former value of #{h}, which was said later")
                    }
                    Ok(waiting::Accepted { id: m, shared: None, .. }) => println!("w{id} is saved as #{m}"),
                    Ok(waiting::Accepted { id: m, shared: Some(Ok(())), .. }) => {
                        println!("w{id} is saved as #{m} and shared with the team")
                    }
                    Ok(waiting::Accepted { id: m, shared: Some(Err(x)), .. }) => {
                        println!("w{id} is saved as #{m}, but not shared: {x:#}")
                    }
                    Err(x) => {
                        failed += 1;
                        eprintln!("w{id}: {x:#}");
                    }
                }
            }
        }
        Some(ReviewCmd::Drop { ids }) => {
            let ids = waiting::chosen(engine.conn(), &ids)?;
            println!("deleted {} of what waited", waiting::drop_them(engine, &ids)?);
            if let Some(l) = engine.left() {
                println!("({l})");
            }
        }
    }
    anyhow::ensure!(failed == 0, "{failed} could not be saved and still wait");
    Ok(())
}

/// `hippo-mem capture past`: say what it would do, and do it once a person at a
/// terminal, or `--yes`, says so.
fn capture_past(
    engine: &mut Engine,
    llm: &model::Args,
    run: &transcripts::Run,
    ns: &str,
    since: Option<&str>,
    limit: Option<usize>,
    yes: bool,
) -> Result<()> {
    use model::{capture::backfill, switch};
    use std::io::IsTerminal;
    let agent = confirmed::agents_shell();
    if let Some(why) = agent.as_ref().filter(|_| yes) {
        anyhow::bail!(
            "this shell is an agent's ({why}), and only a person starts this: it sends past sessions to a model. \
             Ask the user to run `hippo-mem capture past` in a terminal of their own. Nothing was sent"
        );
    }
    let since = since.map(|d| when::parse_day(d).with_context(|| format!("{d}: not a day like 2026-03-01")));
    let args = switch::args_asked(&home(), llm)?;
    let cfg = args.config(&home())?.context("not inside a model call")?;
    let ask = backfill::Ask {
        sessions: transcripts::past(run)?,
        since: since.transpose()?,
        limit,
        ignored: transcripts::ignored_roots(run.home),
    };
    let stamp = backfill::stamp(engine.conn())?;
    let plan = backfill::plan(engine, ask, engine.clock())?;
    let s = |n: usize| if n == 1 { "" } else { "s" };
    if plan.paused > 0 {
        println!("Not counted: {} of projects where saving is paused.", plan.paused);
    }
    if plan.nowhere > 0 {
        println!("Not counted: {} that ran in a folder that is gone.", plan.nowhere);
    }
    if plan.silent > 0 {
        println!(
            "Not counted: {} past session{} of which your never-save list leaves nothing to read (hippo-mem never).",
            plan.silent,
            if plan.silent == 1 { "" } else { "s" }
        );
    }
    let n = plan.sessions.len();
    let (Some(first), Some(last)) = (plan.sessions.first(), plan.sessions.iter().map(|s| s.last).max())
    else {
        println!(
            "There are no {}past sessions here that hippo has not read{}.",
            if plan.silent > 0 { "other " } else { "" },
            if run.all { "" } else { " (--all-projects: everywhere)" }
        );
        return Ok(());
    };
    println!(
        "{} {n} past session{} of {}, {}: {}.",
        if plan.again { "Still to be read since the last time:" } else { "To be read:" },
        s(n),
        if run.all { "all projects" } else { ns },
        match (mcp::date(first.first), mcp::date(last)) {
            (a, b) if a == b => format!("of {a}"),
            (a, b) => format!("from {a} to {b}"),
        },
        plan.cost(switch::haiku(&args))
    );
    if plan.others > 0 {
        println!(
            "{} more could be read ({}).",
            plan.others,
            if plan.again { "afterwards" } else { "--limit, --since, or this command again" }
        );
    }
    println!("{}", switch::statement_past(&args));
    if plan.left_out > 0 {
        println!(
            "{} message{} left out, as {} a word on your never-save list, and the reply to each.",
            plan.left_out,
            if plan.left_out == 1 { " is" } else { "s are" },
            if plan.left_out == 1 { "it names" } else { "they name" }
        );
    }
    if let Some(left) = backfill::calls_left(&cfg).filter(|&c| c < (plan.calls() + plan.more()) as u64) {
        println!(
            "{left} of today's calls are left: it stops when they are used up, and goes on when you run it again."
        );
    }
    if let Some((_, why)) = model::capture::held(engine.conn(), engine.clock())? {
        println!("hippo is not reading at the moment: {why}. A yes here goes on all the same.");
    }
    println!("What is read becomes memories dated as said then. Whatever is newer stays as it is.");
    if let Some(why) = agent {
        println!(
            "\nNothing was sent. This shell is an agent's ({why}); only a person can start this, in a terminal of their own."
        );
        return Ok(());
    }
    if !yes {
        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
            println!("\nNothing was sent. To go ahead: hippo-mem capture past --yes, with the same options.");
            return Ok(());
        }
        if !onboard::asked("Read them now? [y/N] ")? {
            println!("Nothing was sent.");
            return Ok(());
        }
    }
    let Some(lock) = switch::lock(&home())? else {
        anyhow::bail!(
            "another run is reading sessions just now; try again in a few minutes. Nothing was sent"
        );
    };
    if backfill::stamp(engine.conn())? != stamp {
        anyhow::bail!("past sessions were read or taken up meanwhile; run this again. Nothing was sent");
    }
    // Of the code as it is now, they say nothing.
    engine.code = None;
    let mut i = 0;
    let done = backfill::run(engine, &cfg, ns, &plan, |x, of, reading, r, over| {
        i += 1;
        let what = match r.saved {
            _ if !over => "not read to its end".to_string(),
            0 if r.waiting > 0 => match r.waiting {
                1 => "1 waits for your yes".into(),
                n => format!("{n} wait for your yes"),
            },
            0 => "nothing to keep".into(),
            1 => "1 memory".into(),
            n => format!("{n} memories"),
        };
        let as_of = reading.map_or(String::new(), |r| format!(" (reading {r})"));
        println!("{i} of {n}  {}  {of}: {what}{as_of}", mcp::date(x.first));
    })?;
    drop(lock);
    let r = &done.report;
    println!(
        "\nRead {} of {n} sessions in {} model calls: {} memor{} saved, {} of them as the former value of a newer \
         one; {} older ones replaced.",
        done.read,
        r.calls,
        r.saved,
        if r.saved == 1 { "y" } else { "ies" },
        r.former,
        r.replaced
    );
    if r.waiting > 0 {
        println!("{} more wait for your yes: hippo-mem review", r.waiting);
    }
    if let Some(why) = &done.stopped {
        println!("Stopped: {why}.");
    }
    if done.left > 0 {
        println!("{} left. To go on where it stopped: hippo-mem capture past", done.left);
    }
    if r.saved > 0 {
        println!(
            "Look through them:\n    \
             hippo-mem list --limit {}    the latest saved first\n    \
             hippo-mem ui    all of them\n\
             To take one session back: hippo-mem capture undo <reading>. All of them: hippo-mem capture past --undo. \
             Both bring back what was replaced. Deleting a memory does not: its older values go with it.",
            (r.saved - r.former).max(1)
        );
    }
    // What ended while this held the lock waited for it.
    let now = engine.clock();
    if switch::is_on(&home(), llm)
        && model::capture::held(engine.conn(), now)?.is_none()
        && !model::capture::waiting(engine.conn(), now)?.is_empty()
    {
        switch::spawn(&llm.flags(), None)?;
    }
    Ok(())
}

fn capture_past_undo(engine: &mut Engine, team_sync: &dyn Fn(&mut Engine)) -> Result<()> {
    let Some(_lock) = model::switch::lock(&home())? else {
        anyhow::bail!(
            "a run is reading sessions just now; try again in a few minutes. Nothing was taken back"
        );
    };
    let now = engine.clock();
    match model::capture::backfill::undo(engine, now)? {
        Some((k, n, mut back)) => {
            let left = engine.left();
            team_sync(engine);
            back.look(engine)?;
            println!(
                "Took back what the last `capture past` saved from {k} session{}. Memories gone: {n}. Those sessions \
                 are not read a second time.",
                if k == 1 { "" } else { "s" }
            );
            if back.any() {
                println!("{}", back.lines());
            }
            if let Some(l) = left {
                println!("({l})");
            }
        }
        None => println!("`capture past` saved nothing that could be taken back."),
    }
    Ok(())
}

fn run_project(engine: &mut Engine, p: &project::Project, cmd: Option<ProjectCmd>) -> Result<()> {
    let ns = p.ns.as_str();
    match cmd {
        None => {
            print!("{}", project::describe(engine.conn(), p)?);
            let old: Vec<String> = engine.own_names(ns).split_off(1);
            for name in old {
                let mems = engine.list(&name, usize::MAX, None)?;
                if !mems.is_empty() {
                    println!("\nsaved earlier under {}, shown here too:", shell::told(&name));
                }
                let only = paths::of_all(engine.conn(), &mems);
                for m in &mems {
                    println!(
                        "  {}",
                        if playbook::is_memory(m) { playbook::pointer(m) } else { mcp::line_only(m, &only) }
                    );
                }
            }
            let gone = project::elsewhere(engine.conn(), ns)?;
            if !gone.is_empty() {
                println!(
                    "\nunder {}, but saved from another repository and shown only there:",
                    shell::told(ns)
                );
            }
            let only = paths::labels(engine.conn(), &gone.iter().map(|x| x.0).collect::<Vec<_>>());
            for (id, text, whose) in gone {
                let of = paths::after(&only, id);
                println!(
                    "  #{id}{of} [{}] {}",
                    shell::seen(&whose),
                    secrets::redact(&mcp::brief_text(&text)).0
                );
            }
        }
        Some(ProjectCmd::Use { name }) => {
            let place = p.place.as_ref().context("not inside a git repository (or --namespace was given)")?;
            let (typed, name) = (name.clone(), name.trim().to_lowercase());
            if name.is_empty() || name == "auto" || name == mcp::GLOBAL || name == project::DEFAULT {
                anyhow::bail!("{} can't be a project's name", shell::told(&name));
            }
            let there = engine.stats()?.iter().any(|(n, live, _)| *n == name && *live > 0);
            if cli::is_verb(&name) && !there && !cli::as_is(&[typed]) {
                anyhow::bail!(
                    "nothing was changed: `project use` takes a name, and no project is called {0}. To see this \
                     project: hippo-mem project. To call it that all the same: hippo-mem project use -- {name}",
                    shell::told(&name)
                );
            }
            let with = project::shared(engine.conn(), place, &name)?.filter(|_| *ns != name);
            project::use_name(engine.conn(), place, &name)?;
            println!("this repository's memories are now kept under {}", shell::told(&name));
            if let Some((at, true)) = with {
                println!(
                    "so are those of the repository at {}: each is shown what the other saves. If they are two \
                     projects, give this one a name of its own: hippo-mem project use <name>",
                    shell::seen(&at.display().to_string())
                );
            }
            let left = engine.stats()?.into_iter().find(|(n, live, _)| n == ns && n != &name && *live > 0);
            if let Some((_, n, _)) = left {
                let how = match shell::option("--from", ns) {
                    Some(from) => format!("hippo-mem project move {from}"),
                    None => "hippo-mem project move --from, with that name in quotes your shell leaves alone"
                        .into(),
                };
                let (what, them) = if n == 1 { ("memory stays", "it") } else { ("memories stay", "them") };
                println!("{n} {what} under {}; to bring {them} along: {how}", shell::told(ns));
            }
            println!("restart agents that are running here, so that their hippo sees it");
        }
        Some(ProjectCmd::Move { ids, from }) => {
            let ids = match from {
                Some(f) => {
                    let ids: Vec<i64> = engine.list(&f, usize::MAX, None)?.iter().map(|m| m.id).collect();
                    if ids.is_empty() {
                        anyhow::bail!("nothing was moved: no memory is under {}{STATS}", shell::told(&f));
                    }
                    ids
                }
                None => ids,
            };
            let (mut n, mut refused) = (0, false);
            for id in ids {
                match project::movable(engine.conn(), id, ns)? {
                    None => n += engine.move_to(&[id], ns)?,
                    Some(why) if why == project::already(ns) => println!("#{id} {why}: nothing to move"),
                    Some(why) => {
                        println!("not moved: #{id} {why}");
                        refused = true;
                    }
                }
            }
            anyhow::ensure!(n > 0 || !refused, "nothing was moved");
            if n == 0 {
                return Ok(());
            }
            println!("moved {n} {} to {}", if n == 1 { "memory" } else { "memories" }, shell::told(ns));
        }
    }
    Ok(())
}

fn run_team(engine: &mut Engine, ns: &str, root: &std::path::Path, cmd: TeamCmd) -> Result<()> {
    if !team::shareable(ns) {
        anyhow::bail!("{} is not a project namespace; personal memories are never shared", shell::told(ns));
    }
    let file = team::file_in(root);
    let shown = file.strip_prefix(root).unwrap_or(&file).display().to_string();
    let print_report = |engine: &Engine, r: &team::Report| {
        let only = paths::of_all(engine.conn(), r.written.iter().chain(r.refused.iter().map(|x| &x.0)));
        for m in &r.written {
            println!("  shared  {}", mcp::line_only(m, &only));
        }
        for (m, why) in &r.refused {
            println!("  refused {} (looks like it contains {why})", mcp::line_only(m, &only));
        }
        println!("{shown}: {}", r.summary());
        let _ = team::told(engine, &r.alone);
        if let Ok(Some(said)) = team::take_alone(engine, ns) {
            println!("{said}");
        }
    };
    match cmd {
        TeamCmd::Init { all, yes } => {
            if all && !yes {
                let preview = team::preview_all(engine, ns)?;
                let only = paths::of_all(engine.conn(), preview.iter().map(|x| &x.0));
                println!(
                    "`hippo-mem team init --all` would share these memories of {} in {shown}:",
                    shell::told(ns)
                );
                for (m, why) in &preview {
                    match why {
                        None => println!("  {}", mcp::line_only(m, &only)),
                        Some(w) => {
                            println!("  skip {} (looks like it contains {w})", mcp::line_only(m, &only))
                        }
                    }
                }
                if preview.is_empty() {
                    println!("  (none yet)");
                }
                println!(
                    "and every project memory saved later. Personal (global) memories are never shared.\n\
                     Nothing was written. To go ahead: hippo-mem team init --all --yes"
                );
                return Ok(());
            }
            let r = team::init(engine, ns, root, all)?;
            print_report(engine, &r);
            println!(
                "\nThis repository now shares {} memories of {told}. Commit its two files so teammates get them:\n  \
                 git add {DIR}/{FILE} {DIR}/.gitattributes && git commit -m \"Share project memory\"",
                if all { "all" } else { "the marked" },
                told = shell::told(ns),
                DIR = team::DIR,
                FILE = team::FILE
            );
            if !all {
                println!("Share one: hippo-mem team share <id>, or hippo-mem remember --share \"...\"");
            }
        }
        TeamCmd::Share { ids } => {
            if !file.exists() {
                anyhow::bail!("this repository does not share memories yet: run `hippo-mem team init` first");
            }
            team::share(engine, ns, &ids)?;
            team::rewrite(engine, ns, root, &ids)?;
            let r = team::sync(engine, ns, root)?;
            print_report(engine, &r);
        }
        TeamCmd::Unshare { ids } => {
            let done = team::unshare(engine, ns, &ids)?;
            for id in &ids {
                if done.contains(id) {
                    println!(
                        "#{id} is yours alone: it stays out of the team file until you share it (hippo-mem team share {id})"
                    );
                } else {
                    println!("#{id} is no memory of this project");
                }
            }
            if done.is_empty() || !file.exists() {
                return Ok(());
            }
            let mut r = team::sync(engine, ns, root)?;
            // That was said just now.
            team::told(engine, &done)?;
            r.alone.retain(|i| !done.contains(i));
            print_report(engine, &r);
        }
        TeamCmd::Sync => {
            let r = team::sync(engine, ns, root)?;
            print_report(engine, &r);
        }
        TeamCmd::Status => {
            if !file.exists() {
                println!("{}: not shared (no {shown}). Start with: hippo-mem team init", shell::seen(ns));
                return Ok(());
            }
            let mut r = team::sync(engine, ns, root)?;
            // Said below, not as part of the sync.
            let gone = std::mem::take(&mut r.missing);
            let all = team::shares_all(engine, ns, root)?;
            let ids = team::shared_ids(engine, ns)?;
            let not_yet = team::not_yet(engine, ns)?;
            let (missing, mems): (Vec<_>, Vec<_>) = engine
                .list(ns, usize::MAX, None)?
                .into_iter()
                .filter(|m| ids.contains(&m.id) && !gone.contains(&m.id))
                .partition(|m| not_yet.contains(&m.id));
            println!(
                "{}: shares {} {} in {shown} ({}); last sync: {}",
                shell::seen(ns),
                mems.len(),
                if mems.len() == 1 { "memory" } else { "memories" },
                if all { "every project memory" } else { "only marked ones" },
                match r.summary() {
                    s if !gone.is_empty() && s == "up to date" => "some lines are not in the file".into(),
                    s => s,
                }
            );
            if let Some(why) = team::paused(engine, &engine.own_names(ns), root)? {
                println!("{why}");
            }
            let only = paths::of_all(engine.conn(), &mems);
            for m in &mems {
                println!("  {}", mcp::line_only(m, &only));
            }
            if !missing.is_empty() {
                println!(
                    "Shared in another folder of this project, which could not write its file, so not in this one:"
                );
                for m in &missing {
                    println!("  {}", mcp::line(m));
                }
                let ids: Vec<String> = missing.iter().map(|m| m.id.to_string()).collect();
                println!(
                    "Run `hippo-mem team sync` there. If that folder is gone: hippo-mem team share {}",
                    ids.join(" ")
                );
            }
            if !gone.is_empty() {
                println!("{}", team::not_in_file(&gone));
            }
            for texts in team::stuck(root)? {
                println!(
                    "These replaced each other, by a hippo-mem from before 0.30, so none of them holds for the team:"
                );
                for t in &texts {
                    println!("  {t}");
                }
                println!("To choose one: hippo-mem remember \"<its text>\" --share");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drive_paths_from_git_bash_and_file_uris() {
        assert_eq!(drive_path("/c/src/shop").as_deref(), Some("C:/src/shop"));
        assert_eq!(drive_path("/d:/src/shop").as_deref(), Some("D:/src/shop"));
        assert_eq!(drive_path("/c").as_deref(), Some("C:/"));
        assert_eq!(drive_path("/src/shop"), None);
        assert_eq!(drive_path("C:\\src\\shop"), None);
    }

    #[test]
    fn a_given_namespace_is_taken_as_it_is() {
        let e = Engine::in_memory(None).unwrap();
        let p = find_project(e.conn(), "blog", None);
        assert_eq!((p.ns.as_str(), p.place), ("blog", None));
    }
}
