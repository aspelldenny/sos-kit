//! `sos gate ready` — run the project's end-to-end check (`.sos.toml [ready] cmd`) and record the
//! revision and result. Each slice can be green while the combined product is red (Payquill F35 and
//! F31, 23/10/2026), so the handover report quotes this line, not a claim. Not part of `sos gate all`:
//! it may be slow, and it runs at the handover boundary, not on every commit.
//!
//! The record is one plain line per run in `evidence/ready/runs.log`, so `scripts/status.sh` reads
//! it with `tail`: `PASS|FAIL|OVER <rev>[+dirty] <local time> <secs>s exit=<code> — <cmd>`. Exit 0
//! pass, 1 fail, over the time limit or no command, 2 the command could not start or the record could not be written: a run
//! nothing recorded proves nothing.
//!
//! The command grows with every journey, and in Ninety-Five it went from 3 minutes (12/11/2026) to
//! 4.6 hours (03/12) with every small fix waiting for it. So `[ready] max_minutes` caps it: a green
//! run over the limit finishes but is recorded OVER, which is not a pass; at twice the limit it is
//! stopped. What does not fit runs in `full_cmd` (`--full`), once on a candidate, with no limit.
//! Plan: `docs/plans/DUNG-VONG-SOAT-2026-12-15.md`, part B.

use anyhow::{Context, Result};
use sos_gates::config::ReadyConfig;
use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};

/// After the stop signal, how long a command gets to clean up (Ninety-Five's shuts its simulator down).
const GRACE: Duration = Duration::from_secs(90);

pub const LOG: &str = "evidence/ready/runs.log";

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let o = Command::new("git").current_dir(root).args(args).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

/// Why runs were red: `<run time> <cause>[,<cause>] <recorded at> — <evidence>`, one line per answer.
/// Beside the log and not in it: the banner and `skeleton` read the log's last line, and a FAIL stays
/// a FAIL whatever is said about it. Only `sos score` reads this file.
pub const CAUSES: &str = "evidence/ready/causes.log";

/// What made a run red. Not looked into yet is no line at all, never a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
pub enum Cause {
    App,
    Test,
    Machine,
}

pub const CAUSE_WORDS: [(&str, Cause); 3] = [("app", Cause::App), ("test", Cause::Test), ("machine", Cause::Machine)];

/// The latest answer for each run, by the run's time. A line this file's writer would not write is no answer.
pub fn causes(root: &Path) -> std::collections::BTreeMap<String, Vec<Cause>> {
    std::fs::read_to_string(root.join(CAUSES)).unwrap_or_default().lines().filter_map(|l| {
        let (head, evidence) = l.split_once(" — ")?;
        let [run, named, _at] = head.split(' ').collect::<Vec<_>>()[..] else { return None };
        let named: Option<Vec<Cause>> = named.split(',').map(|w| CAUSE_WORDS.iter().find(|c| c.0 == w).map(|c| c.1)).collect();
        (!evidence.trim().is_empty()).then_some((run.to_string(), named?))
    }).collect()
}

/// `sos gate ready-cause`: say why a recorded FAIL was red.
pub fn record_cause(root: &Path, run: &str, named: &[Cause], evidence: &str) -> i32 {
    let evidence = evidence.split_whitespace().collect::<Vec<_>>().join(" ");
    if evidence.is_empty() {
        eprintln!("⛔ sos gate ready-cause: no evidence given.\n  → How to fix: name what shows the cause: the fixing commit, a log line, or the rerun and its result. \
                   Not known yet: record nothing, and `sos score` counts the run as not recorded.");
        return 1;
    }
    let log = std::fs::read_to_string(root.join(LOG)).unwrap_or_default();
    let reds = log.lines().filter(|l| l.starts_with("FAIL ") && l.split(' ').nth(2) == Some(run)).count();
    if reds > 1 {
        eprintln!("⛔ sos gate ready-cause: {LOG} has {reds} FAILs at `{run}`, so one answer would speak for all of them.\n  → How to fix: record nothing for these; `sos score` counts them as not recorded.");
        return 1;
    }
    if reds == 0 {
        eprintln!("⛔ sos gate ready-cause: {LOG} has no FAIL at `{run}`.\n  → How to fix: copy the third field of the FAIL line there, e.g. 2026-11-22T20:54:49. A PASS or OVER has no cause to record.");
        return 1;
    }
    let words = CAUSE_WORDS.iter().filter(|c| named.contains(&c.1)).map(|c| c.0).collect::<Vec<_>>().join(",");
    let before = causes(root).contains_key(run);
    if let Err(e) = append(root, CAUSES, &format!("{run} {words} {} — {evidence}", crate::role::local_time("%Y-%m-%dT%H:%M:%S"))) {
        eprintln!("⛔ sos gate ready-cause: {e:#}.\n  → How to fix: make {CAUSES} writable and record it again.");
        return 2;
    }
    println!("Recorded for {run}: {words}{}. The run stays FAIL.", if before { " (replaces the earlier answer)" } else { "" });
    0
}

