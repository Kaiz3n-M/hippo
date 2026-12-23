//! Whose fact a memory is: a project, a person or a product it names, or, if
//! it names none, whoever its store is about. "Flintdock moved from MQTT to
//! CoAP" says nothing about "Sensors … land on an MQTT broker" saved for
//! another project (`change` marks and reorders only between memories of one
//! owner).
//!
//! Fixed patterns, no model. A **name** is a word that is no ordinary word,
//! tool, place, date or acronym and stands where an owner does:
//! - it owns something: "Flintdock's CI", "ledger's prod DB" (not "the
//!   worker's timeout");
//! - it starts a sentence: "Flintdock moved …", "The Flintdock SDK …",
//!   "In March 2025 Flintdock moved …", "dotsync copies files";
//! - it follows "for", "of", "in" or a verb of moving: "the config format for
//!   Flintdock", "moved Flintdock off Heroku".
//!
//! A name elsewhere ("approved by Dana", "deployed to Netlify") is no owner.
//! When in doubt a word counts as a name: a missing mark costs less than a
//! false one.

use crate::glossary;
use crate::text;
use std::collections::HashSet;
use std::sync::OnceLock;

/// Who a memory is about.
#[derive(Clone, Debug, Default)]
pub struct Owner {
    /// The store it is in.
    ns: String,
    /// Names it gives as owners, each as lowercase words.
    names: Vec<Vec<String>>,
    /// Other unusual capitalised words: they decide only between two
    /// memories that name no owner ("a migration on Flintdock dropped …").
    loose: Vec<String>,
    /// It says "User …" or "Developer …".
    user: bool,
    /// Someone of the owner's it is about: "User's *sister* moved".
    kin: Vec<String>,
    /// All its words, lowercase, without "'s".
    words: HashSet<String>,
}

