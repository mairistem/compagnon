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
