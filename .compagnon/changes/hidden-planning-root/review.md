# Review record: hidden-planning-root

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 Superseding 0014 removes the whole product-name decision from the decisions in effect

```yaml
severity: medium
confidence: high
location: 'design.md#Decision: A new decision supersedes 0014 on the folder''s name'
evidence: |
  Task 1 records `compagnon decision new "The planning root is .compagnon/,
  hidden"`, accepted, superseding 0014 on the planning root's name only (the
  product, the binary, the lock, the key and the skills keep their names).
recommendation: 'There is no partial supersede: 0014 would leave the decisions in effect, with its rules on the product names and on legacy.rs. Have the new decision restate what 0014 decided and still holds, and extend task 1.1 to check it.'
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: 'design.md and tasks 1.1: the new decision restates 0014''s rules still in effect'
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 The generated CI workflow does not name the folder, so the "already migrated" test misses its stale version pin

```yaml
severity: medium
confidence: high
location: 'design.md#Decision: `compagnon migrate` gains one move and one staleness test'
evidence: |
  the refresh that follows
  the move (the code of `compagnon update`) rewrites them; the "already
  migrated" test adds one fact: a generated skill, managed section or
  workflow whose text still names a former root.
recommendation: 'The workflow is stale by its pin, not by a folder name: compare the managed workflow with what the running version renders; add the workflow to the interrupted-migration scenario; correct the proposal.'
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: 'design.md, proposal and migration spec: the managed workflow is compared with the one the running version renders; interrupted-migration scenario names it'
  - status: fixed
    by: skeptic
```

#### R-skeptic-3 The evaluation step lets a quality drop be absorbed by re-recording the baseline

```yaml
severity: medium
confidence: low
location: 'tasks.md#5. Evaluation'
evidence: |
  a step outside its baseline's range is re-recorded or reported
recommendation: 'Per 0008, a step below its range blocks the merge until fixed; only a step above, or a baseline invalidated by the path itself, is re-recorded with its reason; no merge without the comparison.'
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: 'tasks 5.2: below the range blocks the merge; only above, or invalidated by the path, is re-recorded; no merge without the comparison'
  - status: fixed
    by: skeptic
```

#### R-skeptic-4 The hidden-root evaluation case cannot fail on the property it claims to prove

```yaml
severity: low
confidence: high
location: 'specs/planning-evaluation/spec.md#Requirement: The suite proves Claude finds a spec in the hidden planning root'
evidence: |
  whose expected plan modifies a requirement Claude
  can only find by searching the specs.
recommendation: 'CLAUDE.md and the skills hand Claude the path: reword the case as a regression guard, and keep the Grep and Glob check in the new decision as the evidence for the search claim.'
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: 'planning-evaluation spec, design and tasks: the case is a regression guard; the search evidence lives in the new decision'
  - status: fixed
    by: skeptic
```

#### R-skeptic-5 The final check bumps the version after the repository's skills were generated

```yaml
severity: low
confidence: high
location: 'tasks.md#6. Final check'
evidence: |
  - [ ] 6.1 Version 0.8.0 in `Cargo.toml`; run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `mdbook build docs/en`, `mdbook build docs/fr`, `compagnon validate --strict`, `compagnon doctor`; verified by all passing
recommendation: 'Bump the version before task 4.1 builds and migrates, or run compagnon update with the 0.8.0 build before doctor.'
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: 'tasks 4.1 sets 0.8.0 before building and migrating; 6.1 runs compagnon update first'
  - status: fixed
    by: skeptic
```

### accessibility

No finding.

### ops

#### R-ops-1 A teammate or CI job still on 0.7 is told to run `compagnon init`, which creates a second planning root

```yaml
severity: medium
confidence: high
location: 'design.md#Risks / Trade-offs'
evidence: |
  - [Projects and CI jobs pinned to 0.7 keep `_compagnon/`] → the CI
    workflow is pinned to the version that wrote it; `compagnon migrate`
    rewrites it with the new pin. A project only moves when someone runs
    migrate: until then, 0.8 refuses it with the fix.
recommendation: 'A 0.7 binary on a migrated project says "run compagnon init", which recreates _compagnon/ and rewrites skills, CLAUDE.md and the CI pin back to 0.7. Ship a 0.7.x patch that recognizes .compagnon/ and asks for self-update, or at least tell every teammate to update first (release note, migrate output); in 0.8, report a leftover former root next to .compagnon/ instead of ignoring it.'
raised_by: [ops, migration]
history:
  - status: open
    by: ops
  - status: fixed
    by: architect
    ref: 'release note and migrate info entry: everyone updates before pulling; doctor reports former_root_leftover; the 0.7.x patch is left to the owner (design risks)'
  - status: fixed
    by: ops
```

