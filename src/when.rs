//! Relative time in questions: "what did we decide last week?" becomes a
//! window on creation time plus the rest of the question.
//!
//! Days are the user's (`day`), padded by a few hours on each side so that
//! "yesterday" still covers what was said past midnight.

use crate::day::{self, DAY};

const PAD: i64 = 6 * 3_600;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub start: i64,
    pub end: i64,
}

impl Window {
    pub fn contains(&self, t: i64) -> bool {
        (self.start..self.end).contains(&t)
    }
}

const WEEKDAYS: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];

/// The window a question asks about and the question without the time
/// phrase, or None when it names no time.
pub fn parse(query: &str, now: i64) -> Option<(Window, String)> {
    let lower = query.to_lowercase();
    let words: Vec<&str> =
        lower.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).collect();
    // Days as numbers; `day::start` says when each begins.
    let today = day::of(now);
    let monday = today - weekday(today);
    let (y, m, _) = civil(today * DAY);
    let month_start = days_from_civil(y, m, 1);
    let prev_month_start = if m == 1 { days_from_civil(y - 1, 12, 1) } else { days_from_civil(y, m - 1, 1) };
    let start = day::start;
    let past =
        words.iter().any(|w| matches!(*w, "did" | "was" | "were" | "had" | "have" | "decided" | "said"));

    let mut found: Option<(usize, usize, i64, i64)> = None; // (first word, word count, start, end)
    for i in 0..words.len() {
        let w = |j: usize| words.get(i + j).copied().unwrap_or("");
        let hit = match (w(0), w(1), w(2)) {
            ("yesterday", _, _) => Some((1, start(today - 1), start(today))),
            ("today", _, _) if past => Some((1, start(today), now + 1)),
            ("this", "week", _) => Some((2, start(monday), now + 1)),
            ("last", "week", _) => Some((2, start(monday - 7), start(monday))),
            ("this", "month", _) => Some((2, start(month_start), now + 1)),
            ("last", "month", _) => Some((2, start(prev_month_start), start(month_start))),
            // "most recently" asks for an order, not a window.
            ("recently" | "lately", _, _) if i == 0 || words[i - 1] != "most" => {
                Some((1, now - 14 * DAY, now + 1))
            }
            ("the", "other", "day") => Some((3, now - 7 * DAY, now - DAY)),
            ("last" | "on", d, _) if WEEKDAYS.contains(&d) => {
                let target = WEEKDAYS.iter().position(|x| *x == d).unwrap() as i64;
                let mut back = (weekday(today) - target).rem_euclid(7);
                if back == 0 {
                    back = 7;
                }
                Some((2, start(today - back), start(today - back + 1)))
            }
            (n, unit, "ago") => count(n)
                .zip(unit_len(unit))
                .map(|(n, u)| (3, now - n * u - u.min(7 * DAY), now - n * u + DAY)),
            ("past" | "last", n, unit) if count(n).is_some() && unit_len(unit).is_some() => {
                Some((3, now - count(n).unwrap() * unit_len(unit).unwrap(), now + 1))
            }
            ("past" | "last", "few", unit) => unit_len(unit).map(|u| (3, now - 3 * u, now + 1)),
            ("the", "past", unit) => unit_len(unit).map(|u| (3, now - u, now + 1)),
            ("last" | "past" | "this", "weekend", _) => {
                // The most recent Saturday and Sunday, this one if it is the weekend.
                let sat = monday + 5;
                let sat = if today >= sat { sat } else { sat - 7 };
                Some((2, start(sat), start(sat + 2)))
            }
            ("a", "couple" | "few", "of") => {
                let (n, unit) = (if w(1) == "few" { 3 } else { 2 }, w(3));
                (w(4) == "ago")
                    .then_some(unit_len(unit))
                    .flatten()
                    .map(|u| (5, now - n * u - u.min(7 * DAY), now - n * u + DAY))
            }
            ("a", "few", unit) if w(3) == "ago" => {
                unit_len(unit).map(|u| (4, now - 3 * u - u.min(7 * DAY), now - 3 * u + DAY))
            }
            ("in" | "during", "the", "month") if w(3) == "of" && month(w(4), query).is_some() => {
                let (s, e) = month_window(month(w(4), query).unwrap(), y, m, now);
                Some((5, s, e))
            }
            ("in" | "during", mo, _) if month(mo, query).is_some() => {
                let (s, e) = month_window(month(mo, query).unwrap(), y, m, now);
                Some((2, s, e))
            }
            _ => None,
        };
        if let Some((n, start, end)) = hit {
            found = Some((i, n, start, end));
            break;
        }
    }
    let (i, n, start, end) = found?;
    let rest: Vec<&str> =
        words.iter().enumerate().filter(|(j, _)| *j < i || *j >= i + n).map(|(_, w)| *w).collect();
    Some((Window { start: start - PAD, end: end + PAD }, rest.join(" ")))
}

