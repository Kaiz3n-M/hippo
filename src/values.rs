//! What recognisable values in a memory *are*, so "what region is the
//! production database in?" finds "Prod Postgres lives in eu-west-1".
//!
//! The glossary says what a tool is; this says what a value is: a cloud
//! region (with where it is), a port, a version, a cron schedule, an IP
//! address, a hostname or URL, a duration, a timezone, a currency. The
//! question asks for the kind ("which port", "what region") and the memory
//! holds only the value, so neither words nor embeddings connect them. Like
//! glossary hints, these sentences are indexed, embedded and shown to the
//! reranker, never returned, and they are not the memory's own words: the
//! attribute and qualifier checks don't read them. They avoid attribute
//! words a question asks for ("name", "number"): with "api.quarry.io is a
//! hostname, a domain name", the reranker preferred that memory for "what's
//! the name of the production database?".

use regex::Regex;
use std::sync::OnceLock;

fn re(cell: &'static OnceLock<Regex>, src: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(src).expect("valid pattern"))
}

/// AWS region codes and where they are.
#[rustfmt::skip]
const AWS: &[(&str, &str)] = &[
    ("us-east-1", "North Virginia"), ("us-east-2", "Ohio"), ("us-west-1", "North California"),
    ("us-west-2", "Oregon"), ("ca-central-1", "Canada"), ("ca-west-1", "Calgary"),
    ("sa-east-1", "São Paulo, Brazil"), ("mx-central-1", "Mexico"),
    ("eu-west-1", "Ireland"), ("eu-west-2", "London"), ("eu-west-3", "Paris"),
    ("eu-central-1", "Frankfurt, Germany"), ("eu-central-2", "Zurich"), ("eu-north-1", "Stockholm"),
    ("eu-south-1", "Milan, Italy"), ("eu-south-2", "Spain"), ("ap-south-1", "Mumbai, India"),
    ("ap-south-2", "Hyderabad, India"), ("ap-east-1", "Hong Kong"), ("ap-southeast-1", "Singapore"),
    ("ap-southeast-2", "Sydney, Australia"), ("ap-southeast-3", "Jakarta"), ("ap-southeast-4", "Melbourne"),
    ("ap-northeast-1", "Tokyo, Japan"), ("ap-northeast-2", "Seoul"), ("ap-northeast-3", "Osaka"),
    ("me-south-1", "Bahrain"), ("me-central-1", "UAE"), ("il-central-1", "Tel Aviv"),
    ("af-south-1", "Cape Town"),
];

/// Google Cloud region codes and where they are.
#[rustfmt::skip]
const GCP: &[(&str, &str)] = &[
    ("us-central1", "Iowa"), ("us-east1", "South Carolina"), ("us-east4", "North Virginia"),
    ("us-east5", "Columbus, Ohio"), ("us-west1", "Oregon"), ("us-west2", "Los Angeles"),
    ("us-west3", "Salt Lake City"), ("us-west4", "Las Vegas"), ("us-south1", "Dallas"),
    ("northamerica-northeast1", "Montréal"), ("northamerica-northeast2", "Toronto"),
    ("southamerica-east1", "São Paulo, Brazil"), ("europe-west1", "Belgium"), ("europe-west2", "London"),
    ("europe-west3", "Frankfurt, Germany"), ("europe-west4", "the Netherlands"), ("europe-west6", "Zurich"),
    ("europe-west8", "Milan, Italy"), ("europe-west9", "Paris"), ("europe-north1", "Finland"),
    ("europe-central2", "Warsaw"), ("europe-southwest1", "Madrid"), ("asia-east1", "Taiwan"),
    ("asia-east2", "Hong Kong"), ("asia-northeast1", "Tokyo, Japan"), ("asia-northeast3", "Seoul"),
    ("asia-south1", "Mumbai, India"), ("asia-southeast1", "Singapore"), ("australia-southeast1", "Sydney"),
    ("me-west1", "Tel Aviv"),
];

