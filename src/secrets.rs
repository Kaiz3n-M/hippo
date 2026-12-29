//! Secrets in memory text: API keys, tokens, private keys, passwords.
//!
//! Memories are put in front of the model on every prompt and exported as
//! plain text, so a credential must not become one. Every write path stores
//! the text with the secret value replaced by `[redacted]` (the capture hook
//! skips such statements altogether), and `hippo-mem scan` finds the ones stored
//! before this existed.
//!
//! The rules favour precision, in the spirit of gitleaks and trufflehog:
//! tokens with a known shape (a provider prefix, a JWT, a key block) are
//! caught as such; anything else needs a keyword ("password", "api key",
//! "token"...) right before an assignment or "is", and a value that looks
//! like a credential rather than a word, a number, a path or a variable
//! name. `eval/secrets/` holds the corpus that keeps both sides honest.

use regex::Regex;
use std::sync::OnceLock;

/// What replaces a secret value in stored text.
pub const MASK: &str = "[redacted]";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: &'static str,
    /// Byte range of the secret value in the text.
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Copy)]
enum Check {
    /// The shape is enough.
    None,
    /// Looks random: Shannon entropy of at least this many bits per char.
    Entropy(f32),
    /// Random with letters and digits, both cases (OpenAI-style keys).
    Mixed,
    /// A keyword followed by a value (see `plausible`).
    Generic,
    /// The value where a tool or file takes a password (`curl -u user:...`).
    Password,
    /// As `Entropy`, with a digit in it: not words joined by hyphens.
    Digits(f32),
    /// The password part of `scheme://user:password@host`.
    UrlPassword,
    /// `Password=` in a connection string with a server or user next to it.
    ConnString,
}

struct Rule {
    kind: &'static str,
    /// Compiled on first use: most text never needs most rules.
    src: String,
    re: OnceLock<Regex>,
    /// Capture group holding the secret (0: the whole match).
    group: usize,
    check: Check,
}

const KEYWORDS: &str = r"password|passwd|passcode|passphrase|pwd|pin|secret|token|api[_ .-]?key|apikey|access[_ .-]?key|secret[_ .-]?key|private[_ .-]?key|client[_ .-]?secret|auth[_ .-]?token|access[_ .-]?token|refresh[_ .-]?token|bearer[_ .-]?token|credentials?";

