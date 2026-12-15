//! `sos role`: the real binary with stub `codex` / `claude` CLIs on PATH.

use std::path::Path;
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git").current_dir(dir).args(args)
        .env("GIT_AUTHOR_NAME", "t").env("GIT_AUTHOR_EMAIL", "t@t").env("GIT_COMMITTER_NAME", "t").env("GIT_COMMITTER_EMAIL", "t@t")
        .status().unwrap().success();
    assert!(ok, "git {args:?}");
}

/// A repo with a role table, a state doc, a brief, and stub CLIs in `bin/`.
fn setup() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("repo");
    std::fs::create_dir_all(p.join("docs")).unwrap();
    git(&p, &["init", "-q"]);
    std::fs::write(p.join(".sos.toml"), "[state]\nfile = \"docs/PROGRESS.md\"\n\
        [roles.reviewer.claude]\nbackend = \"codex\"\nmodel = \"gpt-x\"\neffort = \"high\"\nsandbox = \"read-only\"\n\
        [roles.reviewer.codex]\nbackend = \"claude\"\nmodel = \"opus\"\neffort = \"high\"\n\
        [roles.worker]\nbackend = \"codex\"\nmodel = \"gpt-y\"\neffort = \"medium\"\n").unwrap();
    std::fs::write(p.join("docs/PROGRESS.md"), "# Progress\n\n## Current\n\nP5 refund fence\n\n## Done\n\nP1 old login screen\n").unwrap();
    std::fs::write(d.path().join("brief.md"), "Check the refund journey.\n").unwrap();
    git(&p, &["add", "-A"]);
    git(&p, &["commit", "-qm", "init"]);
    let bin = d.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    // codex: save stdin, write the -o file, optionally hang.
    let codex = "#!/usr/bin/env bash\nout=\nwhile [ $# -gt 0 ]; do [ \"$1\" = -o ] && out=$2; shift; done\n\
                 cat > \"$STUB_DIR/prompt.txt\"\n[ -n \"$STUB_SLEEP\" ] && sleep \"$STUB_SLEEP\"\necho 'REVIEW: 1 blocking' > \"$out\"\n";
    let claude = "#!/usr/bin/env bash\ncat > \"$STUB_DIR/prompt.txt\"\necho \"$@\" > \"$STUB_DIR/args.txt\"\n\
                  echo '{\"result\":\"CLAUDE REVIEW ok\",\"is_error\":false}'\n";
    // Windows runs neither: npm installs `codex.cmd` / `claude.cmd`, so the stubs are batch files there.
    let codex_cmd = r#"@echo off
setlocal
:a
if "%~1"=="" goto b
if "%~1"=="-o" set "OUT=%~2"
shift
goto a
:b
findstr "^" > "%STUB_DIR%\prompt.txt"
if defined STUB_SLEEP ping -n %STUB_SLEEP% 127.0.0.1 >nul
echo REVIEW: 1 blocking> "%OUT%"
"#;
    let claude_cmd = r#"@echo off
findstr "^" > "%STUB_DIR%\prompt.txt"
echo %*> "%STUB_DIR%\args.txt"
echo {"result":"CLAUDE REVIEW ok","is_error":false}
"#;
    stub(&bin, "codex", codex, codex_cmd);
    stub(&bin, "claude", claude, claude_cmd);
    d
}

