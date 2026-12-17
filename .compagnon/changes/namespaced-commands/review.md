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

## code.review

Mode: isolated.

### migration

#### R-migration-3 The upgrade path's first step runs the move silently, so the kept former skills go unreported

```yaml
severity: medium
confidence: high
location: "crates/compagnon-engine/src/update.rs:455-460"
evidence: |
      let failure = match ports.runner.run(&program, &["update"], Some(&project)) {
          Ok(output) if output.is_ok() => {
              outcome.project_updated = Some(project);
              return;
          }
recommendation: >
  `compagnon self-update` run inside a project already runs the new binary's `compagnon update` there and keeps only `project_updated`, so a hand-edited former skill kept by that run (`former_skills_kept`) is never reported: the user picks "Update now" from a 0.7 skill, the project moves to `/compagnon:<workflow>`, and the edited folder goes on loading as a stale second skill with no message. Run the child `update` with `--json` and pass its warnings on to self-update's own warnings; say in team-rollout (both editions) that `self-update` run inside a project already moves it.
history:
  - status: open
    by: migration
  - status: fixed
    by: developer
    ref: "c13dc07: crates/compagnon-engine/src/update.rs `refresh_project` runs `update --json` and passes on its `former_skills_kept` warnings (`refresh_warnings`, tests `self_update_passes_on_the_former_skills_the_refresh_kept` and `a_refresh_whose_output_is_not_json_passes_nothing_on`); team-rollout step 1, both editions, says self-update in a project already runs the update"
  - status: open
    by: migration
    note: "Self-update now passes on the refresh's warnings, but `refresh_project` runs `update --json` and still reads the failure reason from stderr; in JSON mode the error goes to stdout, so `update_project_refresh_failed` gives no reason. Read the stdout document's error, fall back to stderr."
  - status: fixed
    by: developer
    ref: "16b5dac: `refresh_error` reads the first `error` entry of the stdout document, stderr kept as a fallback; test `self_update_names_the_error_a_json_refresh_reports_on_stdout`"
  - status: fixed
    by: migration
    note: "Verified on 16b5dac, at the owner's request: the refresh's error is read from the stdout JSON document, stderr as a fallback."
```

#### R-migration-4 The JSON and error references leave out the new `retired` field and the `former_skills_kept` code

```yaml
severity: low
confidence: high
location: "docs/en/src/reference/json-output.md:88-89"
evidence: |
    "preserved": ["/home/you/acme-app/.claude/commands/compagnon/apply.md"],
    "skills": ["compagnon:propose", "compagnon:explore", "…"],
recommendation: >
  Add `retired` to the example and the field list of `init`/`update` in json-output.md, and a `former_skills_kept` entry to errors.md with its way out (delete by hand, or `--force` for a configured workflow; by hand only for an unconfigured one), in both editions.
history:
  - status: open
    by: migration
  - status: fixed
    by: developer
    ref: "c13dc07: json-output.md shows and explains `retired`, errors.md has a `former_skills_kept` section, both editions"
  - status: fixed
    by: migration
    note: "Both editions show `retired` and explain `former_skills_kept`, with both ways out."
```

#### R-migration-5 An unstamped command file of the team is overwritten without warning

```yaml
severity: medium
confidence: low
location: "crates/compagnon-agents/src/claude.rs:250-251"
evidence: |
          // Identical, or stamped with another version: compagnon's to rewrite.
          if current == desired || stamped_version(current).as_deref() != Some(version) {
recommendation: >
  From a second isolated migration review of the same diff. A `.claude/commands/compagnon/<workflow>.md` the team wrote itself, with no Compagnon stamp, is overwritten at the first `update` and only listed in `updated`. Treat a file with no generator stamp as not Compagnon's: preserve it and warn, `--force` replaces it.
history:
  - status: open
    by: migration
  - status: disputed
    by: developer
    note: "The rule is not this change's: `is_hand_edited` has treated an unstamped file as Compagnon's to rewrite since the first skills (blame d65efef), for `.claude/skills/compagnon-<workflow>/SKILL.md` as now for the command file. Decision 0016 gives the `compagnon/` subfolder to Compagnon's commands. Changing it is a change of its own."
  - status: rejected
    by: migration
    note: "The rule predates this change and decision 0016 gives these paths to Compagnon: a change of its own, not a defect of this one."
```

### newcomer

#### R-newcomer-1 "Skill" names now point at command files, beside new "former skill" names

```yaml
severity: medium
confidence: high
location: "crates/compagnon-cli/src/commands.rs:8154-8156"
evidence: |
      fn skill_path(workflow: &str) -> PathBuf {
          PathBuf::from(format!("/p/.claude/commands/compagnon/{workflow}.md"))
      }
recommendation: >
  Code that now means a command file still says "skill", beside "former skill" for `.claude/skills/`: `assert!(h.fs.exists(&skill_path("propose")))` sits above `assert!(!h.fs.exists(Path::new("/p/.claude/skills")))`. Rename the test helper to `command_path` and the local `skill` variables of evals/src/runner.rs to `workflow`; rename `plan_skills`/`SkillsPlan`/`SetupOutcome.skills` or say on their doc comments that "skill" there means the command file. The JSON key `skills` is public contract and stays.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "c13dc07: the test helper is `command_path`, the prompt variables of evals/src/runner.rs are `workflow`; `SkillsPlan` and `plan_skills` say that a skill there is the command file. `SetupOutcome.skills` already documents the commands, and the JSON key stays"
  - status: fixed
    by: newcomer
    note: "Verified on c13dc07."
```

