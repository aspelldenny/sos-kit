# Harness Lite — tests and checks

Read this before writing tests or choosing what to run. It extends the [shared contract](CONTRACT.md).

## Writing tests

Each test protects an observable behavior or invariant against a credible regression that existing coverage misses; extend cases rather than duplicate a proof, and avoid tautologies, copies of source shape and production seams added only for a test. For bug fixes, show fail-before/pass-after where feasible. Before deleting a test, keep any unique proof it held; a test that kills no sampled mutant is a candidate, not proof of waste: security, API, protocol, migration, storage, config-default and other independent contracts stay. Build a fake of a device or outside API from a recorded real response, and keep one test that reads that recording: a hand-written fake passes while the real system differs.

## Which check, when

Three tiers, so a small fix never waits for the whole suite:

| Tier | When | What |
|---|---|---|
| Affected | every change; enough to install on Chủ nhà's device | the tests of what changed, plus a fixed, very short list that walks each main journey (its main action is on screen and works); the changed screen looked at on the simulator |
| Daily, `sos gate ready` | after merging a slice, and once on any day the product code changed, in the background | `.sos.toml` `[ready] cmd`: build, all unit tests, one UI test per journey. Over `max_minutes` it is recorded OVER, not a pass |
| Full, `sos gate ready --full` | once on the candidate to submit; when stored data changes shape | `[ready] full_cmd`: everything |

Choose the affected tests by the code they share with the change, not by the screen; the fixed list is never chosen by hand. A build may go on Chủ nhà's device when, on exactly that build, the affected tier is green, the changed screens were looked at, and no known product defect remains in any part of it, except one Chủ nhà was told of and accepted. Whether a defect of a test holds it back is the contract's rule for findings.

Rerun a red test once to sort it, not to clear it. Red then green that touches stored data, money or privacy stays open until its cause is known; any other test that does so in two runs in a row gets the same. A red already judged not to be the product may leave the command: at most three at a time, each with a line and an expiry date in the state doc. Make room under the limit by moving side cases to unit tests or `full_cmd`, never a test that guards a main journey.

Use fast local/unit/integration checks at the smallest adequate boundary during work. Use targeted UI checks for UI-specific bugs, interactions or layout. Where the work has connected journeys, run E2E when one first becomes available, after relevant risky cross-component changes and before a candidate handoff (`sos gate ready` records the revision and result), not every worker return; reuse valid evidence rather than rerunning whole suites by slice count or agent stop. Assert persisted/output data as well as visible flow: a screenshot or open share sheet alone does not prove saved/exported content. For UI changes, inspect rendered output against agreed references, hierarchy, density, content and states. For documents, the artifact is what the reader receives (rendered page, PDF, published post), not the source file. Reuse existing leases for shared resources (simulators, devices, test databases) and resource limits.