fn stub(bin: &Path, name: &str, sh: &str, cmd: &str) {
    if cfg!(windows) {
        std::fs::write(bin.join(format!("{name}.cmd")), cmd.replace('\n', "\r\n")).unwrap();
        return;
    }
    std::fs::write(bin.join(name), sh).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(bin.join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn sos(d: &Path, args: &[&str], extra: &[(&str, &str)]) -> Output {
    let rest = std::env::var_os("PATH").unwrap();
    let path = std::env::join_paths(std::iter::once(d.join("bin")).chain(std::env::split_paths(&rest))).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_sos"));
    c.current_dir(d.join("repo")).args(args).env("PATH", path).env("STUB_DIR", d);
    for (k, v) in extra {
        c.env(k, v);
    }
    // A hung run must fail this test by name, not stall the whole suite.
    c.stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
    let mut child = c.spawn().unwrap();
    let start = std::time::Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > std::time::Duration::from_secs(60) {
            let _ = child.kill();
            panic!("sos {args:?} still running after 60 s");
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    child.wait_with_output().unwrap()
}

fn out(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

#[test]
fn reviewer_for_claude_work_runs_codex_with_stdin_closed() {
    let d = setup();
    let brief = d.path().join("brief.md");
    let o = sos(d.path(), &["role", "reviewer", "--from", "claude", "--brief", brief.to_str().unwrap()], &[]);
    assert!(o.status.success(), "{}", out(&o));
    assert!(String::from_utf8_lossy(&o.stdout).contains("REVIEW: 1 blocking"));
    let prompt = std::fs::read_to_string(d.path().join("prompt.txt")).unwrap();
    assert!(prompt.contains("Check the refund journey") && prompt.contains("P5 refund fence"), "{prompt}");
    // Not a bare "P1": a random temp dir in the prompt can contain it (CI, 20/10/2026: .tmpfP1ttq).
    assert!(!prompt.contains("old login screen"), "only the first state section: {prompt}");
    let log = std::fs::read_to_string(d.path().join("repo/.advise-state/calls.jsonl")).unwrap();
    assert!(log.contains("\"role\":\"reviewer\"") && log.contains("gpt-x"), "{log}");
}

#[cfg(unix)]
#[test]
fn a_non_executable_cli_earlier_on_path_is_skipped() {
    // exec(3) semantics, which the Windows PATHEXT lookup must not lose (review 23/10/2026).
    let d = setup();
    let first = d.path().join("first");
    std::fs::create_dir_all(&first).unwrap();
    std::fs::write(first.join("codex"), "not a program\n").unwrap();
    let path = format!("{}:{}:{}", first.display(), d.path().join("bin").display(), std::env::var("PATH").unwrap());
    let brief = d.path().join("brief.md");
    let o = sos(d.path(), &["role", "reviewer", "--from", "claude", "--brief", brief.to_str().unwrap()], &[("PATH", &path)]);
    assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).contains("REVIEW: 1 blocking"), "{}", out(&o));
}

#[test]
fn reviewer_for_codex_work_runs_claude_read_only() {
    let d = setup();
    let brief = d.path().join("brief.md");
    let o = sos(d.path(), &["role", "reviewer", "--from", "codex", "--brief", brief.to_str().unwrap()], &[]);
    assert!(o.status.success(), "{}", out(&o));
    assert!(String::from_utf8_lossy(&o.stdout).contains("CLAUDE REVIEW ok"));
    // Windows: a .cmd gets `"Read,Glob,Grep,Bash"` quoted (commas); node's argv drops the quotes.
    let args = std::fs::read_to_string(d.path().join("args.txt")).unwrap().replace('"', "");
    assert!(args.contains("--model opus") && args.contains("--effort high") && args.contains("--tools Read,Glob,Grep"), "{args}");
}

#[test]
fn hang_is_stopped_at_the_timeout() {
    let d = setup();
    let brief = d.path().join("brief.md");
    let o = sos(d.path(), &["role", "reviewer", "--from", "claude", "--brief", brief.to_str().unwrap(), "--timeout", "1"],
                &[("STUB_SLEEP", "20")]);
    assert_eq!(o.status.code(), Some(124), "{}", out(&o));
    assert!(out(&o).contains("stopped after 1s"));
}

#[test]
fn missing_role_and_main_checkout_worker_are_refused() {
    let d = setup();
    let brief = d.path().join("brief.md");
    let o = sos(d.path(), &["role", "architect", "--from", "claude", "--brief", brief.to_str().unwrap()], &[]);
    assert_eq!(o.status.code(), Some(2), "{}", out(&o));
    assert!(out(&o).contains("add [roles.architect]"), "{}", out(&o));
    let o = sos(d.path(), &["role", "worker", "--from", "claude", "--brief", brief.to_str().unwrap()], &[]);
    assert_eq!(o.status.code(), Some(2), "{}", out(&o));
    assert!(out(&o).contains("own git worktree"), "{}", out(&o));
    let o = sos(d.path(), &["role", "worker", "--from", "claude", "--brief", brief.to_str().unwrap(), "--dry-run"], &[]);
    assert!(o.status.success() && out(&o).contains("gpt-y") && out(&o).contains("model_reasoning_effort=\\\"medium\\\""), "{}", out(&o));
}

#[test]
fn long_vietnamese_state_and_claude_error_are_handled() {
    let d = setup();
    let p = d.path().join("repo");
    std::fs::write(p.join("docs/PROGRESS.md"), format!("# P\n\n## Hiện tại\n\n{}\n", "Kiểm tra hoàn tiền ế. ".repeat(300))).unwrap();
    let brief = d.path().join("brief.md");
    let o = sos(d.path(), &["role", "reviewer", "--from", "claude", "--brief", brief.to_str().unwrap()], &[]);
    assert!(o.status.success(), "{}", out(&o));
    stub(&d.path().join("bin"), "claude", "#!/usr/bin/env bash\ncat >/dev/null\necho '{\"result\":\"Reached max turns ế\",\"is_error\":true}'\n",
         "@echo off\nfindstr \"^\" >nul\necho {\"result\":\"Reached max turns\",\"is_error\":true}\n");
    let o = sos(d.path(), &["role", "reviewer", "--from", "codex", "--brief", brief.to_str().unwrap()], &[]);
    assert_eq!(o.status.code(), Some(1), "{}", out(&o));
    assert!(out(&o).contains("Reached max turns"), "{}", out(&o));
}

/// `sos` with `input` on stdin, for the hook.
fn hook(d: &Path, input: &str) -> Output {
    use std::io::Write;
    let mut c = Command::new(env!("CARGO_BIN_EXE_sos")).current_dir(d.join("repo")).env("CLAUDE_PROJECT_DIR", d.join("repo"))
        .args(["hook", "claude", "pre-agent", "--protocol", "1"])
        .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    c.wait_with_output().unwrap()
}

#[test]
fn a_review_loop_on_unchanged_product_code_stops_for_a_decision() {
    let d = setup();
    let repo = d.path().join("repo");
    let brief = d.path().join("brief.md");
    let review = || sos(d.path(), &["role", "reviewer", "--from", "claude", "--brief", brief.to_str().unwrap()], &[]);
    let reviewer = r#"{"tool_name":"Agent","tool_input":{"subagent_type":"reviewer"}}"#;

    // Documents only: nothing to count, nothing refused.
    for _ in 0..4 {
        assert!(review().status.success());
    }
    assert!(!repo.join(".advise-state/reviews.jsonl").exists());

    std::fs::create_dir_all(repo.join("App")).unwrap();
    std::fs::create_dir_all(repo.join("AppUITests")).unwrap();
    std::fs::write(repo.join("App/Main.swift"), "let a = 1\n").unwrap();
    assert!(!sos(d.path(), &["review", "decide", "early"], &[]).status.success(), "nothing to decide yet");
    // Two through `sos role`, one through the native subagent: one count. Test code does not reset it,
    // and neither does committing the same content.
    assert!(review().status.success());
    std::fs::write(repo.join("AppUITests/AuditUITests.swift"), "// stricter\n").unwrap();
    assert!(review().status.success());
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "wip"]);
    assert!(hook(d.path(), r#"{"tool_name":"Agent","tool_input":{"subagent_type":"worker"}}"#).status.success());
    assert!(hook(d.path(), reviewer).status.success());

    for o in [review(), hook(d.path(), reviewer)] {
        assert!(!o.status.success() && out(&o).contains("3 reviews") && out(&o).contains("sos review decide"), "{}", out(&o));
    }
    assert_eq!(hook(d.path(), reviewer).status.code(), Some(2), "a hook blocks with 2");
    assert!(out(&sos(d.path(), &["hook", "status"], &[])).contains("Review loop: 3 reviews"));
    assert!(!sos(d.path(), &["review", "decide", "  "], &[]).status.success());
    assert!(sos(d.path(), &["review", "decide", "the audit stays as is; AX5 edges are not covered"], &[]).status.success());
    assert!(review().status.success());

    // From the 10th on only Chủ nhà's words open it.
    for _ in 0..2 {
        assert!(review().status.success());
    }
    assert!(sos(d.path(), &["review", "decide", "again"], &[]).status.success());
    for _ in 0..3 {
        assert!(review().status.success());
    }
    let o = review();
    assert!(!o.status.success() && out(&o).contains("--owner"), "{}", out(&o));
    assert!(!sos(d.path(), &["review", "decide", "once more"], &[]).status.success());
    assert!(sos(d.path(), &["review", "decide", "--owner", "làm tiếp đi"], &[]).status.success());
    assert!(review().status.success());

    // The product changed: a new count.
    std::fs::write(repo.join("App/Main.swift"), "let a = 2\n").unwrap();
    assert!(out(&sos(d.path(), &["review"], &[])).contains("0 review(s)"));
    assert!(review().status.success());
}

#[test]
fn a_review_that_cannot_be_counted_is_refused() {
    let d = setup();
    let toml = d.path().join("repo/.sos.toml");
    std::fs::write(&toml, std::fs::read_to_string(&toml).unwrap() + "[review]\nproduct = '('\n").unwrap();
    git(&d.path().join("repo"), &["add", ".sos.toml"]);
    let o = hook(d.path(), r#"{"tool_name":"Agent","tool_input":{"subagent_type":"reviewer"}}"#);
    assert!(o.status.code() == Some(2) && out(&o).contains("How to fix"), "{}", out(&o));
    assert_eq!(hook(d.path(), "not json").status.code(), Some(2));
}
