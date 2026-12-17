# Review record: tracer-checks-code-against-plan

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### migration

#### R-migration-1 The release note does not tell users to run `compagnon update`, so the new binary can run with the old apply skill

```yaml
severity: medium
confidence: high
location: "proposal.md#Release note"
evidence: |
  - Changed: **BREAKING** A change already reviewed with an older Compagnon
    fails validation until its code review runs again, or until its
    `change.yaml` sets `roles: { tracer: never }`.
recommendation: Tell users to run `compagnon update` to refresh their skills, say that building again works as intended only once they are refreshed, and name the mixed state (new binary, old skill) in the design's Migration Plan.
history:
  - status: open
    by: migration
  - status: fixed
    by: product
    ref: "proposal.md#Release note and design.md#Migration Plan: run `compagnon update` first; the mixed state named, with `skills_outdated`"
  - status: fixed
    by: migration
```

#### R-migration-2 A project's existing `tracer` criteria now also apply at `code.review`, and nothing announces it

```yaml
severity: low
confidence: high
location: "specs/roles/spec.md#Requirement: A built-in role may carry criteria per step"
evidence: |
  criteria. A project's `done_when:` entries SHALL still be added after the
  built-in criteria at every step the role serves.
recommendation: Announce in the release note that criteria under `roles.tracer.done_when` now also apply when the tracer reviews the code, so projects check they still fit there.
history:
  - status: open
    by: migration
  - status: fixed
    by: product
    ref: "proposal.md#Release note: a Changed item for criteria under `roles.tracer.done_when`; design.md#Migration Plan says so"
  - status: fixed
    by: migration
```

### skeptic

#### R-skeptic-1 The paid run has no pass bar for the tracer's new behavior

```yaml
severity: medium
confidence: high
location: "tasks.md#3. Evaluation cases"
evidence: |
  Verified by a passing verdict: the quality of every existing role within the baseline's range, the tracer's cases scored, and the cost increase reported
recommendation: Give task 3.2 a threshold for the tracer at code.review (expected findings matched in a stated share of runs, no invented finding on the control), since compare ignores cases the baseline lacks; and say how the fix path of an unimplemented scenario is checked, the code.review eval forbidding fixes.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 3.2: a bar for the four new cases (expected finding in at least 4 of 5 runs, no invented finding on the control in at least 4 of 5), and the fix path stated as covered only by task 2.1's rendered-skill assertion"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 A risk mitigation relies on a knowledge body the design removes

```yaml
severity: low
confidence: high
location: "design.md#Risks / Trade-offs"
evidence: |
  does not name] → the knowledge asks it to read the design and tasks,
  not only the specs, and the control case measures invented findings.
recommendation: Point the mitigation at the apply skill's tracer paragraph and the tracer's isolated brief.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "design.md#Risks / Trade-offs: the mitigation points at the apply skill's tracer paragraph and isolated brief"
  - status: fixed
    by: skeptic
```

#### R-skeptic-3 Task 3.1 points to the wrong file for the coverage rule

```yaml
severity: low
confidence: high
location: "tasks.md#3. Evaluation cases"
evidence: |
  update the coverage rule of `evals/src/suite.rs` to the role-evaluation requirement.
recommendation: Point at `evals/src/case.rs` (`COVERAGE`, `coverage_gaps`), which counts per role without the step, so it needs a step-aware rule.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 3.1: `evals/src/case.rs` (`COVERAGE`, `coverage_gaps`) made step-aware, its unit test in case.rs"
  - status: fixed
    by: skeptic
```

#### R-skeptic-4 The requirement's three kinds of seeded case cannot be checked

```yaml
severity: low
confidence: high
location: "specs/role-evaluation/spec.md#Requirement: The suite covers every reviewing role"
evidence: |
  case and one control at `plan.trace`, and at `code.review` at least three
  seeded cases — a scenario left unimplemented, behavior the plan does not
  ask for, a contradicted decision — and one control.
recommendation: Drop the list of defect kinds from the SHALL and keep it in task 3.1.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/role-evaluation/spec.md: the kinds of seeded case dropped from the SHALL; task 3.1 keeps them"
  - status: fixed
    by: skeptic
```

## code.review

Mode: isolated.

### tracer

#### R-tracer-1 The repository's own rendered skills were not regenerated, although task 2.1 is checked

```yaml
severity: medium
confidence: high
location: ".claude/skills/compagnon-apply/SKILL.md:176-179"
evidence: |
  and knowledge: the newcomer, as a developer joining the project who has
  seen neither the plan nor this conversation; and the experts the
  proposal's `## Domains` activates, asking whether the implementation
  respects their domain.
