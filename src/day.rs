//! The user's days. Times are stored in unix seconds; what a person, an agent
//! or a model is told is the day in the time zone of this computer.
//!
//! Until 0.25.0 it was the UTC day. In the evening in Phoenix that is
//! tomorrow, and an agent told "until tomorrow: Dagfinn" took the former
//! value for the present one (eval/value); in the morning in Auckland it is
//! yesterday.
//!
//! Every time gets the offset that held at that time, so a note from July
//! keeps its day in January. The offset comes from SQLite, which is built in:
//! it asks the operating system (`localtime_r`, `localtime_s`), in any thread,
//! and heeds `TZ`. Where no zone is set or the asking fails, days are UTC days.
//!
//! Two days are only compared as two of the same kind: both from `of`, or as
//! times that `start` made of them. What people share, the team file and
//! exports, holds unix seconds and no days.

use rusqlite::Connection;
use std::sync::atomic::{AtomicBool, Ordering};

pub const DAY: i64 = 86_400;

/// Set by the benchmarks: their results must not depend on where they run.
static UTC: AtomicBool = AtomicBool::new(false);

pub fn use_utc() {
    UTC.store(true, Ordering::Relaxed);
}

thread_local! {
    static CLOCK: Option<Connection> = Connection::open_in_memory().ok();
}

#[cfg(test)]
thread_local! {
    /// The zone of a test, UTC unless it sets one: what to add at a time.
    static ZONE: std::cell::Cell<fn(i64) -> i64> = const { std::cell::Cell::new(|_| 0) };
}

/// Seconds to add to `at` to read the clock on the wall there and then.
pub fn offset(at: i64) -> i64 {
    #[cfg(test)]
    return ZONE.get()(at);
    #[cfg(not(test))]
    system_offset(at)
}

#[cfg_attr(test, allow(dead_code))]
fn system_offset(at: i64) -> i64 {
    if UTC.load(Ordering::Relaxed) {
        return 0;
    }
    let wall = CLOCK.try_with(|c| {
        let mut q = c
            .as_ref()?
            .prepare_cached("SELECT CAST(strftime('%s', ?1, 'unixepoch', 'localtime') AS INTEGER)")
            .ok()?;
        q.query_row([at], |r| r.get::<_, Option<i64>>(0)).ok()?
    });
    // No zone is further from UTC than this.
    wall.ok().flatten().map(|w| w - at).filter(|o| o.abs() <= DAY + DAY / 12).unwrap_or(0)
}

/// The day of `at`, counted from 1970-01-01.
pub fn of(at: i64) -> i64 {
    (at + offset(at)).div_euclid(DAY)
}

/// When day `n` begins: midnight, or where the clocks skip it what comes
/// first on that day.
pub fn start(n: i64) -> i64 {
    let utc = n * DAY;
    // The offsets before and after a change that may be near.
    [offset(utc - DAY), offset(utc + DAY)]
        .map(|o| utc - o)
        .into_iter()
        .filter(|&t| of(t) >= n)
        .min()
        .unwrap_or(utc - offset(utc))
}

/// "2026-12-27".
pub fn date(at: i64) -> String {
    let (y, m, d) = crate::when::civil(of(at) * DAY);
    format!("{y:04}-{m:02}-{d:02}")
}