#### R-ops-2 CI pins that `compagnon migrate` does not own fail after the move, and the plan never mentions them

```yaml
severity: medium
confidence: high
location: 'design.md#Risks / Trade-offs'
evidence: |
  - [Projects and CI jobs pinned to 0.7 keep `_compagnon/`] → the CI
    workflow is pinned to the version that wrote it; `compagnon migrate`
    rewrites it with the new pin.
recommendation: 'A pasted GitLab job, a hand-edited or taken-over workflow keep installing 0.7 and fail. migrate should report them (human and JSON), the release note should say pipelines pinned to 0.7 must be raised, with a scenario.'
raised_by: [ops, migration]
history:
  - status: open
    by: ops
  - status: fixed
    by: architect
    ref: 'migration spec: ci_pin_outdated warnings for CI migrate does not own, with a scenario; release note'
  - status: fixed
    by: ops
```

#### R-ops-3 The design does not say what the new doctor check does when the git call itself fails

```yaml
severity: low
confidence: low
location: 'design.md#Decision: `compagnon doctor` checks that git keeps the folder'
evidence: |
  `git check-ignore -v --no-index .compagnon/config.yaml` (read-only, local,
  as the `changelog` check's queries): ignored → `missing`,
  `planning_root_ignored`, the fix naming `!.compagnon/` and the pattern git
  reports. Outside a git repository it passes.
recommendation: 'Detect "outside git" with rev-parse; exit 1 is ok; git missing or exit 128 inside a repository is a warning saying the check could not run, with a test.'
history:
  - status: open
    by: ops
  - status: fixed
    by: architect
    ref: 'design and doctor spec: rev-parse for outside git, exit 1 ok, git missing or 128 a warning planning_root_unchecked, with a scenario and a test in 3.3'
  - status: fixed
    by: ops
```

### migration

#### R-migration-1 `compagnon migrate` can move the plans into a folder that git ignores

```yaml
severity: high
confidence: high
location: 'design.md#Decision: `compagnon doctor` checks that git keeps the folder'
evidence: |
  A dot folder is ignored by a `.*` pattern, common in `.gitignore` files.
recommendation: 'With `.*` in .gitignore, migrate then commit deletes every spec, decision and archive from the repository. Run the same check in migrate before moving (dry run too), refuse naming the pattern and !.compagnon/, with a scenario, a test and a release-note sentence.'
history:
  - status: open
    by: migration
  - status: fixed
    by: architect
    ref: 'migration spec and design: migrate refuses with planning_root_ignored before any move, dry run included, with a scenario and a test in 3.1; release note'
  - status: fixed
    by: migration
```

#### R-migration-2 Migrating a shared source silently drops its rules for consumers still on 0.7

```yaml
severity: medium
confidence: high
location: 'proposal.md#Release note'
evidence: |
  - Changed: **BREAKING** An inherited source still on `_compagnon/` is refused until its maintainers run `compagnon migrate` in it, or, for a git source pinned before its migration, until you run `compagnon sources update`.
recommendation: 'A 0.7 consumer of a migrated git source skips it silently. State the rollout order (migrate a shared source once its consumers run 0.8, or keep a pre-move ref they pin) in the release note and the sources chapter.'
history:
  - status: open
    by: migration
  - status: fixed
    by: product
    ref: 'release note and design risks: rollout order for a shared source; the sources chapter in task 4.2'
  - status: fixed
    by: migration
```

## code.review

Mode: isolated.
Summarized: none — each reviewer read the change's code diff (`git diff main...HEAD -- crates evals/src evals/tests` and the documentation it names) itself, and sampled the mechanical path sweep.

### accessibility

No finding.

### ops

#### R-ops-4 `compagnon migrate` drops an unanswered git check without a word and moves the plans anyway

```yaml
severity: medium
confidence: high
location: 'crates/compagnon-cli/src/commands.rs:460'
evidence: |
      let moves = !facts.former_roots.is_empty();
recommendation: 'Handle GitKeeps::Unchecked in migrate: refuse, or at least a warning notice in the human and JSON output, with a test where check-ignore exits 128.'
history:
  - status: open
    by: ops
  - status: fixed
    by: developer
    ref: '4a978a0 — an unanswered git adds a `planning_root_unchecked` warning notice and the move goes ahead; test an_unanswered_git_is_said_and_the_move_goes_ahead'
  - status: fixed
    by: ops
```