/// Azure region names and where they are.
#[rustfmt::skip]
const AZURE: &[(&str, &str)] = &[
    ("eastus", "Virginia"), ("eastus2", "Virginia"), ("westus", "California"), ("westus2", "Washington"),
    ("westus3", "Arizona"), ("centralus", "Iowa"), ("northcentralus", "Illinois"),
    ("southcentralus", "Texas"), ("canadacentral", "Toronto"), ("brazilsouth", "São Paulo, Brazil"),
    ("northeurope", "Ireland"), ("westeurope", "the Netherlands"), ("uksouth", "London"),
    ("ukwest", "Cardiff"), ("francecentral", "Paris"), ("germanywestcentral", "Frankfurt, Germany"),
    ("switzerlandnorth", "Zurich"), ("swedencentral", "Sweden"), ("norwayeast", "Oslo"),
    ("italynorth", "Milan, Italy"), ("polandcentral", "Warsaw"), ("eastasia", "Hong Kong"),
    ("southeastasia", "Singapore"), ("japaneast", "Tokyo, Japan"), ("koreacentral", "Seoul"),
    ("centralindia", "Pune, India"), ("australiaeast", "Sydney"),
];

/// Where a region code's prefix is.
fn continent(code: &str) -> &'static str {
    let p = code.split('-').next().unwrap_or("");
    match p {
        "us" | "northamerica" => "North America",
        "ca" => "North America",
        "sa" | "southamerica" | "mx" => "the Americas",
        "eu" | "europe" => "Europe",
        "ap" | "asia" | "australia" => "Asia Pacific",
        "me" | "il" => "the Middle East",
        "af" | "africa" => "Africa",
        _ => "",
    }
}

#[rustfmt::skip]
const ZONES: &[&str] = &[
    "UTC", "GMT", "CET", "CEST", "EET", "EEST", "WET", "WEST", "BST", "PST", "PDT", "MST", "MDT", "CST", "CDT",
    "EST", "EDT", "IST", "JST", "KST", "AEST", "AEDT", "NZST", "HKT", "SGT",
];

#[rustfmt::skip]
const CURRENCIES: &[(&str, &str)] = &[
    ("EUR", "euros"), ("USD", "US dollars"), ("GBP", "pounds sterling"), ("CHF", "Swiss francs"),
    ("JPY", "Japanese yen"), ("CAD", "Canadian dollars"), ("AUD", "Australian dollars"),
    ("SEK", "Swedish kronor"), ("NOK", "Norwegian kroner"), ("DKK", "Danish kroner"), ("PLN", "Polish złoty"),
    ("INR", "Indian rupees"), ("CNY", "Chinese yuan"), ("BRL", "Brazilian reais"),
];

/// A region code as written in `word` (lowercase, trimmed), and where it is.
fn region(word: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let find = |t: &'static [(&str, &str)]| t.iter().find(|(c, _)| *c == word).copied();
    if let Some((c, at)) = find(AWS) {
        return Some((c, "an AWS region", at));
    }
    if let Some((c, at)) = find(GCP) {
        return Some((c, "a Google Cloud region", at));
    }
    find(AZURE).map(|(c, at)| (c, "an Azure region", at))
}

/// Whether a lowercase word is a cloud region code ("eu-west-1", "westeurope").
pub fn is_region(word: &str) -> bool {
    region(word).is_some()
}