fn rules() -> &'static [Rule] {
    static R: OnceLock<Vec<Rule>> = OnceLock::new();
    R.get_or_init(|| {
        let generic = format!(
            r#"(?i)(?:^|[^a-z0-9])({KEYWORDS})(s|_[a-z0-9_]{{1,24}})?["']?(?:\s+(?:for|of|on)(?:\s+[a-z0-9_.\-]+){{1,3}}?)?(\s+(?:(?:is|was|were|has\s+been|have\s+been)\s+)?(?:now\s+)?(?:changed|set|reset|rotated|updated)\s+to\s+|\s+(?:is|are|was|to)\s+|\s*\*{{0,2}}(?:=|:|:=|=>|->)\*{{0,2}}\s*)["'`]?([^\s"'`,;&<>()\[\]{{}}]+)"#
        );
        // dbPassword, clientSecret, "accessToken": the keyword starts at a capital.
        let camel = r#"\b[a-z][A-Za-z0-9]{0,30}(Password|Passwd|Passphrase|Secret|Token|ApiKey|AccessKey|SecretKey|PrivateKey)()["']?(\s*(?:=|:|:=|=>|->)\s*)["'`]?([^\s"'`,;&<>()\[\]{}]+)"#;
        // PGPASSWORD, DB_PASS.
        let pass = r#"(?i)(?:^|[^a-z0-9])(?:[a-z0-9]+_)*(pgpassword|pass)()["']?(\s*(?:=|:)\s*)["'`]?([^\s"'`,;&<>()\[\]{}]+)"#;
        let flag = r#"(?i)(?:^|\s)--(password|passwd|token|api-key|secret|client-secret)()(=|\s+)["']?([^\s"'`,;&<>()]+)"#;
        let mk = |kind, re: &str, group, check| Rule { kind, src: re.to_string(), re: OnceLock::new(), group, check };
        use Check::*;
        vec![
            mk(
                "private key",
                r"-----BEGIN[ A-Z0-9]*PRIVATE KEY(?: BLOCK)?-----[\sA-Za-z0-9+/=:,\-\\]*?[A-Za-z0-9+/=]{20,}(?s:.*?)(?:-----END[ A-Z0-9]*PRIVATE KEY(?: BLOCK)?-----|\z)",
                0,
                None,
            ),
            mk("AWS access key", r"\b(?:AKIA|ASIA|ABIA|ACCA|AIDA|AROA|AIPA|ANPA|ANVA|APKA)[A-Z0-9]{16}\b", 0, Entropy(3.0)),
            mk(
                "AWS secret key",
                r#"(?i)aws[a-z0-9_ .\-]{0,25}(?:secret|private)[a-z0-9_ .\-]{0,25}["']?\s*(?:\s(?:is|was)\s|=|:|:=|=>)\s*["']?([A-Za-z0-9/+]{40})(?:[^A-Za-z0-9/+=]|$)"#,
                1,
                Entropy(3.5),
            ),
            // The key beside its id, as `aws configure` asks for them.
            mk(
                "AWS secret key",
                r"\b(?:AKIA|ASIA)[A-Z0-9]{16}\b[^A-Za-z0-9/+][^\n]{0,30}?[^A-Za-z0-9/+]([A-Za-z0-9/+]{40})(?:[^A-Za-z0-9/+=]|$)",
                1,
                Entropy(4.0),
            ),
            mk("GitHub token", r"\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{36,255}\b", 0, Entropy(3.0)),
            mk("GitHub token", r"\bgithub_pat_[A-Za-z0-9_]{40,255}\b", 0, Entropy(3.0)),
            mk("GitLab token", r"\b(?:glpat|glptt|gldt|glrt|glcbt|glft|glsoat|gloas)-[A-Za-z0-9_\-]{20,}", 0, Entropy(3.0)),
            mk("Slack token", r"\b(?:xoxe\.)?xox[abeposr]-[A-Za-z0-9\-]{10,}", 0, Entropy(3.0)),
            mk("Slack token", r"\bxapp-[0-9]-[A-Za-z0-9\-]{20,}", 0, Entropy(3.0)),
            mk("Slack webhook", r"https://hooks\.slack\.com/(?:services|workflows|triggers)/[A-Za-z0-9/_\-]{20,}", 0, None),
            mk(
                "Discord webhook",
                r"https://(?:ptb\.|canary\.)?discord(?:app)?\.com/api/webhooks/\d+/[A-Za-z0-9_\-]{20,}",
                0,
                None,
            ),
            mk("Stripe key", r"\b(?:sk|rk)_(?:live|test)_[A-Za-z0-9]{16,}\b", 0, Entropy(3.0)),
            mk("Stripe webhook secret", r"\bwhsec_[A-Za-z0-9]{24,}\b", 0, Entropy(3.0)),
            mk("Anthropic key", r"\bsk-ant-[A-Za-z0-9_\-]{20,}", 0, Entropy(3.0)),
            mk("OpenAI key", r"\bsk-(?:proj-|svcacct-|admin-)?[A-Za-z0-9_\-]{20,}", 0, Mixed),
            // OpenRouter, DeepSeek and others: lowercase hex.
            mk("API key", r"\bsk-(?:or-v1-[a-f0-9]{64}|[a-f0-9]{32,64})\b", 0, Digits(3.0)),
            mk("API key", r"\b(?:gsk_[A-Za-z0-9]{40,}|xai-[A-Za-z0-9]{60,}|pplx-[A-Za-z0-9]{40,}|r8_[A-Za-z0-9]{37})\b", 0, Digits(3.0)),
            mk("API key", r"\bNRAK-[A-Z0-9]{27}\b|\bPMAK-[a-f0-9]{24}-[a-f0-9]{34}\b|\bHRKU-[A-Za-z0-9_\-]{36,}", 0, Digits(3.0)),
            mk("access token", r"\b(?:dckr_(?:pat|oat)_[A-Za-z0-9_\-]{27,}|glsa_[A-Za-z0-9]{32}_[a-f0-9]{8}|figd_[A-Za-z0-9_\-]{40,})", 0, Digits(3.0)),
            mk("access token", r"\b(?:ntn_[A-Za-z0-9]{40,}|secret_[A-Za-z0-9]{43}|sbp_[a-f0-9]{40}|pul-[a-f0-9]{40}|rubygems_[a-f0-9]{48})\b", 0, Digits(3.0)),
            mk("access token", r"\b(?:tskey-[a-z]+-[A-Za-z0-9]+-[A-Za-z0-9]{20,}|pscale_(?:pw|tkn)_[A-Za-z0-9_\-]{32,}|dp\.(?:pt|st|ct|sa)\.[A-Za-z0-9._\-]{40,})", 0, Digits(3.0)),
            mk("access token", r"\b(?:sntrys_eyJ[A-Za-z0-9+/=_\-]{40,}|ops_eyJ[A-Za-z0-9+/=_\-]{40,}|sk\.eyJ[A-Za-z0-9_\-]{20,}\.[A-Za-z0-9_\-]{20,}|fm2_[A-Za-z0-9+/=]{60,})", 0, Digits(3.0)),
            mk("access token", r"\b[A-Za-z0-9]{14}\.atlasv1\.[A-Za-z0-9_\-]{60,}|\bsq0(?:atp|csp)-[A-Za-z0-9_\-]{22,}|\bre_[A-Za-z0-9]{8}_[A-Za-z0-9]{24}\b", 0, Digits(3.0)),
            mk("age key", r"\bAGE-SECRET-KEY-1[A-Z0-9]{58}\b", 0, None),
            mk("Google API key", r"\bAIza[0-9A-Za-z_\-]{35}", 0, Entropy(3.0)),
            mk("Google OAuth secret", r"\bGOCSPX-[A-Za-z0-9_\-]{20,}", 0, Entropy(3.0)),
            mk("Google OAuth token", r"\bya29\.[0-9A-Za-z_\-]{30,}", 0, Entropy(3.0)),
            mk("JWT", r"\beyJ[A-Za-z0-9_\-]{8,}\.eyJ[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}", 0, None),
            mk("npm token", r"\bnpm_[A-Za-z0-9]{36}\b", 0, Entropy(3.0)),
            mk("PyPI token", r"\bpypi-AgE[A-Za-z0-9_\-]{50,}", 0, None),
            mk("Hugging Face token", r"\bhf_[A-Za-z0-9]{34,}\b", 0, Entropy(3.5)),
            mk("SendGrid key", r"\bSG\.[A-Za-z0-9_\-]{16,}\.[A-Za-z0-9_\-]{30,}", 0, Entropy(3.0)),
            mk("DigitalOcean token", r"\bdo[opr]_v1_[a-f0-9]{64}\b", 0, None),
            mk("Shopify token", r"\bshp(?:at|ss|ca|pa)_[a-fA-F0-9]{32}\b", 0, None),
            mk("Vault token", r"\bhv[sb]\.[A-Za-z0-9_\-]{24,}", 0, Entropy(3.0)),
            mk("Databricks token", r"\bdapi[a-f0-9]{32}\b", 0, None),
            mk("Telegram bot token", r"\b\d{8,10}:AA[A-Za-z0-9_\-]{33}", 0, None),
            mk("Mailgun key", r"\bkey-[0-9a-f]{32}\b", 0, Entropy(3.0)),
            mk("Twilio key", r"\bSK[0-9a-f]{32}\b", 0, Entropy(3.0)),
            mk("Linear key", r"\blin_api_[A-Za-z0-9]{40}\b", 0, None),
            mk("Atlassian token", r"\bATATT3[A-Za-z0-9_\-=]{60,}", 0, None),
            mk("Azure storage key", r"(?i)AccountKey=([A-Za-z0-9+/]{40,}={0,2})", 1, Entropy(3.5)),
            mk(
                "password in URL",
                r"\b[a-zA-Z][a-zA-Z0-9+.\-]{1,20}://([^\s:/@?#]{0,64}):([^\s/@?#]{1,128})@[A-Za-z0-9.\-\[]",
                2,
                UrlPassword,
            ),
            mk("token in URL", r"\b[a-z][a-z0-9+.\-]{1,20}://([A-Za-z0-9_\-]{20,}):?@[A-Za-z0-9.\-]", 1, Digits(3.0)),
            mk("signature in URL", r"[?&](?:sig|X-Amz-Signature)=([A-Za-z0-9%+/=_\-]{20,})", 1, Digits(3.0)),
            mk("password in connection string", r#"(?i)(?:^|[;\s"'])(?:password|pwd)\s*=\s*([^;'"\s]{3,})"#, 1, ConnString),
            mk("bearer token", r"(?i)\bbearer\s+([A-Za-z0-9\-._~+/]{20,}=*)", 1, Digits(3.0)),
            mk("basic auth", r"(?i)\bauthorization:?\s*basic\s+([A-Za-z0-9+/]{12,}={0,2})", 1, Entropy(2.5)),
            mk("basic auth", r"(?i)(?:^|[\s:])_auth\s*=\s*([A-Za-z0-9+/]{16,}={0,2})", 1, Digits(2.5)),
            mk("authorization header", r#"(?i)\bauthorization["']?\s*:\s*["']?([A-Za-z0-9_\-.]{20,})"#, 1, Digits(3.0)),
            mk("password in a command", r#"(?:^|\s)(?:-u|--user)[ =]?["']?[^\s:"']{1,64}:([^\s"']{4,})"#, 1, Password),
            mk("password in a command", r#"\bsshpass\s+-p\s*["']?([^\s"']{4,})"#, 1, Password),
            mk("password in a command", r#"\bmysql(?:dump|admin)?\s[^\n|;]{0,80}?\s-p([^\s"']{4,})"#, 1, Password),
            mk("password in netrc", r"\blogin\s+\S+\s+password\s+(\S{4,})", 1, Password),
            mk("secret", &generic, 4, Generic),
            mk("secret", camel, 4, Generic),
            mk("secret", pass, 4, Generic),
            // STRIPE_KEY=, ENCRYPTION_KEY=: only a long random value.
            mk("secret", r#"\b[A-Z][A-Z0-9_]*_KEY["']?\s*[=:]\s*["']?([A-Za-z0-9+/]{24,}={0,2})(?:[^A-Za-z0-9_\-]|$)"#, 1, Digits(3.5)),
            mk(
                "secret",
                r"(?i)\b(?:token|api[_ -]?key|secret|password)\s+([A-Za-z0-9_\-+/=]{20,})",
                1,
                Mixed,
            ),
            mk("secret", flag, 4, Generic),
        ]
    })
}

/// Lowercase text one of which a rule of this kind cannot match without.
/// Checking these first keeps a hook from compiling forty regexes for a
/// sentence about pnpm.
fn triggers(kind: &str) -> &'static [&'static str] {
    match kind {
        "private key" => &["private key"],
        "AWS access key" => &["akia", "asia", "abia", "acca", "aida", "aroa", "aipa", "anpa", "anva", "apka"],
        "AWS secret key" => &["aws", "akia", "asia"],
        "GitHub token" => &["ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_"],
        "GitLab token" => &["glpat-", "glptt-", "gldt-", "glrt-", "glcbt-", "glft-", "glsoat-", "gloas-"],
        "API key" => &["sk-", "gsk_", "xai-", "pplx-", "r8_", "nrak-", "pmak-", "hrku-"],
        "access token" => &[
            "dckr_",
            "glsa_",
            "figd_",
            "ntn_",
            "secret_",
            "sbp_",
            "pul-",
            "rubygems_",
            "tskey-",
            "pscale_",
            "dp.",
            "sntrys_",
            "ops_eyj",
            "sk.eyj",
            "fm2_",
            ".atlasv1.",
            "sq0",
            "re_",
        ],
        "age key" => &["age-secret-key-"],
        "Slack token" => &["xox", "xapp-"],
        "Slack webhook" => &["hooks.slack.com"],
        "Discord webhook" => &["discord"],
        "Stripe key" => &["sk_live_", "sk_test_", "rk_live_", "rk_test_"],
        "Stripe webhook secret" => &["whsec_"],
        "Anthropic key" => &["sk-ant-"],
        "OpenAI key" => &["sk-"],
        "Google API key" => &["aiza"],
        "Google OAuth secret" => &["gocspx-"],
        "Google OAuth token" => &["ya29."],
        "JWT" => &["eyj"],
        "npm token" => &["npm_"],
        "PyPI token" => &["pypi-"],
        "Hugging Face token" => &["hf_"],
        "SendGrid key" => &["sg."],
        "DigitalOcean token" => &["_v1_"],
        "Shopify token" => &["shpat_", "shpss_", "shpca_", "shppa_"],
        "Vault token" => &["hvs.", "hvb."],
        "Databricks token" => &["dapi"],
        "Telegram bot token" => &[":aa"],
        "Mailgun key" => &["key-"],
        "Twilio key" => &["sk"],
        "Linear key" => &["lin_api_"],
        "Atlassian token" => &["atatt3"],
        "Azure storage key" => &["accountkey="],
        "password in URL" | "token in URL" => &["://"],
        "signature in URL" => &["sig=", "signature="],
        "authorization header" => &["authorization"],
        "password in a command" => &["-u", "--user", "sshpass", "mysql"],
        "password in netrc" => &["login"],
        "password in connection string" => &["password", "pwd"],
        "bearer token" => &["bearer"],
        "basic auth" => &["basic", "_auth"],
        _ => &["pass", "pwd", "pin", "secret", "token", "key", "credential"],
    }
}

/// Secrets in `text`, by position, without overlaps.
pub fn find(text: &str) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    let lower = text.to_ascii_lowercase();
    for r in rules() {
        if !triggers(r.kind).iter().any(|t| lower.contains(t)) {
            continue;
        }
        let re = r.re.get_or_init(|| Regex::new(&r.src).expect("valid rule"));
        for c in re.captures_iter(text) {
            let Some(m) = c.get(r.group) else { continue };
            let v = m.as_str();
            let ok = match r.check {
                Check::None => !placeholder(v),
                Check::Entropy(min) => !placeholder(v) && entropy(v) >= min,
                Check::Digits(min) => {
                    !placeholder(v)
                        && entropy(v) >= min
                        && v.bytes().any(|b| b.is_ascii_digit())
                        && !c[0].contains("PUBLIC_KEY")
                }
                // `docker run -u 1000:1000` gives a group, not a password.
                Check::Password => {
                    !v.bytes().all(|b| b.is_ascii_digit()) && plausible("password", "", "=", v)
                }
                Check::Mixed => {
                    !placeholder(v)
                        && entropy(v) >= 3.5
                        && v.bytes().any(|b| b.is_ascii_digit())
                        && v.bytes().any(|b| b.is_ascii_uppercase())
                        && v.bytes().any(|b| b.is_ascii_lowercase())
                }
                Check::Generic => {
                    let kw = c.get(1).map_or("", |m| m.as_str());
                    let suffix = c.get(2).map_or("", |m| m.as_str());
                    let sep = c.get(3).map_or("", |m| m.as_str());
                    plausible(kw, suffix, sep, v)
                }
                Check::UrlPassword => {
                    let user = c.get(1).map_or("", |m| m.as_str());
                    !placeholder(v) && !v.eq_ignore_ascii_case(user) && v.len() >= 3
                }
                Check::ConnString => conn_context(text) && !placeholder(v) && v.len() >= 3,
            };
            if !ok {
                continue;
            }
            let end = match r.check {
                Check::Generic => rest_of_value(text, m.start(), m.end()),
                Check::UrlPassword => rest_of_password(text, m.end()),
                _ => m.end(),
            };
            let (start, end) = trim_value(text, m.start(), end);
            if start < end {
                out.push(Finding { kind: r.kind, start, end });
            }
        }
    }
    out.sort_by_key(|f| (f.start, std::cmp::Reverse(f.end)));
    let mut merged: Vec<Finding> = Vec::new();
    for f in out {
        match merged.last_mut() {
            Some(l) if f.start < l.end => l.end = l.end.max(f.end),
            _ => merged.push(f),
        }
    }
    merged
}

/// `text` with each secret value replaced by `MASK`, and the kinds found.
pub fn redact(text: &str) -> (String, Vec<&'static str>) {
    let found = find(text);
    if found.is_empty() {
        return (text.to_string(), Vec::new());
    }
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    let mut kinds: Vec<&'static str> = Vec::new();
    for f in &found {
        out.push_str(&text[at..f.start]);
        out.push_str(MASK);
        at = f.end;
        if !kinds.contains(&f.kind) {
            kinds.push(f.kind);
        }
    }
    out.push_str(&text[at..]);
    (out, kinds)
}

/// A memory's fields as they may be stored (see `redact_memory`).
#[derive(Debug, Clone, PartialEq)]
pub struct Clean {
    pub text: String,
    pub key: Option<String>,
    pub tags: Vec<String>,
    pub kinds: Vec<&'static str>,
}

/// A memory without its secrets: masked in the text; a key or tag that
/// holds one is left out (two masked keys would be the same key, and one
/// memory would replace the other). A text that is only a value is judged
/// with its key: "hunter2-Zx" under `staging.db.password`.
pub fn redact_memory(text: &str, key: Option<&str>, tags: &[String]) -> Clean {
    let (mut text, mut kinds) = redact(text);
    let mut add = |found: Vec<Finding>| {
        let any = !found.is_empty();
        for f in found {
            if !kinds.contains(&f.kind) {
                kinds.push(f.kind);
            }
        }
        any
    };
    let key = key.filter(|k| !add(find(k))).map(str::to_string);
    let tags = tags.iter().filter(|t| !add(find(t))).cloned().collect();
    if let Some(k) = key.as_deref().filter(|_| !text.trim().contains(char::is_whitespace)) {
        let named = format!("{k}: {}", text.trim());
        if add(find(&named).into_iter().filter(|f| f.start == k.len() + 2).collect()) {
            text = MASK.to_string();
        }
    }
    Clean { text, key, tags, kinds }
}

/// Kinds as a phrase for messages: "a GitHub token and a password in URL".
pub fn describe(kinds: &[&str]) -> String {
    let v: Vec<String> = kinds.iter().map(|k| format!("a {k}")).collect();
    match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]),
    }
}

