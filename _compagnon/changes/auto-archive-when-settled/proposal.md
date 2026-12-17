# Proposal: Apply archives the change once nothing is left to settle

## Why

A change ends today in two requests: `/compagnon-apply` implements and
reviews it, then stops and asks the user to say "archive the change",
even when the review left nothing to decide. The user already approved
the plan before the implementation, and reviews the code in the pull
request, where the archive is part of the diff: the second request adds
a turn and a session-end ritual to every change, small ones included,
without adding a check. Now, because the coming `small`, `medium` and
`large` schemas aim at fewer turns for simple changes, and this one is
the same for all three.

## What Changes

- **BREAKING** `/compagnon-apply` archives the change itself, as its last
  step, when every task is checked, the project's test suite passes,
  `compagnon validate <change> --strict` reports nothing, the review
  record leaves nothing to settle, and the change is not on the
  repository's default branch, where no pull request would show the
  archive to a person. It then reports what the archive merged and where
  the change moved, as `/compagnon-archive` does.
- "Nothing to settle" means no finding reported to the human (confidence
  `high`, not `rejected`) of severity `medium` or `high` that still awaits
  someone: an `open` finding, a `disputed` one, a fix not yet verified. A
  finding `fixed` and verified, `rejected`, `accepted-risk` or `deferred`
  is settled. A low-confidence finding, never shown to the user, and a
  `low`-severity one, which does not decide whether the change is
  correct, do not hold the archive: they stay in the review notes.
- `compagnon review --json` says whether the record is settled, under
  `archive.settled`, with the findings that keep it from being, so that
  the skill reads it instead of judging the record itself.
- When something is not settled, nothing is archived, and the change can
  always go on:
  - a task ambiguous or blocked → the question, as today;
  - the tests fail, or `validate --strict` reports an error → the failure
    is reported, the change is not done;
  - `validate --strict` reports only warnings → a suggested domain left
    unticked (`domain_suggested`) goes under **To decide**; a record's
    evidence that moved (`review_evidence_moved`,
    `review_evidence_unchecked`) is corrected in the record, then
    validation runs again; any other warning is reported as a failure;
  - on the default branch → the summary ends with the request to
    archive, as before;
  - findings left to settle → listed under **To decide**; once the user
    has decided each one, in the same conversation, the skill archives;
  - in a later session, "continue the change" with every task checked
    resumes at the review, from the record, then archives once settled.
- If `compagnon archive` refuses (`validation_failed`, `review_blocked`),
  the skill reports the refusal as `/compagnon-archive` does and fixes
  nothing on its own.
- A new configuration value, `apply: { archive: auto | explicit }`.
  `auto` is the default. `explicit` keeps the previous behavior: the
  skill stops and recommends archiving as the next step. The schemas will
  carry the same setting in a later change.
- A run told not to archive, such as an evaluation run, does not archive:
  the session's instruction wins.
- A skill newer than the `compagnon` binary that serves it — a teammate
  one release behind — does not archive: without `apply.archive` in
  `status --json` it acts as `explicit`, and without `archive.settled` in
  `review --json` it takes the record as not settled.
- A decision records that the human checkpoint of a change is the
  approval of its plan and the review of its pull request, not a request
  to archive.

## Capabilities

### New Capabilities

### Modified Capabilities

- skills
- configuration
- review-record
- docs

### Removed Capabilities

## Impact

- `assets/workflows/apply.md`: step 1 (every task checked: resume at the
  review), step 6 (archive when settled), the boundary that says the
  skill does not archive, its guardrails, and the rendered skills under
  `.claude/skills/`; `crates/compagnon-agents/src/workflows.rs`: the
  skill's catalog description, which says it does not archive.
- `crates/compagnon-core/src/apply.rs` and
  `crates/compagnon-engine/src/config.rs`: the `apply.archive` value;
  `crates/compagnon-cli/src/contract.rs`: `apply.archive` in
  `status --json` and `archive.settled` in `review --json`;
  `crates/compagnon-core/src/review/`: what settled means.
- `_compagnon/decisions/`: a new decision on the human checkpoint.
- Builds on `apply-pause-per-group` and `propose-size-guard` (pull
  request mairistem/compagnon#78): `apply:` and `unknown_config_value`.
- Documentation, `docs/en` and `docs/fr`: `reference/configuration.md`,
  `reference/json-output.md`, `skills.md`, `workflow.md`, and
  `guides/build-and-file.md`, whose Claude Ship sequence archives after
  `/ship` and so needs `apply: { archive: explicit }`.

## Domains

- [ ] security — no input, secret or dependency changes
- [ ] personal-data — no personal data handled
- [ ] user-interface — no graphical interface
- [ ] performance — no hot path
- [ ] operations — no logs, metrics or deployment
- [x] migration

## Release note

- Changed: **BREAKING** `/compagnon-apply` now archives the change itself once every task is checked, the tests and `compagnon validate --strict` pass, and the review leaves nothing to decide; otherwise it lists what is left to decide and archives once you have decided. To keep archiving as a separate step, set `apply: { archive: explicit }`. If you follow Compagnon with Claude Ship, set it before you update, so that the archive still comes after `/ship`. On the default branch, the build still ends with the request to archive.
- Added: `compagnon review --json` says whether the review is settled, under `archive.settled`, and `compagnon status --json` reports `apply.archive`. The `archive` value of `apply` needs Compagnon 0.8.
