//! Fields of a tool call that hippo does not have. Clients send things of their
//! own along, so a stranger is only named in the reply. One that is a known field
//! written wrong changes what a save or a deletion means: `expire` for `expires`
//! would keep for good what should end. That call does nothing and says why, unless
//! nothing is lost by passing over it: the right field is there too, or it says `false`.

use serde_json::{Map, Value};

/// What models write for a field, beside slips of the pen.
const MEANT: [(&str, &[&str]); 7] = [
    (
        "expires",
        &["expiry", "expiration", "ttl", "until", "validuntil", "expiresat", "expiresin", "duration"],
    ),
    ("scope", &["global", "isglobal", "personal"]),
    ("namespace", &["project", "projectname"]),
    ("replaces", &["supersedes", "replaceid", "corrects"]),
    ("shared", &["share", "team"]),
    ("older", &["history", "restore", "withhistory"]),
    ("id", &["memoryid", "ids", "number"]),
];

/// What is to be said of the fields that are not in `has`.
#[derive(Default, Debug)]
pub struct Unknown {
    /// (as it was given, the field that was meant)
    meant: Vec<(String, &'static str)>,
    /// The same, where passing over it loses nothing.
    passed: Vec<(String, &'static str)>,
    strange: Vec<String>,
}

/// `same`: whether the call says the same without this value, which was meant for that field.
pub fn unknown(
    more: &Map<String, Value>,
    has: &[&'static str],
    same: impl Fn(&str, &Value) -> bool,
) -> Unknown {
    let mut u = Unknown::default();
    // `_meta` and the like are the client's, and a null says nothing.
    for (k, v) in more.iter().filter(|(k, v)| !k.starts_with('_') && !v.is_null()) {
        let name = crate::shell::told(&k.chars().take(60).collect::<String>());
        match has.iter().find(|h| like(k, h)) {
            Some(h) if *v == Value::Bool(false) || same(h, v) => u.passed.push((name, h)),
            Some(h) => u.meant.push((name, h)),
            None => u.strange.push(name),
        }
    }
    u
}

impl Unknown {
    /// Why a call that writes does nothing.
    pub fn refuse(&self) -> Option<String> {
        let (given, meant) = self.meant.first()?;
        let how = match *meant {
            "scope" => "scope: \"global\" for what is about the user",
            "expires" => "expires: \"session\", \"7d\" or a date",
            m => m,
        };
        Some(format!("nothing is done: there is no field {given}. Did you mean {how}? Call again with that"))
    }

    /// Said under the reply of a call that was done all the same.
    pub fn note(&self) -> String {
        let meant = self.meant.iter().chain(&self.passed).map(|(g, m)| format!("{g} (did you mean {m}?)"));
        let all: Vec<String> = meant.chain(self.strange.iter().cloned()).take(5).collect();
        if all.is_empty() {
            String::new()
        } else {
            format!("\n(not a field, so ignored: {})", all.join(", "))
        }
    }
}

fn like(given: &str, has: &str) -> bool {
    let g: String =
        given.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).take(40).collect();
    // A client's own word, one letter from `scope`.
    if g == "score" {
        return false;
    }
    g == has
        || g.strip_suffix('s') == Some(has)
        || MEANT.iter().any(|(h, v)| *h == has && v.contains(&g.as_str()))
        || (has.len() > 3 && crate::cli::distance(&g, has) <= if has.len() > 5 { 2 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_slip_is_told_from_what_a_client_sends_along() {
        let has = ["text", "key", "replaces", "tags", "scope", "namespace", "shared", "expires", "cues"];
        let of = |v: Value| unknown(v.as_object().unwrap(), &has, |h, _| h == "namespace");
        for (given, meant) in [
            ("expire", "expires"),
            ("expiresAt", "expires"),
            ("exipres", "expires"),
            ("ttl", "expires"),
            ("global", "scope"),
            ("tag", "tags"),
            ("replace", "replaces"),
            ("Scope", "scope"),
        ] {
            let why = of(json!({ given: "7d" })).refuse().unwrap_or_default();
            assert!(why.contains(given) && why.contains(&format!("mean {meant}")), "{given}: {why}");
        }
        for other in ["toolCallId", "explanation", "thought", "toolSummary", "priority", "reason", "source"] {
            let u = of(json!({ other: "x" }));
            assert!(u.refuse().is_none() && u.note().contains(other), "{other}: {u:?}");
        }
        // The right one is there too, or there is nothing to lose.
        for v in [
            json!({"project": "shop"}),
            json!({"team": false}),
            json!({"global": false}),
            json!({"score": 1}),
        ] {
            let u = of(v.clone());
            assert!(u.refuse().is_none() && u.note().contains("not a field"), "{v}: {u:?}");
        }
        let quiet = of(json!({"_meta": {"progressToken": 1}, "expire": null}));
        assert!(quiet.refuse().is_none() && quiet.note().is_empty());
    }
}