/// Where a value found up to `end` really ends. The rules stop at characters
/// that usually close a value ("password=x&user=y"), but a password can hold
/// them, and the half behind one must not stay: to the closing quote if it
/// is quoted, else over what follows without a space, unless that names
/// another field.
fn rest_of_value(text: &str, start: usize, end: usize) -> usize {
    let rest = &text[end..];
    if let Some(q) = text[..start].chars().next_back().filter(|c| matches!(c, '"' | '\'' | '`')) {
        let close = rest.find([q, '\n']).filter(|&i| i <= 100 && rest[i..].starts_with(q));
        return close.map_or(end, |i| end + i);
    }
    let tail = &rest[..rest.find(char::is_whitespace).unwrap_or(rest.len())];
    let mut c = tail.chars();
    let joined =
        c.next().is_some_and(|c| "&,;<>('".contains(c)) && c.next().is_some_and(char::is_alphanumeric);
    if joined && !tail.contains(['=', ':', '"', '/']) { end + tail.len() } else { end }
}

/// The same for a password in a URL, which ends at the last "@" before the
/// path.
fn rest_of_password(text: &str, end: usize) -> usize {
    let rest = &text[end..];
    let host =
        &rest[..rest.find(|c: char| c.is_whitespace() || "/?#\"'`<>,;)".contains(c)).unwrap_or(rest.len())];
    end + host.rfind('@').unwrap_or(0)
}

