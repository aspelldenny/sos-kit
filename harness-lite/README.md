# Harness Lite (SOS Kit v3)

A small harness for building with AI agents. Chủ nhà (the human owner) holds both ends: intent and taste at the start, acceptance at the end. Agents do the middle: plan, build, check, repair. Model-neutral; works in Claude Code, Codex, or any harness that reads `AGENTS.md`.

This folder is **kit-owned**: `sos update` replaces files you have not edited and puts the new version of an edited file next to it as `<file>.sos-new`. Hashes live in `UPSTREAM.json`. Put project-specific rules in the project's own files (`AGENTS.md`, `.sos.toml`, `hooks/*.local`), not here.

## Roles

Runtime input is the [contract](CONTRACT.md), one role, and the task brief. Do not load every role into every agent.

| Who | Role file | When |
|---|---|---|
| Main session | [Quản đốc](roles/orchestrator.md) | Always: holds intent and state, delegates, integrates, reports to Chủ nhà |
| Subagent | [Kiến trúc sư](roles/architect.md) | Before building a new app or area: writes the blueprint (journeys with concrete examples, data model, irreversible actions) and corrects it after review |
| Subagent | [Thợ](roles/worker.md) | Implementation: the skeleton journey first, then the rest one at a time |
| Subagent or fresh session | [Người soát](roles/reviewer.md) | On events, not every slice: a blueprint is written, before anything is built on it; a journey first connects; data, money, privacy or sync is touched; before handoff |

An adversarial pass by a different model family before acceptance is optional. Work on screens is held to [CRAFT-UI](CRAFT-UI.md), a floor counted per component type.

## Stages

A new app, or a new area of one, goes through five stages; [Quản đốc](roles/orchestrator.md) holds the order. Two of them have a gate, run by hand at the boundary and not part of `sos gate all`:

| Stage | Who | Gate |
|---|---|---|
| 1. Blueprint | Kiến trúc sư | `sos gate blueprint`: the file in `.sos.toml` `[blueprint] file` (template: `templates/BLUEPRINT.md`) has journeys, each with a concrete example and one marked `(skeleton)`, a data model and the irreversible actions. Presence only; whether they are right is the review |
| 2. Blueprint review | Người soát | none; the brief opens with `Reviewing:` and `Goals:` |
| 3. Skeleton | Thợ | `sos gate skeleton`: the last recorded `sos gate ready` run passed, so one journey works end to end. Until one has, the session-start status says so |
| 4. Growth | Thợ | each journey adds one UI test to `[ready] cmd`; side cases go to unit tests or `full_cmd` |
| 5. Review of the running product, then Chủ nhà | Người soát | `sos gate ready` |

The gates cannot see which journey the ready command walks, or that a second journey is being started; Quản đốc runs `sos gate skeleton` before briefing one and quotes its line.

