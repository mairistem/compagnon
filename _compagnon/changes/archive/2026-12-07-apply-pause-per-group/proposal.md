# Proposal: Apply pauses after each group of tasks

## Why

A team that used Compagnon on a 16-group change saw no result they could
check for 2.5 days. `/compagnon-apply` runs through every task in one go,
and nothing in it says that its state already lives on disk (`tasks.md`,
`review.md`). So nothing suggests that a group can be finished,
committed, and the next one started in a fresh session. The team rebuilt
that pause by hand. This change is accountable for that visibility: a
result to look at after each group, and a natural point to stop.

The same team used 98 % of its weekly quota. Its session logs show one
session that carried planning, five implementation steps and the
verification, re-reading about 430,000 tokens of context on every call.
That motivates the advice to continue in a fresh session. This change
does not measure a saving, and does not claim one (design.md).

## What Changes

- **BREAKING** for scripted runs: `/compagnon-apply` stops, by default, when it has checked the last task
  of a group (a `## N. …` section of `tasks.md`) and unchecked tasks
  remain. At that pause it:
  - summarizes what the group produced;
  - says how to see the result;
  - proposes a commit message and the files to commit (it runs no git
    command that writes);
  - recommends continuing in a fresh session, where saying "continue the
    change" resumes at the first unchecked task;
  - ends on that one request.
- The review (`code.review`) and the final summary keep their place: once,
  when every task is checked.
- A run without a user, such as the evaluation suite's, does not pause.
- When the `developer` has a model, its sub-agent implements one group at
  a time, so that the session can pause between groups.
- A new configuration key, `apply: { pause: group | none }`, chosen by the
  project. `group` is the default. `none` keeps the previous behavior: one
  run through every task.
- `compagnon status --json` serves the pause that applies (`apply.pause`
  and its origin), so that the skill does not read the configuration
  itself.
- `/compagnon-propose` ends its summary by recommending that the
  implementation start in a fresh session, since the plan is on disk.

## Capabilities

### New Capabilities

### Modified Capabilities

- `skills`
- `configuration`

### Removed Capabilities

## Impact

- `assets/workflows/apply.md` (steps 3 and 6, a new pause step) and
  `assets/workflows/propose.md` (the output), then the skills re-rendered
  in `.claude/skills/`.
- `compagnon-engine` (`config.rs`): the new `apply` section and its
  `pause` key, validated like `review.mode`.
- `compagnon-cli` (`contract.rs`): an additive `apply` object in
  `StatusV1`. Skills rendered before this change ignore it.
- Tests of `compagnon-agents` that check the rendered skills.
- Documentation, in `docs/en` and `docs/fr`:
  - the configuration reference;
  - the JSON output reference;
  - the skills and workflow pages that describe `/compagnon-apply`.
- Evaluation: `code.implement` and `plan.write`, compared with
  `compagnon-evals` (decision 0008).

## Domains

- [ ] security — no input, authorization, secret or dependency is touched
- [ ] personal-data — none handled
- [ ] user-interface — no graphical interface; the change is in the skills' conversation
- [ ] performance — no runtime cost in the binary; the token cost is measured by the evaluation suite
- [ ] operations — no logs, metrics or timeouts
- [x] migration

## Release note

- Changed: **BREAKING** `/compagnon-apply` now pauses after each group of
  tasks. It summarizes the group, proposes a commit message, and
  recommends continuing in a fresh session. A script or CI job that runs
  it without a user must say in its prompt to ask no question, or the
  project must set `apply: { pause: none }`. Otherwise the run stops after
  the first group, without the review. `apply: { pause: none }` also keeps
  the previous behavior for interactive use.
- Changed: `/compagnon-propose` recommends starting the implementation in
  a fresh session.
- Added: `compagnon status --json` reports the pause that applies, under
  `apply`. The `apply` key needs Compagnon 0.8. Compagnon 0.6 and 0.7 warn
  on it (`unknown_config_key`), so `compagnon validate --strict` fails
  there; Compagnon 0.5 and earlier reject the file. Before setting it,
  raise `compagnon_version` to `">=0.8"` and update any CI pin.
- Added: an `apply.pause` value this Compagnon does not know is reported
  with the new `unknown_config_value` warning by `compagnon status`,
  `compagnon validate` (which fails with `--strict`) and `compagnon doctor`,
  and the pause stays on.