/// Trailing punctuation that ends a sentence is not part of the value.
fn trim_value(text: &str, start: usize, mut end: usize) -> (usize, usize) {
    while end > start && matches!(text.as_bytes()[end - 1], b'.' | b',' | b'!' | b'?' | b':' | b')') {
        // Keep base64 padding and a dot inside the value ("a.b").
        end -= 1;
    }
    (start, end)
}

/// Shannon entropy in bits per character.
pub fn entropy(s: &str) -> f32 {
    let mut counts = [0u32; 256];
    let mut n = 0u32;
    for b in s.bytes() {
        counts[b as usize] += 1;
        n += 1;
    }
    if n == 0 {
        return 0.0;
    }
    let n = n as f32;
    counts.iter().filter(|&&c| c > 0).map(|&c| c as f32 / n).map(|p| -p * p.log2()).sum()
}

/// Documentation stand-ins: `<password>`, `${TOKEN}`, `xxxx`, `AKIA...EXAMPLE`.
fn placeholder(v: &str) -> bool {
    let l = v.to_ascii_lowercase();
    const WORDS: &[&str] = &[
        "example",
        "xxxx",
        "****",
        "....",
        "redacted",
        "placeholder",
        "changeme",
        "change_me",
        "your_",
        "your-",
        "yourpass",
        "yourtoken",
        "yourkey",
        "dummy",
        "sample",
        "<",
        ">",
        "...",
        "{{",
        "process.env",
        "os.environ",
        "getenv",
    ];
    if WORDS.iter().any(|w| l.contains(w)) {
        return true;
    }
    // How a password is kept, not what it is.
    const HOW: &[&str] = &["base64", "argon2", "sha256", "sha512", "utf8", "utf-8"];
    if HOW
        .iter()
        .any(|w| l.strip_prefix(w).is_some_and(|r| r.len() < 10 && !r.bytes().any(|b| b.is_ascii_digit())))
    {
        return true;
    }
    if l.starts_with(['$', '%', '{', '@', '*', '!']) || l.starts_with("arn:") {
        return true;
    }
    let mut chars = l.chars();
    let first = chars.next();
    // One character repeated.
    if first.is_some_and(|f| chars.all(|c| c == f)) {
        return true;
    }
    matches!(l.as_str(), "password" | "passwd" | "pass" | "pwd" | "secret" | "token" | "pw" | "none" | "null")
}

