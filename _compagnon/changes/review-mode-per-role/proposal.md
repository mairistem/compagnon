# Proposal: Choose the review mode role by role

## Why

The review mode is one setting for a whole project or a whole change, so
a team pays the isolated mode's cost (about 73 % more, decision 0010) for
every reviewer, or gives up every reviewer's independence. Yet the roles
do not need it equally: the newcomer is meant to read without having seen
the plan or the conversation, which only the isolated mode gives, while
an expert reading its domain may do as well inline. Decision 0010 already
names "the review mode per role" as where the next savings are sought.

## What Changes

- A role under `roles:` in `_compagnon/config.yaml` accepts a `review:`
  key, `inline` or `isolated`, beside `when`, `done_when` and `model`.
- A role's effective mode is, in this order: the change's `review.mode`
  in its `change.yaml` (for all its roles), the role's `review`, the
  project's `review.mode`, then `inline`. `review.mode` stays the default
  for every role a project does not set. No built-in role sets a mode.
- `compagnon roles --json` gives each role its mode and the origin of
  that mode; the step's `review` keeps giving the step's default mode and
  its material.
- A `review` on a role that reviews at no step is reported as
  `role_review_unused`, as `model` is.
- The `propose` and `apply` skills run a step whose roles mix both modes:
  they review the inline roles themselves, start a sub-agent for each
  isolated one, then hold the meeting. They list the sub-agent tool as
  soon as one reviewing role is isolated by the project's configuration.
- The review record keeps the step's `Mode:` line, and a role whose mode
  differs from it carries a `Reviewed: inline.` or `Reviewed: isolated.`
  line, distinct from `Fallback:`. An older Compagnon ignores that line.
  `compagnon review --json` gives each role `reviewed`, an additive field.
- The Roles chapter, the configuration reference and the review-record
  guide, in English and French, document the setting.

## Capabilities

### New Capabilities

### Modified Capabilities

- review-mode
- roles
- skills
- review-record

### Removed Capabilities

## Impact

- `compagnon-core`: role settings (`roles.rs`), the review mode's
  resolution and the record's parser (`review/`).
- `compagnon-engine` and `compagnon-cli`: `compagnon roles` and
  `compagnon review` and their JSON contract v1 (`reviewMode`,
  `reviewModeOrigin` per role of `roles`, `reviewed` per role of
  `review`, all additive), the skill rendering's permission.
- `assets/workflows/` (the propose and apply review procedure and the
  isolated-review fragment); the installed skills are refreshed by
  `compagnon update`.
- The evaluation suite measures the review steps as decision 0008
  requires; running it costs money and is asked to the user first.
- Documentation, in both editions: `roles.md`, `skills.md` (when the
  skills use the sub-agent tool), `reference/configuration.md` (the
  `roles:` keys and the tool permissions), `reference/json-output.md`,
  `reference/file-formats.md` (the record's lines) and
  `guides/review-record.md`; the documentation test of
  `crates/compagnon-cli/src/docs.rs` that keeps the role codes in them.

## Domains

- [x] security
- [ ] personal-data
- [ ] user-interface
- [ ] performance — the product's speed is untouched; what a review costs in tokens changes only when a project sets the key, and the pull request reports it
- [ ] operations
- [x] migration

## Release note

- Added: Each reviewing role can review inline or in isolation, with
  `review: inline` or `review: isolated` under `roles:` in
  `_compagnon/config.yaml`; `review.mode` stays the default for the
  others. An older Compagnon warns about the new key: before setting it,
  raise `compagnon_version` in `_compagnon/config.yaml` to this release,
  and the `COMPAGNON_VERSION=` pin of the CI workflow too, then run
  `compagnon update` so the skills know mixed steps.
