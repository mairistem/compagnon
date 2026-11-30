# Review record: document-claude-ship-sequence

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 CODEOWNERS cannot stop PR Steward from editing review.md, the plan or the specs

```yaml
severity: high
confidence: high
location: "proposal.md#What Changes"
evidence: |
  `review.md`. The `CODEOWNERS` rule the page already describes is what
  enforces them.
recommendation: Do not say that CODEOWNERS enforces the PR Steward rule; it decides whose approval a pull request needs, not who may push. Say the Claude Approvals rule holds only when branch protection requires a code owner's approval and the Claude app is not a code owner, and mark the PR Steward rule as a convention, with a person checking every PR Steward push touching `_compagnon/`. Fix the same sentence in the spec and in task 3.1.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "proposal.md, specs/docs/spec.md, tasks.md 3.1: the conditions under which the Approvals rule holds; the PR Steward rule stated as a convention nothing enforces; the spec forbids saying CODEOWNERS stops a push and the check refuses it"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 No skill or rule defines "bring the review record up to date with the code"

```yaml
severity: medium
confidence: high
location: "specs/docs/spec.md#Requirement: The guides say how Compagnon and Claude Ship follow each other"
evidence: |
  the Compagnon check fails after PR Steward's pushes, Claude brings the
  review record up to date with the code, and that PR Steward edits neither
recommendation: Say exactly what the user asks for and what may change, grounded in an existing skill, or put the skill change in scope.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/docs/spec.md: the reader says \"build it\" again; every task being checked, /compagnon-apply re-runs its code review on the code as it now is, and its record check corrects locations and evidence without changing what a finding says, a risk still decided by a person; design.md names the risk and task 2.1 confirms the behavior in assets/workflows/apply.md first"
  - status: fixed
    by: skeptic
```

#### R-skeptic-3 Archiving after /ship can start another round of PR Steward pushes

```yaml
severity: medium
confidence: high
location: "design.md#Risks / Trade-offs"
evidence: |
  - [Archiving after `/ship` pushes again, which may start another billed
    Code Review] → the "Under the hood" block says so, so that a team can
    choose when its reviews run.
recommendation: Stop PR Steward (`@claude stop`) before archiving, or check again after the archiving push; put it in the spec's order and in the check.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "design.md, specs/docs/spec.md, tasks.md 1.1 and 2.1: `@claude stop` before archiving and the check passing on the archiving push are in the order; the check refuses a section archiving without `@claude stop`, with its own scenario"
  - status: fixed
    by: skeptic
```

#### R-skeptic-4 The proposal's Domains is None, but the plan touches billing and approval control

```yaml
severity: medium
confidence: high
location: "proposal.md#Domains"
evidence: |
  None
recommendation: Tick operations and security, so that their experts check the plan.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "proposal.md#Domains: security ticked; operations kept unticked with its reason, the pages mentioning token billing but changing no log, metric, timeout or rollback"
    note: Operations covers logs, metrics, timeouts and rollback; a sentence about billing in a guide touches none of them.
  - status: fixed
    by: skeptic
    note: The reason on the operations line answers the billing mention; the security expert now reviews the approval rules.
```

#### R-skeptic-5 Task 4.1's grep matches lines unrelated to Claude Ship

```yaml
severity: low
confidence: high
location: "tasks.md#4. Whole verification"
evidence: |
  `grep -n -i -E '\$|€|USD|price|prix|plan|forfait|token|jeton' docs/*/src/guides/build-and-file.md docs/*/src/guides/team-rollout.md`, each hit in the added text being an announced fact
recommendation: Drop `plan` from the pattern, or limit the grep to the lines the change adds.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 4.1: the grep runs on the added lines of `git diff -U0 main` only, and looks for prices and plan names rather than the word plan"
  - status: fixed
    by: skeptic
```

### security

#### R-security-1 The code-owner condition misses stale approvals, so later PR Steward pushes keep an earlier approval

```yaml
severity: low
confidence: high
location: "proposal.md#What Changes"
evidence: |
  plan and the decisions), which holds when branch protection requires a
  code owner's approval and the Claude app is not a code owner of those
  paths; and PR Steward never edits a change's `review.md`, the plan or
recommendation: Add the condition that branch protection dismisses stale approvals when new commits are pushed; without it, the rule must not say it holds.
history:
  - status: open
    by: security
  - status: fixed
    by: product
    ref: "proposal.md, specs/docs/spec.md, tasks.md 3.1: the rule holds only when branch protection also dismisses stale approvals when new commits are pushed"
  - status: fixed
    by: security
```

## code.review

Mode: isolated.

### security

No finding.

### newcomer

#### R-newcomer-1 Archiving-request phrases mix English and French with no hint why

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:704-708"
evidence: |
      let lower = body.to_lowercase();
      let archive = ["archive it", "archive-la"]
          .iter()
          .filter_map(|request| lower.find(request))
          .min();
recommendation: Name the phrases in a constant tying each one to an edition, and say the match runs on the lowercased body and keeps the first request in either language.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "docs_checks.rs: ARCHIVE_REQUESTS constant naming each edition's request, and a comment on the lowercased match and the first request kept"
  - status: fixed
    by: newcomer
```

#### R-newcomer-2 Bilingual CODEOWNERS verb list is unnamed and matches substrings

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:745-752"
evidence: |
      let joined = body.replace('\n', " ");
      for sentence in joined.split(". ") {
          let lower = sentence.to_lowercase();
          if sentence.contains("CODEOWNERS")
              && ["block", "stop", "bloque", "empêche"]
                  .iter()
                  .any(|verb| lower.contains(verb))
recommendation: Name the list (English and French stems) and say in a comment that stems match their inflections, that the sentence split is rough, and that only sentences naming CODEOWNERS are checked.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "docs_checks.rs: BLOCKING_VERBS constant documented as English and French stems; a comment on the rough sentence split; the condition split into names_codeowners and claims_blocking"
  - status: fixed
    by: newcomer
```

#### R-newcomer-3 Test names describe one case while each test checks several behaviors

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:2220-2244"
evidence: |
      fn a_guide_that_archives_before_shipping_is_caught() {
          assert!(claude_ship_problems(SHIP_GOOD).is_empty());
recommendation: Split into one test per behavior, and name the rollout test's variables for what they remove.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "docs_checks.rs tests: one test per behavior (passing section, missing names, missing section, passing rules, CODEOWNERS claim) and variables named for what they remove"
  - status: fixed
    by: newcomer
```

#### R-newcomer-4 The "late stop" test builds its input by chaining replaces and puts a French phrase in English text

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:2253-2258"
evidence: |
          let late = SHIP_GOOD.replace("Then: archive it.", "Then: archive-la, `@claude stop`.");
          let late = late.replace("Say `@claude stop`. ", "");
recommendation: Write the input as a literal, and test the French archiving request in its own test.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "docs_checks.rs tests: literal inputs instead of chained replaces, and the_french_archiving_request_is_recognised on its own"
  - status: fixed
    by: newcomer
```
