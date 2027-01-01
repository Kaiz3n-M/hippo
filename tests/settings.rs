//! A setting means the same on every way in: the prompt hook, the MCP server
//! on stdio and over HTTP, and the command line. With both models, made here
//! and tiny: what the reranker says is always 0, so that a score is what the
//! first stage makes of the words two texts share.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

const NOTES: &[&str] = &[
    "The atlas API listens on port 8080",
    "Install packages with pnpm",
    "Staging listens on 8443",
    "User has a ginger cat named Miso",
];

const WORDS: &str = "[PAD] [UNK] [CLS] [SEP] the atlas api listens on port 8080 install packages with pnpm \
    staging 8443 user has a ginger cat named miso who is s vet what does production use which package manager do \
    we of does berlin copilot in and say about it";

struct Home(PathBuf);

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A safetensors file of 32-bit floats.
fn weights(path: &Path, tensors: &[(String, Vec<usize>, Vec<f32>)]) {
    let (mut head, mut data) = (serde_json::Map::new(), Vec::new());
    for (name, shape, v) in tensors {
        assert_eq!(shape.iter().product::<usize>(), v.len());
        let at = data.len();
        data.extend(v.iter().flat_map(|x| x.to_le_bytes()));
        head.insert(name.clone(), json!({"dtype": "F32", "shape": shape, "data_offsets": [at, data.len()]}));
    }
    let mut head = Value::Object(head).to_string();
    while !head.len().is_multiple_of(8) {
        head.push(' ');
    }
    let mut out = (head.len() as u64).to_le_bytes().to_vec();
    out.extend(head.bytes());
    out.extend(data);
    std::fs::write(path, out).unwrap();
}

fn models(dir: &Path) {
    let words: Vec<&str> = WORDS.split_whitespace().collect();
    let mut vocab = serde_json::Map::new();
    for w in &words {
        let next = vocab.len();
        vocab.entry(*w).or_insert(json!(next));
    }
    let n = vocab.len();
    let special = |w: &str, id: usize| {
        json!({"id": id, "content": w, "single_word": false, "lstrip": false, "rstrip": false,
               "normalized": false, "special": true})
    };
    let sep = json!({"SpecialToken": {"id": "[SEP]", "type_id": 0}});
    let cls = json!({"SpecialToken": {"id": "[CLS]", "type_id": 0}});
    let a = json!({"Sequence": {"id": "A", "type_id": 0}});
    let tokenizer = json!({
        "version": "1.0", "truncation": null, "padding": null,
        "added_tokens": words[..4].iter().enumerate().map(|(i, w)| special(w, i)).collect::<Vec<_>>(),
        "normalizer": {"type": "BertNormalizer", "clean_text": true, "handle_chinese_chars": true,
                       "strip_accents": null, "lowercase": true},
        "pre_tokenizer": {"type": "BertPreTokenizer"},
        "post_processor": {"type": "TemplateProcessing", "single": [cls, a, sep],
            "pair": [cls, a, sep, {"Sequence": {"id": "B", "type_id": 1}}, {"SpecialToken": {"id": "[SEP]", "type_id": 1}}],
            "special_tokens": {"[CLS]": {"id": "[CLS]", "ids": [2], "tokens": ["[CLS]"]},
                               "[SEP]": {"id": "[SEP]", "ids": [3], "tokens": ["[SEP]"]}}},
        "decoder": {"type": "WordPiece", "prefix": "##", "cleanup": true},
        "model": {"type": "WordPiece", "unk_token": "[UNK]", "continuing_subword_prefix": "##",
                  "max_input_chars_per_word": 100, "vocab": vocab},
    })
    .to_string();
    let folder = |name: &str, config: Value| {
        let d = dir.join(name);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("tokenizer.json"), &tokenizer).unwrap();
        std::fs::write(d.join("config.json"), config.to_string()).unwrap();
        d.join("model.safetensors")
    };
    // A word is like itself and like no other.
    let own = (0..n * n).map(|i| if i / n == i % n { 1.0 } else { 0.0 }).collect();
    let f = folder("embedder", json!({"model_type": "model2vec", "normalize": true, "hidden_dim": n}));
    weights(&f, &[("embeddings".into(), vec![n, n], own)]);

    let h = 8;
    let f = folder(
        "reranker",
        json!({"vocab_size": n, "hidden_size": h, "num_hidden_layers": 1, "num_attention_heads": 1,
            "intermediate_size": h, "hidden_act": "gelu", "max_position_embeddings": 128, "type_vocab_size": 2,
            "layer_norm_eps": 1e-12}),
    );
    let zero = |name: &str, shape: &[usize]| {
        (name.to_string(), shape.to_vec(), vec![0f32; shape.iter().product::<usize>()])
    };
    let mut t = vec![
        zero("bert.embeddings.word_embeddings.weight", &[n, h]),
        zero("bert.embeddings.position_embeddings.weight", &[128, h]),
        zero("bert.embeddings.token_type_embeddings.weight", &[2, h]),
        zero("classifier.weight", &[1, h]),
        zero("classifier.bias", &[1]),
    ];
    let layer = "bert.encoder.layer.0";
    for m in [
        format!("{layer}.attention.self.query"),
        format!("{layer}.attention.self.key"),
        format!("{layer}.attention.self.value"),
        format!("{layer}.attention.output.dense"),
        format!("{layer}.intermediate.dense"),
        format!("{layer}.output.dense"),
        "bert.pooler.dense".into(),
    ] {
        t.push(zero(&format!("{m}.weight"), &[h, h]));
        t.push(zero(&format!("{m}.bias"), &[h]));
    }
    for m in [
        "bert.embeddings.LayerNorm".to_string(),
        format!("{layer}.attention.output.LayerNorm"),
        format!("{layer}.output.LayerNorm"),
    ] {
        t.push(zero(&format!("{m}.weight"), &[h]));
        t.push(zero(&format!("{m}.bias"), &[h]));
    }
    weights(&f, &t);
}

