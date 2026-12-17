# Tasks

<!-- Definition of done for every task: cargo fmt --all --check,
     cargo clippy --workspace --all-targets -- -D warnings and
     cargo test --workspace pass. -->

## 1. The `apply` configuration key

- [x] 1.1 In `crates/compagnon-engine/src/config.rs`, add `apply` to the known top-level keys and an `APPLY_KEYS` section (`pause`). Read `apply.pause` into a validated value (`group` | `none`, `group` when absent). Report an unknown value, or an `apply` that is not a mapping, as a new `unknown_config_value` warning, then fall back to `group`. Do not read `apply` from an inherited source. Verified by unit tests in its `mod tests`, using the in-memory `FileSystem`: `apply_pause_defaults_to_group`, `apply_pause_none_is_read_from_the_project`, `an_unknown_apply_pause_value_warns_and_falls_back_to_group`, `an_unknown_apply_key_warns`, `an_inherited_source_apply_is_not_read`.
- [x] 1.2 Report the new warning in `compagnon validate` (item of kind `config`, at the key's line) and in `compagnon doctor`, as `unknown_config_key` is. Verified by `validate_strict_fails_on_an_unknown_apply_pause_value` (exit code 1, `warning` finding `unknown_config_value` at its line) and `validate_reports_an_unknown_apply_pause_value_without_failing` (exit code 0), in `crates/compagnon-engine/src/validate/mod.rs` tests, and by `unknown_config_values_are_a_warning` in `crates/compagnon-core/src/doctor.rs`, next to `unknown_config_keys_are_a_warning`.

## 2. `apply` in `compagnon status --json`

- [x] 2.1 Add an additive `apply: { pause, origin }` object to `StatusV1` in `crates/compagnon-cli/src/contract.rs`, built from the engine's configuration (`origin`: `project` or `default`). Verified by `status_json_carries_the_default_apply_pause`, `status_json_carries_the_project_apply_pause` and `status_json_reports_an_unknown_apply_pause_value` (exit code 0, `group`/`default`, warning in `status`) in `crates/compagnon-cli/src/commands.rs` tests, and `status_json_reports_an_unknown_apply_key` (`apply.budget`).

## 3. The pause in the `apply` skill

- [x] 3.1 In `assets/workflows/apply.md`, step 1, read `apply.pause` from the `compagnon status` JSON already fetched. In step 3, add the pause: after checking the last task of a group while a later group has unchecked tasks, and when `pause` is `group` or absent, stop. Say which group is done and what remains, summarize the group and how to see it, propose a commit message and the files changed without running a git command that writes, recommend a fresh session, then end on the plain request to continue the change (shortcut `/compagnon-apply <name>`). State the exceptions: no pause with `pause: none`, in a run without a user, for a single group or no group heading, or for a group already checked before the run; a stop on an ambiguity or a blocker comes first. Verified by these tests on the rendered body, in `crates/compagnon-agents/src/workflows.rs`:
  - `apply_pauses_after_a_group_without_committing`;
  - `apply_does_not_pause_in_a_run_without_a_user_or_with_pause_none`;
  - `apply_resumes_at_the_first_unchecked_task_and_reviews_only_at_the_end`;
  - `apply_does_not_pause_on_a_group_stopped_by_a_blocker`;
  - `apply_final_review_and_summary_cover_every_group` (diff of the whole change, tasks counted from `tasks.md`);
  - `apply_pause_recommends_a_branch_on_the_default_branch`;
  - `apply_pause_lists_uncommitted_work_of_earlier_groups`.

  These assertions check the skill's text. An automated test of the agent actually pausing, and of a user continuing in a new session, is not possible: the evaluation suite runs each case as one headless session without a user, which by design never pauses. Task 5.1 checks that this path is unchanged.
- [x] 3.2 In the same file, when the `developer` has a model and the pause applies, the sub-agent's brief names the current group's tasks only, and it stops after the group's last task. A sub-agent restarted after a stop gets the rest of the current group only. The review and the summary still run once, when every task is checked. Verified by `apply_hands_one_group_at_a_time_to_the_developer_model` and `apply_restarts_the_developer_on_the_rest_of_the_group_after_a_stop` in `workflows.rs` tests, and by the existing apply tests still passing.
- [x] 3.3 In `assets/workflows/propose.md`, in the Output section, before the last line, recommend implementing in a fresh session, because the plan is saved in the change's folder. Verified by `propose_recommends_a_fresh_session_for_the_implementation` in `workflows.rs` tests, and by the existing `Propose closes on the request to build the plan` test still passing.
- [x] 3.4 Re-render the installed skills of this repository (`compagnon update`) and check that `.claude/skills/compagnon-apply/SKILL.md` and `compagnon-propose/SKILL.md` carry the new text. Verified by `compagnon doctor` reporting no stale skill, and by `git diff --stat .claude/skills`.

## 4. Documentation

- [x] 4.1 In `docs/en` and `docs/fr` (same chapters, French in vouvoiement):
  - `reference/configuration.md`: the `apply.pause` key, with the paragraph "Compagnon 0.7 and earlier do not know this key", which explains that 0.6 and 0.7 warn and fail `validate --strict`, that 0.5 and earlier reject the file, and to raise `compagnon_version` to `">=0.8"` first;
  - `reference/json-output.md`: the `apply` object of `status`;
  - `reference/errors.md`: `unknown_config_value`;
  - `skills.md` and `workflow.md`: the pause after each group and the advice to continue in a fresh session.

  Verified by the docs checks (`cargo test -p compagnon-cli docs_checks`) and `compagnon docs --print --lang fr` showing the new sections.
- [x] 4.2 Check that the release note of the proposal reaches the changelog through `compagnon changelog`. Verified by `compagnon changelog --json` listing the four items of the proposal's release note: the pause marked **BREAKING** with its two ways out, the `propose` advice, `apply` in `status` with Compagnon 0.8 and what older versions do, and `unknown_config_value`.

## 5. Evaluation and checks

- [ ] 5.1 Run `compagnon-evals compare --step code.implement` and `--step plan.write` against the committed baseline (decision 0008). Quality stays within the baseline's range, no implementation case stops before its review, and the cost does not rise beyond the baseline's spread. Verified by the pasted `compare` output in the pull request. No saving is claimed (design, last decision).
- [x] 5.2 Run `compagnon validate apply-pause-per-group --strict`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. Verified by all four passing.
