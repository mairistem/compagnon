# Tasks

## 1. The roles disabled at a step

- [ ] 1.1 In `crates/compagnon-core/src/roles.rs`, add `disabled_at(roles, step)`: the roles that serve the step and whose activation is `never`, in workflow order; verified by unit tests `the_roles_set_to_never_are_disabled_at_their_step` (project `newcomer: never` → `newcomer` at `code.review`, not at `plan.challenge`) `a_role_turned_back_on_by_the_change_is_not_disabled` (project `never`, change `always`) and `an_inactive_expert_is_not_disabled`
- [ ] 1.2 Pass it through `ResolvedRoles` (`crates/compagnon-engine/src/roles.rs`) and `commands::roles` (`RolesOutcome.disabled`, empty without `--at`); add `disabled` (`id`, `name`, `whenOrigin`) to `RolesV1` and a line naming them to the human output (`render.rs`); verified by the new test `roles_list_the_roles_disabled_at_the_step` (scenario "The roles disabled at a step", JSON and human output, and nothing at a step the role does not serve), `roles_document_exposes_the_contract_fields` with `disabled`, the new `roles_without_at_have_no_disabled` (the rule "empty without `--at`"), and `roles_failure_keeps_the_shape` extended to assert `disabled` is empty (scenario "An unknown step")

## 2. The skills

- [ ] 2.1 In `assets/workflows/_review-record.md`: resume with `compagnon review --change "<name>"` as printed, and word steps a, g and h in the terms of that output — the findings it lists per role, its "Waiting for an answer" list (author, reviewer, human), its "Issues in the record", its low-confidence mark — instead of `findings[]`, `awaiting`, `issues[]` and `reported`; write `Disabled by configuration.` for each role under `disabled` of the step's `compagnon roles --at` call; check the record with `compagnon review --change "<name>"`; add the rule to read compagnon's output as printed, never through another program. In `_isolated-review.md`, take the ids already in the record from the same output; verified by the new test `the_review_record_takes_disabled_roles_from_the_step_and_reads_compagnon_as_printed` in `crates/compagnon-agents/src/workflows.rs` (scenario "The disabled roles come with the active ones") and by the existing test `propose_and_apply_describe_the_record_and_the_loop`, updated to expect `compagnon review --change "<name>"` without `--json` and the human output's terms instead of the JSON field names (scenario "The skills describe the record and the loop")
- [ ] 2.2 Refresh compagnon's own installed skills with the compagnon the change builds (`cargo run -q -p compagnon-cli -- update`) and check them; verified by `cargo run -q -p compagnon-cli -- doctor` reporting the skills up to date

## 3. The evaluation prompt

- [ ] 3.1 In `evals/src/runner.rs`, have the review prompt say to check the record as the skill says instead of naming `compagnon review --json`; verified by the unit test `the_review_prompt_names_the_skill_step_and_the_evaluation_mode` extended to assert the prompt no longer contains `--json` after `compagnon review`

## 4. Documentation

- [ ] 4.1 Document `disabled` in `docs/en/src/reference/json-output.md` and `docs/fr/src/reference/json-output.md` (the `compagnon roles` document and its example), the line naming the disabled roles in the `compagnon roles` section of both `reference/cli.md`, and, in both `guides/review-record.md`, that the skills resume from `compagnon review`'s printed output rather than its JSON; verified by `cargo test -p compagnon-cli` (the docs checks) and a read of the six pages

## 5. Checks

- [ ] 5.1 Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `cargo run -q -p compagnon-cli -- validate --strict`; verified by all four passing
