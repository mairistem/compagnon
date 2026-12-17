# Review record: tracer-eval-cases

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 The "Role evaluations" workflow cannot record a five-run baseline into `evals/baseline/`

```yaml
severity: medium
confidence: high
location: "tasks.md#2. The full evaluation"
evidence: |
  ## 2. The full evaluation
recommendation: "Name a route that can produce the baseline: a local `compagnon-evals run --repeat 5` with the API key exported; the workflow runs 1 to 3 repetitions and only uploads its output."
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 2.1 and proposal.md#Impact: `compagnon-evals run` on a workstation with `ANTHROPIC_API_KEY` exported; the workflow's limits named"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 A run "on `main`" cannot measure cases that only exist on this branch

```yaml
severity: medium
confidence: high
location: "proposal.md#What Changes"
evidence: |
  - Four `tracer` cases at `code.review` join the suite: a scenario of the
recommendation: "Say the run is made on this change's branch, `main` with this change on top, in the proposal, the design and the tasks."
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "proposal.md#What Changes, design.md#Decision: Merged with the full run, not before, tasks.md 2.1: the run is made on this change's branch"
  - status: fixed
    by: skeptic
```

#### R-skeptic-3 No outcome is planned if the bar is missed

```yaml
severity: medium
confidence: high
location: "design.md#Risks / Trade-offs"
evidence: |
  ## Risks / Trade-offs
recommendation: "Say what happens to the pull request and to the other roles' baseline when the bar is missed, without leaving task 2.1 failing."
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "design.md#Risks / Trade-offs and tasks.md 2.1: the baseline is recorded and the change merged, the miss reported with a follow-up change named; the bar is not lowered"
  - status: fixed
    by: skeptic
```

#### R-skeptic-4 The per-step minimum at `plan.trace` has no scenario

```yaml
severity: low
confidence: high
location: "specs/role-evaluation/spec.md#Requirement: The suite covers every reviewing role"
evidence: |
  ### Requirement: The suite covers every reviewing role
recommendation: "Add a scenario where the tracer's cases are all at `code.review`, failing on `plan.trace`."
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/role-evaluation: scenario 'A tracer without plan-trace cases'; tasks.md 1.1 adds its unit test"
  - status: fixed
    by: skeptic
```

#### R-skeptic-5 Impact says no user-facing documentation changes, but `reliability.md` is regenerated

```yaml
severity: low
confidence: high
location: "proposal.md#Impact"
evidence: |
  ## Impact
recommendation: "List the regenerated reliability pages, in both editions, as changed documentation."
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "proposal.md#Impact: `reliability.md`, in English and French, changes only by regeneration; tasks.md 2.1 checks no other page changes"
  - status: fixed
    by: skeptic
```
