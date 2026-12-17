# Review record: auto-archive-when-settled

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 A `validate --strict` warning stops the archive, and the user is not told what to do next

```yaml
severity: medium
confidence: high
location: "proposal.md#What Changes"
evidence: |
  - the tests or `validate --strict` fail → the failure is reported, the
    change is not done;
recommendation: Route the strict-only warnings that come up in normal use instead of reporting them as a failure — `domain_suggested` under To decide, `review_evidence_moved` and `review_evidence_unchecked` corrected in the record then validated again — and add a scenario for each.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "proposal.md#What Changes, design.md#Decision: Strict validation decides, and its warnings are routed, specs/skills/spec.md (two scenarios), tasks.md 3.1"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 A confident `low`-severity finding holds the archive, and the design only argues the case for `medium`

```yaml
severity: medium
confidence: high
location: "design.md#Decision: Pending means reported and awaiting someone"
evidence: |
  A finding is pending when it is reported to the human — confidence
  `high`, not `rejected` — and its `awaiting` is `author`, `reviewer` or
  `human`.
recommendation: Decide on `low` severity explicitly in the decision and the review-record requirement, with a scenario.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "design.md#Decision: Pending means reported, of consequence, and awaiting someone; specs/review-record/spec.md and specs/skills/spec.md (low-severity scenarios); tasks.md 2.1"
    note: A low-severity finding no longer holds the archive; it stays in the review notes.
  - status: fixed
    by: skeptic
```

#### R-skeptic-3 The new archive behavior is never evaluated, against decision 0008

```yaml
severity: medium
confidence: high
location: "tasks.md#6. Evaluation and checks"
evidence: |
  no case archives its change (the evaluation prompt says not to)
recommendation: Cover the archive path with an evaluation case where archiving is allowed and the resulting tree is checked.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 6.1; design.md#Decision: A session told not to archive does not archive"
  - status: fixed
    by: skeptic
```

#### R-skeptic-4 The human checkpoint assumes a pull request that the apply workflow itself says may not exist

```yaml
severity: medium
confidence: high
location: "design.md#Decision: The human checkpoint is the plan's approval and the pull request's review"
evidence: |
  task, and reviews the code in the pull request, where the archive —
recommendation: Archive automatically only off the default branch, and otherwise end on the explicit request, with a scenario.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "design.md#Decision: The human checkpoint is the plan's approval and the pull request's review; proposal.md; specs/skills/spec.md (default-branch scenario); tasks.md 3.1"
  - status: fixed
    by: skeptic
```

### migration

#### R-migration-1 An older binary behind the committed skill drops `archive: explicit` and the settled check

```yaml
severity: high
confidence: high
location: "design.md#Migration Plan"
evidence: |
  The new JSON fields
  (`apply.archive`, `apply.archiveOrigin`, `archive.settled`,
  `archive.pending`) are additive. Rollback: set `explicit`.
recommendation: Fail closed when the JSON comes from a Compagnon without these fields — a missing `apply.archive` means `explicit`, a missing `archive.settled` means not settled, never `archive.ready` — with a rendered-body test for each.
history:
  - status: open
    by: migration
  - status: fixed
    by: architect
    ref: "design.md#Decision: A skill newer than its binary does not archive; proposal.md; specs/skills/spec.md (older-binary scenario); tasks.md 3.1"
  - status: fixed
    by: migration
```

#### R-migration-2 The release note does not tell teams that follow Claude Ship that they must now set `archive: explicit`

```yaml
severity: low
confidence: high
location: "proposal.md#Release note"
evidence: |
  - Changed: **BREAKING** `/compagnon-apply` now archives the change itself once every task is checked, the tests and `compagnon validate --strict` pass, and the review leaves nothing to decide; otherwise it lists what is left to decide and archives once you have decided. To keep archiving as a separate step, set `apply: { archive: explicit }`.
recommendation: "Tell Claude Ship teams in the BREAKING item to set `apply: { archive: explicit }` before they update."
history:
  - status: open
    by: migration
  - status: fixed
    by: product
    ref: "proposal.md#Release note"
  - status: fixed
    by: migration
```
