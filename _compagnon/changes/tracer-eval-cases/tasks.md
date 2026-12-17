# Tasks

## 1. The cases

- [ ] 1.1 Keep the four `tracer` cases at `code.review` (`tracer-code-missing-scenario`, `tracer-code-unplanned-flag`, `tracer-code-contradicted-decision`, `tracer-control-code-follows-plan`), their three categories in `evals/categories.yaml`, and `STEP_COVERAGE` with its unit test `coverage_names_a_tracer_without_code_review_cases` ("A tracer without code-review cases") in `evals/src/case.rs`, on top of `tracer-checks-code-against-plan` once merged. Verified by `cargo test -p compagnon-evals` passing every test but `every_case_has_a_baseline_observation`, which waits for task 2.1, and by the coverage test on the repository's suite ("The repository's suite meets the minimum")

## 2. The full evaluation

- [ ] 2.1 In the full evaluation run on `main`, paid with the repository's `ANTHROPIC_API_KEY` secret through the "Role evaluations" workflow (or `compagnon-evals run` with an API key), record the four cases with `--repeat 5` into `evals/baseline/`, then regenerate `reliability.md` with `compagnon-evals docs`. Verified by `every_case_has_a_baseline_observation` passing, each seeded case's expected finding matched in at least 4 of 5 runs and the control without an invented finding in at least 4 of 5, and the report pasted in the pull request; without the run, this task stays blocked and the change is not merged