recommendation: "Task 2.1 is verified in part by `compagnon update` regenerating the repository's own skills with no other diff. The tracked `.claude/skills/compagnon-apply/SKILL.md` still has the old step 5 (no tracer), and neither it nor `.claude/skills/compagnon-propose/SKILL.md` has the isolated brief line for the tracer, so this repository's own `/compagnon-apply` does not have the tracer review the code. Regenerate the skills and commit them, or reword the task's verification."
history:
  - status: open
    by: tracer
  - status: fixed
    by: developer
    ref: ".claude/skills/: the eight installed skills regenerated with `compagnon update` built from this branch; a second run changes nothing. The regeneration also brings in the drift `main` already had."
  - status: fixed
    by: tracer
```

#### R-tracer-2 "Every review role turned off" is covered by an engine test, not by the CLI test task 2.2 names

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/commands.rs:3947"
evidence: |
  fn archive_with_every_review_role_turned_off_needs_no_record() {
recommendation: "Add a CLI test for the scenario \"Every review role turned off\" with `tracer: never`, or name the engine test in the task's verification."
history:
  - status: open
    by: tracer
  - status: fixed
    by: developer
    ref: "crates/compagnon-cli/src/commands.rs: new test archive_with_every_review_role_turned_off_needs_no_record (all three roles off: archived; tracer still active: refused)"
  - status: fixed
    by: tracer
```

#### R-tracer-3 The isolated-brief test does not check that no other role receives the plan

```yaml
severity: low
confidence: high
location: "crates/compagnon-agents/src/workflows.rs:903"
evidence: |
  fn the_isolated_tracer_reads_the_plan_and_no_one_else_does() {
recommendation: "The scenario \"In isolated mode, the tracer reads the change's plan\" ends with \"AND that no other role's brief names them\". Assert that the brief step names the plan only once, in the tracer's line, or rename the test."
history:
  - status: open
    by: tracer
  - status: fixed
    by: developer
    ref: "crates/compagnon-agents/src/workflows.rs: the test now counts, within the brief step of `propose` and `apply`, exactly one mention of the change's proposal, delta specs, design and tasks"
  - status: fixed
    by: tracer
```

### migration

No finding.

### newcomer

#### R-newcomer-1 Role keeps the same criteria in two fields that must be kept in step

```yaml
severity: low
confidence: high
location: "crates/compagnon-core/src/roles.rs:257-262"
evidence: |
      /// The criteria at the role's first step — at every step, unless
      /// [`Role::step_criteria`] holds a list per step.
      pub criteria: Vec<Criterion>,
      /// The criteria of each step the role serves, for a role whose criteria
      /// differ by step; empty when [`Role::criteria`] applies at every step.
      pub step_criteria: BTreeMap<String, Vec<Criterion>>,
recommendation: "Keep one source of truth: build the lists per step from either `done_when` shape and read them only through `criteria_at(step)`; or rename `criteria` (for example `first_step_criteria`) so each call site shows which list it reads."
history:
  - status: open
    by: newcomer
  - status: disputed
    by: developer
    note: "design.md#Decision: Criteria per step in the role file, not a second role keeps `criteria` as the first step's list, the one served without `--at`. Every other role has a single list, and the 19 places that read `criteria` stay unchanged; the two doc comments say which list each field holds. A single store would rewrite those readers for a gain in readability only."
  - status: rejected
    by: newcomer
```

#### R-newcomer-2 Test helper `tracer_criteria` repeats the role lookup that `role_by_id` provides

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/commands.rs:2786"
evidence: |
  fn tracer_criteria(json: &serde_json::Value) -> Vec<String> {
recommendation: "Use `role_by_id(json, \"tracer\")` in `tracer_criteria` and in `the_tracer_checks_the_plan_then_the_code`, and give the joined criteria a distinct name instead of shadowing `code`."
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "crates/compagnon-cli/src/commands.rs: both lookups use role_by_id; the joined criteria are named code_criteria"
  - status: fixed
    by: newcomer
```

#### R-newcomer-3 Unneeded collect inside flat_map in the catalog-criteria test

```yaml
severity: low
confidence: high
location: "crates/compagnon-agents/src/workflows.rs:934-935"
evidence: |
              // A role with criteria per step keeps each step's list in
              // `step_criteria`; `criteria` repeats only the first.
recommendation: "Drop the `.collect::<Vec<_>>()` inside `flat_map` and say in a comment why both fields are chained."
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "crates/compagnon-agents/src/workflows.rs: the closure chains both fields without collecting, under a comment"
  - status: fixed
    by: newcomer
```