/// Words a note starts with, or that a capital or "'s" doesn't make a name.
#[rustfmt::skip]
const ORDINARY: &str = "
user users developer developers dev devs team teams company client customer customers everyone nobody
staff group department office people someone anyone member members owner owners maintainer maintainers
admin author manager lead boss
staging production prod preview previews sandbox local localhost remote main master trunk branch branches
release releases version versions build builds deploy deploys deployment pipeline ci cd job jobs task tasks
worker workers queue queues cron scheduler schedule server servers service services microservice cluster
node nodes host hosting box machine laptop desktop monitor keyboard mouse phone tablet editor terminal shell
prompt font theme browser app apps application backend frontend api apis endpoint endpoints gateway proxy
router web website site page pages homepage landing dashboard dashboards admin portal checkout cart payment
payments billing invoice invoices order orders booking bookings search index cache caches caching session
sessions auth authentication login signup sso token tokens secret secrets password passwords credentials key
keys certificate certificates cert database databases db data datastore storage bucket buckets file files
folder directory path backup backups replica replicas migration migrations schema table tables column columns
row rows record records query queries report reports analytics metric metrics log logs logger tracing trace
traces alert alerts alerting monitoring error errors exception exceptions crash crashes incident incidents
outage uptime latency performance budget cost costs price pricing bill plan plans license licence
package packages dependency dependencies library libraries framework module modules component components
plugin plugins extension extensions sdk cli tool tools tooling toolchain runtime compiler linter linting lint
formatter formatting format style code coding codebase repo repos repository monorepo workspace project
projects product products feature features flag flags config configs configuration setting settings env
environment environments variable variables default defaults port ports url urls domain domains dns email
emails mail mails message messages messaging notification notifications sms chat channel channels thread
webhook webhooks event events stream streams topic broker sensor sensors device devices gateway gateways
firmware hardware board boards telemetry reading readings radio uplink downlink network vpn wifi internet
image images photo photos video videos audio asset assets media font fonts icon icons map maps document
documents documentation docs doc wiki note notes notebook spreadsheet sheet template templates pdf pdfs
test tests testing unit integration e2e end snapshot coverage suite fixture fixtures mock mocks benchmark
benchmarks review reviews reviewer reviewers pr prs commit commits merge merges pull issue issues ticket
tickets bug bugs hotfix fix fixes patch patches sprint sprints standup retro meeting meetings call calls
on-call oncall rotation roadmap milestone deadline deadlines decision decisions convention conventions rule
rules policy policies standard standards process workflow workflows routine habit
state store model models view views controller route routes routing request requests response responses
transport protocol serialization encoding compression encryption translation translations locale language
languages type types class classes function functions method methods script scripts command commands number
numbers id ids uuid timestamp timestamps date dates time timezone currency money amount amounts tax taxes
container containers docker orchestration infrastructure infra provisioning cloud region regions zone vm
load balancer orm sql nosql graphql rest rpc json yaml xml csv toml html css
gym car bike bicycle train bus flight coffee tea lunch dinner breakfast food diet doctor dentist therapist
bank account accounts insurance rent mortgage house home flat apartment city country town address birthday
school university job salary hobby music guitar piano book books podcast garden living bedroom kitchen
wedding holiday holidays vacation trip dog cat pet
we i you he she it they my our your his her their its this that these those there here the a an
one two three four five six seven eight nine ten first second third last next each every all both any some
no none many most several few other another half
in on at by for from to of with without within under over since until before after during while when where
why how what which who if as so but and or nor not only also just still then than because although though
once whenever unless through across along around about against between into onto off out up down via per
now currently nowadays today yesterday tomorrow recently previously formerly originally initially eventually
finally instead meanwhile however always never usually often sometimes early earlier late later later mid
old new older newer legacy former current previous original existing internal external public private
primary secondary custom general global shared common basic full daily weekly monthly yearly nightly hourly
annual morning evening night afternoon weekend weekday weekdays week month year quarter day hour minute
spring summer autumn fall winter january february march april may june july august september october november
december jan feb mar apr jun jul aug sep sept oct nov dec monday tuesday wednesday thursday friday saturday
sunday mondays tuesdays wednesdays thursdays fridays saturdays sundays mon tue wed thu fri sat sun christmas
easter
use uses using run runs ran running keep keeps kept store stores stored set sets put puts write writes
written read reads make makes made do does don't doesn't did is are was were be been has have had will would
should can could must may might need needs want wants prefer prefers like likes love loves hate hates avoid
avoids get gets got go goes went gone take takes took give gives gave come comes came see sees check checks
ask asks tell call called stop stops start starts add adds send sends sent sell sold buy buys bought build
built move moves switch switches migrate migrates drop drops replace replaces upgrade change changes turn
turns bring brings brought find finds found leave leaves left lose lost pay pays paid quit let lets work
works live lives connect connects enable disable install note warning careful reminder important
moved switched migrated upgraded downgraded replaced dropped ported converted transitioned renamed removed retired
deprecated decommissioned added changed fixed deployed released shipped published pinned bumped enabled disabled
rewrote split merged deleted created introduced adopted ditched abandoned swapped updated decided agreed asked
contributor contributors reporter contractor freelancer teammate
fact status update summary context reason goal purpose problem solution answer question example
everything nothing something anything thanks please yes ok okay well actually background transactional
reusable idempotency raw free open closed stock health system systems brand supported unsupported golden
delivery deliveries shipping sign-up signups scraping parsing serving compute memory cpu gpu disk network
encrypted structured static dynamic async sync batch bulk realtime real-time end-to-end single multi double
inbound outbound incoming outgoing upstream downstream client-side server-side in-app push pushes pull pulls
retry retries timeout timeouts throttling rate limit limits quota quotas permission permissions role roles
access audit audits compliance security privacy encryption support helpdesk onboarding training marketing
finance legal sales operations ops engineering design designs designer engineer engineers analyst writer
editor mobile web-app ios android desktop-app watch video voice text texts string strings object objects
upload uploads download downloads attachment attachments avatar avatars thumbnail thumbnails logo color colour
colors colours button buttons form forms menu navigation header footer sidebar layout css styling styles
hot cold warm fast slow large small big high low long short heavy light internal-only blue green red
dr mr mrs ms prof st sir
";

