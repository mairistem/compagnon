# Proposal: Propose offers to split a change that is too large

## Why

`/compagnon-propose` writes a plan of any size in one pass, and nothing
warns when a plan grows beyond what one change can carry. A user's plan of
150 scenarios in 16 groups of tasks used almost a whole weekly quota and
showed no result for two and a half days. Compagnon's own changes stay
under 54 scenarios and 8 groups in nine cases out of ten. Pausing between groups of tasks
(`apply-pause-per-group`) makes a large change readable, but does not make
it smaller. Now, because the same oversized plans keep the cost high.

## What Changes

- **BREAKING** `/compagnon-propose` estimates the size of the change once the proposal
  is written and before it writes the specs: the scenarios, the groups of
  tasks and the files touched it expects, from the proposal and its
  investigation. When an estimate exceeds its limit, it stops before
  writing the specs and offers a split: two or more smaller changes, each
  with a name, its scope and the order to build them in. The user
  chooses to split, in which case the current change keeps the first part
  and the others are listed for later plans, or to keep the change whole.
- Once `tasks.md` is written, `compagnon status --json` gives the measured
  size of the change — scenarios in its delta specs, groups and tasks in
  `tasks.md` — with the limits that apply. When the measure exceeds a
  limit the user did not accept, the `propose` summary says so under
  **To decide** and names the split it would suggest.
- A run without a user never stops on size: the summary reports it.
- A schema declares the size of the changes it fits, under a new optional
  top-level key `fits:`: `scenarios`, `groups` and `files`, each a whole
  number of at least 1. The built-in `spec-driven` schema fits 60
  scenarios, 10 groups and 40 files. A project that wants other limits
  copies the schema into `_compagnon/schemas/spec-driven/` and edits its
  `fits:`, as it already does to change any part of a schema. A schema
  without `fits:` sets no limit, and the skill checks no size. The limits
  thus belong to the schema, so that the coming `small`, `medium` and
  `large` schemas each declare the size they accept.

## Capabilities

### New Capabilities

### Modified Capabilities

- skills
- schemas
- changes

### Removed Capabilities

## Impact

- `assets/workflows/propose.md`: the size check after the proposal, the
  size check after the tasks, the summary; the rendered skills under
  `.claude/skills/`.
- `crates/compagnon-core`: the size of a change (pure count), the limits,
  and the `fits:` key of a schema; `assets/schemas/spec-driven/schema.yaml`:
  its `fits:`;
  `crates/compagnon-cli/src/contract.rs` and `commands.rs`: the `size`
  object of `status --json`.
- Builds on `apply-pause-per-group`, already archived on the same branch.
- Documentation, `docs/en` and `docs/fr`: `reference/file-formats.md` (the
  schema format), `reference/json-output.md`, `skills.md`, `workflow.md`.

## Domains

- [ ] security
- [ ] personal-data
- [ ] user-interface
- [ ] performance
- [ ] operations
- [x] migration

## Release note

- Changed: **BREAKING** `/compagnon-propose` estimates the size of a change before writing its specs, and stops to offer a split into smaller changes when it exceeds 60 scenarios, 10 groups of tasks or 40 files. You can always keep the change whole. A run told to ask no question never stops: its summary reports the size.
- Added: a schema declares the size of the changes it fits, under `fits:` (`scenarios`, `groups`, `files`). To change the limits, copy the built-in schema into `_compagnon/schemas/spec-driven/` and edit its `fits:`; such a schema needs Compagnon 0.8, since Compagnon 0.7 and earlier warn on the key (`schema_unknown_key`) and fail `compagnon validate --strict`.
- Added: `compagnon status --json` reports the measured size of a change and the limits of its schema, under `size`.
