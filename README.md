# SOS Kit

A small harness for one person building with AI coding agents (Claude Code, Codex, or any agent that reads `AGENTS.md`). It works for apps, web services, command-line tools and libraries, and for writing projects.

**The idea:** the human holds both ends: intent and taste at the start, acceptance at the end. Agents do the middle: plan, build, check, repair. SOS Kit gives that middle a few roles, a few checks that cannot be skipped, and a stronger model to ask when the work is stuck.

## Quick start

```bash
curl -fsSL https://raw.githubusercontent.com/aspelldenny/sos-kit/main/install.sh | sh   # installs the `sos` binary
cd your-project
sos install --dry-run      # see what it would add
sos install                # add the harness
sos check                  # confirm it is wired
```

Needs `git` and `gitleaks`, and `~/.local/bin` on `PATH`. Hooks call `sos` directly; Python is needed only for Codex hooks on Windows and for apps still on older wiring, and `sos check` says so in those repos. Prebuilt binaries: macOS on Apple silicon, Linux x64 and Windows x64 (run `install.sh` from Git Bash). Also on npm: `npm install -g sos-kit`; when npm skips the package's install script (the default from npm 12), the first `sos` command (other than `sos gate`/`sos filter`, which never download) fetches the binary, checksum-verified, and says so. Elsewhere install Rust, clone this repo and run `cargo install --path crates/sos-cli`. On Windows (Git for Windows), those hooks call `python`, since `python3` there is usually the Microsoft Store alias; `SOS_PYTHON` picks another interpreter. Run `sos install` at the top level of a git repository (`git init` first for a new project).

Then fill in the placeholders in `AGENTS.md` (what the project is, where its sources of truth live, how to build and test), write the first item in `docs/BACKLOG.md`, and start your agent in the repo. The main session takes the Quản đốc role and delegates as the role file says.

## What `sos install` adds

| Added | Owner | What it is |
|---|---|---|
| `harness-lite/` | SOS Kit (`sos update` refreshes it) | The shared contract and four roles: **Quản đốc** (orchestrator), **Kiến trúc sư** (architect, writes the blueprint), **Thợ** (worker), **Người soát** (independent reviewer); and the screen craft floor `CRAFT-UI.md`. Plus the scripts, agent adapters and git hooks below. |
| Git hooks | SOS Kit | Every commit runs `sos gate all`; every push runs `sos gate local-secrets`. Project-specific checks (type checks, tests) go in `harness-lite/hooks/pre-commit.local`. |
| `AGENTS.md`, `CLAUDE.md` | Your project | Project instructions; `CLAUDE.md` imports `AGENTS.md` so Claude Code and Codex read the same text. |
| `.sos.toml` | Your project | Rules for the gates (wording, doc size, feature list, branch) and the advisor. |
| `docs/BACKLOG.md`, `docs/FEATURES.json` | Your project | Current work (agents see its first section at session start) and the feature list with pass/fail status. |
| `.claude/`, `.codex/` | Your project | Hooks for Claude Code and Codex: a status line at session start, a block on editing real `.env` files, and the advisor. |

Existing files are never overwritten; the only change to an existing file is three lines appended to `.gitignore`. If the project already has git hooks, `sos install` leaves them active and tells you how to chain them; `--force-hooks` copies them to `harness-lite/hooks/` (`pre-commit`, `pre-push` and `commit-msg` become `*.local`, run after the gates) and switches git to the new hooks.

## The gates

`sos gate all` runs at every commit, reads what is staged, and blocks with a "how to fix" line when something fails. A gate that cannot run (for example `gitleaks` missing, or an unreadable file) blocks too.