/// Names of places: "lives in Lyon" and "in Frankfurt" name no owner.
#[rustfmt::skip]
const PLACES: &str = "
europe asia africa america americas usa uk eu us england scotland wales ireland france germany spain italy
portugal netherlands belgium switzerland austria sweden norway denmark finland iceland poland czechia hungary
romania bulgaria greece turkey ukraine russia israel egypt morocco nigeria kenya india china japan korea
singapore malaysia thailand vietnam indonesia philippines taiwan australia zealand canada mexico brazil
argentina chile colombia peru dubai emirates
london paris berlin munich hamburg frankfurt cologne amsterdam rotterdam utrecht brussels ghent antwerp zurich
geneva basel vienna stockholm gothenburg oslo bergen copenhagen aarhus helsinki reykjavik warsaw krakow prague
budapest bucharest sofia athens istanbul kyiv moscow madrid barcelona valencia seville bilbao lisbon porto rome
milan turin naples florence bologna venice bari dublin cork belfast edinburgh glasgow manchester birmingham
leeds liverpool bristol cardiff cambridge oxford lyon marseille nice toulouse bordeaux lille tokyo osaka kyoto
seoul busan beijing shanghai shenzhen bangkok hanoi jakarta manila mumbai delhi bangalore bengaluru hyderabad
chennai pune sydney melbourne brisbane perth adelaide auckland wellington christchurch dunedin toronto montreal
vancouver ottawa calgary york boston chicago seattle portland denver austin dallas houston atlanta miami
philadelphia phoenix detroit minneapolis washington oakland brooklyn manhattan sacramento san los angeles diego
francisco virginia oregon ohio california texas ontario paulo rio buenos aires santiago bogota lima nairobi
lagos cairo cape johannesburg
english british scottish irish welsh french german spanish italian portuguese dutch belgian swiss austrian swedish
norwegian danish finnish polish czech hungarian greek turkish ukrainian russian european american canadian mexican
brazilian chinese japanese korean indian thai vietnamese australian african asian arabic hebrew hindi mandarin
";

/// Someone of the owner's.
#[rustfmt::skip]
const KIN: &[&str] = &[
    "wife", "husband", "partner", "spouse", "fiancé", "fiancée", "girlfriend", "boyfriend", "ex", "ex-wife",
    "ex-husband", "son", "daughter", "kid", "kids", "child", "children", "baby", "mother", "mum", "mom",
    "father", "dad", "parents", "brother", "sister", "twin", "sibling", "siblings", "cousin", "aunt", "uncle",
    "nephew", "niece", "grandmother", "grandma", "grandfather", "grandpa", "friend", "friends", "roommate",
    "flatmate", "lodger", "neighbour", "neighbor", "landlord", "colleague", "coworker", "co-worker", "boss",
    "manager", "mentor", "in-laws", "dog", "cat", "puppy", "kitten",
];

const USER: &[&str] = &["user", "developer"];

/// Words that open a sentence before its subject: "After the outage, Flintdock …".
const OPENERS: &[&str] = &[
    "in",
    "on",
    "after",
    "since",
    "when",
    "last",
    "as",
    "following",
    "during",
    "before",
    "until",
    "while",
    "at",
];

const ARTICLES: &[&str] = &["the", "a", "an", "our", "this", "that"];

/// Words before "in X" that make X a place or a time, not an owner.
#[rustfmt::skip]
const LOCATED: &[&str] = &[
    "live", "lives", "lived", "living", "based", "born", "located", "office", "offices", "region", "hosted",
    "grew", "stayed", "stays", "works", "worked", "studied", "settled", "flat", "apartment", "house", "home",
    "room", "conference", "meetup", "datacenter", "data-centre", "city", "arrived", "parked",
];

/// Verbs whose object is what moved: "moved Flintdock from Heroku".
#[rustfmt::skip]
const MOVED: &[&str] = &[
    "moved", "switched", "migrated", "upgraded", "ported", "converted", "transitioned", "moving", "switching",
    "migrating", "upgrading",
];

fn listed(list: &'static str, cell: &'static OnceLock<HashSet<&'static str>>, w: &str) -> bool {
    cell.get_or_init(|| list.split_whitespace().collect()).contains(w)
}

fn ordinary(w: &str) -> bool {
    static S: OnceLock<HashSet<&'static str>> = OnceLock::new();
    listed(ORDINARY, &S, w) || text::is_stopword(w)
}

