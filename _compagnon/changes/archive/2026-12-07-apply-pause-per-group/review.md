# Review record: apply-pause-per-group

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 The final review and summary in a fresh session can miss the groups committed earlier

```yaml
severity: medium
confidence: high
location: "specs/skills/spec.md#Requirement: The `apply` skill pauses after each group of tasks"
evidence: |
  SHALL NOT run the review (`code.review`) or the final summary: they run
  once, when every task is checked, as before.
recommendation: >
  The final review reads the change's diff from the merge-base of HEAD and the default branch; when the user commits each group on the default branch itself, the last session's diff holds only the last group. Say what the final review and summary cover (every group, committed or not) and how the last session finds that scope; add a scenario where group 1 is committed and group 2 is done in a fresh session, and cover it in task 3.1 or 3.2.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/skills/spec.md (final review and summary cover every group; branch advice on the default branch; two scenarios), tasks.md 3.1 (two tests)"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 The Why is about quota, but the design ships for "control and readability"

```yaml
severity: low
confidence: high
location: "proposal.md#Why"
evidence: |
  2.5 days, they had used 98 % of their weekly quota and still felt they had
recommendation: >
  State in the Why which problem this change is accountable for — visibility, which the pause addresses — and present the quota as motivation that is not measured here.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "proposal.md#Why (accountable for visibility; quota as unmeasured motivation)"
  - status: fixed
    by: skeptic
```

#### R-skeptic-3 "The files it changed" is undefined when the previous group was not committed

```yaml
severity: low
confidence: high
location: "specs/skills/spec.md#Requirement: The `apply` skill pauses after each group of tasks"
evidence: |
  - propose a commit message for the group and list the files it changed,
recommendation: >
  Say which files the pause lists when an earlier group was not committed (every uncommitted change, saying that it also holds earlier groups' work), and add that case to the scenarios.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/skills/spec.md (uncommitted files listed, earlier groups named; scenario), tasks.md 3.1 (test)"
  - status: fixed
    by: skeptic
```

### migration

#### R-migration-1 The migration plan says nothing breaks, but `apply:` fails older Compagnons' `validate --strict` and is rejected by 0.5 and earlier

```yaml
severity: medium
confidence: high
location: "design.md#Migration Plan"
evidence: |
  warning, and its skills never pause. Nothing breaks, so no
  `compagnon_version` is required (decision 0013, point 5): the release note
recommendation: >
  A CI pinned to 0.7 that runs `compagnon validate --strict` fails once a team sets `apply: { pause: none }`, and Compagnon 0.5 and earlier reject the file (CHANGELOG 0.6.0). Name the release that introduces `apply` in the release note, say what older versions do, advise raising `compagnon_version` and the CI pin before setting the key, fix the Migration Plan, and add the "Compagnon 0.7 and earlier do not know this key" paragraph to reference/configuration.md (en, fr) in task 4.1.
history:
  - status: open
    by: migration
  - status: fixed
    by: architect
    ref: "design.md#Migration Plan, proposal.md#Release note (Compagnon 0.8, older versions, raise compagnon_version first), tasks.md 4.1 and 4.2"
  - status: fixed
    by: migration
```

#### R-migration-2 The default pause changes scripted `/compagnon-apply` runs, with no BREAKING item

```yaml
severity: medium
confidence: low
location: "proposal.md#Release note"
evidence: |
  - Changed: `/compagnon-apply` now pauses after each group of tasks. It
recommendation: >
  A headless script that runs `/compagnon-apply` without saying to ask no question would stop after group 1, without the review and without an error. Mark the item BREAKING and tell such scripts to say "ask no question" or to set `apply: { pause: none }`.
history:
  - status: open
    by: migration
  - status: fixed
    by: product
    ref: "proposal.md#What Changes and #Release note (BREAKING for scripted runs, with the two ways out), design.md#Migration Plan"
  - status: fixed
    by: migration
```

## code.review

Mode: isolated.
Summarized: crates/compagnon-agents/src/workflows.rs — over the material limit; its diff given verbatim (under 200 changed lines).
Summarized: crates/compagnon-cli/src/commands.rs — over the material limit; its diff given verbatim (under 200 changed lines).
Summarized: crates/compagnon-cli/src/contract.rs — over the material limit; its diff given verbatim (under 200 changed lines).
Summarized: crates/compagnon-cli/src/main.rs — over the material limit; its diff given verbatim (under 200 changed lines).
Summarized: crates/compagnon-core/src/doctor.rs — over the material limit; its diff given verbatim (under 200 changed lines).
Summarized: crates/compagnon-engine/src/config.rs — over the material limit; its diff given verbatim (under 200 changed lines).
Summarized: crates/compagnon-engine/src/validate/mod.rs — over the material limit; its diff given verbatim (under 200 changed lines).
Summarized: docs/en/src/reference/file-formats.md — over the material limit; its diff given verbatim (under 200 changed lines).
Summarized: docs/en/src/reference/json-output.md — over the material limit; its diff given verbatim (under 200 changed lines).
Summarized: docs/fr/src/reference/configuration.md — over the material limit; its diff given verbatim (under 200 changed lines).
Summarized: docs/fr/src/reference/file-formats.md — over the material limit; its diff given verbatim (under 200 changed lines).
Summarized: docs/fr/src/reference/json-output.md — over the material limit; its diff given verbatim (under 200 changed lines).

### migration

No finding.

### newcomer

#### R-newcomer-1 A variant named `None` inside `Option<ApplyPause>` makes `None` mean two opposite things

```yaml
severity: medium
confidence: high
location: "crates/compagnon-core/src/apply.rs:8-16"
evidence: |
  pub enum ApplyPause {
recommendation: >-
  Rename the variant to something that cannot be confused with
  `Option::None`, such as `Never`, keeping `as_str()` at "none" so that the
  YAML and JSON values do not change; reword the doc of `parse`, which said
  "`None` when this compagnon does not know it".
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "crates/compagnon-core/src/apply.rs: variant renamed `Never`, `parse` doc reworded"
  - status: fixed
    by: newcomer
```

#### R-newcomer-2 Test variables named `resolve` and `guardrails` hold the whole skill body

```yaml
severity: low
confidence: high
location: "crates/compagnon-agents/src/workflows.rs:1528-1555"
evidence: |
          let skill = body("apply");
recommendation: >-
  Cut out the section the name promises with `section(...)`, or name the
  variable for what it holds, and render the body once per test.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "crates/compagnon-agents/src/workflows.rs: `resolve_step` and `guardrails` now hold their sections, the body is rendered once"
  - status: fixed
    by: newcomer
```

#### R-newcomer-3 The sub-agent brief list uses semicolons both to separate its items and inside one item

```yaml
severity: low
confidence: high
location: "assets/workflows/apply.md:128-133"
evidence: |
  tasks to implement (when the pause applies, the current group's tasks
recommendation: >-
  Put the condition in parentheses, so that "otherwise every remaining
  task" reads as the else branch of the item, not as an item of its own.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "assets/workflows/apply.md: the condition is in parentheses"
  - status: fixed
    by: newcomer
```
