# Review record: propose-size-guard

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 A split names the first part, but the plan never says whether the current change takes that name

```yaml
severity: medium
confidence: high
location: "specs/skills/spec.md#Requirement: The `propose` skill offers to split a change that is too large"
evidence: |
  When the user chooses to split, the skill SHALL rewrite the proposal so
  that the current change covers the first part only, list the other parts
recommendation: >-
  Say what happens to the first part's name: either the current change
  keeps its folder name and the split names only the later parts, or it is
  renamed, and then say how. Update the scenario "The user splits the
  change" and its test accordingly.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "specs/skills/spec.md: the first part is the current change, under its existing name; only later parts get a new name; scenario rewritten"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 The defaults rest on figures from the archive that a count does not confirm

```yaml
severity: low
confidence: high
location: "design.md#Decision: Defaults of 60 scenarios, 10 groups and 40 files"
evidence: |
  Counted over Compagnon's 81 archived changes (scenario headings of their
recommendation: >-
  Recount the archive and restate the evidence: no change holds both 88
  scenarios and 12 groups, and 60 and 8 would stop 12 of 81 changes,
  including small changes with many groups. Justify or adjust the groups
  limit, and say what the files limit of 40 rests on.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: design
    ref: "design.md: figures recounted; groups default raised to 10 (8 of 81 changes stop); files limit stated as an assumption"
  - status: fixed
    by: skeptic
```

### migration

#### R-migration-1 Scripted propose runs now stop after the proposal, but the release note does not mark this BREAKING

```yaml
severity: medium
confidence: high
location: "proposal.md#Release note"
evidence: |
  - Changed: **BREAKING** `/compagnon-propose` estimates the size of a change before writing its specs, and stops to offer a split into smaller changes when it exceeds 60 scenarios, 10 groups of tasks or 40 files.
recommendation: >-
  Mark the item BREAKING, say who is affected (a script or CI job that runs
  /compagnon-propose without a user) and give the ways out: tell the session
  to ask no question, or raise `propose.split_above`. Add the same to the
  Migration Plan.
history:
  - status: open
    by: migration
  - status: fixed
    by: product
    ref: "proposal.md: release note and What Changes marked BREAKING with both ways out; design.md Migration Plan updated"
  - status: fixed
    by: migration
```

#### R-migration-2 The plan says 0.9 is required, but this change may ship in 0.8

```yaml
severity: medium
confidence: low
location: "design.md#Migration Plan"
evidence: |
  and nothing to migrate. The key ships in Compagnon 0.8, the next release,
recommendation: >-
  Name the release that ships `propose:`. If it is the same unreleased
  version as `apply-pause-per-group` (0.8), use ">=0.8" and "0.6 and 0.7
  warn" in the release note, the Migration Plan and task 4.1.
history:
  - status: open
    by: migration
  - status: fixed
    by: design
    ref: "proposal.md, design.md, tasks.md: Compagnon 0.8, with apply-pause-per-group"
  - status: fixed
    by: migration
```
