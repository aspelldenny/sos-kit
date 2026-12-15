//! `sos review`: a review loop stops by itself when the product has stopped changing.
//!
//! Why (Ninety-Five, 26/11–03/12/2026): 34 reviews in a row of one accessibility test tool while the
//! app's code did not change; each round found a new counterexample in the tool, so "stop when there
//! is no new evidence" never applied, and only Chủ nhà ended it. Plan:
//! `docs/plans/DUNG-VONG-SOAT-2026-12-15.md`. Before each review the kit takes a fingerprint of the
//! product code in the working tree and counts the reviews already made of exactly that code. After
//! 3 it asks for a recorded decision, every 3 more again, and from 9 on for Chủ nhà's own words.
//! Both ways to call Người soát are counted: `sos role reviewer` and Claude Code's `reviewer`
//! subagent (`sos hook claude pre-agent`).
//!
//! Its own log, not `calls.jsonl`: older `sos` binaries read every line there as an advisor call.

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use regex::Regex;
use serde_json::{json, Value};
use sos_gates::config::ReviewConfig;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub const LOG: &str = ".advise-state/reviews.jsonl";
/// Reviews of unchanged product code before a decision is due, and added by each decision.
const STEP: usize = 3;
/// From this many on, a decision needs Chủ nhà's words.
const OWNER_AT: usize = 9;

#[derive(Subcommand)]
pub enum ReviewCmd {
    /// Record what changes after 3 reviews of unchanged product code; allows 3 more.
    Decide {
        /// What will be done differently, or which limit is recorded and what the check then does not catch.
        text: String,
        /// The text is what Chủ nhà answered (needed from the 10th review on).
        #[arg(long)]
        owner: bool,
    },
}

/// Whether `path` is product code: `[review] product` when set, else everything but docs, tests,
/// evidence, the kit, scripts and hidden files. Xcode test targets are folders named `…Tests`.
fn is_product(path: &str, custom: Option<&Regex>) -> bool {
    if let Some(re) = custom {
        return re.is_match(path);
    }
    let mut parts: Vec<&str> = path.split('/').collect();
    let name = parts.pop().unwrap_or("");
    if parts.first().is_some_and(|d| ["docs", "evidence", "harness-lite", "scripts"].contains(d)) {
        return false;
    }
    let test_dir = |d: &&str| ["test", "tests", "e2e", "fixtures", "__tests__"].contains(d) || d.ends_with("Tests");
    if parts.iter().any(|d| d.starts_with('.') || test_dir(&d)) || name.starts_with('.') || name.ends_with(".md") {
        return false;
    }
    let stem = name.split('.').next().unwrap_or("");
    !(name.contains(".test.") || name.contains(".spec.") || stem.ends_with("_test") || stem.starts_with("test_"))
}

pub fn pattern(cfg: &ReviewConfig) -> Result<Option<Regex>> {
    if cfg.product.is_empty() {
        return Ok(None);
    }
    Regex::new(&cfg.product).map(Some).with_context(|| format!(".sos.toml [review] product is not a valid regex: {:?}", cfg.product))
}

