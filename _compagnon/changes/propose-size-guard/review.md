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

## code.review

Mode: isolated.

### migration

#### R-migration-3 The regenerated propose skill has no fallback when an older binary's `status --json` has no `size`

```yaml
severity: low
confidence: low
location: "assets/workflows/propose.md:210-216"
evidence: |
  investigation of the code three sizes of the change: the scenarios its
recommendation: >-
  Add one sentence to step f and to "The measured size": when `size` is
  absent from the status output (a Compagnon older than 0.8), use the
  defaults of 60 scenarios, 10 groups and 40 files and skip the measured
  check.
history:
  - status: open
    by: migration
  - status: fixed
    by: developer
    ref: "assets/workflows/propose.md, step 4 f and step 5; asserted in crates/compagnon-agents/src/workflows.rs tests"
  - status: fixed
    by: migration
```

### newcomer

#### R-newcomer-1 `tasks` changes meaning midway through `measure`

```yaml
severity: low
confidence: high
location: "crates/compagnon-engine/src/size.rs:35-41"
evidence: |
  let tasks_path = change_dir.join("tasks.md");
recommendation: Rename the first binding to say what it holds, e.g. `tasks_md`, so that `tasks` means only the count of task lines.
history:
  - status: open
    by: newcomer
    note: "The quoted lines `let tasks = if fs.exists(&tasks_path) {` … `let (groups, tasks) = count_tasks(tasks.as_deref());` were replaced by the fix; the evidence keeps the unchanged line above them."
  - status: fixed
    by: developer
    ref: "crates/compagnon-engine/src/size.rs: `tasks_md`, and the counts read from a `TaskCount`"
  - status: fixed
    by: newcomer
```

#### R-newcomer-2 `count_tasks` returns an unnamed pair, and its fence mask is called `literal`

```yaml
severity: low
confidence: high
location: "crates/compagnon-core/src/size.rs:70"
evidence: |
  pub fn count_tasks(tasks_md: Option<&str>) -> TaskCount {
recommendation: Rename `literal` to `in_code` or `fenced`, and make the return type say which number is which, e.g. a small struct with `groups` and `tasks` fields.
history:
  - status: open
    by: newcomer
    note: "The quoted signature returned `(u32, u32)` and the mask was bound to `literal`; the fix changed both, so the evidence quotes the signature as it is now."
  - status: fixed
    by: developer
    ref: "crates/compagnon-core/src/size.rs: `TaskCount { groups, tasks }` and `in_code_lines`"
  - status: fixed
    by: newcomer
```

#### R-newcomer-3 `read_split_above` sets up three closures before its logic and returns an unlabeled `(Limits, bool, Vec<_>)`

```yaml
severity: low
confidence: high
location: "crates/compagnon-engine/src/config.rs:392-462"
evidence: |
  pub fn read_split_above(
recommendation: Inline `defaults_text` into `not_a_mapping`, move the per-limit check into a named function such as `parse_limit(value) -> Option<u32>`, and return a named result instead of the tuple.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "crates/compagnon-engine/src/config.rs: `defaults_text` inlined, `parse_limit` extracted"
    note: The tuple stays, as `read_apply_pause` beside it returns one and its single caller names the three parts at once.
  - status: fixed
    by: newcomer
```

#### R-newcomer-4 `propose.split_above` is special-cased inline inside the generic section loop of `unknown_keys`

```yaml
severity: low
confidence: high
location: "crates/compagnon-engine/src/config.rs:616"
evidence: |
  if key == "propose" {
recommendation: Extract an `unknown_split_above_keys(raw, propose_mapping)` function, as `unknown_role_keys` does for `roles`, and call it from the loop.
history:
  - status: open
    by: newcomer
    note: "The quoted block called `unknown_keys_of` inline; the fix moved it into `unknown_split_above_keys`, so the evidence quotes the line that remains."
  - status: fixed
    by: developer
    ref: "crates/compagnon-engine/src/config.rs: `unknown_split_above_keys`"
  - status: fixed
    by: newcomer
```

#### R-newcomer-5 Test helper renamed to `the_config_finding`, which hides that it asserts exactly one finding

```yaml
severity: low
confidence: high
location: "crates/compagnon-engine/src/validate/mod.rs:704-711"
evidence: |
  assert_eq!(item.findings.len(), 1, "{:?}", item.findings);
recommendation: Use a name that says what it checks and returns, such as `validate_with_one_config_finding`.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "crates/compagnon-engine/src/validate/mod.rs: `validate_with_one_config_finding`"
  - status: fixed
    by: newcomer
```
