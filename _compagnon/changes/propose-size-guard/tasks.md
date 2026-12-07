# Tasks

<!-- Definition of done for every task: cargo fmt --all --check,
     cargo clippy --workspace --all-targets -- -D warnings and
     cargo test --workspace pass. Build this change after
     apply-pause-per-group is archived: it reuses `unknown_config_value`. -->

## 1. The size of a change and its limits

- [x] 1.1 In `compagnon-core`, add a pure module `size` that counts the scenario headings of delta specs (through `parser::delta`), and the group headings (`## N. …`) and task lines (`- [ ]`, `- [x]`) of a `tasks.md`, outside fenced code; and that compares a measure with limits (`over`, in the order `scenarios`, `groups`). Verified by unit tests in its `mod tests`, which serve the configuration scenarios "Default limits", "The project sets one limit" and "A change without specs or tasks yet": `scenarios_are_counted_across_delta_specs`, `groups_and_tasks_are_counted_outside_code_fences`, `a_missing_file_counts_zero`, `over_lists_the_sizes_above_their_limit_in_order`.
- [x] 1.2 In `crates/compagnon-engine/src/config.rs`, add `propose` to the known top-level keys with `split_above` (`scenarios`, `groups`, `files`), defaults 60, 10 and 40. Report an unknown key as `unknown_config_key` (`propose.<key>`, `propose.split_above.<key>`), and a limit that is not a whole number of at least 1, or a non-mapping `propose` or `split_above`, as `unknown_config_value` with the default applied. Do not read `propose` from an inherited source. Verified by unit tests with the in-memory `FileSystem`: "Default limits" → `size_limits_default_to_60_10_40`; "The project sets one limit" → `a_project_limit_is_read_and_others_keep_their_default`; "A limit that is not a whole number" → `a_limit_that_is_not_a_whole_number_warns_and_falls_back` and `a_zero_limit_warns_and_falls_back`; "A `propose` that is not a mapping" → `a_non_mapping_propose_warns_and_falls_back`; "An unknown key under `propose`" → `an_unknown_propose_key_warns`; "An inherited source's limits are not read" → `an_inherited_source_propose_is_not_read`; and by `validate_strict_fails_on_an_invalid_size_limit` in `crates/compagnon-engine/src/validate/mod.rs` tests (warning at the key's line), and "`compagnon doctor` reports an invalid limit" → `an_invalid_size_limit_is_a_doctor_warning` in `crates/compagnon-core/src/doctor.rs` tests.

## 2. `size` in `compagnon status --json`

- [x] 2.1 Add an additive `size: { limits, measured, over }` object to `StatusV1` in `crates/compagnon-cli/src/contract.rs`, present only with `--change`, built from the engine's configuration and the change's files read through the `FileSystem` port. Verified in `crates/compagnon-cli/src/commands.rs` tests: "Default limits" → `status_json_carries_the_default_size_limits_and_the_measure`; "The project sets one limit" → `status_json_lists_a_size_over_the_project_limit`; "A change without specs or tasks yet" → `status_json_measures_zero_before_specs_and_tasks`; "A limit that is not a whole number" → `status_json_reports_an_invalid_size_limit`; "A `propose` that is not a mapping" → `status_json_reports_a_non_mapping_propose`; "An inherited source's limits are not read" → `status_json_ignores_an_inherited_size_limit`; and `status_json_without_a_change_has_no_size`.

## 3. The size check in the `propose` skill

- [ ] 3.1 In `assets/workflows/propose.md`, after the proposal is written and before the specs, add the size check: estimate scenarios, groups and files from the proposal and the investigation; compare with `size.limits` from `compagnon status`; above a limit, stop, give the estimates against the limits, propose a split (names, scope, estimated size, order) and end on the plain request to split as proposed, naming the choice to keep it whole before that line. On a split, narrow the proposal to the first part and list the others under Impact, creating no other change; when kept whole, go on and say so in the summary. In a run without a user, never stop: report the size in the summary. Verified by tests on the rendered body in `crates/compagnon-agents/src/workflows.rs`: "A change within its limits" → `propose_goes_on_without_a_size_item_when_within_the_limits`; "A change estimated too large" → `propose_estimates_the_size_after_the_proposal_and_before_the_specs` and `propose_offers_a_split_with_a_plain_request_on_the_last_line`; "Only the files exceed their limit" → `propose_stops_when_any_one_estimate_exceeds_its_limit`; "The user splits the change" → `propose_split_narrows_the_proposal_and_creates_no_other_change`; "The user keeps the change whole" → `propose_kept_whole_is_said_in_the_summary_and_not_under_to_decide`; "A run without a user does not stop on size" → `propose_does_not_stop_on_size_in_a_run_without_a_user`; "The rendered skill carries the size check" → all of them.

  These assertions check the skill's text. An automated test of the agent actually stopping is not possible: the evaluation suite runs each case without a user, which by design never stops on size. Task 5.1 checks that this path is unchanged.
- [ ] 3.2 In the same file, once `tasks.md` is written, read `size.measured` and `size.over`: a measure over its limit that the user did not keep whole goes under **To decide** with the split the skill would suggest. Verified by "The measure exceeds a limit the estimate did not" → `propose_reports_a_measured_size_over_its_limit_under_to_decide` in `workflows.rs` tests, and by `propose_closes_on_the_request_to_build` still passing.
- [ ] 3.3 Re-render the installed skills of this repository (`compagnon update`), and check that `.claude/skills/compagnon-propose/SKILL.md` carries the size check. Verified by `compagnon doctor` reporting no stale skill.

## 4. Documentation

- [ ] 4.1 In `docs/en` and `docs/fr` (same chapters, French in vouvoiement, French lexicon):
  - `reference/configuration.md`: the `propose.split_above` key, its defaults and why, and the paragraph saying that Compagnon 0.7 and earlier do not know it (0.6 and 0.7 warn and fail `validate --strict`, 0.5 and earlier reject the file), so raise `compagnon_version` to `">=0.8"` first; a row in the unknown keys table;
  - `reference/json-output.md`: the `size` object of `status`;
  - `skills.md` and `workflow.md`: the size check of `/compagnon-propose` and the split.

  Verified by the docs checks (`cargo test -p compagnon-cli docs_checks`) and `compagnon docs --print --lang fr` showing the new sections.
- [ ] 4.2 Check that the proposal's release note reaches the changelog. Verified by `compagnon changelog --format json`, once the change is archived in a throwaway worktree, listing its two items, the first marked **BREAKING** with its two ways out.

## 5. Evaluation and checks

- [ ] 5.1 Run `compagnon-evals compare --step plan.write` against the committed baseline (decision 0008): quality stays within the baseline's range, and no case stops before its plan. Verified by the pasted `compare` output in the pull request.
- [ ] 5.2 Run `compagnon validate propose-size-guard --strict`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. Verified by all four passing.