/// Hint sentences for the values `text` holds, or an empty string.
pub fn hints(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let lower = text.to_lowercase();
    let mut push = |s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    let has_word = |w: &str| {
        lower.split(|c: char| !c.is_alphanumeric()).any(|t| t == w || t.strip_suffix('s') == Some(w))
    };

    // Words, as written, with surrounding punctuation trimmed.
    let words: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || ",;()[]\"'`".contains(c))
        .map(|w| w.trim_end_matches(['.', ':', '!', '?']))
        .filter(|w| !w.is_empty())
        .collect();

    for w in &words {
        let lw = w.to_lowercase();
        if let Some((code, cloud, at)) = region(&lw) {
            let cont = continent(code);
            let place =
                if cont.is_empty() || at.contains(cont) { at.to_string() } else { format!("{at}, {cont}") };
            push(format!("{code} is {cloud}, a data centre location in {place}."));
        }
    }

    // Ports: "port 5432", ":8443", "listens on 8443".
    static PORT: OnceLock<Regex> = OnceLock::new();
    let port =
        re(&PORT, r"(?i)(?:\blisten(?:s|ing)?\s+on\s+(?:port\s+)?:?|[a-z0-9\]]:|\bport\s+)(\d{2,5})\b");
    if !has_word("port") {
        for c in port.captures_iter(text) {
            // "10:30" is a time, not a port.
            let n = &c[1];
            let whole = c.get(0).map_or("", |m| m.as_str());
            if whole.chars().next().is_some_and(|ch| ch.is_ascii_digit()) && n.len() <= 2 {
                continue;
            }
            push(format!("{n} is a network port."));
        }
    }

    // IP addresses.
    static IP: OnceLock<Regex> = OnceLock::new();
    for m in re(&IP, r"\b\d{1,3}(?:\.\d{1,3}){3}\b").find_iter(text) {
        push(format!("{} is an IP address.", m.as_str()));
    }

    // URLs and hostnames.
    static URL: OnceLock<Regex> = OnceLock::new();
    static HOST: OnceLock<Regex> = OnceLock::new();
    let mut hosts: Vec<String> = Vec::new();
    for m in re(&URL, r"\bhttps?://[^\s,;)\]]+").find_iter(text) {
        let url = m.as_str().trim_end_matches(['.', '/']);
        push(format!("{url} is a URL, a web address."));
        if let Some(h) = url.split("://").nth(1).and_then(|r| r.split(['/', ':']).next()) {
            hosts.push(h.to_lowercase());
        }
    }
    let host = re(
        &HOST,
        r"(?i)\b(?:[a-z0-9][a-z0-9-]*\.)+(?:com|io|app|dev|net|org|co|ai|cloud|internal|local|tech|uk|eu|de|it|fr|xyz|me)\b",
    );
    for m in host.find_iter(text) {
        let h = m.as_str().to_lowercase();
        // An e-mail address, a file name or a tool name ("fly.io") is not a host here.
        let before = text[..m.start()].chars().next_back();
        if matches!(before, Some('@' | '/')) || crate::glossary::is_tool(&h) || hosts.contains(&h) {
            continue;
        }
        push(format!("{} is a hostname, a web domain.", m.as_str()));
    }

    // Versions: "1.4.2", "v2.3", or a number after a known tool ("Python 3.11").
    static SEMVER: OnceLock<Regex> = OnceLock::new();
    let semver = re(&SEMVER, r"^v?\d+\.\d+\.\d+(?:-[0-9a-z.]+)?$|^v\d+(?:\.\d+)?$");
    if !has_word("version") {
        for (i, w) in words.iter().enumerate() {
            let lw = w.to_lowercase();
            // The word itself first: few are numbers.
            let after_tool = i > 0
                && lw.chars().next().is_some_and(|c| c.is_ascii_digit())
                && lw.chars().all(|c| c.is_ascii_digit() || c == '.')
                && lw.matches('.').count() <= 2
                && crate::glossary::is_tool(&words[i - 1].to_lowercase());
            if (semver.is_match(&lw) && lw.matches('.').count() < 3) || after_tool {
                if after_tool {
                    push(format!("{w} is the version of {}.", words[i - 1]));
                } else {
                    push(format!("{w} is a version number."));
                }
            }
        }
    }

    // Cron schedules: five fields of digits, *, /, - and commas, with a *.
    static CRON: OnceLock<Regex> = OnceLock::new();
    let cron = re(&CRON, r"(?:^|\s)((?:[\d*/,\-]+\s+){4}[\d*/,\-]+)(?:\s|$|[.,;)])");
    for c in cron.captures_iter(text) {
        let s = c[1].trim();
        if s.contains('*') {
            push(format!("{s} is a cron schedule, when a job runs."));
        }
    }

    // Durations written compactly: "800ms", "30s", "6h", "15m", "7d".
    static DUR: OnceLock<Regex> = OnceLock::new();
    for c in re(&DUR, r"\b(\d+(?:\.\d+)?)(ms|s|m|h|d|min|mins|hrs?)\b").captures_iter(text) {
        let unit = match &c[2] {
            "ms" => "milliseconds",
            "s" => "seconds",
            "m" | "min" | "mins" => "minutes",
            "h" | "hr" | "hrs" => "hours",
            _ => "days",
        };
        push(format!("{} is a duration of {} {unit}.", &c[0], &c[1]));
    }

    // Timezones: "Europe/Rome", "UTC", "CET".
    static IANA: OnceLock<Regex> = OnceLock::new();
    let iana =
        re(&IANA, r"\b(?:Africa|America|Asia|Atlantic|Australia|Europe|Pacific|Indian)/[A-Z][A-Za-z_]+\b");
    for m in iana.find_iter(text) {
        push(format!("{} is a timezone, a time zone.", m.as_str()));
    }
    for w in &words {
        let bare = w.trim_matches(|c: char| !c.is_alphanumeric());
        if ZONES.contains(&bare) {
            push(format!("{bare} is a timezone, a time zone."));
        }
    }

    // Currencies: "EUR", "€4.99".
    for w in &words {
        let bare = w.trim_matches(|c: char| !c.is_alphanumeric());
        if let Some((code, name)) = CURRENCIES.iter().find(|(c, _)| *c == bare) {
            push(format!("{code} is a currency, {name}."));
        }
    }
    static MONEY: OnceLock<Regex> = OnceLock::new();
    for c in re(&MONEY, r"([€£¥])\s?\d+(?:[.,]\d+)?").captures_iter(text) {
        let name = match &c[1] {
            "€" => "euros (EUR)",
            "£" => "pounds sterling (GBP)",
            _ => "yen (JPY)",
        };
        push(format!("{} is a price in {name}, a currency.", &c[0]));
    }

    out.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_say_what_a_value_is() {
        let h = hints("Prod Postgres lives in eu-west-1, database atlas_prod.");
        assert_eq!(h, "eu-west-1 is an AWS region, a data centre location in Ireland, Europe.");
        assert!(hints("Backend on Supabase in eu-central-1").contains("Frankfurt"));
        assert!(hints("GKE cluster in europe-west4").contains("a Google Cloud region"));
        assert_eq!(hints("Staging listens on 8443."), "8443 is a network port.");
        assert!(hints("Redis at cache.internal:6379").contains("6379 is a network port."));
        assert!(hints("Admin UI at http://10.20.0.15:9000").contains("10.20.0.15 is an IP address."));
        assert!(hints("Docs live at docs.quarry.io").contains("docs.quarry.io is a hostname"));
        assert!(
            hints("The search service runs OpenSearch 2.11.").contains("2.11 is the version of OpenSearch.")
        );
        assert!(hints("Release v3.1.4 ships Friday").contains("v3.1.4 is a version number."));
        assert!(
            hints("Backups run from cron at 30 2 * * * (UTC).").contains("30 2 * * * is a cron schedule")
        );
        assert!(
            hints("The HTTP client timeout is 800ms.").contains("800ms is a duration of 800 milliseconds.")
        );
        assert!(hints("User's timezone is Europe/Rome.").contains("Europe/Rome is a timezone"));
        assert!(
            hints("Prices are shown in EUR; Pro costs €4.99 a month.").contains("EUR is a currency, euros.")
        );
    }

    #[test]
    fn leaves_other_text_alone() {
        for t in [
            "I spent the afternoon at the park with my sister.",
            "The API listens on port 8080.",
            "Meet at 10:30 by the station.",
            "I paid $40 for the tickets and it took 2 hours.",
            "Run scripts/wait-for-db.sh before the tests.",
            "Mail me at kim@example.com.",
        ] {
            assert_eq!(hints(t), "", "{t}");
        }
    }
}