type Env<'a> = &'a [(&'a str, &'a str)];

impl Home {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("hippo-settings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("shop/.git")).unwrap();
        let t = Self(dunce::canonicalize(&root).unwrap());
        models(&t.0.join("m"));
        for n in NOTES {
            t.run(&["remember", n], "", &[]);
        }
        t
    }

    fn command(&self, args: &[&str], env: Env) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hippo-mem"));
        for (k, _) in std::env::vars_os() {
            if k.to_string_lossy().starts_with("HIPPO_") {
                c.env_remove(k);
            }
        }
        c.args(args)
            .current_dir(self.0.join("shop"))
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("HIPPO_HOME", self.0.join("h"))
            .env("HIPPO_MODEL", self.0.join("m/embedder"))
            .env("HIPPO_RERANKER", self.0.join("m/reranker"))
            .env("HIPPO_NO_ENCODER", "1")
            .env_remove("CLAUDE_CONFIG_DIR")
            .env_remove("CLAUDE_CODE_SESSION_ID")
            .envs(env.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        c
    }

    fn run(&self, args: &[&str], stdin: &str, env: Env) -> String {
        let mut child = self.command(args, env).spawn().unwrap();
        child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        let o = child.wait_with_output().unwrap();
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(o.status.success() && !err.contains("continuing without"), "{args:?}: {err}");
        String::from_utf8(o.stdout).unwrap()
    }

    fn hook(&self, prompt: &str, env: Env) -> String {
        let input = json!({"prompt": prompt, "cwd": self.0.join("shop")});
        self.run(&["hook", "prompt"], &input.to_string(), env)
    }

    fn stdio(&self, query: &str, env: Env) -> String {
        let mut child = Stop(self.command(&["serve"], env).spawn().unwrap());
        let mut stdin = child.0.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.0.stdout.take().unwrap());
        let mut said = String::new();
        for (m, answered) in asks(query) {
            writeln!(stdin, "{m}").unwrap();
            if answered {
                said.clear();
                stdout.read_line(&mut said).unwrap();
            }
        }
        reply(&said)
    }

    fn http(&self, query: &str, env: Env) -> String {
        let mut child = Stop(
            self.command(&["serve", "--http", "127.0.0.1:0"], env).env("HIPPO_TOKEN", "t0k").spawn().unwrap(),
        );
        let mut lines = BufReader::new(child.0.stderr.take().unwrap()).lines();
        let url = lines
            .find_map(|l| Some(l.unwrap().split_once("MCP over HTTP at ")?.1.trim().to_string()))
            .expect("the address");
        let denied = ureq::post(&url).send("{}").unwrap_err();
        assert!(matches!(denied, ureq::Error::StatusCode(401)), "{denied}");
        let (mut session, mut said) = (None, String::new());
        for (m, answered) in asks(query) {
            let mut r = ureq::post(&url)
                .header("authorization", "Bearer t0k")
                .header("content-type", "application/json")
                .header("accept", "application/json, text/event-stream");
            if let Some(s) = &session {
                r = r.header("mcp-session-id", s);
            }
            let got = r.send(m.to_string()).unwrap();
            if let Some(s) = got.headers().get("mcp-session-id") {
                session = Some(s.to_str().unwrap().to_string());
            }
            if answered {
                said = BufReader::new(got.into_body().into_reader())
                    .lines()
                    .map(|l| l.unwrap())
                    .find_map(|l| Some(l.strip_prefix("data:")?.trim().to_string()).filter(|l| !l.is_empty()))
                    .expect("an answer");
            }
        }
        reply(&said)
    }
}