/// A server, host or user next to `Password=` makes it a connection string.
fn conn_context(text: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)(?:^|[;\s])(?:server|host|data source|user id|uid|username|user|database|initial catalog)\s*=")
            .unwrap()
    })
    .is_match(text)
}

/// Does `v`, after `kw` (and `suffix`, `sep`), read as a credential?
/// Words ("the password is required"), numbers with no reason to be secret
/// ("max_tokens=4096"), variable names (`OPENAI_API_KEY`), paths, URLs and
/// stand-ins are not.
fn plausible(kw: &str, suffix: &str, sep: &str, v: &str) -> bool {
    let kw = kw.to_ascii_lowercase();
    let suffix = suffix.to_ascii_lowercase();
    let sep = sep.trim().to_ascii_lowercase();
    let v = v.trim_end_matches(['.', ',', '!', '?', ':', ')']);
    let password_like = ["password", "passwd", "passcode", "passphrase", "pwd", "pin", "pgpassword", "pass"]
        .contains(&kw.as_str());
    // GPIO17, python3.11: what something is pinned to.
    if kw == "pin" && !v.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    // A setting about the secret, not the secret: password_min_length, token_ttl.
    const ABOUT: &[&str] = &[
        "len", "min", "max", "ttl", "expir", "timeout", "size", "count", "limit", "policy", "hash", "salt",
        "round", "file", "path", "url", "uri", "env", "name", "type", "header", "field", "id", "endpoint",
        "prefix", "format", "store", "manager", "rotation", "age", "reset", "budget", "usage", "arn",
    ];
    if ABOUT.iter().any(|a| suffix.contains(a)) {
        return false;
    }
    if sep == "to" && !password_like {
        return false;
    }
    if v.len() < 4 || v.len() > 200 || placeholder(v) {
        return false;
    }
    // The keyword itself with a digit or two: "Password1", "secret123".
    let lower = v.to_ascii_lowercase();
    if lower
        .strip_prefix(kw.as_str())
        .is_some_and(|r| r.len() <= 4 && !r.bytes().any(|b| b.is_ascii_alphabetic()))
    {
        return false;
    }
    let has_digit = v.bytes().any(|b| b.is_ascii_digit());
    let has_lower = v.bytes().any(|b| b.is_ascii_lowercase());
    let has_upper = v.bytes().any(|b| b.is_ascii_uppercase());
    let has_letter = has_lower || has_upper;
    let symbol = v.bytes().any(|b| !b.is_ascii_alphanumeric() && b != b'_' && b != b'-');
    if !v.bytes().any(|b| b.is_ascii_alphanumeric()) {
        return false;
    }
    if v.bytes().all(|b| b.is_ascii_digit()) {
        // A PIN or numeric password, but never a token count or a TTL.
        return password_like && suffix.is_empty() && v.len() >= 4 && v.len() <= 12;
    }
    if !has_letter {
        return false; // 1.2.3, 10:30, 2024-01-01
    }
    if !has_digit && !symbol {
        return false; // words and identifiers: required, get_token, Bearer
    }
    if v.contains("://") || v.starts_with(['/', '~', '.']) || v.contains('\\') {
        return false;
    }
    if v.contains('@') && v.rsplit('@').next().is_some_and(|d| d.contains('.') && !d.contains(['!', '#'])) {
        return false; // an email address
    }
    if ident_path(v) || env_name(v) || unit_number(v) {
        return false;
    }
    if password_like {
        v.len() >= 6 && entropy(v) >= 2.2
    } else {
        // Tokens and keys are long and random.
        v.len() >= 12 && has_digit && entropy(v) >= 3.0
    }
}

