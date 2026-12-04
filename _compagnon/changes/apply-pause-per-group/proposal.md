# Proposal: Apply pauses after each group of tasks

## Why

Field feedback from a team that used Compagnon on a 16-group change: after
2.5 days, they had used 98 % of their weekly quota and still felt they had
seen nothing. Their session logs show the main session re-read about
430,000 tokens of context on every call. One session had carried planning,
five implementation steps and the verification, without ever being
cleared. `/compagnon-apply` runs through every task in one go. Nothing in
it says that its state already lives on disk (`tasks.md`, `review.md`),
so a group can be finished, committed, and the next one started in a fresh
session. The team rebuilt that pause by hand. Compagnon should offer it by
default.

## What Changes

- `/compagnon-apply` stops, by default, when it has checked the last task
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

- Changed: `/compagnon-apply` now pauses after each group of tasks. It
  summarizes the group, proposes a commit message, and recommends
  continuing in a fresh session. Set `apply: { pause: none }` in
  `_compagnon/config.yaml` to keep running through every task at once.
- Changed: `/compagnon-propose` recommends starting the implementation in
  a fresh session.
- Added: `compagnon status --json` reports the pause that applies, under
  `apply`. The `apply` key needs this release to take effect: an older
  Compagnon only reports it with an `unknown_config_key` warning, and its
  skills never pause.
- Added: an `apply.pause` value this Compagnon does not know is reported
  with the new `unknown_config_value` warning by `compagnon status`,
  `compagnon validate` (which fails with `--strict`) and `compagnon doctor`,
  and the pause stays on.