/// A server, stopped with the test.
struct Stop(Child);

impl Drop for Stop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn asks(query: &str) -> [(Value, bool); 3] {
    [
        (
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18",
                "capabilities":{},"clientInfo":{"name":"t","version":"0"}}}),
            true,
        ),
        (json!({"jsonrpc":"2.0","method":"notifications/initialized"}), false),
        (
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"recall",
                "arguments":{"query": query}}}),
            true,
        ),
    ]
}

fn reply(line: &str) -> String {
    let v: Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("{e}: {line}"));
    v["result"]["content"][0]["text"].as_str().unwrap_or_else(|| panic!("{line}")).to_string()
}

/// The stored notes `out` shows.
fn shown(out: &str) -> Vec<&'static str> {
    NOTES.iter().copied().filter(|n| out.contains(n)).collect()
}

const PORT: &str = "which port does the atlas api listens on";

#[test]
fn the_threshold_counts_on_every_way_in() {
    let t = Home::new("threshold");
    for (env, some) in [
        (&[][..], true),
        (&[("HIPPO_THRESHOLD", "-5.6")][..], true),
        (&[("HIPPO_THRESHOLD", "2")][..], true),
        (&[("HIPPO_THRESHOLD", "30")][..], false),
        // Each scorer by its own numbers.
        (&[("HIPPO_NO_RERANK", "1"), ("HIPPO_THRESHOLD", "1.1")][..], true),
        (&[("HIPPO_NO_RERANK", "1"), ("HIPPO_THRESHOLD", "9")][..], false),
        (&[("HIPPO_NO_MODEL", "1"), ("HIPPO_THRESHOLD", "0.4")][..], true),
        (&[("HIPPO_NO_MODEL", "1"), ("HIPPO_THRESHOLD", "9")][..], false),
    ] {
        // Without it the server adds what is close to what matches, and the command
        // shows that where nothing matches.
        let strict: Vec<_> = env.iter().copied().chain([("HIPPO_STRICT", "1")]).collect();
        for (way, out) in [
            ("hook", t.hook(PORT, env)),
            ("command", t.run(&["recall", PORT], "", &strict)),
            ("server", t.stdio(PORT, &strict)),
            ("http", t.http(PORT, &strict)),
        ] {
            assert_eq!(shown(&out).contains(&NOTES[0]), some, "{way} {env:?}: {out}");
            assert!(some || shown(&out).is_empty(), "{way} {env:?}: {out}");
        }
    }
    // The flag, as setup may have written it into the hook's command.
    let input = json!({"prompt": PORT, "cwd": t.0.join("shop")}).to_string();
    assert_eq!(t.run(&["--threshold", "30", "hook", "prompt"], &input, &[]), "");
}

/// A low threshold must not bring in what the reranker was never asked about.
#[test]
fn a_low_threshold_does_not_let_everything_into_a_prompt() {
    let t = Home::new("low");
    let env = [("HIPPO_THRESHOLD", "-9"), ("HIPPO_STRICT", "1")];
    for ask in ["say it about berlin and copilot", "what is the vet of production"] {
        assert_eq!(t.run(&["recall", ask], "", &env).trim(), "no memory", "{ask}");
        assert_eq!(t.hook(ask, &env), "", "{ask}");
    }
}

#[test]
fn the_other_settings_count_on_every_way_in() {
    let t = Home::new("others");
    let mut wrong = Vec::new();
    // Asked for, the note, and whether it is shown without the setting and with it.
    for (ask, note, name, off, on) in [
        ("who is the vet of the ginger cat named Miso?", 3, "HIPPO_NO_ATTRIBUTE_CHECK", false, true),
        ("which port does production listens on?", 2, "HIPPO_NO_QUALIFIER_CHECK", false, true),
        ("does Copilot install packages with pnpm?", 1, "HIPPO_NAME_CHECK", true, false),
        ("which package manager do we use?", 1, "HIPPO_NO_GLOSSARY", true, false),
        (PORT, 0, "HIPPO_NO_RERANK", true, true),
        (PORT, 0, "HIPPO_NO_MODEL", true, true),
        (PORT, 0, "HIPPO_STRICT", true, true),
    ] {
        for (env, want) in [(&[][..], off), (&[(name, "1")][..], on)] {
            let strict: Vec<_> = env.iter().copied().chain([("HIPPO_STRICT", "1")]).collect();
            for (way, out) in [
                ("hook", t.hook(ask, env)),
                ("command", t.run(&["recall", ask], "", &strict)),
                ("server", t.stdio(ask, &strict)),
            ] {
                if out.contains(NOTES[note]) != want {
                    wrong.push(format!("{ask} {env:?} {way}: {out}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