/// "14:05", and "14:05 UTC" where that is the zone.
pub fn clock(at: i64) -> String {
    let o = offset(at);
    let t = (at + o).rem_euclid(DAY);
    format!("{:02}:{:02}{}", t / 3600, t % 3600 / 60, if o == 0 { " UTC" } else { "" })
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const H: i64 = 3600;

    pub fn phoenix(_: i64) -> i64 {
        -7 * H
    }

    pub fn kolkata(_: i64) -> i64 {
        5 * H + H / 2
    }

    /// Summer time from the last Sunday of September, 2:00, to the first
    /// Sunday of April, 3:00: 2026-04-04 14:00 UTC and 2026-09-26 14:00 UTC.
    pub fn auckland(at: i64) -> i64 {
        if (utc(2026, 4, 4) + 14 * H..utc(2026, 9, 26) + 14 * H).contains(&at) { 12 * H } else { 13 * H }
    }

    /// Clocks go from 0:00 to 1:00 on 2026-04-24 and from 24:00 to 23:00 on
    /// 2026-10-29, as in Cairo: one midnight is missing, one is late.
    pub fn cairo(at: i64) -> i64 {
        if (utc(2026, 4, 23) + 22 * H..utc(2026, 10, 29) + 21 * H).contains(&at) { 3 * H } else { 2 * H }
    }

    pub fn utc(y: i64, m: i64, d: i64) -> i64 {
        crate::when::parse_day(&format!("{y:04}-{m:02}-{d:02}")).unwrap() * DAY
    }

    /// Runs `f` with the zone of this thread set.
    pub fn at<T>(zone: fn(i64) -> i64, f: impl FnOnce() -> T) -> T {
        struct Back(fn(i64) -> i64);
        impl Drop for Back {
            fn drop(&mut self) {
                ZONE.set(self.0);
            }
        }
        let _back = Back(ZONE.replace(zone));
        f()
    }

    #[test]
    fn a_time_has_the_day_of_the_place() {
        // 2026-12-28 01:22 UTC: the evening before in Phoenix.
        let t = utc(2026, 12, 28) + H + 22 * 60;
        let on = |z: fn(i64) -> i64, t| at(z, || (date(t), clock(t)));
        assert_eq!(on(|_| 0, t), ("2026-12-28".into(), "01:22 UTC".into()));
        assert_eq!(on(phoenix, t), ("2026-12-27".into(), "18:22".into()));
        assert_eq!(on(kolkata, t), ("2026-12-28".into(), "06:52".into()));
        // 20:00 UTC: the morning after in Auckland, and in Kolkata.
        let t = utc(2026, 12, 27) + 20 * H;
        assert_eq!(on(auckland, t), ("2026-12-28".into(), "09:00".into()));
        assert_eq!(on(kolkata, t), ("2026-12-28".into(), "01:30".into()));
        // Before 1970 too.
        assert_eq!(on(phoenix, 0), ("1969-12-31".into(), "17:00".into()));
    }

    #[test]
    fn each_time_has_the_offset_of_its_own_moment() {
        at(auckland, || {
            // 11:30 UTC is 23:30 in winter and 0:30 of the next day in summer.
            assert_eq!(date(utc(2026, 7, 1) + 11 * H + H / 2), "2026-07-01");
            assert_eq!(date(utc(2026, 12, 1) + 11 * H + H / 2), "2026-12-02");
        });
    }

    #[test]
    fn a_day_begins_where_it_does_and_ends_where_the_next_begins() {
        for zone in [|_| 0, phoenix, kolkata, auckland, cairo] {
            at(zone, || {
                for n in utc(2026, 1, 1) / DAY..utc(2027, 1, 1) / DAY {
                    let t = start(n);
                    assert_eq!((of(t), of(t - 1)), (n, n - 1), "{n}");
                    assert!((23 * H..=25 * H).contains(&(start(n + 1) - t)), "{n}");
                }
            });
        }
        at(cairo, || {
            assert_eq!(clock(start(utc(2026, 4, 24) / DAY)), "01:00");
            assert_eq!(clock(start(utc(2026, 10, 30) / DAY)), "00:00");
        });
        // A day that was left out, as in Samoa: the next one's beginning.
        let samoa = |t| if t < utc(2011, 12, 30) + 10 * H { -10 * H } else { 14 * H };
        at(samoa, || assert_eq!(date(start(utc(2011, 12, 30) / DAY)), "2011-12-31"));
    }

    #[test]
    fn the_system_is_asked_from_every_thread() {
        let t = utc(2026, 7, 1);
        let here = system_offset(t);
        assert!(here.abs() <= 14 * H && here % 60 == 0, "{here}");
        let all: Vec<_> = (0..16).map(|_| std::thread::spawn(move || system_offset(t))).collect();
        assert!(all.into_iter().all(|x| x.join().unwrap() == here));
        // Out of the calendar: UTC.
        assert_eq!(system_offset(i64::MAX / 2), 0);
    }
}
