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

## code.review

Mode: isolated.
Material: the change's own diff from 189b6f3 to HEAD, planning files excluded — the project has no local default branch, and a diff against `main` would include the unmerged work of mairistem/compagnon#77.

### migration

No finding.

### newcomer

#### R-newcomer-1 Render test asserts the absence of a removed job a newcomer cannot identify

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/render.rs:1801-1804"
evidence: |
          assert!(
              !rendered.contains("        compagnon:\n"),
              "no job to paste: {rendered}"
          );
recommendation: Remove the assertion; `integration_line` has no code path that prints an indented block any more, and the assertions above already describe the CI line and its reason.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "crates/compagnon-cli/src/render.rs: assertion removed"
  - status: fixed
    by: newcomer
```

#### R-newcomer-2 `Forge` is a one-variant enum wrapped in `Option`

```yaml
severity: low
confidence: low
location: "crates/compagnon-core/src/detect/forge.rs:7-11"
evidence: |
  /// A code forge compagnon knows how to integrate with.
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum Forge {
      GitHub,
  }
recommendation: Replace the enum with a boolean helper, or keep it and say in a comment that it stays as the place to add another forge.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "crates/compagnon-core/src/detect/forge.rs: comment on the enum, kept as the place to add a forge"
  - status: fixed
    by: newcomer
```