fn append(root: &Path, file: &str, line: &str) -> Result<()> {
    let path = root.join(file);
    std::fs::create_dir_all(path.parent().unwrap_or(root)).with_context(|| format!("creating the folder of {file}"))?;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path).with_context(|| format!("opening {file}"))?;
    writeln!(f, "{line}").with_context(|| format!("writing {file}"))
}

/// A process as `ps` shows it: pid and start time, so a reused pid is not taken for the old one.
#[cfg(unix)]
type Proc = (u32, String);

/// Every process now: itself and its parent's pid.
#[cfg(unix)]
fn processes() -> Vec<(Proc, u32)> {
    let out = Command::new("ps").env("LC_ALL", "C").args(["-A", "-o", "pid=,ppid=,lstart="]).output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    out.lines().filter_map(|l| {
        let mut f = l.split_whitespace();
        let (pid, parent) = (f.next()?.parse().ok()?, f.next()?.parse().ok()?);
        Some(((pid, f.collect::<Vec<_>>().join(" ")), parent))
    }).collect()
}

/// `known`, less what has ended, plus everything started under what is left.
#[cfg(unix)]
fn living(known: &[Proc], now: &[(Proc, u32)]) -> Vec<Proc> {
    let mut all: Vec<Proc> = now.iter().filter(|(p, _)| known.contains(p)).map(|(p, _)| p.clone()).collect();
    let mut i = 0;
    while i < all.len() {
        let parent = all[i].0;
        let new: Vec<Proc> = now.iter().filter(|(p, pp)| *pp == parent && !all.contains(p)).map(|(p, _)| p.clone()).collect();
        all.extend(new);
        i += 1;
    }
    all
}