| Gate | Blocks |
|---|---|
| `secrets` | Secrets in the staged diff (gitleaks) |
| `env-commit` | A real `.env` file being committed (`.env.example` is fine) |
| `case` | Two paths that differ only by letter case (breaks macOS and Windows checkouts) |
| `branch` | Non-Markdown commits on the default branch, when `[git] protect_default_branch = true` |
| `text` | In files you list in `[text].files`: your banned phrases and leak patterns, a built-in list of AI vendor and model names (`[text] base = false` turns it off), and `<thinking>`/`<reflection>` blocks |
| `docs` | State documents past a line limit, and docs listed in `[docs] sized` past a total size or with one line too long (`[docs]`) |
| `links` | In docs listed in `[docs] links`: a relative link or heading anchor that does not resolve, judged on what will be committed |
| `features` | Deleting or malforming entries in `docs/FEATURES.json` |
| `stage` | When `.sos.toml` is staged: a stage recorded in `[stage.gates]`, or `current` moved on, while an earlier stage has neither `"date | evidence"` nor `"bỏ qua | reason"` |
| `local-secrets` (push) | Tokens in `.git/config` and agent config files (gitleaks rules); a real `.env` file tracked anywhere, or one at the repo root that is not ignored |

`sos gate ready` runs `.sos.toml` `[ready] cmd`, the one command that checks the whole product, and records revision and result in `evidence/ready/`. It is not part of `all`: run it after merging a slice and before a handover. A green run longer than `max_minutes` is recorded OVER, not PASS; `--full` runs `full_cmd`, everything, once on the candidate to submit. `sos gate ready-cause` records why a FAIL was red (app, test or machine, with evidence); the run stays FAIL, and `sos score` reports the share of false alarms. `sos check` and the session-start status say when it is empty; the session-start status otherwise shows the last result, and says when that run no longer speaks for the current tree.

`sos gate blueprint` and `sos gate skeleton` are the two stage gates, also outside `all`: the blueprint (`[blueprint] file`, default `docs/BLUEPRINT.md`) has journeys with concrete examples, one marked as the skeleton, a data model and the irreversible actions; and the last recorded `sos gate ready` run passed, so one journey works end to end before a second is started. `.sos.toml` `[stage]` records where the app is in the full A→K order (research to keep-or-stop; blueprint is E, skeleton G, growth and review H): `sos stage` prints it with what is missing and who acts next, and the pre-commit (`sos gate stage`) blocks a stage recorded over an earlier one that has neither a date and evidence nor a reason it was skipped. `sos gate commit-msg` asks every fix commit for `Caught-by:` (what found the defect) and `Escaped-from:` (the stage that let it through); `sos score` counts both.

`sos filter` applies the wording rules to text on stdin, for filtering model output at runtime.

`sos usage` shows where tokens went, read from the agents' local transcripts (`~/.claude/projects`, subagent files included, and with `--agent codex|all` the Codex rollouts in `~/.codex/sessions`): calls and tokens by role, model, project, day or session (`--by`); `--by skill` instead counts runs of skills, subagents, the advisor and `sos role`, from the transcripts and the repo's `.advise-state/calls.jsonl`, filtered with `--since`, `--until` and `--project`, with an estimated cost from a dated price table (`--prices FILE` to use your own), what each subagent handed back to its parent, and a few savings hints. `--json` for scripts, `--explain` for how each number was found. Read-only: nothing is sent, written or run, and no prompt or tool text is kept, only ids and counts.

`sos hook claude|codex <session-start|pre-edit|pre-bash|pre-agent|post-bash> --protocol 1` is what the agent hooks call (payload on stdin, exit 2 blocks); the guards (pre-edit, pre-bash, and for Claude Code pre-agent, which counts reviews) block when `sos` is missing, too old or fails. Apps installed before call `harness-lite/adapters/*/hook.py`: `sos update --wiring` rewrites those commands in `.claude/settings.json` and `.codex/hooks.json` (shown first, `--dry-run` to only look; other entries untouched), and `sos check` warns until it is done. The project-owned files are otherwise never overwritten by `sos update`.

`sos advise [question]` asks a stronger model for direction from a snapshot of the work (question, intent from the state doc, latest failure, git state, the files they mention); `sos hook … post-bash` calls it by itself after `[advisor] after` failing runs of the same test command. `--check` proves the configured CLI answers after a login fix; `--config` prints the settings.