/// The events a question compares in time, each as its own search: "how many
/// days between the day I X and the day I Y", "which did I do first, X or
/// Y", "how long had I been X when I Y", "the order of: X, Y and Z". One
/// search for the whole question tends to find only one of them. Empty when
/// the question compares nothing.
pub fn parts(query: &str) -> Vec<String> {
    let q = query.trim().trim_end_matches(['?', '.', '!']).trim();
    // ASCII lowercase keeps byte offsets valid for `q`.
    let lower = q.to_ascii_lowercase();
    let at = |pat: &str| lower.find(pat);
    let how = lower.starts_with("how many") || lower.starts_with("how long");
    let mut out: Vec<String> = Vec::new();

    if let Some(i) = at(" between ") {
        // "between the day I X and the day I Y"
        let rest = &q[i + 9..];
        let lr = &lower[i + 9..];
        let cut = [" and the day ", " and the time ", " and "].iter().find_map(|p| lr.find(p));
        if let Some(j) = cut {
            out = vec![rest[..j].to_string(), rest[j + 5..].to_string()];
        }
    } else if let (Some(c), true) = (q.rfind(','), COMPARE.iter().any(|w| has_word(&lower, w))) {
        // "which did I do first, X or Y"
        let alts = &q[c + 1..];
        if lower[c + 1..].contains(" or ") {
            let head = strip_cue(&q[..c]);
            out = split_list(alts, &[" or ", ", "])
                .into_iter()
                .map(|a| format!("{head} {}", clean_part(&a)))
                .collect();
        }
    } else if let Some(c) = at(": ").filter(|_| has_word(&lower, "order")) {
        // "the order of the three events: 'X', 'Y', and 'Z'"
        out = split_list(&q[c + 2..], &[", and ", ", ", " and "]);
    } else if let (Some(j), true) = (at(" when "), how) {
        // "how many days had passed since I X when I Y" / "how long had I been X when I Y"
        let ll = &lower[..j];
        if let Some(k) =
            [" since ", " been ", " ago did "].iter().find_map(|p| ll.find(p).map(|k| k + p.len()))
        {
            out = vec![q[k..j].to_string(), q[j + 6..].to_string()];
        }
    } else if let (Some(b), Some(d), true) = (at(" before "), at(" did i "), how) {
        // "how many days before X did I Y"
        if b < d {
            out = vec![q[b + 8..d].to_string(), q[d + 5..].to_string()];
        }
    }
    let out: Vec<String> = out.iter().map(|p| clean_part(p)).filter(|p| !p.is_empty()).collect();
    if out.len() < 2 { vec![] } else { out }
}

/// Words that make "X or Y" a question about time order.
const COMPARE: &[&str] =
    &["first", "earlier", "earliest", "later", "latest", "recently", "before", "after", "last"];

fn has_word(lower: &str, w: &str) -> bool {
    lower.split(|c: char| !c.is_alphanumeric()).any(|x| x == w)
}

/// The question without its question word and order cue: "Which device did
/// I set up first" -> "device did I set up".
fn strip_cue(head: &str) -> String {
    let words: Vec<&str> = head.split_whitespace().collect();
    let skip = ["which", "who", "what", "most", "first", "earlier", "later", "recently"];
    words.iter().filter(|w| !skip.contains(&w.to_lowercase().as_str())).copied().collect::<Vec<_>>().join(" ")
}

fn split_list(s: &str, seps: &[&str]) -> Vec<String> {
    let mut items = vec![s.to_string()];
    for sep in seps {
        items = items
            .iter()
            .flat_map(|it| {
                let lower = it.to_ascii_lowercase();
                let mut out = Vec::new();
                let mut from = 0;
                while let Some(k) = lower[from..].find(sep) {
                    out.push(it[from..from + k].to_string());
                    from += k + sep.len();
                }
                out.push(it[from..].to_string());
                out
            })
            .collect();
    }
    items
}

/// Trim a part, drop its quotes (not apostrophes) and filler ("the day I ...").
fn clean_part(p: &str) -> String {
    let chars: Vec<char> = p.trim().chars().collect();
    let edge = |c: Option<&char>| c.is_none_or(|c| !c.is_alphanumeric());
    let mut s: String = (0..chars.len())
        .filter(|&i| {
            let quote = "'\"‘’“”".contains(chars[i]);
            !quote || !(edge(i.checked_sub(1).and_then(|j| chars.get(j))) || edge(chars.get(i + 1)))
        })
        .map(|i| chars[i])
        .collect();
    s = s.trim().trim_matches(|c: char| ",;:".contains(c)).trim().to_string();
    for lead in ["the day ", "the time ", "the date ", "when "] {
        if s.to_ascii_lowercase().starts_with(lead) {
            s = s[lead.len()..].to_string();
        }
    }
    s
}

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// Month number (1-12) of a lowercase word. "May" counts only when the
/// question capitalises it, so "in may" stays a verb.
fn month(w: &str, query: &str) -> Option<i64> {
    let i = MONTHS.iter().position(|m| *m == w)?;
    (w != "may" || query.contains("May")).then_some(i as i64 + 1)
}

