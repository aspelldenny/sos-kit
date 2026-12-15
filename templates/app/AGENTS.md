# <Project name> — working agreement

<One paragraph: what this project is, for whom, and what it must never do.>

## Harness

This repo uses SOS Kit's harness (`harness-lite/`). Chủ nhà owns intent, taste and final acceptance; the agents do the middle (plan, build, check, repair).

- Main session: apply `harness-lite/CONTRACT.md` and take the role in `harness-lite/roles/orchestrator.md` (Quản đốc): delegate when it pays, do small changes directly, call the reviewer on the events the role lists. A new app or area follows the stages there: blueprint (the file `.sos.toml` `[blueprint]` names, `sos gate blueprint`), its review, one skeleton journey (`sos gate skeleton`), growth, review of the running product.
- Give each subagent the contract, its own role file (`architect.md`, `worker.md`, `reviewer.md`) and a bounded brief. Model and effort per role are set in `.sos.toml` [roles], mirrored in the Claude wrappers `.claude/agents/` (`sos check` compares them); the advisor's model is `advisorModel` in `.claude/settings.json`. Read them there; this file does not repeat the names. Change them there, not per call. When `[roles.reviewer.<family that built the work>]` names the other family, Người soát runs through `sos role reviewer --from <builder> --brief <file>`, not the session's own reviewer subagent.
- Gates run at commit and push (`sos gate all`, `sos gate local-secrets`); rules in `.sos.toml`. Do not bypass with `--no-verify`.
- After repeated failing tests, advice from a stronger model may appear in your context (`.sos.toml` `[advisor]`); weigh it against your evidence.

## Sources of truth

| What | Where |
|---|---|
| Current state and next steps | `docs/BACKLOG.md` (first section) |
| Scope and pass/fail status | `docs/FEATURES.json` |
| Journeys, data model, irreversible actions | the blueprint (`.sos.toml` `[blueprint] file`), once written |
| <design, wording, architecture> | <paths> |

Keep this file and `CLAUDE.md` short (under 200 lines together): point to the file that holds a fact instead of copying it here. Docs layers: `harness-lite/README.md` "Docs".

## Design handoff

Before planning or building screens or wording, read this. If it is empty for the work at hand, ask Chủ nhà; do not start a spike in its place.

- **Approved by Chủ nhà:** <soul / design docs and the version agreed>
- **Reference screens or renders:** <paths or links the result must match>
- **Still a proposal, or waiting on an API:** <items not to build as if final>
- **Accepted when:** <the journeys Chủ nhà will walk to accept it>

## Commands

| Purpose | Command |
|---|---|
| Build / test | <e.g. `make check`> |
| Slice merged, ready to hand over | `sos gate ready` (runs `.sos.toml` [ready] cmd, records the result) |
| Candidate to submit | `sos gate ready --full` (runs [ready] full_cmd) |