`sos review` shows how many reviews were made of the product code as it is now. After three with no change to that code, `sos role reviewer` and the Claude `reviewer` subagent are refused until `sos review decide "<what changes>"` records a decision; from the tenth on the decision must be the owner's words (`--owner`). `.sos.toml` `[review] product` says which paths are product code.

`sos role <worker|reviewer|architect> --from <claude|codex> --brief <file>` runs a role on the model and effort `.sos.toml` `[roles]` names (for a reviewer, keyed by the family that built the work), from any agent: prompt on stdin with stdin closed, a time limit, the final message in `evidence/roles/`, one line in `.advise-state/calls.jsonl`.

`sos bite` measures whether a change's tests catch a wrong version of it (`--audit` does the same for the tests that exist), in a throwaway worktree; `.sos.toml` `[bite]` sets the test command. `sos sim boot|settle|destination` uses one iOS simulator gently. `sos predict` lists written predictions and thresholds by age, for the depth-check skill. `sos check-links <dir>` checks relative links and anchors in Markdown. `sos sessions idle|count` reads the Claude desktop app's session files. `sos hook rules --file <toml>` runs declarative hook rules, and `sos hook word-limit` counts the words of a turn's closing message.

## How work runs

1. **Brief.** Chủ nhà states the outcome, scope, references and how it will be accepted.
2. **Blueprint, then its review.** For a new app or area, Kiến trúc sư writes journeys with concrete examples, the data model and the irreversible actions; Người soát reads it before anything is built, because a gap found there costs a paragraph and the same gap found in the running app costs a rebuild.
3. **Build.** One journey end to end on real data first (the skeleton), then the others one at a time; screens are held to `harness-lite/CRAFT-UI.md`. Quản đốc gives bounded work to Thợ (or does a small change itself), each checking the brief against the real code or text first and verifying with independently computed expectations.
4. **Advice when stuck.** After two failing runs of the same test or build runner (pytest, cargo, swift, xcodebuild, npm/yarn/pnpm, vitest, jest, go, make check/test/ready/build; flags and log paths do not start a new count, and a script whose output carries an Xcode or cargo verdict counts too), the agent's hook asks a stronger model (Opus or Codex, configurable) for a direction. It is told the current work from the state doc (`.sos.toml` `[state] file`).
5. **Independent review at the moments that matter**, not every slice: when a blueprint is written, when a journey first works end to end, when data, money, privacy or sync is touched, and before handing over something meant for real use. Người soát uses the result as its user would.
6. **Acceptance.** Chủ nhà uses the real thing. Reports say plainly what ran for real, what ran only on sample data, and what is unverified.

## This repository

| Path | What it is |
|---|---|
| [`harness-lite/`](harness-lite/README.md) | Contract and roles (installed into projects) |
| [`adapters/`](adapters/README.md), `scripts/`, `templates/app/` | Agent adapters and agent-neutral scripts (kept for apps on older wiring), and the templates `sos install` writes |
| `crates/` | The `sos` binary (`sos-cli`, `sos-gates`, `sos-rules`; Rust), and `sos-dev`, the kit's own trust gate and docs check (not released) |
| [`recipes/`](recipes/README.md), `skills/apply/` | Implementation patterns taken from shipped code, and the skill that applies one |
| [`skills/depth-check/`](skills/depth-check/SKILL.md) | Checks whether a project's expertise is real: rawest source, the field's instruments, a judge outside the model, a closed feedback loop |
| [`docs/`](docs/PHILOSOPHY.md) | Philosophy, backlog, plans and research behind v3 |
| `archive/v2/` | The previous, heavier workflow (tag `v2-final`), kept as history |

Maintainers: [`CLAUDE.md`](CLAUDE.md) has the rules for changing this repo; [`SECURITY.md`](SECURITY.md) lists what runs automatically and why it is safe; [`CHANGELOG.md`](CHANGELOG.md) has the history.

## License

[MIT](LICENSE)
