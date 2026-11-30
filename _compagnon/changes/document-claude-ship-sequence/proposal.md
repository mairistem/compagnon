# Proposal: Document how Compagnon and Claude Ship follow each other

## Why

Anthropic released Claude Ship in beta on 2026-11-23: its `/ship` command
opens the pull request, and its agents review it (Code Review), push fixes
for comments and failing checks (PR Steward) and may approve it under a
policy (Claude Approvals). Teams using Compagnon will chain the two, and the
naive order breaks things. PR Steward edits the code after Compagnon's
`code.review`. The evidence quoted by the review record's unresolved
findings then no longer matches the code, and `compagnon validate --strict`
fails. A plan archived before `/ship` leaves the project's specs behind
whatever PR Steward changes afterwards.

## What Changes

- `guides/build-and-file.md`, in English and French, gains a section on
  following Compagnon with Claude Ship. It gives the safe order: the plan
  approved by a person, then "build it" with Compagnon's review, then
  `/ship` with PR Steward's fixes, then PR Steward stopped on the pull
  request (`@claude stop`), then `compagnon validate --strict` again, then
  archiving, then the check passing on the archiving push, then merging
  by a person. It says why: what PR Steward changes after the review, and
  the specs that would lag behind. It also says what to do when the
  Compagnon check fails after PR Steward's pushes: ask Claude to build the
  change again, which, every task being checked, re-runs Compagnon's code
  review on the code as it now is and corrects the record's locations and
  evidence, never what a finding says.
- `guides/team-rollout.md`, in English and French, gains two rules under
  "Who approves what": Claude Approvals never approves changes to
  `_compagnon/changes/` or `_compagnon/decisions/` (a person approves the
  plan and the decisions), which holds when branch protection requires a
  code owner's approval, dismisses stale approvals when new commits are
  pushed, and the Claude app is not a code owner of those paths; and PR Steward never edits a change's `review.md`, the plan or
  the specs, a convention that nothing on GitHub enforces, so a person
  checks every PR Steward push that touches `_compagnon/`.
- The pages only state what Anthropic's announcement says about Claude
  Ship: a beta, on GitHub, for the Team and Enterprise plans, billed on
  tokens. They state no price and no other plan detail.
- The docs specification gains a requirement, checked by the
  `compagnon-cli` test suite, that both editions keep this guidance.

## Capabilities

### New Capabilities

### Modified Capabilities

- docs

### Removed Capabilities

## Impact

- `docs/en/src/guides/build-and-file.md`,
  `docs/fr/src/guides/build-and-file.md`,
  `docs/en/src/guides/team-rollout.md`,
  `docs/fr/src/guides/team-rollout.md`.
- A new check in the `compagnon-cli` documentation tests, beside the
  existing checks of `crates/compagnon-cli/src/docs_checks.rs`.
- No change to the binary's behavior, the skills, the CI workflow or the
  pull request template that `compagnon init` writes. No new chapter: the
  tunnel's chapter list stays as the docs specification fixes it.
- Out of scope: splitting the code review between Compagnon and Claude
  Code Review, and making Claude Approvals read Compagnon's results. Both
  need a measure or information not available yet.

## Domains

- [x] security
- [ ] personal-data
- [ ] user-interface
- [ ] performance
- [ ] operations — the pages mention token billing, but change no log, metric, timeout or rollback
- [ ] migration

## Release note

- Added: The guide "Building and filing away" explains how to follow
  Compagnon with Claude Ship, in which order and why, and the team guide
  says what Claude Approvals and PR Steward must leave to people.