/// The latest month `mo` that has started by `now`, as a window (up to now
/// for the current month).
fn month_window(mo: i64, y: i64, m: i64, now: i64) -> (i64, i64) {
    let y = if mo > m { y - 1 } else { y };
    let next = if mo == 12 { days_from_civil(y + 1, 1, 1) } else { days_from_civil(y, mo + 1, 1) };
    (day::start(days_from_civil(y, mo, 1)), day::start(next).min(now + 1))
}

fn count(w: &str) -> Option<i64> {
    match w {
        "a" | "an" | "one" => Some(1),
        "two" | "couple" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "five" => Some(5),
        "six" => Some(6),
        "seven" => Some(7),
        "eight" => Some(8),
        "nine" => Some(9),
        "ten" => Some(10),
        _ => w.parse::<i64>().ok().filter(|n| (1..=400).contains(n)),
    }
}

fn unit_len(w: &str) -> Option<i64> {
    match w.trim_end_matches('s') {
        "day" => Some(DAY),
        "week" => Some(7 * DAY),
        "month" => Some(30 * DAY),
        "year" => Some(365 * DAY),
        _ => None,
    }
}

/// Monday = 0, of a day counted from 1970-01-01, a Thursday.
pub fn weekday(day: i64) -> i64 {
    (day + 3).rem_euclid(7)
}