fn git(root: &Path, args: &[&str], input: &str) -> Result<String> {
    let mut child = Command::new("git").current_dir(root).args(args)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().context("starting git")?;
    let mut stdin = child.stdin.take().expect("piped stdin");
    let text = input.to_string();
    let writer = std::thread::spawn(move || { let _ = stdin.write_all(text.as_bytes()); });
    let o = child.wait_with_output()?;
    let _ = writer.join();
    if !o.status.success() {
        bail!("git {} failed: {}", args.join(" "), String::from_utf8_lossy(&o.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

/// The mode git would store for the edited regular file `path`; `indexed` is its "<mode> <blob>" now.
#[cfg(unix)]
fn mode(root: &Path, path: &str, _indexed: Option<&String>) -> String {
    use std::os::unix::fs::PermissionsExt;
    let exec = std::fs::metadata(root.join(path)).is_ok_and(|m| m.permissions().mode() & 0o100 != 0);
    if exec { "100755" } else { "100644" }.into()
}

/// Windows has no executable bit to read: what the index says stands.
#[cfg(not(unix))]
fn mode(_root: &Path, _path: &str, indexed: Option<&String>) -> String {
    indexed.and_then(|e| e.split(' ').next()).unwrap_or("100644").into()
}

/// The state of the product code in the working tree: the same whether a change is uncommitted,
/// staged or committed. `None` when no file counts as product (a repo of documents).
pub fn fingerprint(root: &Path, cfg: &ReviewConfig) -> Result<Option<String>> {
    let re = pattern(cfg)?;
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    for e in git(root, &["ls-files", "-s", "-z"], "")?.split('\0') {
        // "<mode> <blob> <stage>\t<path>"
        let Some((meta, path)) = e.split_once('\t') else { continue };
        if is_product(path, re.as_ref()) {
            files.insert(path.into(), meta.rsplit_once(' ').map_or(meta, |(mode_blob, _)| mode_blob).into());
        }
    }
    // What the index does not say: edited, deleted and new files.
    let mut edited: Vec<String> = Vec::new();
    for path in git(root, &["ls-files", "-z", "-m", "-d", "-o", "--exclude-standard"], "")?.split('\0') {
        if path.is_empty() || path.contains('\n') || !is_product(path, re.as_ref()) {
            continue;
        }
        // A symlink is its target's path, as git stores it, not what it points to.
        let full = root.join(path);
        match std::fs::symlink_metadata(&full) {
            Ok(m) if m.is_symlink() => {
                let to = std::fs::read_link(&full)?.to_string_lossy().into_owned();
                files.insert(path.into(), format!("120000 {}", git(root, &["hash-object", "--stdin"], &to)?.trim()));
            }
            Ok(m) if m.is_file() => edited.push(path.into()),
            _ => {
                files.remove(path);
            }
        }
    }
    edited.sort();
    edited.dedup();
    if !edited.is_empty() {
        let blobs = git(root, &["hash-object", "--stdin-paths"], &(edited.join("\n") + "\n"))?;
        for (path, blob) in edited.into_iter().zip(blobs.lines()) {
            let mode = mode(root, &path, files.get(&path));
            files.insert(path, format!("{mode} {blob}"));
        }
    }
    if files.is_empty() {
        return Ok(None);
    }
    let list: String = files.iter().map(|(p, b)| format!("{b} {p}\n")).collect();
    Ok(Some(git(root, &["hash-object", "--stdin"], &list)?.trim().to_string()))
}

/// Whether product code differs between commit `rev` and the working tree.
pub fn changed_since(root: &Path, cfg: &ReviewConfig, rev: &str) -> bool {
    let Ok(re) = pattern(cfg) else { return false };
    git(root, &["diff", "--name-only", "-z", rev, "--"], "")
        .is_ok_and(|o| o.split('\0').any(|p| !p.is_empty() && is_product(p, re.as_ref())))
}

/// The reviews and decisions recorded for one state of the product code.
#[derive(Debug, Default, PartialEq)]
pub struct Loop {
    pub reviews: usize,
    pub decisions: usize,
    /// Local time of the first of these reviews.
    pub since: String,
}

impl Loop {
    fn allowed(&self) -> usize {
        STEP * (1 + self.decisions)
    }
    fn due(&self) -> bool {
        self.reviews >= self.allowed()
    }
}

pub fn state(root: &Path, product: &str) -> Loop {
    let mut l = Loop::default();
    for line in std::fs::read_to_string(root.join(LOG)).unwrap_or_default().lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        if v["product"].as_str() != Some(product) {
            continue;
        }
        match v["kind"].as_str() {
            Some("review") => {
                if l.reviews == 0 {
                    l.since = v["ts"].as_str().unwrap_or("").into();
                }
                l.reviews += 1;
            }
            Some("decision") => l.decisions += 1,
            _ => {}
        }
    }
    l
}

fn append(root: &Path, line: Value) -> Result<()> {
    let path = root.join(LOG);
    std::fs::create_dir_all(path.parent().unwrap_or(root))?;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path).with_context(|| format!("opening {LOG}"))?;
    writeln!(f, "{line}").with_context(|| format!("writing {LOG}"))
}

fn now() -> String {
    crate::role::local_time("%Y-%m-%dT%H:%M:%S")
}

pub fn record(root: &Path, product: &str, via: &str) -> Result<()> {
    append(root, json!({"ts": now(), "kind": "review", "via": via, "product": product}))
}

/// Claude Code is about to start its `reviewer` subagent: the refusal, or the review counted.
pub fn native(root: &Path) -> Result<Option<String>> {
    let cfg = sos_gates::config::load(root)?;
    let Some(p) = fingerprint(root, &cfg.review)? else { return Ok(None) };
    let why = refusal(&state(root, &p));
    if why.is_none() {
        record(root, &p, "subagent")?;
    }
    Ok(why)
}

/// "over 14 h" since `ts`, or nothing when a clock cannot be read.
fn over(ts: &str) -> String {
    crate::ready::minutes_between(ts, &now()).map(|m| format!(" over {:.1} h", m as f64 / 60.0)).unwrap_or_default()
}

/// Why one more review may not start, or `None`.
pub fn refusal(l: &Loop) -> Option<String> {
    if !l.due() {
        return None;
    }
    let head = format!("⛔ {} reviews{} and the product code has not changed since the first of them: this loop is no longer improving the product.\n",
                       l.reviews, over(&l.since));
    Some(head + &if l.reviews >= OWNER_AT {
        "  → How to fix: stop here unless Chủ nhà wants it. Tell them in plain words how many reviews and hours this took, what a user gets from more, \
         and what is not checked if it stops; then record the answer: sos review decide --owner \"<what Chủ nhà said>\" (3 more reviews).".to_string()
    } else {
        "  → How to fix: do not just review again. Choose one: repair it another way; drop or replace the check; or record the limit in the state doc and move on. \
         An open defect in the product stays open whatever you choose. Then: sos review decide \"<the choice, and what the check does not catch>\" (3 more reviews).".to_string()
    })
}

/// The banner line once a loop has passed its first decision point.
pub fn note(root: &Path, cfg: &ReviewConfig) -> Option<String> {
    if !root.join(LOG).is_file() {
        return None;
    }
    let l = state(root, &fingerprint(root, cfg).ok()??);
    (l.reviews >= STEP).then(|| format!("Review loop: {} reviews{} since the product code last changed, {} decision(s) recorded (`sos review`).",
                                        l.reviews, over(&l.since), l.decisions))
}

pub fn run(cmd: Option<ReviewCmd>) -> Result<i32> {
    let root = crate::kit::repo_root(Path::new("."))?;
    let cfg = sos_gates::config::load(&root)?;
    let Some(product) = fingerprint(&root, &cfg.review)? else {
        println!("No file here counts as product code, so reviews are not counted. Set `.sos.toml` [review] product (a regex of paths) if some should.");
        return Ok(0);
    };
    let l = state(&root, &product);
    match cmd {
        None => {
            println!("{} review(s){} of the product code as it is now, {} decision(s); the next decision is due at {}.",
                     l.reviews, if l.reviews > 0 { over(&l.since) } else { String::new() }, l.decisions, l.allowed());
            if let Some(why) = refusal(&l) {
                println!("{why}");
            }
            Ok(0)
        }
        Some(ReviewCmd::Decide { text, owner }) => {
            let text = text.trim();
            if text.is_empty() {
                bail!("the decision is empty: say what changes, or which limit is recorded and what the check does not catch");
            }
            if !l.due() {
                bail!("nothing to decide yet: {} of {} reviews used on this product code", l.reviews, l.allowed());
            }
            if l.reviews >= OWNER_AT && !owner {
                bail!("{} reviews of unchanged product code: from {OWNER_AT} on only Chủ nhà decides. Ask, then pass their words with --owner", l.reviews);
            }
            append(&root, json!({"ts": now(), "kind": "decision", "owner": owner, "text": text, "product": product}))?;
            println!("Recorded; {STEP} more reviews of this product code.");
            Ok(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_targets_docs_and_kit_files_are_not_product() {
        for p in ["ios/NinetyFive/UI/App.swift", "src/main.rs", "app/page.tsx", "ios/project.yml", "lib/contests/a.py"] {
            assert!(is_product(p, None), "{p}");
        }
        for p in ["ios/NinetyFiveUITests/A11yAuditUITests.swift", "ios/NinetyFiveTests/X.swift", "tests/a.rs", "src/a.test.ts", "src/b.spec.tsx",
                  "pkg/x_test.go", "pkg/test_x.py", "docs/A.html", "README.md", "evidence/roles/a.md", "harness-lite/CONTRACT.md",
                  "scripts/ready.sh", ".sos.toml", ".claude/settings.json", "web/__tests__/a.js"] {
            assert!(!is_product(p, None), "{p}");
        }
        // Ninety-Five: the statistics engine the app links lives under scripts/.
        let re = Regex::new("^(ios/NinetyFive|scripts/engine/Sources)/").unwrap();
        assert!(is_product("scripts/engine/Sources/NFEngine/Stats.swift", Some(&re)));
        assert!(!is_product("ios/NinetyFiveUITests/A11yAuditUITests.swift", Some(&re)));
    }

    #[cfg(unix)]
    #[test]
    fn staging_and_committing_keep_the_fingerprint_and_any_real_change_moves_it() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        let cfg = ReviewConfig::default();
        let g = |a: &[&str]| git(r, a, "").unwrap();
        let fp = || fingerprint(r, &cfg).unwrap();
        g(&["init", "-q"]);
        assert_eq!(fp(), None);
        std::fs::write(r.join("run.sh"), "echo\n").unwrap();
        std::fs::write(r.join("b.sh"), "echo b\n").unwrap();
        std::os::unix::fs::symlink("run.sh", r.join("link")).unwrap();
        std::fs::set_permissions(r.join("b.sh"), std::fs::Permissions::from_mode(0o755)).unwrap();
        let new = fp();
        g(&["add", "-A"]);
        assert_eq!(fp(), new, "staged");
        g(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "x"]);
        assert_eq!(fp(), new, "committed");
        std::fs::set_permissions(r.join("run.sh"), std::fs::Permissions::from_mode(0o755)).unwrap();
        let exec = fp();
        assert_ne!(exec, new, "made executable");
        g(&["add", "-A"]);
        assert_eq!(fp(), exec);
        std::fs::remove_file(r.join("link")).unwrap();
        std::os::unix::fs::symlink("b.sh", r.join("link")).unwrap();
        let relinked = fp();
        assert_ne!(relinked, exec, "points elsewhere");
        g(&["add", "-A"]);
        assert_eq!(fp(), relinked);
        std::fs::remove_file(r.join("b.sh")).unwrap();
        assert_ne!(fp(), relinked, "deleted");
    }

    /// The 34 reviews of 30/11–03/12/2026 on one state of the app: the 4th is refused, a decision
    /// buys 3, and no decision of Quản đốc's own gets past the 9th.
    #[test]
    fn the_ninety_five_loop_meets_a_decision_at_four_and_the_owner_at_ten() {
        let mut l = Loop::default();
        let (mut asked, mut owner_asked) = (Vec::new(), Vec::new());
        for n in 1..=34 {
            if let Some(why) = refusal(&l) {
                asked.push(n);
                if why.contains("--owner") {
                    owner_asked.push(n);
                }
                l.decisions += 1;
            }
            assert_eq!(refusal(&l), None, "one decision allows the next review");
            l.reviews += 1;
        }
        assert_eq!(asked, [4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34]);
        assert_eq!(owner_asked[0], 10);
    }
}