fn place(w: &str) -> bool {
    static S: OnceLock<HashSet<&'static str>> = OnceLock::new();
    listed(PLACES, &S, w)
}

/// A word of a text as written.
struct Word {
    /// Lowercase, without "'s".
    w: String,
    /// It starts with a capital.
    cap: bool,
    /// All capitals, or a plural of such: "API", "SKUs".
    acronym: bool,
    /// It ends in "'s".
    owns: bool,
    /// Place in its sentence, from 0.
    at: usize,
    /// Its sentence is not one after ";" or ":".
    opens: bool,
    /// Punctuation follows.
    ends: bool,
}

fn words(text: &str) -> Vec<Word> {
    let mut out = Vec::new();
    let (mut at, mut stop) = (0, ' ');
    for raw in text.split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | '—' | '"' | '“' | '”'))
    {
        let raw = raw.replace('’', "'");
        let trimmed = raw.trim_matches(|c: char| !c.is_alphanumeric());
        if trimmed.is_empty() {
            continue;
        }
        let (bare, owns) = match trimmed.strip_suffix("'s") {
            Some(b) => (b, true),
            // "Atlas' CI"
            None => (
                trimmed,
                raw.ends_with("s'") && !raw.starts_with('\'') && raw.starts_with(char::is_uppercase),
            ),
        };
        let last = raw.trim_end_matches(['\'', '`', '*']).chars().last().unwrap_or(' ');
        out.push(Word {
            w: bare.to_lowercase(),
            cap: bare.chars().next().is_some_and(char::is_uppercase),
            acronym: bare.chars().count() > 1
                && !bare.strip_suffix('s').unwrap_or(bare).chars().any(char::is_lowercase),
            owns,
            at,
            opens: out.is_empty() || !matches!(stop, ';' | ':'),
            ends: !last.is_alphanumeric() && last != '\'',
        });
        let title = ["dr", "mr", "mrs", "ms", "prof", "st", "e.g", "i.e", "vs"]
            .contains(&trimmed.to_lowercase().as_str());
        at = if matches!(last, '.' | '!' | '?' | ':' | ';') && !title { 0 } else { at + 1 };
        if at == 0 {
            stop = last;
        }
    }
    out
}

/// Whether `x` can be a name at all: no ordinary word, tool, number, path.
fn unusual(x: &Word) -> bool {
    let w = x.w.as_str();
    w.chars().count() > 1
        && !x.acronym
        && w.chars().next().is_some_and(char::is_alphabetic)
        && w.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
        && !ordinary(w)
        && !KIN.contains(&w)
        && !w.split(['-', '_']).all(ordinary)
        && !glossary::is_tool(w)
}

/// A word that starts a sentence and has the shape of an ordinary one:
/// "Upgraded …", "Hosting …", "Sensors transmit …" (but "Atlas uses …").
fn common_shape(x: &Word, next: Option<&Word>) -> bool {
    let w = x.w.as_str();
    #[rustfmt::skip]
    const ENDS: &[&str] = &["ed", "ing", "tion", "sion", "tions", "sions", "ment", "ments", "ity", "ness", "ly", "ies"];
    if x.owns {
        return false;
    }
    if w.len() > 5 && ENDS.iter().any(|e| w.ends_with(e)) {
        return true;
    }
    w.ends_with('s')
        && !w.ends_with("ss")
        && next.is_some_and(|n| {
            let n = n.w.as_str();
            !(n.ends_with('s') || n.ends_with("ed") || ordinary_past(n))
        })
}

/// Past forms that tell nothing about the number of their subject.
fn ordinary_past(w: &str) -> bool {
    #[rustfmt::skip]
    const V: &[&str] = &["went", "chose", "ran", "had", "will", "can", "must", "may", "should", "kept", "took", "got", "now"];
    V.contains(&w)
}