#### R-ops-5 A `rev-parse` failure inside a repository counts as "not a repository"

```yaml
severity: medium
confidence: low
location: 'crates/compagnon-engine/src/planning_root.rs:36'
evidence: |
  pub fn git_keeps(runner: &dyn ProcessRunner, root: &Path) -> GitKeeps {
recommendation: 'NotARepository only when rev-parse says so (stdout false, or "not a git repository"); any other failure is Unchecked; doctor says "not in a git repository" when outside git, "kept by git" only after git answered.'
history:
  - status: open
    by: ops
  - status: fixed
    by: developer
    ref: '4a978a0 — rev-parse failures other than "not a git repository" are Unchecked (test a_repository_git_refuses_is_unchecked); doctor says ".compagnon/ is not in a git repository" outside git'
  - status: fixed
    by: ops
```

### migration

#### R-migration-3 A negated pattern deciding for the file is taken for an ignoring one

```yaml
severity: high
confidence: high
location: 'crates/compagnon-engine/src/planning_root.rs:79'
evidence: |
  fn deciding_pattern(verbose: &str) -> Option<(String, String)> {
recommendation: 'git check-ignore -v exits 0 on a path whose deciding pattern is a negation: treat a pattern starting with `!` as kept, with a unit test and a migrate test showing the fix unblocks the move.'
history:
  - status: open
    by: migration
  - status: fixed
    by: developer
    ref: '4a978a0 — checked with git 2.43: `!.compagnon/` after `.*` exits 1 (kept), but `!.compagnon/**` exits 0 with the negation printed; a deciding `!` pattern is now Kept (tests a_negation_deciding_for_the_file_keeps_it, a_negation_in_the_gitignore_unblocks_the_move)'
  - status: fixed
    by: migration
```

### newcomer

#### R-newcomer-1 `git_keeps` asks git about a file and never says why

```yaml
severity: low
confidence: high
location: 'crates/compagnon-engine/src/planning_root.rs:36'
evidence: |
  pub fn git_keeps(runner: &dyn ProcessRunner, root: &Path) -> GitKeeps {
recommendation: 'Say why a file inside the folder is asked about rather than the folder.'
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: '4a978a0 — the doc comment says that with --no-index a file is matched by folder and broad patterns, and -v names the deciding one'
  - status: fixed
    by: newcomer
```

#### R-newcomer-2 Two different rules decide "this is a decision, keep its text"

```yaml
severity: low
confidence: high
location: 'evals/src/runner.rs:2700'
evidence: |
  pub fn through_history_at(path: &str, text: &str) -> String {
recommendation: 'One helper used by the runner and the history reader.'
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: '4a978a0 — through_history_at, called from runner.rs and suite.rs'
  - status: fixed
    by: newcomer
```

#### R-newcomer-3 The `compagnon migrate` section is cut out two ways, with different ends

```yaml
severity: low
confidence: high
location: 'crates/compagnon-cli/src/docs_checks.rs:661'
evidence: |
  fn migrate_section(md: &str) -> Option<std::ops::Range<usize>> {
recommendation: 'One helper giving the section range, used by both functions.'
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: '4a978a0 — migrate_section, ending at the next ## or ### heading'
  - status: fixed
    by: newcomer
```

#### R-newcomer-4 `ignored_by` is set to `None` in `gather`, then filled in by the CLI

```yaml
severity: low
confidence: high
location: 'crates/compagnon-cli/src/commands.rs:460'
evidence: |
      let moves = !facts.former_roots.is_empty();
recommendation: 'Compute moves first and use it; say at gather that the shell fills ignored_by.'
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: '4a978a0 — moves computed first and reused; comments at both places'
  - status: fixed
    by: newcomer
```

#### R-newcomer-5 The `planning_root_unchecked` fix line repeats the reason

```yaml
severity: low
confidence: high
location: 'crates/compagnon-core/src/doctor.rs:290'
evidence: |
              format!("run `git check-ignore -v {root}/config.yaml` to see why git cannot answer"),
recommendation: 'Give an action as the fix.'
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: '4a978a0'
  - status: fixed
    by: newcomer
```

#### R-newcomer-6 One test covers four behaviors, and its helper puts a failure on every response

```yaml
severity: low
confidence: high
location: 'crates/compagnon-engine/src/planning_root.rs:79'
evidence: |
  fn deciding_pattern(verbose: &str) -> Option<(String, String)> {
recommendation: 'Empty stderr by default; one test per outcome.'
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: '4a978a0 — answer() and failure() helpers; one test per outcome'
  - status: fixed
    by: newcomer
```