#### R-newcomer-2 migrate: the comment and the "edited by hand" label do not match what `former_kept` holds

```yaml
severity: medium
confidence: high
location: "crates/compagnon-cli/src/commands.rs:581-588"
evidence: |
      // The former skill folders the refresh left in place were edited by
      // hand: kept, like a former file the move itself keeps.
      for kept in refresh.former_kept.iter().filter(|k| k.configured) {
          outcome.kept.push(format!(
              "kept {}/SKILL.md (edited by hand)",
recommendation: >
  A folder is also kept when it holds another file, or when `--force` removed its SKILL.md but not the folder; the line then names a SKILL.md that may not exist. Word it as `former_kept_warning` does ("edited by hand or holds another file"), name the folder, and say that unconfigured folders are already reported by their warning.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "c13dc07: the comment and the label say \"edited by hand or holds another file\", name the folder, and say that unconfigured folders are named by their warning"
  - status: fixed
    by: newcomer
    note: "Verified on c13dc07."
```

#### R-newcomer-3 `plan_skills` now does two jobs, with a 4-way branch inlined in the second

```yaml
severity: low
confidence: high
location: "crates/compagnon-agents/src/claude.rs:335-337"
evidence: |
          let mut retired = Vec::new();
          let mut former_kept = Vec::new();
          for workflow in crate::workflows::CATALOG {
recommendation: >
  Extract the retirement of former skill folders into its own function, with a doc line on why it walks the whole catalog rather than the configured workflows, so that each outcome is written once.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "c13dc07: `ClaudeCode::plan_former_skills`, with a doc on why it walks the whole catalog and one `match` per outcome"
  - status: fixed
    by: newcomer
    note: "Verified on c13dc07."
```

#### R-newcomer-4 Stale doc comments in `ClaudeCode` describe the former skill layout

```yaml
severity: low
confidence: high
location: "crates/compagnon-agents/src/claude.rs:182"
evidence: |
      /// Renders the complete `SKILL.md`: generated frontmatter, body as is.
recommendation: >
  `render` now produces the command file; say "Renders the complete command file", and "A command file edited by hand…" in the loop comment of `plan_skills`.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "c13dc07: \"Renders the complete command file\", \"A command file edited by hand\""
  - status: fixed
    by: newcomer
    note: "Verified on c13dc07."
```

#### R-newcomer-5 The new `present_before` block is wedged between the deletions' comment and the deletion loop

```yaml
severity: low
confidence: high
location: "crates/compagnon-engine/src/apply.rs:83-91"
evidence: |
      // Deletions come after writes — "write what is new, remove what no
      // longer belongs" — and before moves, to keep the destructive step
      // atomic. A file missing at deletion time is not an error — the
      // change may already have been applied, or the file may have been
      // deleted by hand between planning and execution.
      // Which emptied-directory removals target a directory present now,
      // before the deletions: one that vanishes with its last file (as a
      // directory does in an in-memory tree) still counts as removed.
      let present_before: Vec<bool> = plan.dir_removals.iter().map(|d| fs.exists(d)).collect();
recommendation: >
  Put the `present_before` comment and line above the deletions' comment, separated by a blank line, so that the deletions' comment sits on its loop again.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "c13dc07: the `present_before` block comes first, then a blank line, then the deletions' comment on its loop"
  - status: fixed
    by: newcomer
    note: "Verified on c13dc07."
```

#### R-newcomer-6 `former_kept_warning` hand-rolls the path slashing that `slashed` already does

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/commands.rs:726-732"
evidence: |
      let dir = kept
          .dir
          .strip_prefix(layout.project_root())
          .unwrap_or(&kept.dir)
          .display()
          .to_string()
          .replace('\\', "/");
recommendation: >
  Use `slashed(kept.dir.strip_prefix(layout.project_root()).unwrap_or(&kept.dir))`, as the migrate code above does.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "c13dc07: `former_kept_warning` uses `slashed`"
  - status: fixed
    by: newcomer
    note: "Verified on c13dc07."
```

#### R-newcomer-7 The fixture tests write skills to folders no layout has: `.claude/skills/compagnon:propose/`

```yaml
severity: medium
confidence: high
location: "evals/tests/fixture.rs:41"
evidence: |
          &repo.join(".claude/commands/compagnon/propose.md"),
recommendation: >
  From a second isolated newcomer review. The sweep turned `compagnon-propose` into `compagnon:propose` inside folder names, so the tests wrote `.claude/skills/compagnon:propose/SKILL.md`, a layout that does not exist; they passed because only the copy is checked. Use `.claude/commands/compagnon/<workflow>.md`.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "35013a6: every fixture path is `.claude/commands/compagnon/<workflow>.md`; the evidence quotes the line as fixed"
  - status: fixed
    by: newcomer
    note: "Verified on 35013a6; the two remaining paths of the `source_of` tests in evals/src/runner.rs and the two main-spec scenarios were fixed in 19b47f8."
```

#### R-newcomer-8 `{name}description:` in the render format reads as a typo

```yaml
severity: low
confidence: high
location: "crates/compagnon-agents/src/claude.rs:224"
evidence: |
               {name}description: {description}\n\
recommendation: >
  From a second isolated newcomer review. Say why the optional `name:` line shares the line of `description:`.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "35013a6: a comment above the format says that `{name}` is a whole line or nothing"
  - status: fixed
    by: newcomer
    note: "Verified on 35013a6."
```
