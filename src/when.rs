//! Relative time in questions: "what did we decide last week?" becomes a
//! window on creation time plus the rest of the question.
//!
//! Days are UTC days, padded by a few hours on each side so that "yesterday"
//! still covers a late evening in most time zones.

const DAY: i64 = 86_400;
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
    let today = now.div_euclid(DAY) * DAY;
    let monday = today - weekday(today) * DAY;
    let (y, m, _) = civil(today);
    let month_start = days_from_civil(y, m, 1) * DAY;
    let prev_month_start =
        if m == 1 { days_from_civil(y - 1, 12, 1) } else { days_from_civil(y, m - 1, 1) } * DAY;
    let past =
        words.iter().any(|w| matches!(*w, "did" | "was" | "were" | "had" | "have" | "decided" | "said"));

    let mut found: Option<(usize, usize, i64, i64)> = None; // (first word, word count, start, end)
    for i in 0..words.len() {
        let w = |j: usize| words.get(i + j).copied().unwrap_or("");
        let hit = match (w(0), w(1), w(2)) {
            ("yesterday", _, _) => Some((1, today - DAY, today)),
            ("today", _, _) if past => Some((1, today, now + 1)),
            ("this", "week", _) => Some((2, monday, now + 1)),
            ("last", "week", _) => Some((2, monday - 7 * DAY, monday)),
            ("this", "month", _) => Some((2, month_start, now + 1)),
            ("last", "month", _) => Some((2, prev_month_start, month_start)),
            ("recently" | "lately", _, _) => Some((1, now - 14 * DAY, now + 1)),
            ("the", "other", "day") => Some((3, now - 7 * DAY, now - DAY)),
            ("last" | "on", d, _) if WEEKDAYS.contains(&d) => {
                let target = WEEKDAYS.iter().position(|x| *x == d).unwrap() as i64;
                let mut back = (weekday(today) - target).rem_euclid(7);
                if back == 0 {
                    back = 7;
                }
                let start = today - back * DAY;
                Some((2, start, start + DAY))
            }
            (n, unit, "ago") => count(n)
                .zip(unit_len(unit))
                .map(|(n, u)| (3, now - n * u - u.min(7 * DAY), now - n * u + DAY)),
            ("past" | "last", n, unit) if count(n).is_some() && unit_len(unit).is_some() => {
                Some((3, now - count(n).unwrap() * unit_len(unit).unwrap(), now + 1))
            }
            ("past" | "last", "few", unit) => unit_len(unit).map(|u| (3, now - 3 * u, now + 1)),
            ("the", "past", unit) => unit_len(unit).map(|u| (3, now - u, now + 1)),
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

fn count(w: &str) -> Option<i64> {
    match w {
        "a" | "an" | "one" => Some(1),
        "two" | "couple" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "five" => Some(5),
        "six" => Some(6),
        "seven" => Some(7),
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

/// Monday = 0. 1970-01-01 was a Thursday.
fn weekday(t: i64) -> i64 {
    (t.div_euclid(DAY) + 3).rem_euclid(7)
}

/// (year, month, day) from unix seconds (Howard Hinnant's algorithm).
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
    fn calendar_helpers_agree() {
        assert_eq!(civil(NOW), (2026, 12, 16));
        assert_eq!(weekday(NOW), 2);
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
}