impl Owner {
    pub fn of(memory: &str, ns: &str) -> Self {
        let mut o = Owner { ns: ns.to_lowercase(), ..Owner::default() };
        // "Jon: I moved from …": whoever speaks.
        let mut body = memory;
        if let Some((who, rest)) = memory.split_once(": ")
            && who.split_whitespace().count() == 1
            && who.chars().next().is_some_and(char::is_uppercase)
            && words(who).first().is_some_and(unusual)
        {
            o.names.push(vec![who.to_lowercase()]);
            body = rest;
        }
        let t = words(body);
        o.words = t.iter().map(|x| x.w.clone()).chain(o.names.iter().flatten().cloned()).collect();
        let mut i = 0;
        while i < t.len() {
            let x = &t[i];
            let before = |k: usize| (i >= k && x.at >= k).then(|| &t[i - k]);
            if USER.contains(&x.w.as_str()) {
                o.user = true;
            }
            if KIN.contains(&x.w.as_str()) && x.at <= 5 {
                // "her twin sister", "User's brother", not "and his wife".
                let whose = (1..=3).find(|k| {
                    before(*k).is_some_and(|p| {
                        p.owns || ["my", "his", "her", "their", "your", "our"].contains(&p.w.as_str())
                    })
                });
                if whose.is_some_and(|k| {
                    before(k + 1)
                        .is_none_or(|p| p.w == "the" || p.ends || !p.cap && ordinary(&p.w) && x.at <= 3)
                }) && !(1..=3).any(|k| before(k).is_some_and(|p| p.w == "and" || p.w == "with"))
                {
                    o.kin.push(x.w.clone());
                }
            }
            // A run of capitalised words is one name: "Kestrel Hale".
            let mut end = i + 1;
            if unusual(x) && x.cap && !x.owns && !x.ends {
                while end < t.len() && t[end].at > 0 && t[end].cap && unusual(&t[end]) {
                    end += 1;
                    if t[end - 1].owns || t[end - 1].ends {
                        break;
                    }
                }
            }
            if unusual(x) && Self::placed(&t, i, end) {
                o.names.push(t[i..end].iter().map(|x| x.w.clone()).collect());
            } else if x.cap && x.at > 0 && unusual(x) && !place(&x.w) {
                o.loose.extend(t[i..end].iter().map(|x| x.w.clone()));
            }
            i = end;
        }
        o
    }

    /// Whether the unusual word or run `t[i..end]` stands where an owner does.
    fn placed(t: &[Word], i: usize, end: usize) -> bool {
        let x = &t[i];
        let prev = |k: usize| (i >= k && x.at >= k).then(|| &t[i - k]);
        let prev_is = |k: usize, ws: &[&str]| prev(k).is_some_and(|p| ws.contains(&p.w.as_str()));
        let article = usize::from(prev_is(1, ARTICLES));
        if t[end - 1].owns {
            // "the cellular carrier's NAT" is no name, "after Dana's review" no owner.
            if prev_is(1, &["after", "per", "by", "with"]) {
                return false;
            }
            return x.cap || !(1..=3).any(|k| prev_is(k, ARTICLES) || prev_is(k, &["each", "every"]));
        }
        if x.at == 0 {
            // "Kestrel Hale" has no ordinary shape; "; cutover was …" is no name.
            return (x.cap || x.opens) && (end > i + 1 || !common_shape(x, t.get(i + 1).filter(|_| !x.ends)));
        }
        if !x.cap || (i..end).all(|j| place(&t[j].w)) {
            return false;
        }
        // "The Flintdock SDK", "In March 2025 Flintdock moved": all before it
        // in the sentence says when, or is an article.
        let when = |p: &Word| {
            ARTICLES.contains(&p.w.as_str())
                || OPENERS.contains(&p.w.as_str())
                || ["from", "early", "late", "mid", "of", "every", "each", "local", "old", "new", "legacy"]
                    .contains(&p.w.as_str())
                || ["spring", "summer", "autumn", "fall", "winter", "week", "month", "year"]
                    .contains(&p.w.as_str())
                || p.w.starts_with(|c: char| c.is_ascii_digit())
                || p.cap && ordinary(&p.w)
                || is_month(&p.w)
        };
        let in_place = |k: usize| (k..=k + 3).any(|j| prev_is(j, LOCATED));
        if prev_is(article + 1, &["in"]) {
            return !in_place(article + 2);
        }
        // "After the outage on 9 May, Flintdock shortened …".
        let opened = OPENERS.contains(&t[i - x.at].w.as_str());
        let next_lower = t.get(end).is_some_and(|n| !n.cap && n.at > 0);
        if opened && prev(1).is_some_and(|p| p.ends) && next_lower {
            return true;
        }
        x.at <= 7 && (1..=x.at).all(|k| prev(k).is_some_and(when))
            || prev_is(article + 1, &["for", "of"])
            || prev_is(1, &["because", "caused"])
            || prev_is(article + 1, MOVED)
    }