/// Stop the command and all it started: asked first, so its own cleanup runs, then killed. Not by
/// process group: the command stays in ours, so Ctrl-C and a stopped agent shell still reach it.
/// The tree is read again each time, for what a cleanup starts and for pids that ended meanwhile.
/// Known limit: a cleanup that starts a background process and exits before the next reading leaves
/// it running, as it would after a normal run; it is never killed by guess.
fn stop(child: &mut Child, grace: Duration) {
    #[cfg(unix)]
    {
        // SAFETY: kill(2) on processes just listed as our own descendants; no memory is touched.
        let send = |ps: &[Proc], sig| ps.iter().for_each(|p| unsafe { libc::kill(p.0 as i32, sig); });
        let now = processes();
        let root: Vec<Proc> = now.iter().filter(|(p, _)| p.0 == child.id()).map(|(p, _)| p.clone()).collect();
        let mut tree = living(&root, &now);
        send(&tree, libc::SIGTERM);
        let t = Instant::now();
        while !tree.is_empty() && t.elapsed() < grace {
            std::thread::sleep(Duration::from_millis(100));
            let _ = child.try_wait(); // reap it, or it counts as alive
            tree = living(&tree, &processes());
        }
        // A few rounds, for what was started between a listing and its kill.
        for _ in 0..5 {
            if tree.is_empty() {
                break;
            }
            send(&tree, libc::SIGKILL);
            let _ = child.try_wait();
            std::thread::sleep(Duration::from_millis(50));
            tree = living(&tree, &processes());
        }
    }
    #[cfg(not(unix))]
    {
        let _ = grace;
        crate::role::kill_group(child.id());
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Wait for `child`; `None` when it was stopped after `limit`.
fn wait(child: &mut Child, limit: Option<Duration>, grace: Duration) -> std::io::Result<Option<ExitStatus>> {
    let Some(limit) = limit else { return child.wait().map(Some) };
    let start = Instant::now();
    loop {
        if let Some(s) = child.try_wait()? {
            return Ok(Some(s));
        }
        if start.elapsed() >= limit {
            stop(child, grace);
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// PASS only when green within the limit.
fn word(green: bool, secs: u64, max_minutes: u64) -> &'static str {
    match (green, max_minutes > 0 && secs > max_minutes * 60) {
        (false, _) => "FAIL",
        (true, true) => "OVER",
        (true, false) => "PASS",
    }
}

/// Minutes between two `YYYY-MM-DDTHH:MM:SS` local times; `None` when either is not one.
pub fn minutes_between(a: &str, b: &str) -> Option<i64> {
    let at = |s: &str| -> Option<i64> {
        let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
        let (y, m, d) = (n(0..4)?, n(5..7)?, n(8..10)?);
        // Days since 1970-01-01 (Hinnant, days_from_civil).
        let y = if m <= 2 { y - 1 } else { y };
        let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
        let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
        let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
        Some(days * 1440 + n(11..13)? * 60 + n(14..16)?)
    };
    Some(at(b)? - at(a)?)
}

/// Runs in a row, up to the last, that did not pass, and their seconds. A run that stopped at once
/// (0 s: a lint or a full disk) tested nothing and is not counted.
fn red_streak(log: &str) -> (usize, u64) {
    log.lines().rev().take_while(|l| !l.starts_with("PASS "))
        .filter_map(|l| l.split(' ').nth(3)?.strip_suffix('s')?.parse::<u64>().ok())
        .filter(|s| *s > 0)
        .fold((0, 0), |(n, t), s| (n + 1, t + s))
}

/// Two or more runs in a row without a pass: more runs are not the way out (four of 4.3–4.7 hours,
/// 03–05/12/2026, had one product defect between them).
pub fn streak_note(root: &Path) -> Option<String> {
    let (n, secs) = red_streak(&std::fs::read_to_string(root.join(LOG)).ok()?);
    (n >= 2).then(|| format!("Ready: {n} runs in a row without a pass ({:.1} h). Before another: name each red as product, test or machine, \
                              and rerun only the red tests until they are explained.", secs as f64 / 3600.0))
}

/// The last pass is more than a day old and the product has changed since: in Ninety-Five a button
/// pushed off the screen stayed hidden for 8 days that way (25/11–03/12/2026).
pub fn stale_note(root: &Path, review: &sos_gates::config::ReviewConfig) -> Option<String> {
    let log = std::fs::read_to_string(root.join(LOG)).ok()?;
    let mut f = log.lines().rev().find(|l| l.starts_with("PASS "))?.split(' ').skip(1);
    let (rev, at) = (f.next()?.trim_end_matches("+dirty"), f.next()?);
    let days = minutes_between(at, &crate::role::local_time("%Y-%m-%dT%H:%M:%S"))? / 1440;
    (days >= 1 && crate::review::changed_since(root, review, rev))
        .then(|| format!("Ready: no pass for {days} day(s) and the product code has changed since: run `sos gate ready` in the background today."))
}

pub fn run(root: &Path, cfg: &ReadyConfig, full: bool) -> i32 {
    let cmd = if full { cfg.full_cmd.trim() } else { cfg.cmd.trim() };
    let max = if full { 0 } else { cfg.max_minutes };
    if full && cmd.is_empty() {
        eprintln!("⛔ .sos.toml [ready] full_cmd is empty, so there is no full check to run.\n  \
                   → How to fix: set `full_cmd` to everything that proves a candidate (the slow tests `cmd` leaves out included), `git add .sos.toml`, then run this again. \
                   If `cmd` already runs everything, `sos gate ready` is the full check.");
        return 1;
    }
    if cmd.is_empty() {
        eprintln!("⛔ .sos.toml [ready] cmd is empty, so nothing proves the whole product works.\n  \
                   → How to fix: set `cmd` to what exercises the app end to end (e.g. \"make ready\"), `git add .sos.toml` (gates read what will be committed), then run this again.");
        return 1;
    }
    let rev = git(root, &["rev-parse", "--short", "HEAD"]).unwrap_or_else(|| "no-commit".into());
    // Its own log must not mark the next run dirty in an app whose .gitignore lacks the line yet.
    let rev = if tree_changed(root) { format!("{rev}+dirty") } else { rev };
    let ts = crate::role::local_time("%Y-%m-%dT%H:%M:%S");
    let start = Instant::now();
    // Git for Windows provides `sh`, as it does for hooks.
    let limit = (max > 0).then(|| Duration::from_secs(max * 120));
    let status = match Command::new("sh").args(["-c", cmd]).current_dir(root).spawn().and_then(|mut c| wait(&mut c, limit, GRACE)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("⛔ sos gate ready: could not start `sh` ({e}).\n  → How to fix: put a POSIX shell on PATH (Git for Windows ships one).");
            return 2;
        }
    };
    let secs = start.elapsed().as_secs();
    let word = word(status.is_some_and(|s| s.success()), secs, max);
    let code = status.map_or(124, |s| s.code().unwrap_or(-1));
    let line = format!("{word} {rev} {ts} {secs}s exit={code} — {}", cmd.split_whitespace().collect::<Vec<_>>().join(" "));
    if let Err(e) = append(root, LOG, &line) {
        eprintln!("⛔ sos gate ready: {e:#}.\n  → How to fix: make {LOG} writable and run again; the result was: {line}");
        return 2;
    }
    eprintln!("sos gate ready: {line}");
    let how = match (word, status) {
        ("PASS", _) => return 0,
        ("OVER", _) => format!("every check passed, but it took longer than [ready] max_minutes = {max}, so it does not count as a pass. Move side cases down to unit tests \
                                or into `full_cmd`; a test that guards a main journey stays. Raise the limit only with the reason beside it in .sos.toml."),
        (_, None) => format!("stopped at twice [ready] max_minutes = {max}. Find out whether it hung or has outgrown the limit, then split it: side cases go to unit tests or `full_cmd`."),
        _ => "fix what the command reported and rerun those tests alone; run `sos gate ready` again when they are green.".into(),
    };
    eprintln!("  → How to fix: {how}");
    if word == "FAIL" {
        eprintln!("  Once you know why it was red: sos gate ready-cause {ts} <app|test|machine, comma-separated> --evidence \"<commit, log line or rerun>\"");
    }
    if let Some(n) = streak_note(root) {
        eprintln!("  {n}");
    }
    1
}

/// What the banner says while nothing has ever passed. Same text as `scripts/status.sh`.
pub const NO_PASS: &str = "Note: `sos gate ready` has never passed here: get one journey working end to end (`sos gate skeleton`) before starting another.";

/// Whether any recorded run passed.
pub fn ever_passed(root: &Path) -> bool {
    std::fs::read_to_string(root.join(LOG)).is_ok_and(|l| l.lines().any(|l| l.starts_with("PASS ")))
}

/// `sos gate skeleton` — the skeleton stands: one journey runs end to end, proven by the last
/// recorded `sos gate ready`. Growing a second journey on a skeleton that does not run is how an
/// app ends up with every screen drawn and nothing working (plan
/// `docs/plans/QUY-TRINH-LAM-APP-NHAP-2026-11-12.md`, change 3). It reads the record and runs
/// nothing; it cannot know which journey the command walks, only that one was run and passed.
pub fn skeleton(root: &Path, cfg: &ReadyConfig) -> i32 {
    const HOW: &str = "finish the skeleton journey of the blueprint end to end on real data with a test that walks it, \
                       set `.sos.toml` [ready] cmd to run that test, and run `sos gate ready` until it passes. Do not start a second journey before that.";
    if cfg.cmd.trim().is_empty() {
        eprintln!("⛔ sos gate skeleton: .sos.toml [ready] cmd is empty, so nothing shows that one journey works end to end.\n  → How to fix: {HOW}");
        return 1;
    }
    let log = std::fs::read_to_string(root.join(LOG)).unwrap_or_default();
    // A `--full` run is another command and says nothing against the skeleton's.
    let words = |c: &str| c.split_whitespace().collect::<Vec<_>>().join(" ");
    let full = words(&cfg.full_cmd);
    let other = |l: &str| !full.is_empty() && full != words(&cfg.cmd) && l.split_once(" — ").is_some_and(|(_, ran)| ran == full);
    match log.lines().rev().find(|l| !l.trim().is_empty() && !other(l)) {
        Some(last) => match stands(last, cfg.cmd.trim()) {
            Ok(()) => {
                eprintln!("sos gate skeleton: ok — {}", last_note(root).unwrap_or_else(|| last.to_string()));
                0
            }
            Err(why) => {
                eprintln!("⛔ sos gate skeleton: the last end-to-end record {why}: {last}\n  → How to fix: {HOW}");
                1
            }
        },
        None => {
            eprintln!("⛔ sos gate skeleton: `sos gate ready` has never been run here ({LOG} has no run).\n  → How to fix: {HOW}");
            1
        }
    }
}

/// Whether a line of the log is a pass of the command configured now: the shape `run` writes
/// (`PASS <rev> <time> <secs>s exit=0 — <cmd>`) and the same command. A pass of another command
/// says nothing about the one the app now calls its end-to-end check.
fn stands(line: &str, cmd: &str) -> Result<(), &'static str> {
    let Some((head, ran)) = line.split_once(" — ") else { return Err("is not a line `sos gate ready` writes") };
    let f: Vec<&str> = head.split(' ').collect();
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let rev = |s: &str| s == "no-commit" || (s.len() >= 4 && s.bytes().all(|b| b.is_ascii_hexdigit()));
    // 2026-11-12T10:00:00
    let time = |s: &str| s.len() == 19 && s.bytes().enumerate().all(|(i, b)| match i {
        4 | 7 => b == b'-',
        10 => b == b'T',
        13 | 16 => b == b':',
        _ => b.is_ascii_digit(),
    });
    let shaped = f.len() == 5
        && ["PASS", "FAIL", "OVER"].contains(&f[0])
        && rev(f[1].strip_suffix("+dirty").unwrap_or(f[1]))
        && (time(f[2]) || digits(f[2])) // Unix seconds where `date` is not available
        && f[3].strip_suffix('s').is_some_and(digits)
        && f[4].strip_prefix("exit=").is_some_and(|c| digits(c.strip_prefix('-').unwrap_or(c)));
    if !shaped {
        return Err("is not a line `sos gate ready` writes");
    }
    if f[0] != "PASS" || f[4] != "exit=0" {
        return Err("did not pass");
    }
    if ran != cmd.split_whitespace().collect::<Vec<_>>().join(" ") {
        return Err("is for another command than `.sos.toml` [ready] cmd now names (run `sos gate ready` again)");
    }
    Ok(())
}

/// The tree is the record's own business: its log must not count as a change.
fn tree_changed(root: &Path) -> bool {
    git(root, &["status", "--porcelain", "--", ".", ":!evidence/ready"]).is_some_and(|s| !s.is_empty())
}

/// The last recorded run in `root`, with a note when it may not speak for what is here now: a PASS on
/// the same commit proves nothing about edits since, and one made on a dirty tree cannot be matched
/// to the tree now. Same text as `scripts/status.sh`.
pub fn last_note(root: &Path) -> Option<String> {
    let log = std::fs::read_to_string(root.join(LOG)).ok()?;
    let line = log.lines().rev().find(|l| !l.trim().is_empty())?;
    let logged = line.split(' ').nth(1).unwrap_or("");
    let rev = logged.trim_end_matches("+dirty");
    let head = git(root, &["rev-parse", "--short", "HEAD"]).unwrap_or_default();
    Some(if rev != head {
        format!("Ready: {line} (HEAD is now {head})")
    } else if rev != logged || tree_changed(root) {
        format!("Ready: {line} (the tree may differ from that run: rerun before handover)")
    } else {
        format!("Ready: {line}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAY_DIFFER: &str = "(the tree may differ from that run: rerun before handover)";

    fn repo() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        for a in [&["init", "-q"][..], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "x"][..]] {
            assert!(Command::new("git").current_dir(d.path()).args(a).status().unwrap().success());
        }
        d
    }

    #[test]
    fn records_revision_and_result_of_each_run() {
        let d = repo();
        let cfg = |c: &str| ReadyConfig { cmd: c.into(), ..Default::default() };
        assert_eq!(run(d.path(), &cfg("  "), false), 1);
        assert!(!d.path().join(LOG).exists());
        assert_eq!(last_note(d.path()), None);

        assert_eq!(run(d.path(), &cfg("exit 3"), false), 1);
        assert_eq!(run(d.path(), &cfg("pwd >/dev/null\ntrue"), false), 0);
        let log = std::fs::read_to_string(d.path().join(LOG)).unwrap();
        let head = git(d.path(), &["rev-parse", "--short", "HEAD"]).unwrap();
        let lines: Vec<&str> = log.lines().collect();
        assert!(lines[0].starts_with(&format!("FAIL {head} ")) && lines[0].contains(" exit=3 — exit 3"), "{log}");
        assert!(lines[1].starts_with(&format!("PASS {head} ")) && lines[1].ends_with("— pwd >/dev/null true"), "{log}");
        assert_eq!(last_note(d.path()).unwrap(), format!("Ready: {}", lines[1]));

        // Edited after a clean PASS: same commit, but the record no longer speaks for the tree.
        std::fs::write(d.path().join("later.txt"), "x").unwrap();
        assert!(last_note(d.path()).unwrap().ends_with(MAY_DIFFER), "{:?}", last_note(d.path()));
        std::fs::remove_file(d.path().join("later.txt")).unwrap();

        // A later commit: the record no longer speaks for HEAD, and the note says so.
        assert!(Command::new("git").current_dir(d.path())
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "y"]).status().unwrap().success());
        let now = git(d.path(), &["rev-parse", "--short", "HEAD"]).unwrap();
        assert!(last_note(d.path()).unwrap().ends_with(&format!("(HEAD is now {now})")));
    }

    #[test]
    fn skeleton_stands_only_when_the_last_recorded_run_passed() {
        let d = repo();
        let cfg = |c: &str| ReadyConfig { cmd: c.into(), ..Default::default() };
        // No command, then a command never run: both block.
        assert_eq!(skeleton(d.path(), &cfg("")), 1);
        assert_eq!(skeleton(d.path(), &cfg("true")), 1);
        assert!(!ever_passed(d.path()));
        // A failed run blocks; a pass opens it; a later failure closes it again.
        assert_eq!(run(d.path(), &cfg("false"), false), 1);
        assert_eq!(skeleton(d.path(), &cfg("false")), 1);
        assert!(!ever_passed(d.path()));
        assert_eq!(run(d.path(), &cfg("true"), false), 0);
        assert_eq!(skeleton(d.path(), &cfg("true")), 0);
        assert!(ever_passed(d.path()));
        assert_eq!(run(d.path(), &cfg("false"), false), 1);
        assert_eq!(skeleton(d.path(), &cfg("true")), 1);
        // The record still holds the command: an emptied [ready] cmd blocks whatever the log says.
        assert_eq!(run(d.path(), &cfg("true"), false), 0);
        assert_eq!(skeleton(d.path(), &cfg(" ")), 1);
        // A pass of another command, or a line `sos gate ready` did not write, proves nothing.
        assert_eq!(skeleton(d.path(), &cfg("true && true")), 1);
        assert_eq!(skeleton(d.path(), &cfg("true")), 0);
        std::fs::write(d.path().join(LOG), "PASS garbage\n").unwrap();
        assert_eq!(skeleton(d.path(), &cfg("true")), 1);
        for bad in ["PASS garbage garbage garbage exit=0 — true", "PASS abc1234 yesterday 1s exit=0 — true",
                    "PASS abc1234 2026-11-12T10:00:00 fast exit=0 — true", "PASS not-a-rev 2026-11-12T10:00:00 1s exit=0 — true"] {
            std::fs::write(d.path().join(LOG), format!("{bad}\n")).unwrap();
            assert_eq!(skeleton(d.path(), &cfg("true")), 1, "{bad}");
        }
        std::fs::write(d.path().join(LOG), "FAIL abc1234 2026-11-12T10:00:00 1s exit=1 — true\nPASS abc1234+dirty 1794477600 1s exit=0 — true\n").unwrap();
        assert_eq!(skeleton(d.path(), &cfg("true")), 0);
        std::fs::write(d.path().join(LOG), "PASS abc1234 2026-11-12T10:00:00 1s exit=1 — true\n").unwrap();
        assert_eq!(skeleton(d.path(), &cfg("true")), 1);
    }

    #[test]
    fn a_dirty_tree_is_named_and_a_run_that_cannot_be_recorded_fails() {
        let d = repo();
        std::fs::write(d.path().join("x.txt"), "x").unwrap();
        assert_eq!(run(d.path(), &ReadyConfig { cmd: "true".into(), ..Default::default() }, false), 0);
        let head = git(d.path(), &["rev-parse", "--short", "HEAD"]).unwrap();
        assert!(std::fs::read_to_string(d.path().join(LOG)).unwrap().starts_with(&format!("PASS {head}+dirty ")));
        // Run on a dirty tree, then read on a dirty or a clean one: neither can be matched to that run.
        assert!(last_note(d.path()).unwrap().ends_with(MAY_DIFFER));
        std::fs::remove_file(d.path().join("x.txt")).unwrap();
        assert!(last_note(d.path()).unwrap().ends_with(MAY_DIFFER));
        // `evidence/ready` is a file: the check passes but leaves no record, so the gate says no.
        let e = repo();
        std::fs::create_dir(e.path().join("evidence")).unwrap();
        std::fs::write(e.path().join("evidence/ready"), "").unwrap();
        assert_eq!(run(e.path(), &ReadyConfig { cmd: "true".into(), ..Default::default() }, false), 2);
    }

    #[test]
    fn a_green_run_over_the_limit_is_not_a_pass() {
        assert_eq!(word(true, 45 * 60, 45), "PASS");
        assert_eq!(word(true, 47 * 60, 45), "OVER"); // Ninety-Five, 15/11/2026
        assert_eq!(word(false, 1, 45), "FAIL");
        assert_eq!(word(true, 24_000, 0), "PASS");
        // Recorded, read back as a line of the gate, and not a standing skeleton.
        assert_eq!(stands("OVER abc1234 2026-11-15T08:16:00 2820s exit=0 — true", "true"), Err("did not pass"));
    }

    #[cfg(unix)]
    #[test]
    fn a_run_at_twice_the_limit_is_stopped_with_everything_it_started() {
        let d = tempfile::tempdir().unwrap();
        let mut c = Command::new("sh").current_dir(d.path())
            .args(["-c", "trap 'echo cleaned > cleaned; exit 143' TERM; sleep 300 & echo $! > pid; wait"]).spawn().unwrap();
        let t = Instant::now();
        assert!(wait(&mut c, Some(Duration::from_secs(1)), Duration::from_secs(10)).unwrap().is_none());
        assert!(t.elapsed() < Duration::from_secs(8), "{:?}", t.elapsed());
        assert!(d.path().join("cleaned").is_file(), "its own cleanup ran");
        let pid = std::fs::read_to_string(d.path().join("pid")).unwrap();
        assert!(!Command::new("kill").args(["-0", pid.trim()]).stderr(std::process::Stdio::null()).status().unwrap().success(), "the grandchild is gone");
        let mut quick = Command::new("sh").args(["-c", "exit 3"]).spawn().unwrap();
        assert_eq!(wait(&mut quick, Some(Duration::from_secs(30)), GRACE).unwrap().unwrap().code(), Some(3));
    }

    #[cfg(unix)]
    #[test]
    fn a_process_the_cleanup_starts_is_stopped_and_a_reused_pid_is_not() {
        let d = tempfile::tempdir().unwrap();
        // The cleanup itself hangs on a new process, past the grace period.
        let mut c = Command::new("sh").current_dir(d.path())
            .args(["-c", "trap 'sh -c \"trap : TERM; echo \\$\\$ > late; while :; do sleep 1; done\"' TERM; while :; do sleep 1; done"]).spawn().unwrap();
        assert!(wait(&mut c, Some(Duration::from_secs(1)), Duration::from_secs(3)).unwrap().is_none());
        let pid = std::fs::read_to_string(d.path().join("late")).expect("the cleanup started it");
        assert!(!Command::new("kill").args(["-0", pid.trim()]).stderr(std::process::Stdio::null()).status().unwrap().success(), "{pid} still runs");

        let p = |pid: u32, at: &str| (pid, at.to_string());
        let now = vec![(p(10, "Mon 10:00"), 1), (p(11, "Mon 12:00"), 1), (p(12, "Mon 10:05"), 10)];
        // 11 ended and its pid went to someone else's process (another start time): left alone.
        assert_eq!(living(&[p(10, "Mon 10:00"), p(11, "Mon 10:01")], &now), vec![p(10, "Mon 10:00"), p(12, "Mon 10:05")]);
    }

    #[test]
    fn full_runs_its_own_command_and_leaves_the_skeleton_alone() {
        let d = repo();
        let cfg = ReadyConfig { cmd: "true".into(), full_cmd: "true  && false".into(), max_minutes: 45 };
        assert_eq!(run(d.path(), &ReadyConfig { cmd: "true".into(), ..Default::default() }, true), 1);
        assert!(!d.path().join(LOG).exists());
        assert_eq!(run(d.path(), &cfg, false), 0);
        assert_eq!(run(d.path(), &cfg, true), 1);
        assert!(last_note(d.path()).unwrap().contains("— true && false"));
        assert_eq!(skeleton(d.path(), &cfg), 0);
    }

    #[test]
    fn a_cause_is_recorded_beside_the_run_and_changes_no_verdict() {
        use Cause::*;
        let d = repo();
        let p = d.path();
        let cfg = ReadyConfig { cmd: "r".into(), ..Default::default() };
        std::fs::create_dir_all(p.join("evidence/ready")).unwrap();
        let log = "FAIL abc1234 2026-11-22T20:54:49 0s exit=1 — r\nPASS abc1234 2026-11-22T21:00:00 9s exit=0 — r\n\
                   OVER abc1234 2026-11-22T22:00:00 9s exit=0 — r\nFAIL abc1234 2026-11-23T09:44:02 7837s exit=65 — r\n";
        std::fs::write(p.join(LOG), log).unwrap();
        assert!(causes(p).is_empty(), "a log from before this file has no answers");

        // Refused: no such run, a PASS, an OVER, no evidence. Nothing is written.
        for run in ["2026-01-01T00:00:00", "2026-11-22T21:00:00", "2026-11-22T22:00:00", ""] {
            assert_eq!(record_cause(p, run, &[Test], "x"), 1, "{run}");
        }
        assert_eq!(record_cause(p, "2026-11-22T20:54:49", &[Machine], " \n "), 1);
        assert!(!p.join(CAUSES).exists());

        // Two reds that started in the same second cannot be told apart.
        std::fs::write(p.join(LOG), format!("{log}FAIL abc1234 2026-11-23T09:44:02 1s exit=1 — r\n")).unwrap();
        assert_eq!(record_cause(p, "2026-11-23T09:44:02", &[Machine], "x"), 1);
        assert!(!p.join(CAUSES).exists());
        std::fs::write(p.join(LOG), log).unwrap();

        let note = last_note(p);
        assert_eq!(record_cause(p, "2026-11-22T20:54:49", &[App], "a guess"), 0);
        assert_eq!(record_cause(p, "2026-11-22T20:54:49", &[Machine], "stale lock:\npid 15319 was dead"), 0);
        assert_eq!(record_cause(p, "2026-11-23T09:44:02", &[Machine, Test, Machine], "erase + fcfbedb"), 0);
        let c = causes(p);
        assert_eq!(c["2026-11-22T20:54:49"], [Machine], "the latest answer counts");
        assert_eq!(c["2026-11-23T09:44:02"], [Test, Machine]);
        assert_eq!(std::fs::read_to_string(p.join(CAUSES)).unwrap().lines().count(), 3, "earlier answers stay on file");

        assert_eq!(std::fs::read_to_string(p.join(LOG)).unwrap(), log);
        assert_eq!(last_note(p), note);
        assert_eq!(skeleton(p, &cfg), 1);

        // Edited by hand: an unknown word or no evidence is no answer.
        std::fs::write(p.join(CAUSES), "a flake t — x\nb test t — \nc test,flake t — x\nd test t — x\ngarbage\n").unwrap();
        assert_eq!(causes(p).into_keys().collect::<Vec<_>>(), ["d"]);
    }

    #[test]
    fn counts_reds_in_a_row_and_a_pass_gone_stale() {
        // 03–05/12/2026: four reds of 4.3–4.7 h; the two that stopped at once tested nothing.
        let log = "PASS 5d788ac 2026-11-23T17:03:00 7260s exit=0 — r\nFAIL a 2026-11-26T09:15:00 0s exit=1 — r\nFAIL b 2026-12-03T16:17:00 16390s exit=1 — r\n\
                   FAIL c 2026-12-04T14:16:00 16946s exit=1 — r\nFAIL d 2026-12-05T07:44:00 15599s exit=1 — r\nFAIL e 2026-12-05T12:16:00 15950s exit=1 — r\n";
        assert_eq!(red_streak(log), (4, 64_885));
        assert_eq!(red_streak("FAIL a t 9s exit=1 — r\nPASS b t 9s exit=0 — r\n"), (0, 0));
        assert_eq!(minutes_between("2026-11-30T23:50:00", "2026-12-01T00:10:00"), Some(20));
        assert_eq!(minutes_between("2024-02-28T00:00:00", "2024-03-01T00:00:00"), Some(2 * 1440));
        assert_eq!(minutes_between("1794477600", "2026-12-01T00:10:00"), None);

        let d = repo();
        let head = git(d.path(), &["rev-parse", "--short", "HEAD"]).unwrap();
        std::fs::create_dir_all(d.path().join("evidence/ready")).unwrap();
        std::fs::write(d.path().join(LOG), format!("PASS {head} 2020-11-23T17:03:00 9s exit=0 — r\n")).unwrap();
        let cfg = Default::default();
        assert_eq!(stale_note(d.path(), &cfg), None, "nothing changed");
        std::fs::write(d.path().join("App.swift"), "x").unwrap();
        assert!(Command::new("git").current_dir(d.path()).args(["add", "App.swift"]).status().unwrap().success());
        assert!(stale_note(d.path(), &cfg).unwrap().contains("no pass for"));
    }
}
