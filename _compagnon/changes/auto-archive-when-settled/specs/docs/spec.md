## MODIFIED Requirements

### Requirement: The guides say how Compagnon and Claude Ship follow each other

`guides/build-and-file.md`, in both editions, SHALL hold a section on
following Compagnon with Claude Ship. It SHALL give the steps in this
order: the plan approved by a person, the build with Compagnon's review,
`/ship`, PR Steward stopped on the pull request (`@claude stop`),
`compagnon validate --strict` run again, archiving, the check passing on
the archiving push, and merging by a person. It SHALL say why archiving comes after `/ship`: PR Steward
changes the code after Compagnon's review, the evidence of the review
record's unresolved findings may then no longer match the code, and specs
archived earlier would not describe those changes. It SHALL say that when
the Compagnon check fails after PR Steward's pushes, the reader asks
Claude to build the change again: every task being checked, Claude re-runs
Compagnon's code review on the code as it now is, and corrects the review
record's locations and evidence without changing what a finding says, a
risk still being decided by a person. It SHALL say that a project
following Compagnon with Claude Ship sets `apply: { archive: explicit }`,
since `/compagnon-apply` otherwise archives the change at the end of the
build, before `/ship`.

`guides/team-rollout.md`, in both editions, SHALL say, in its "Who
approves what" section, that Claude Approvals never approves a change to
`_compagnon/changes/` or `_compagnon/decisions/`, which holds only when
branch protection requires a code owner's approval, dismisses stale
approvals when new commits are pushed, and the Claude app is not a code
owner of those paths; and that PR Steward never edits a
change's `review.md`, the plan or the specs, a convention nothing on
GitHub enforces, so that a person checks every PR Steward push touching
`_compagnon/`. These pages MUST NOT say that `CODEOWNERS` stops a push.

About Claude Ship, these pages MUST state no price and no plan other than
those Anthropic's announcement names (Team and Enterprise).

The test suite checks the order of the steps and the names each page
holds; whether the explanation reads well, and whether Claude Ship is
described only by the announced facts, is checked by reading.

#### Scenario: Both editions keep the guidance

- **GIVEN** the English and French editions
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** `guides/build-and-file.md` names `/ship` and
  `compagnon validate --strict`, PR Steward and `review.md` in its Claude
  Ship section, and names `/ship`, then `@claude stop`, before that
  section's archiving request
- **AND** its Claude Ship section names `archive: explicit`
- **AND** `guides/team-rollout.md` names Claude Approvals, PR Steward,
  `_compagnon/changes/`, `_compagnon/decisions/` and `review.md` in its
  "Who approves what" section, and no sentence of that section says that
  `CODEOWNERS` blocks or stops a push

#### Scenario: A guide that archives before shipping is caught

- **GIVEN** a `guides/build-and-file.md` whose Claude Ship section asks to
  archive before it names `/ship`
- **WHEN** the check runs on it
- **THEN** it fails naming the order

#### Scenario: A guide that archives without stopping PR Steward is caught

- **GIVEN** a `guides/build-and-file.md` whose Claude Ship section names
  `/ship` and the archiving request, but not `@claude stop` before it
- **WHEN** the check runs on it
- **THEN** it fails naming `@claude stop`

#### Scenario: A Claude Ship section that lets apply archive is caught

- **GIVEN** a `guides/build-and-file.md` whose Claude Ship section never
  names `archive: explicit`
- **WHEN** the check runs on it
- **THEN** it fails naming `archive: explicit`

#### Scenario: A Claude Ship section that never archives is caught

- **GIVEN** a `guides/build-and-file.md` whose Claude Ship section names
  `/ship` and no archiving request
- **WHEN** the check runs on it
- **THEN** it fails naming the missing archiving request

#### Scenario: A rollout guide without the rules is caught

- **GIVEN** a `guides/team-rollout.md` whose "Who approves what" section
  does not name Claude Approvals
- **WHEN** the check runs on it
- **THEN** it fails naming Claude Approvals

#### Scenario: The French edition names the agents in French

- **GIVEN** the French `guides/build-and-file.md` and
  `guides/team-rollout.md`
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** neither holds "review" or "pull request" in prose outside
  parentheses

#### Scenario: Claude Ship is described only by the announced facts

- **GIVEN** the Claude Ship section of both `guides/build-and-file.md`
  and the added rules of both `guides/team-rollout.md`
- **WHEN** a person reads them, a test being unable to tell a price from
  another figure
- **THEN** they state no price and no plan other than Team and Enterprise