    /// Whether two memories can be about the same owner. `values`: the stems
    /// of what changed, which are no names here ("Opsgenie pages …" beside
    /// "We dropped Opsgenie").
    pub fn same(&self, other: &Owner, values: &[&String]) -> bool {
        // "User's sister moved from Bari" is not the user.
        if self.kin.iter().any(|k| !other.words.contains(k))
            || other.kin.iter().any(|k| !self.words.contains(k))
        {
            return false;
        }
        let names = |o: &Owner| -> Vec<Vec<String>> {
            o.names
                .iter()
                .filter(|n| !n.iter().flat_map(|w| text::terms(w)).all(|s| values.contains(&&s)))
                .cloned()
                .collect()
        };
        let (a, b) = (names(self), names(other));
        let loose = |o: &Owner, p: &Owner| -> bool {
            let mut w =
                o.loose.iter().filter(|w| !text::terms(w).iter().all(|s| values.contains(&s))).peekable();
            w.peek().is_some() && !w.any(|w| p.words.contains(w))
        };
        // In a project's own store such a word is no other project.
        let shared = |o: &Owner| ["", "default", crate::mcp::GLOBAL].contains(&o.ns.as_str());
        let open =
            a.is_empty() && b.is_empty() && shared(self) && shared(other) && !(self.user && other.user);
        if open && loose(self, other) && loose(other, self) {
            return false;
        }
        // "Kestrel" and "Kestrel Hale", not "Kestrel Hale" and "Kestrel Moss".
        let within = |x: &[String], y: &[String]| x.iter().all(|w| y.contains(w));
        if a.iter().any(|x| b.iter().any(|y| within(x, y) || within(y, x))) {
            return true;
        }
        // "Grafana runs on Heroku", "we moved Grafana off Heroku".
        let holds = |o: &Owner, n: &[Vec<String>]| n.iter().any(|x| x.iter().all(|w| o.words.contains(w)));
        if a.is_empty() && holds(self, &b) || b.is_empty() && holds(other, &a) {
            return true;
        }
        // One names nobody, or the project its store is for.
        let home = |o: &Owner, n: &[Vec<String>]| n.is_empty() || n.iter().any(|x| is_store(x, &o.ns));
        match (home(self, &a), home(other, &b)) {
            (true, true) if self.ns == other.ns => true,
            // In two stores: the user in both.
            (true, true) => a.is_empty() && b.is_empty() && self.user && other.user,
            (true, false) => b.iter().any(|x| is_store(x, &self.ns)),
            (false, true) => a.iter().any(|x| is_store(x, &other.ns)),
            (false, false) => false,
        }
    }

    /// The stems of the names it gives.
    pub fn stems(&self) -> HashSet<String> {
        self.names.iter().flatten().flat_map(|w| text::terms(w)).collect()
    }
}

fn is_month(w: &str) -> bool {
    #[rustfmt::skip]
    const M: &[&str] = &[
        "january", "february", "march", "april", "may", "june", "july", "august", "september", "october",
        "november", "december",
    ];
    M.contains(&w)
}