/// `settings.API_KEY`, `secrets/stripe`, `config:token`.
fn ident_path(v: &str) -> bool {
    let parts: Vec<&str> = v.split(['.', '/', ':']).collect();
    parts.len() > 1
        && parts.iter().all(|p| {
            p.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        })
        && !parts.iter().any(|p| {
            // Random-looking: both cases and a digit, as in base64.
            p.chars().any(|c| c.is_ascii_digit())
                && p.chars().any(|c| c.is_ascii_uppercase())
                && p.chars().any(|c| c.is_ascii_lowercase())
        })
}

/// `OPENAI_API_KEY`, `DB_PASSWORD_V2`.
fn env_name(v: &str) -> bool {
    v.contains('_')
        && v.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && v.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// `3600s`, `15min`, `v1.2.3`, `128k`, `2fa`.
fn unit_number(v: &str) -> bool {
    let l = v.to_ascii_lowercase();
    let l = l.strip_prefix('v').unwrap_or(&l);
    let digits = l.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
    digits.len() < l.len() && digits.len() <= 4 && digits.chars().all(|c| c.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_the_value_and_keeps_the_sentence() {
        let (t, k) = redact("the staging DB password is hunter2");
        assert_eq!(t, "the staging DB password is [redacted]");
        assert_eq!(k, vec!["secret"]);
        let (t, _) = redact("Deploy uses postgres://app:s3cr3t-Pw@db.internal:5432/shop.");
        assert_eq!(t, "Deploy uses postgres://app:[redacted]@db.internal:5432/shop.");
        let key = format!("sk-proj-{}", "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY");
        let (t, k) = redact(&format!("OPENAI_API_KEY={key} in .env"));
        assert_eq!(t, "OPENAI_API_KEY=[redacted] in .env");
        assert_eq!(describe(&k), "a OpenAI key");
    }

    #[test]
    fn keys_and_tags_hold_no_secret_either() {
        let tok = format!("ghp_{}", "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xYz2A4");
        let c = redact_memory("CI pushes images", Some(&format!("ci.{tok}")), &[tok.clone(), "ci".into()]);
        assert_eq!((c.text.as_str(), c.key, c.tags), ("CI pushes images", None, vec!["ci".to_string()]));
        assert_eq!(c.kinds, ["GitHub token"]);
        // A bare value under a key that says what it is.
        let c = redact_memory("hunter2-Zx91", Some("staging.db.password"), &[]);
        assert_eq!((c.text.as_str(), c.key.as_deref()), (MASK, Some("staging.db.password")));
        for (text, key) in [
            ("5433", "staging.db.port"),
            ("oauth2-proxy", "auth.provider"),
            ("Tokens last 15min, see auth2/README", "auth.token"),
            ("required", "staging.db.password"),
        ] {
            let c = redact_memory(text, Some(key), &["ops".into()]);
            assert_eq!((c.text.as_str(), c.key.as_deref(), c.tags.len()), (text, Some(key), 1));
            assert!(c.kinds.is_empty(), "{text}");
        }
    }

    #[test]
    fn leaves_ordinary_developer_notes_alone() {
        for s in [
            "the password policy requires 12 characters",
            "use a token bucket for rate limiting",
            "OPENAI_API_KEY is read from the environment",
            "The password is required on first login",
            "max_tokens=4096",
            "api_key = settings.API_KEY",
            "postgres://postgres:postgres@localhost:5432/app",
            "password: ${DB_PASSWORD}",
            "AKIAIOSFODNN7EXAMPLE is the docs example key",
            "commit 3f9a2c1e8b7d6f5a4c3b2a1908f7e6d5c4b3a291 fixed it",
        ] {
            assert!(find(s).is_empty(), "{s}: {:?}", find(s));
        }
    }

    /// Fills `{A:n}` (mixed alnum), `{a:n}` (lower alnum), `{U:n}` (upper
    /// alnum), `{h:n}` (hex), `{b:n}` (base64), `{u:n}` (url-safe) and `{d:n}`
    /// (digits) with seeded random characters, and returns the text and
    /// every generated or `[[marked]]` span, which must not survive redaction.
    /// Random fill keeps realistic-looking keys out of the repository.
    fn fill(template: &str, seed: &mut u64) -> (String, Vec<String>) {
        let mut rnd = || {
            *seed ^= *seed << 13;
            *seed ^= *seed >> 7;
            *seed ^= *seed << 17;
            *seed
        };
        let mut out = String::new();
        let mut spans = Vec::new();
        let mut rest = template;
        while !rest.is_empty() {
            if let Some(r) = rest.strip_prefix("[[") {
                let end = r.find("]]").expect("closing ]]");
                spans.push(r[..end].to_string());
                out.push_str(&r[..end]);
                rest = &r[end + 2..];
            } else if let Some(end) = rest.find('}').filter(|&e| {
                let b = rest.as_bytes();
                b[0] == b'{' && e > 3 && b[2] == b':' && b[3..e].iter().all(u8::is_ascii_digit)
            }) {
                let (class, n) = rest[1..end].split_once(':').unwrap();
                let n: usize = n.parse().expect("length");
                let set: &[u8] = match class {
                    "A" => b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
                    "a" => b"abcdefghijklmnopqrstuvwxyz0123456789",
                    "U" => b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
                    "h" => b"0123456789abcdef",
                    "b" => b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/",
                    "u" => b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_",
                    "d" => b"0123456789",
                    c => panic!("unknown class {c}"),
                };
                let s: String = (0..n).map(|_| set[(rnd() % set.len() as u64) as usize] as char).collect();
                spans.push(s.clone());
                out.push_str(&s);
                rest = &rest[end + 1..];
            } else {
                let c = rest.chars().next().unwrap();
                out.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
        (out, spans)
    }

    fn cases(file: &str) -> Vec<&str> {
        file.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("# ")).collect()
    }

    /// Precision and recall on `eval/secrets/`: every positive must be found
    /// and fully masked, no hard negative may be touched. Prints the counts
    /// (`cargo test corpus -- --nocapture`).
    #[test]
    fn corpus() {
        let pos = cases(include_str!("../eval/secrets/positives.txt"));
        let neg = cases(include_str!("../eval/secrets/negatives.txt"));
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        let (mut tp, mut fp, mut missed, mut leaked) = (0, 0, Vec::new(), Vec::new());
        for t in &pos {
            for _ in 0..2 {
                let (text, spans) = fill(t, &mut seed);
                let (red, kinds) = redact(&text);
                if kinds.is_empty() {
                    missed.push(text.clone());
                    continue;
                }
                tp += 1;
                if let Some(s) = spans.iter().find(|s| red.contains(s.as_str())) {
                    leaked.push(format!("{text} -> {red} (kept {s})"));
                }
            }
        }
        let mut false_pos = Vec::new();
        for t in &neg {
            let (text, _) = fill(t, &mut seed);
            if !find(&text).is_empty() {
                fp += 1;
                false_pos.push(format!("{text} -> {}", redact(&text).0));
            }
        }
        let n_pos = pos.len() * 2;
        println!(
            "secrets corpus: {} positive templates ({n_pos} cases), {} hard negatives; \
             recall {:.3}, precision {:.3}, false positives {fp}, partly masked {}",
            pos.len(),
            neg.len(),
            tp as f64 / n_pos as f64,
            tp as f64 / (tp + fp).max(1) as f64,
            leaked.len()
        );
        assert!(pos.len() >= 150 && neg.len() >= 300, "corpus too small");
        let report = format!(
            "false positives:\n{}\npartly masked:\n{}\nmissed:\n{}",
            false_pos.join("\n"),
            leaked.join("\n"),
            missed.join("\n")
        );
        assert!(false_pos.is_empty() && leaked.is_empty() && missed.is_empty(), "{report}");
    }

    /// No memory of the retrieval datasets looks like a secret: redaction
    /// must leave the benchmarks exactly as they were.
    #[test]
    fn eval_memories_are_untouched() {
        for file in [
            include_str!("../eval/dataset.json"),
            include_str!("../eval/dev_dataset.json"),
            include_str!("../eval/heldout_dataset.json"),
        ] {
            let v: serde_json::Value = serde_json::from_str(file).unwrap();
            for m in v["memories"].as_array().unwrap() {
                let t = m["text"].as_str().unwrap();
                assert!(find(t).is_empty(), "{t}: {:?}", redact(t));
            }
        }
    }
}
