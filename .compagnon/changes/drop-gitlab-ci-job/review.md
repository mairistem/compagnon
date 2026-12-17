# Review record: drop-gitlab-ci-job

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 The plan says the JSON output is unchanged, but the `path` of the skipped CI step changes on a GitLab repository

```yaml
severity: medium
confidence: high
location: "proposal.md#Impact"
evidence: |
  - The JSON output is unchanged: the snippet was human output only, and the
    `reason` of a skipped step is free text.
recommendation: >-
  Today `plan_ci` sets `Some(PathBuf::from(".gitlab-ci.yml"))` on the skipped
  step (crates/compagnon-engine/src/integration.rs:332) and the contract writes
  it out (crates/compagnon-cli/src/contract.rs:1285); the design sets `path: null`.
  Correct the claim in proposal.md#Impact, design.md#Evaluation and the
  release-note decision; add a `path: null` THEN line to the two init scenarios
  outside GitHub and assert it in task 1.1; add one clause to the release note
  for scripts reading `integration[].path`. `path` is already documented as
  possibly `null` and no skill reads `integration`, so `Removed` without
  BREAKING still holds.
raised_by: [skeptic, migration]
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "proposal.md#Impact, proposal.md#Release note, design.md#Decision: The release note is a `Removed` item, not breaking, design.md#Evaluation, specs/init/spec.md, tasks.md 1.1"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 Task 5.1's search cannot pass: "GitHub or GitLab" stays in a kept docs-check test

```yaml
severity: low
confidence: high
location: "tasks.md#5. Verification"
evidence: |
  - [ ] 5.1 Search `assets/` and `crates/` for the former reason text "GitHub or GitLab" and for `is_gitlab`, `render_gitlab_snippet` and `snippet`; verified by no remaining match outside tests of the recognized `.gitlab-ci.yml`
recommendation: >-
  `an_approval_guide_naming_gitlab_is_caught` (crates/compagnon-cli/src/docs_checks.rs:2869)
  holds "Your team works on GitHub or GitLab."; search for the full former
  reason "no GitHub or GitLab repository detected" instead.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 5.1"
  - status: fixed
    by: skeptic
```

### migration

No finding.