/// Whether a name is the store's: "Tidewater" for `tidewater`, "Atlas" for
/// `proj-atlas`, "Fernleaf" for `fernleaf-shop`.
fn is_store(name: &[String], ns: &str) -> bool {
    if ns.is_empty() || ns == crate::mcp::GLOBAL || ns == "default" {
        return false;
    }
    let parts = |s: &str| -> Vec<String> {
        s.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).map(str::to_string).collect()
    };
    let (n, s) = (parts(&name.join(" ")), parts(ns));
    !n.is_empty()
        && (n.iter().all(|w| s.contains(w)) || n.concat() == s.concat() || s.iter().all(|w| n.contains(w)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(text: &str) -> Vec<String> {
        Owner::of(text, "").names.iter().map(|n| n.join(" ")).collect()
    }

    #[test]
    fn owners_named() {
        for (text, who) in [
            ("Flintdock moved from MQTT to CoAP", "flintdock"),
            ("ledger's prod DB is MySQL", "ledger"),
            ("dotsync copies files", "dotsync"),
            ("The Flintdock SDK speaks CoAP", "flintdock"),
            ("In March 2025 Flintdock moved its queue to Kafka", "flintdock"),
            ("After the outage on 9 May, Flintdock shortened its timeouts", "flintdock"),
            ("The team dropped YAML for Flintdock", "flintdock"),
            ("Moved Flintdock from Heroku to Fly.io", "flintdock"),
            ("Kestrel Hale lives in Lyon", "kestrel hale"),
            ("Jon: I moved from Lyon to Paris", "jon"),
        ] {
            assert_eq!(names(text), [who], "{text}");
        }
        for text in [
            "Sensors transmit over LoRaWAN every 15 minutes",
            "Staging runs on Heroku in Frankfurt",
            "We moved staging from Heroku to Fly.io in March",
            "User lives in Hackney",
            "The worker's timeout is 30 s",
            "Payments moved from Adyen to Mollie after Dana's review",
            "Jenkins was replaced by GitHub Actions",
            "Upgraded Node from 18 to 20",
            "Migrated off Resque; background jobs run on Sidekiq",
        ] {
            let n: Vec<String> = names(text).into_iter().filter(|n| n != "node").collect();
            assert!(n.is_empty(), "{text}: {n:?}");
        }
    }

    #[test]
    fn one_owner_or_two() {
        let same = |a: (&str, &str), b: (&str, &str)| {
            let ab = Owner::of(a.1, a.0).same(&Owner::of(b.1, b.0), &[]);
            assert_eq!(ab, Owner::of(b.1, b.0).same(&Owner::of(a.1, a.0), &[]), "{a:?} {b:?}");
            ab
        };
        let staging = "Staging runs on Heroku";
        let tidewater = "Tidewater moved staging from Heroku to Fly.io";
        // A name the store carries, from either side.
        assert!(same(("tidewater", staging), ("tidewater", tidewater)));
        assert!(same(("proj-tidewater", staging), ("global", tidewater)));
        assert!(!same(("orbit", staging), ("global", tidewater)));
        assert!(!same(("global", staging), ("global", tidewater)));
        assert!(!same(("orbit", "Orbit's staging runs on Heroku"), ("global", tidewater)));
        // No name: one store, or the user in both.
        assert!(same(("orbit", staging), ("orbit", "We moved staging off Heroku")));
        assert!(!same(("orbit", staging), ("global", "We moved staging off Heroku")));
        assert!(same(("orbit", "User moved to Zed"), ("global", "User's editor is Vim")));
        // People.
        let user = ("global", "User lives in Lyon");
        assert!(!same(user, ("global", "Dana moved from Lyon to Paris")));
        assert!(!same(user, ("global", "User's sister moved from Lyon to Paris")));
        assert!(!same(("global", "Dana Hale lives in Lyon"), ("global", "Dana Moss moved to Paris")));
        assert!(same(("global", "Dana Hale lives in Lyon"), ("global", "Dana moved to Paris")));
    }

    /// Not a test: the owners read in each memory of HIPPO_MARKS_IN, one
    /// `names|user|kin<TAB>text` a line, for `eval/marks`.
    #[test]
    #[ignore = "a measurement: see eval/marks/README.md"]
    fn every_owner() {
        let read = std::env::var("HIPPO_MARKS_IN").expect("HIPPO_MARKS_IN");
        let text = std::fs::read_to_string(read).unwrap();
        for l in text.lines() {
            let o = Owner::of(l, "");
            let n: Vec<String> = o.names.iter().map(|n| n.join(" ")).collect();
            println!("@{}|{}|{}\t{l}", n.join(","), o.user, o.kin.join(","));
        }
    }
}