/// (year, month, day) from unix seconds, in UTC (Howard Hinnant's algorithm).
pub fn civil(t: i64) -> (i64, i64, i64) {
    let z = t.div_euclid(DAY) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// A `YYYY-MM-DD` day, counted from 1970-01-01. None for a day that no
/// calendar has, such as 30 February.
pub fn parse_day(s: &str) -> Option<i64> {
    let mut it = s.trim().splitn(3, '-');
    let (y, m, d) = (it.next()?, it.next()?, it.next()?);
    if y.len() != 4 || m.len() != 2 || d.len() != 2 {
        return None;
    }
    let (y, m, d): (i64, i64, i64) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    let day = ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| days_from_civil(y, m, d))?;
    (civil(day * DAY) == (y, m, d)).then_some(day)
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    // Wednesday 2026-12-16 15:00 UTC.
    const NOW: i64 = 1_797_433_200;

    fn day(y: i64, m: i64, d: i64) -> i64 {
        days_from_civil(y, m, d) * DAY
    }

    #[test]
    fn windows_are_days_of_the_place() {
        use crate::day::tests::{at, auckland, phoenix, utc};
        const H: i64 = 3_600;
        let w = |q: &str, now| parse(q, now).unwrap().0;
        // Sunday 2026-12-27, 20:00 in Phoenix: Monday in UTC.
        let now = utc(2026, 12, 28) + 3 * H;
        at(phoenix, || {
            let midnight = |m, d| utc(2026, m, d) + 7 * H;
            let y = w("what did we decide yesterday", now);
            assert_eq!((y.start, y.end), (midnight(12, 26) - PAD, midnight(12, 27) + PAD));
            // Still the week that began on the 21st, and a weekend.
            assert_eq!(w("what did we do this week", now).start, midnight(12, 21) - PAD);
            assert_eq!(w("what did we do last weekend", now).start, midnight(12, 26) - PAD);
            // The last evening of a month is not of the next.
            let last = utc(2026, 12, 1) + 3 * H;
            assert_eq!(w("what did we decide this month", last).start, midnight(11, 1) - PAD);
        });
        at(auckland, || {
            // Monday 2026-12-28, 9:00: Sunday in UTC.
            let y = w("what did we decide yesterday", utc(2026, 12, 27) + 20 * H);
            assert_eq!(
                (y.start, y.end),
                (utc(2026, 12, 26) + 11 * H - PAD, utc(2026, 12, 27) + 11 * H + PAD)
            );
            // The day the clocks go back has 25 hours.
            let y = w("what did we decide yesterday", utc(2026, 4, 5) + 20 * H);
            assert_eq!(y.end - y.start, 25 * H + 2 * PAD);
            // March began in summer time, and April did.
            let m = w("what did we decide in march", utc(2026, 7, 1));
            assert_eq!((m.start, m.end), (utc(2026, 2, 28) + 11 * H - PAD, utc(2026, 3, 31) + 11 * H + PAD));
        });
    }

    #[test]
    fn calendar_helpers_agree() {
        assert_eq!(civil(NOW), (2026, 12, 16));
        assert_eq!(weekday(day::of(NOW)), 2);
        assert_eq!(day(2026, 12, 16), NOW.div_euclid(DAY) * DAY);
    }

    #[test]
    fn reads_common_phrases() {
        let (w, rest) = parse("What did we decide last week?", NOW).unwrap();
        assert_eq!((w.start, w.end), (day(2026, 12, 7) - PAD, day(2026, 12, 14) + PAD));
        assert_eq!(rest, "what did we decide");
        let (w, _) = parse("what did I say yesterday", NOW).unwrap();
        assert_eq!((w.start, w.end), (day(2026, 12, 15) - PAD, day(2026, 12, 16) + PAD));
        let (w, _) = parse("anything new this month", NOW).unwrap();
        assert_eq!(w.start, day(2026, 12, 1) - PAD);
        let (w, _) = parse("what changed last month", NOW).unwrap();
        assert_eq!((w.start, w.end), (day(2026, 11, 1) - PAD, day(2026, 12, 1) + PAD));
        let (w, _) = parse("what did we agree on last friday", NOW).unwrap();
        assert_eq!(w.start, day(2026, 12, 11) - PAD);
        let (w, rest) = parse("the decision from 3 days ago", NOW).unwrap();
        assert!(w.contains(NOW - 3 * DAY) && !w.contains(NOW - 9 * DAY));
        assert_eq!(rest, "the decision from");
        assert!(parse("in the past 2 weeks what broke", NOW).unwrap().0.contains(NOW - 10 * DAY));
    }

    #[test]
    fn ignores_questions_without_time() {
        assert_eq!(parse("which port does atlas use", NOW), None);
        assert_eq!(
            parse("fix today's build", NOW),
            None,
            "'today' without a past cue is the task, not a window"
        );
        assert_eq!(parse("the last step of the deploy", NOW), None);
    }

    #[test]
    fn splits_comparisons_into_events() {
        assert_eq!(
            parts(
                "How many days passed between the day I fixed my mountain bike and the day I decided to upgrade my road bike's pedals?"
            ),
            ["I fixed my mountain bike", "I decided to upgrade my road bike's pedals"]
        );
        assert_eq!(
            parts("Which show did I start watching first, 'The Crown' or 'Game of Thrones'?"),
            ["show did I start watching The Crown", "show did I start watching Game of Thrones"]
        );
        assert_eq!(
            parts("Which mode of transport did I use most recently, a bus or a train?"),
            ["mode of transport did I use a bus", "mode of transport did I use a train"]
        );
        assert_eq!(
            parts("How long had I been taking guitar lessons when I bought the new guitar amp?"),
            ["taking guitar lessons", "I bought the new guitar amp"]
        );
        assert_eq!(
            parts(
                "How many days before the 'Rack Fest' did I participate in the 'Turbocharged Tuesdays' event?"
            ),
            ["the Rack Fest", "I participate in the Turbocharged Tuesdays event"]
        );
        assert_eq!(
            parts(
                "What is the order of the three events: 'I signed up at ShopRite', 'I used a coupon', and 'I redeemed $12'?"
            ),
            ["I signed up at ShopRite", "I used a coupon", "I redeemed $12"]
        );
    }

    #[test]
    fn leaves_other_questions_whole() {
        for q in [
            "How do I restart the server when it hangs?",
            "Do I prefer tabs or spaces?",
            "Who graduated first, second and third among Emma, Rachel and Alex?",
            "What new kitchen gadget did I invest in before getting the Air Fryer?",
            "which port does atlas use",
        ] {
            assert!(parts(q).is_empty(), "{q}: {:?}", parts(q));
        }
    }

    #[test]
    fn reads_months_and_weekends() {
        // NOW is Wednesday 2026-12-16.
        let (w, rest) = parse("How many museums did I visit in the month of February?", NOW).unwrap();
        assert_eq!((w.start, w.end), (day(2026, 2, 1) - PAD, day(2026, 3, 1) + PAD));
        assert_eq!(rest, "how many museums did i visit");
        let (w, _) = parse("what did I cook in December", NOW).unwrap();
        assert_eq!((w.start, w.end), (day(2026, 12, 1) - PAD, NOW + 1 + PAD));
        assert!(parse("what may I bring in may", NOW).is_none(), "lowercase may is a verb");
        assert!(parse("Which did I use most recently, a bus or a train?", NOW).is_none());
        let (w, _) = parse("Which bike did I fix the past weekend?", NOW).unwrap();
        assert_eq!((w.start, w.end), (day(2026, 12, 12) - PAD, day(2026, 12, 14) + PAD));
        let (w, _) = parse("I mentioned cooking something a couple of days ago", NOW).unwrap();
        assert!(w.contains(NOW - 2 * DAY) && !w.contains(NOW - 12 * DAY));
    }
}