These five sit inside a longer order, A to K: A research, B intent page, C demand test, D harness, E blueprint and its review, F visual design (alongside G, needed before H), G skeleton, H growth and review, I hand-over, J launch, K keep-or-stop decision. `.sos.toml` `[stage]` records where the app is: `current` and one line per passed stage, `"YYYY-MM-DD | evidence"`, or `"bỏ qua | reason"` for a stage skipped on purpose (`"mặc định | reason"` for F's default UI). `sos stage` prints the table, what is missing, and who acts next with what they read (`--json` for a board); `[stage.reads]` adds the app's own reading per stage, for example a launch playbook kept outside the repo. The pre-commit (`sos gate stage`, when `.sos.toml` is staged) blocks a stage recorded, or `current` moved, over an earlier one with nothing; it checks presence, not whether the evidence is good. Right after `sos install`, set `current = "D"` and backfill A to C in the same commit.

## What runs automatically

| Layer | Files | Applies to |
|---|---|---|
| **Git gates** (the real boundary) | `hooks/pre-commit` → `sos gate pre-commit` (= `sos gate all`, then `pre-commit.local`); `hooks/pre-push` → `sos gate pre-push` (= `sos gate local-secrets`, then `pre-push.local`); `hooks/commit-msg` → `sos gate commit-msg` (a fix commit names what caught the defect and the stage that let it through, `Caught-by:` and `Escaped-from:`; then `commit-msg.local`) | Every agent and every person |
| Agent-neutral scripts | `scripts/env-guard.sh`, `sim-guard`, `status.sh`, `test-watch.py`, `advise`, `bite` (`sos hook` does the guards, the status and the advisor trigger itself, `sos advise` and `sos bite` the rest; the scripts stay for older wiring) | Anything that runs a command |
| Agent hooks (earlier feedback) | `.claude/settings.json`, `.codex/hooks.json` → `sos hook claude\|codex <event> --protocol 1`; a guard that cannot run `sos` blocks. Apps wired before this call `adapters/*/hook.py`: `sos update --wiring` rewrites those commands (shown first; other entries untouched) | That agent only; see `adapters/README.md` |

`sos gate all` covers: staged secrets (gitleaks), `.env` commits, case collisions, the default-branch rule, wording rules, state-doc size caps, dead links in the docs agents read, `FEATURES.json` identity and the `[stage]` table (when `.sos.toml` is staged). Configure them in `.sos.toml` (template: `templates/sos.toml`). Extra project checks go in `hooks/pre-commit.local` / `hooks/pre-push.local` / `hooks/commit-msg.local` (executable, project-owned).

**Review loops.** `sos` counts the reviews made while the product code (`.sos.toml` `[review] product`) does not change. After three it refuses the next until `sos review decide "<what changes>"`; from the tenth on it needs Chủ nhà's words (`--owner`). `sos review` shows the count.

**Ready.** `sos gate ready` runs `.sos.toml` `[ready] cmd` after a merged slice and before a handover, within `max_minutes` (`--full` runs `full_cmd`, with no limit, once on the candidate to submit) and records revision and result in `evidence/ready/`; the session-start status shows the last result, says when it no longer speaks for the current tree, or that nothing checks the whole product yet. Not part of `sos gate all`.

**Models.** `.sos.toml` `[roles]` sets backend, model and effort per role; the Claude wrappers in `.claude/agents/` mirror it and `sos check` compares them. `sos role` runs a role from any agent on that table (stdin closed, time limit, logged); use it instead of hand-written `codex exec` / `claude -p` calls.

**Test bite.** `sos bite` measures whether a change's tests catch a wrong version of it: with the changed source put back to the base, new or edited tests must fail; and one-token mutants (`==` → `!=`, `<` → `>=`, `n` → `n+1` …) on the changed lines must each turn some test red (a mutant that breaks the build counts as neither). Per-test results come from `unittest -v`, `pytest -v`, XCTest, `node --test`, `vitest --reporter=verbose`, `jest --verbose`, TAP and `cargo test` output; the checkout's `node_modules` is linked into the throwaway worktree. `sos bite --audit` does the same to the tests that already exist: mutants across a module, and the tests that killed none or only what another test killed, as candidates for an audit (OpenClaw reported deleting ~400k lines of tests with little coverage change). Người soát runs it on slices that change logic and reports survivors (`.sos.toml` `[bite]`: test command, source and test regexes; each mutant runs the test command once, so keep it narrow for slow suites).

**Score.** `sos score` prints one scorecard for the repo: commits and active days; fix commits by the layer that caught them (from the `Caught-by:` trailer the commit-msg gate asks for: gate, test, bite, reviewer, advisor, owner, user, prod), by the stage that let the defect through (`Escaped-from:` blueprint, skeleton, growth, review; the stage with the most is the one to repair) and the escape rate, the share of recorded fixes a person found (owner, user, prod); the `[ready]` command and its runs; bite kill rate; advisor calls. `--since YYYY-MM-DD` narrows it, `--json` prints it for comparison, `--save` keeps it in `evidence/score/`, `--tokens` adds `sos usage` for this folder. Compare two runs (an app with the kit and one without, the same app before and after a kit upgrade): a falling escape rate means defects are caught earlier. `.sos.toml` `[ledger]` sets the fix-subject pattern, drops the stage question (`stage = false`) or turns the gate off.

**Advisor.** After two consecutive failing runs of the same test or build runner, the `sos hook` advisor trigger asks a stronger model (`sos advise`) for a direction and adds the answer to the worker's context; the advisor is shown the files the failure and the change point at. Each call needs two more failures; after the second call, the next two failures tell the worker to stop and report. Choose the backend in `.sos.toml` `[advisor]` (`claude`, `codex`, `auto` for the other model family, `off`), and list test commands the hook does not know (`tests = ["node scripts/check.mjs"]`); calls and costs are logged in `.advise-state/calls.jsonl`. An advisor that cannot run (its CLI is logged out) does not use up a call: Chủ nhà gets a desktop notification, the worker is told to report it at once, the session-start status and `sos check` repeat it until a call succeeds, and `sos advise --check` proves the fix.

## Commands

```bash
sos install            # once per repo (--dry-run to preview)
sos check              # kit files, hooks, tools, .sos.toml, agent wiring
sos update             # after upgrading sos
sos gate all           # what the pre-commit runs
sos gate blueprint     # the blueprint has its three parts (before its review)
sos gate skeleton      # one journey works end to end (before a second one)
sos stage              # where the app is in A→K, what is missing, who acts next
sos role reviewer --from claude --brief brief.md   # run a role on its configured model
sos bite --base <ref>  # do this change's tests catch a wrong version of it?
sos score --since <day> --json   # where defects were caught, escape rate, ready, bite, advisor
```

Requirements: `git`, `gitleaks` and the `sos` binary on `PATH`. Python only for Codex hooks on Windows and for apps on older wiring.

## Templates

`templates/` holds the starting versions of project-owned files (`AGENTS.md`, `CLAUDE.md`, `.sos.toml`, `docs/BACKLOG.md`, `docs/FEATURES.json` with a filled example in `FEATURES.example.json`, `.claude/settings.json`, `.codex/hooks.json`, `.claude/agents/*`) and `BLUEPRINT.md`, which Kiến trúc sư copies to `docs/BLUEPRINT.md` when a new app or area starts. `sos install` copies each project-owned file only if the project lacks it; compare with them when merging by hand.

## Docs

Agents read what is loaded at session start and grep the rest. Docs stay useful when each fact has one home and each layer has one job:

| Layer | Files (examples) | Budget | Update when |
|---|---|---|---|
| Entry | `AGENTS.md`, `CLAUDE.md` | under 200 lines together | how work is done changes, or a task needs a new pointer. A router (task → file), not a reference |
| State | first section of `docs/BACKLOG.md` (`[state] file`) | under 80 lines | an item opens or closes. Open items only; finished ones go to the changelog |
| Sources | soul, character, voice, design spec, product, invariants, constants | one fact, one file | intent, voice, an invariant or infrastructure changes |
| Map guides | backend, frontend, prompts, data | none | a flow or boundary changes. Flows, reasons and pitfalls, pointing at code; never copies of signatures, schemas or prompts |
| History | changelog, discoveries, old tickets, archives | `.sos.toml` [docs] caps | always appended; grepped, never preloaded |

Anything else lives in the code and the changelog. `sos check` and the session-start status warn when the entry or state budget is exceeded.

## Limits

Codex runs `.codex/hooks.json` only once you trust it (`codex` → `/hooks`); `sos check` cannot see that. Role behavior is guidance, not enforcement; gates and runtime permissions are the boundary. Agent hooks do not see shell writes, and Codex runs no hooks inside custom-role subagents (`openai/codex#21753`); the git gates cover both. History of this harness: SOS Kit `docs/research/` (pilot 2026-10-05, survey 2026-10-08).
