# Design: Apply archives the change once nothing is left to settle

## Context

`/compagnon-apply` (rendered from `assets/workflows/apply.md`) implements
the tasks, reviews the code (`code.review`) with the answer loop of the
review record, runs the test suite, then ends on "The change is ready to
be archived" and the guardrail "Do not archive yourself. The user must
review first". The `skills` spec makes that a requirement: the skill
"MUST NOT archive or sync on its own".

`compagnon archive` already refuses a change that fails validation
(`validation_failed`) or whose review is not settled enough to archive
(`review_blocked`: a missing record or step, a `high` finding `open` or
`disputed`). `compagnon review --json` already says, per finding, whether
it is reported to the human (`reported`, confidence `high`) and who must
act next (`awaiting`), and whether the record lets the change be archived
(`archive.ready`). It does not say whether anything at all is left to
settle: a `medium` finding still `open` lets `archive.ready` be `true`.

`apply-pause-per-group` (pull request mairistem/compagnon#78) added the
`apply:` configuration section, its tolerant reading, the
`unknown_config_value` warning and the `apply` object of `status --json`.

The guide "Building and filing away" makes teams that follow Compagnon
with Claude Ship archive after `/ship`, because PR Steward changes the
code after Compagnon's review (`docs` spec).

## Goals / Non-Goals

**Goals**

- One request from an approved plan to an archived change when the review
  leaves nothing to decide.
- No state the user cannot get out of: each case where the archive does
  not happen says what is needed, and "continue the change" resumes.
- The decision of whether the record is settled made by the binary,
  exactly, not by the model reading the record.

**Non-Goals**

- Carrying `archive` in the schemas: it comes with the `small`, `medium`
  and `large` schemas. This change sets it in the configuration only.
- Changing what `compagnon archive` checks: its gate (`review_blocked`)
  stays as it is; settled is a stricter condition the skill applies on
  top of it.
- Archiving from `/compagnon-propose` or `/compagnon-update`.
- Committing or pushing: the archive moves files in the working tree,
  and the pause between groups already proposes commits without running
  them.

## Decisions

### Decision: The binary says whether the record is settled; the skill archives

`compagnon review --json` gains `archive.settled` and `archive.pending`,
computed in `compagnon-core` from the parsed record, next to the gate it
already computes (decision 0001). The skill reads them, then runs
`compagnon archive --json`, as the `archive` skill does (decision 0007:
the orchestration lives in the skill text). Asking the model to judge
the record would depend on it reading every history correctly; the
parser already knows each finding's `awaiting`.

**Alternatives considered**:

- Having `compagnon archive` refuse an unsettled record. It would change
  what `/compagnon-archive` accepts today, for a choice — archiving a
  change with a `medium` finding left open — that a person may make
  explicitly.
- A new command, `compagnon apply finish`. One more contract for what
  `review` and `archive` already serve.

### Decision: Pending means reported, of consequence, and awaiting someone

A finding is pending when it is reported to the human — confidence
`high`, not `rejected` —, its severity is `medium` or `high`, and its
`awaiting` is `author`, `reviewer` or `human`. A low-confidence finding
is never shown to the user: if it held the archive, the change would
stop without the user seeing why. A `low`-severity finding "does not
decide whether the change is correct": readability notes are the most
common findings, and holding the archive on them would bring back the
turn this change removes; they stay in the summary's review notes and in
the archived record. A fix not yet verified holds it: the answer loop is
not finished.

**Alternatives considered**:

- An empty record. A record of findings all `fixed` and verified is the
  normal outcome of a good review, and must let the change go.
- Only `high` findings, as `compagnon archive` does. A `medium` finding is
  "to fix in this change or to defer deliberately": archiving it silently
  is neither.
- Every severity. A nit would cost a turn on most changes.

### Decision: `auto` by default; an unknown value means `explicit`

The value that removes a turn is the default, so that every project gets
the shorter path without knowing the key. An unknown value of
`apply.archive` warns, as decision 0013 requires for a value whose
ignoring weakens no check, and falls back to `explicit`, not to the
default: a value written for a newer Compagnon may mean a stricter
archive, and `explicit` keeps a person's request in front of it, at the
cost of one turn.

**Alternatives considered**:

- `explicit` by default, `auto` on request. The projects that would gain
  from it are those that do not know to ask, as for the pause between
  groups.
- An unknown value falling back to `auto`, like `pause` falls back to its
  default. A misspelled `explicti` would then archive without asking.

### Decision: The human checkpoint is the plan's approval and the pull request's review

The guardrail "Do not archive yourself. The user must review first" put
a person between the implementation and the archive. That person
already approved the plan, which the implementation follows task by
task, and reviews the code in the pull request, where the archive —
specs merged, folder moved — is part of the diff; the review record
decides what only a person can decide, and anything left to decide holds
the archive. The request to archive added a turn, not a check. This is a
principle of how Compagnon works, recorded as a decision promoted from
this block.

The pull request is part of that checkpoint, so the skill archives on
its own only off the repository's default branch, which it already
reads to recommend a branch before committing. On the default branch,
no person would see the archive before it is part of the main specs: the
summary ends with the request to archive, as before.

**Alternatives considered**:

- Keeping the request, and only shortening it. The turn stays, for every
  change.
- Archiving on the default branch too. A project working alone on its
  default branch would merge specs no person has seen.

### Decision: Strict validation decides, and its warnings are routed

The skill archives only when `compagnon validate <change> --strict`
reports nothing, stricter than `compagnon archive`, which refuses on
errors only: a warning is something a person was meant to see. Two
warnings come up in normal use and each has a way out instead of a dead
end: `domain_suggested` is already a decision of step 5, so it goes under
**To decide** and holds the archive as one; `review_evidence_moved` and
`review_evidence_unchecked` mean the fixes of the review moved lines a
finding cites, so the skill corrects the record's location and evidence,
as the record's own check step does, and validates again. Any other
warning is reported as a failure, with the line `compagnon validate`
gives.

### Decision: A skill newer than its binary does not archive

`.claude/skills/` is committed, and decision 0013 says one repository is
read by several Compagnon versions at once. A teammate whose binary
predates this change runs the skill rendered by a newer one: its
`status --json` has no `apply.archive` and its `review --json` no
`archive.settled`. Reading the first as `auto` would archive a change a
project asked to keep explicit; falling back to `archive.ready` would
archive with a `medium` finding open. So the skill fails closed: a
missing `apply.archive` means `explicit`, a missing `archive.settled`
means not settled, and it says that a newer Compagnon archives on its
own. This keeps decision 0013's second point — a key whose ignoring
would weaken a check is not ignored silently — without raising
`compagnon_version` for every project.

**Alternatives considered**:

- Raising `compagnon_version` in every project's configuration. The
  skill cannot know which projects need it, and the update check already
  says when a newer release exists.

### Decision: A session told not to archive does not archive

The evaluation suite runs `/compagnon-apply` with the instruction not to
archive or sync, and checks the change's files where they are. The
instruction of the session wins over `apply.archive`, as the instruction
to ask no question wins over the pause between groups. The measure of
`code.implement` stays comparable with its baseline (decision 0008).

The archive itself is evaluated too, as decision 0008 requires for a
step the suite does not cover: an implementation case may say in its
`case.yaml` that archiving is allowed; the runner then leaves the
instruction not to archive out of its prompt, and checks that the change
moved to `_compagnon/changes/archive/` and that the main specs hold its
deltas. One such case, from an archived change of this repository whose
review is settled, joins the suite.

### Decision: Claude Ship teams keep archiving explicit

With Claude Ship, PR Steward changes the code after Compagnon's review, and
the guide archives after `/ship` so that the specs describe the code that
is merged. An archive at the end of the build would come before. The
guide tells those teams to set `apply: { archive: explicit }`, and its
check fails without it. The default stays `auto`: Claude Ship is one way
to ship among others.

## Risks / Trade-offs

- [The pull request's review asks for a change after the archive] → The
  archived change is frozen; the fix is a new, usually small, change.
  The archive is visible in the pull request's diff, and a project that
  reviews specs before they merge sets `explicit`.
- [A teammate's older binary] → The skill fails closed (decision above).
- [The tests pass in the session but fail in CI] → The archive happened
  on the branch, not on the default branch: CI fails the pull request as
  it does today, and the specs merge only when the pull request does.
- [A user expects to read the code before the archive] → The summary
  names what was archived; the release note marks the change
  **BREAKING** and names `explicit`.
- [The skill text grows] → Step 6 replaces its closing line with a
  branch; decision 0010 looks for savings elsewhere, and the saving here
  is a turn per change.

## Migration Plan

The default behavior of `/compagnon-apply` changes once the skills are
regenerated by `compagnon update`: a settled change is archived at the
end of the build. The release note marks it **BREAKING** and gives
`apply: { archive: explicit }` to keep the previous behavior. The `apply`
key ships in Compagnon 0.8, with the pause between groups: Compagnon 0.7
and earlier warn `unknown_config_key` on it. The new JSON fields
(`apply.archive`, `apply.archiveOrigin`, `archive.settled`,
`archive.pending`) are additive. Rollback: set `explicit`.
