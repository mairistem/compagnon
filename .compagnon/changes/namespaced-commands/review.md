# Review record: namespaced-commands
<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 The retirement rule deletes every hand-edited former skill

```yaml
severity: high
confidence: high
location: "specs/skills/spec.md#Requirement: `compagnon update` regenerates the skills of the configured workflows"
evidence: |
  version, matching its own checksum, or differing from the former
raised_by: [skeptic, migration]
recommendation: >
  The running Compagnon never writes a former SKILL.md, so every former
  SKILL.md on disk carries an earlier version stamp, and "stamped with
  another compagnon version" alone makes it deletable: a team that edited
  `.claude/skills/compagnon-apply/SKILL.md` under an earlier release loses the
  edit on its first `update`, listed in `retired` with no warning, against
  the release note's promise. The only "kept" scenario uses a former skill
  stamped with the running version, which no release can produce. Judge a
  former SKILL.md by its own checksum whatever its version (as migrate's
  `is_generated_rendering` does): matching, retire; not matching, keep and
  name; no checksum, retire only if it equals the former rendering of the
  running version, else keep. Write the same rule in the proposal, the
  design and the spec, and make the hand-edited scenarios and test use an
  earlier version stamp.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/skills/spec.md, proposal.md#What Changes, design.md, tasks.md 3.4: a former SKILL.md is judged by its own checksum whatever its version; hand-edited scenario now stamped with an earlier version; new scenario A former skill from before checksums"
  - status: fixed
    by: skeptic
    note: "The rule no longer has a version clause, the kept scenario is reachable by a real upgrade, and the proposal, design and spec say the same; migration agrees (raised_by)."
```

#### R-skeptic-2 Raising `compagnon_version` does not stop an older Compagnon from bringing the former skills back

```yaml
severity: medium
confidence: high
location: "proposal.md#Release note"
evidence: |
  to this release, so that a teammate on an older Compagnon does not bring
raised_by: [skeptic, migration]
recommendation: >
  `compagnon_version` gates only `validate`, `sync` and `archive` (decision
  0013; `require_compagnon_version` in commands.rs). A teammate on an older
  release whose `doctor` reports `skills_missing` runs `compagnon update`,
  which writes the former skills back and the former names into `CLAUDE.md`.
  Restate the mitigation: the raise only makes older teammates' verdict
  commands fail, prompting an upgrade; have everyone upgrade before the
  move is committed, commit it as one commit, and a current `update`
  retires the former skills again. Correct the design's Risks too.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "proposal.md#Release note and design.md#Risks / Trade-offs: say `compagnon_version` gates only validate, sync and archive; upgrade everyone, commit in one commit; a current update retires again"
  - status: fixed
    by: skeptic
    note: "The mitigation now claims only what 0013 gives."
```

#### R-skeptic-3 Task 6.1 raises `compagnon_version` before the release exists, against decision 0013

```yaml
severity: medium
confidence: high
location: "tasks.md#6. This repository and the documentation"
evidence: |
  raise `compagnon_version` in `.compagnon/config.yaml` to the release that will ship this change
recommendation: >
  Decision 0013: "Raise it only once the release that satisfies it is
  out." Raised in this change, every contributor and CI pin on the current
  release fails `validate`, `sync` and `archive` until the release ships.
  Take the raise out of the change and say in the design it follows the
  release, per 0013.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 6.1 leaves `compagnon_version` as it is; design.md#Risks / Trade-offs and Migration Plan: raised once the release is out, per 0013"
  - status: fixed
    by: skeptic
    note: "Follows 0013."
```

#### R-skeptic-4 The scenario keeping a former folder with another file contradicts its requirement

```yaml
severity: medium
confidence: high
location: "specs/skills/spec.md#Requirement: `compagnon update` regenerates the skills of the configured workflows"
evidence: |
  given. A file other than `SKILL.md` in a former folder MUST never be
recommendation: >
  As written, an untouched SKILL.md is deleted even when its folder holds
  another file, while the scenario "A former folder holding another file
  is kept", the design and task 3.4 keep SKILL.md without `--force`. Add
  to the requirement: without `--force`, a former folder holding any file
  other than SKILL.md is kept whole.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/skills/spec.md: without `--force`, a former folder holding another file is kept whole; with `--force` only SKILL.md is deleted"
  - status: fixed
    by: skeptic
    note: "Requirement and scenario now agree on both runs."
```

#### R-skeptic-5 Task 1's stop rule leaves out check (d), which the rendering depends on

```yaml
severity: low
confidence: high
location: "tasks.md#1. Check Claude Code first"
evidence: |
  If any of (a)–(c) fails, stop here and go back to the exploration with what failed
recommendation: >
  The version stamp and checksum live in `metadata`; if Claude Code
  rejects or drops it in a command file, the plan cannot be built as
  designed. Make (d) part of the stop rule.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 1.1: the stop rule covers (a)–(d)"
  - status: fixed
    by: skeptic
    note: "Check (d) now stops the change."
```

### migration

#### R-migration-1 The rollback leaves `compagnon_version` raised

```yaml
severity: medium
confidence: high
location: "design.md#Migration Plan"
evidence: |
  3. Rollback: reinstall the previous release and run `compagnon update
recommendation: >
  After teams raise `compagnon_version`, the previous release refuses
  `validate`, `sync` and `archive` with `compagnon_version_unsatisfied`, so a
  team following the rollback sees its next `compagnon validate --strict`
  fail with nothing explaining why. Add to the rollback and the upgrade
  notes: lower `compagnon_version` back, delete `.claude/commands/compagnon/`
  by hand.
history:
  - status: open
    by: migration
  - status: fixed
    by: architect
    ref: "design.md#Migration Plan step 3 and tasks.md 6.2: lower `compagnon_version`, reinstall, `update --force`, delete `.claude/commands/compagnon/`"
  - status: fixed
    by: migration
    note: "The rollback now ends with validate passing on the previous release."
```

#### R-migration-2 The hint for an unconfigured workflow's former folder offers a `--force` that does not remove it

```yaml
severity: low
confidence: high
location: "specs/skills/spec.md#Requirement: `compagnon update` regenerates the skills of the configured workflows"
evidence: |
  delete them by hand once their edits are carried over, or to rerun with
recommendation: >
  Projects that narrowed `workflows:` hold former folders of unconfigured
  workflows; the spec keeps them even with `--force`, yet the hint says to
  rerun with `--force`, so the folder and the warning stay. Give these
  folders their own hint: delete by hand; `--force` does not touch a
  workflow that is not configured.
history:
  - status: open
    by: migration
  - status: fixed
    by: qa
    ref: "specs/skills/spec.md: a separate hint for an unconfigured workflow's former folder, saying `--force` does not touch it; scenario updated"
  - status: fixed
    by: migration
    note: "The hint no longer offers a way out that does nothing."
```
