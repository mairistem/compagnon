# Tasks

## 1. `compagnon init` no longer offers a GitLab job

- [x] 1.1 In `crates/compagnon-engine/src/integration.rs`, remove `RepoFacts::is_gitlab`, `render_gitlab_snippet` and the `snippet` field of `IntegrationStep`; keep `gitlab_ci` and its use in `ci_files_running_validate`. In `plan_ci`, `Init` mode without GitHub: skip naming the first file of `ci_files_running_validate` ("<file> already runs compagnon validate", `path: None`) when there is one, otherwise skip with "no GitHub repository detected — add `compagnon validate --strict` to your CI". Replace `gitlab_project_gets_a_snippet_and_no_write` with `a_gitlab_project_gets_the_generic_hint_and_no_write` (a `.gitlab-ci.yml` not running validate and a `gitlab.com` remote in `.git/config`: no write, skipped, `path` is `None`, reason holds the hint) and add `a_pipeline_outside_github_already_running_validate_is_named` (skipped, `path` is `None`, reason names `.gitlab-ci.yml`, no write); verified by `cargo test -p compagnon-engine integration`
- [x] 1.2 In `crates/compagnon-core/src/detect/forge.rs`, remove the `GitLab` variant and its host matching; adapt `github_and_gitlab_remotes_are_recognized` into a test that a `gitlab.com` remote yields `None`; verified by `cargo test -p compagnon-core forge`
- [x] 1.3 In `crates/compagnon-cli/src/render.rs`, remove the snippet printing from `integration_line` and its doc comment, and adapt the render test around line 1790 to a skipped CI line with no snippet; in `crates/compagnon-cli/src/contract.rs`, drop the `snippet` field from the test fixture at line 2842 while keeping the assertion that the JSON entry has only `step`, `action`, `path` and `reason`; verified by `cargo test -p compagnon-cli render` and `cargo test -p compagnon-cli contract`

## 2. `compagnon doctor` gives the generic fix outside GitHub

- [x] 2.1 In `crates/compagnon-core/src/doctor.rs`, remove `DoctorFacts::is_gitlab` and the GitLab branch of the `ci` fix; replace `ci_fix_depends_on_the_forge` with `ci_fix_outside_github_is_generic` (no GitHub, no CI file: `missing`, `ci_validate_missing`, fix "add `compagnon validate --strict` to your CI pipeline", not naming `compagnon init`) and add `a_pipeline_outside_github_satisfies_ci` (`ci_validating_files: [".gitlab-ci.yml"]`, no GitHub: `ok`, message names `.gitlab-ci.yml`); remove `is_gitlab` from `crates/compagnon-cli/src/commands.rs` (line 2323); verified by `cargo test -p compagnon-core doctor`
- [x] 2.2 Add the command-level test `doctor_gives_the_generic_ci_fix_on_a_gitlab_remote` in `crates/compagnon-cli/src/commands.rs`, next to `doctor_does_not_ask_git_for_a_diff`, on a project whose `.git/config` holds a `gitlab.com` remote and no CI file: `ci` is `missing` with the generic fix; verified by `cargo test -p compagnon-cli doctor_gives_the_generic_ci_fix_on_a_gitlab_remote`

## 3. `compagnon migrate` keeps warning about a pasted job

- [x] 3.1 Confirm `migrate::unowned_ci` still lists `.gitlab-ci.yml` after group 1 (no code change expected); verified by the existing `a_pipeline_migrate_does_not_own_is_reported` passing with `cargo test -p compagnon-cli migrate`

## 4. The documentation names GitLab nowhere

- [x] 4.1 Rewrite, in `docs/en/src/reference/cli.md` and `docs/fr/src/reference/cli.md`, the `init` CI paragraph, the `migrate` `ci_pin_outdated` bullet and the `doctor` `ci` row as the design's "The documentation check loses its exception" decision words them, in both editions (the French one in French words); in both `reference/json-output.md`, reduce the last sentence to "The `compagnon doctor` hint is human output only."; verified by `grep -rni gitlab docs/` returning nothing
- [x] 4.2 In `crates/compagnon-cli/src/docs_checks.rs`, remove `GITLAB_EXCEPTIONS` and its use in `the_documentation_names_github_only`, update the comment of `lines_naming`, and add `a_reference_chapter_naming_gitlab_is_caught` (a CLI-reference excerpt listing "a `.gitlab-ci.yml`" makes `lines_naming` report that line); verified by `cargo test -p compagnon-cli gitlab` (both `..._naming_gitlab_is_caught` tests) and `cargo test -p compagnon-cli the_documentation_names_github_only`

## 5. Verification

- [x] 5.1 Search `assets/` and `crates/` for the former reason "no GitHub or GitLab repository detected" and for `is_gitlab`, `render_gitlab_snippet` and `snippet`; verified by no remaining match
- [x] 5.2 Run the full suite and the lints; verified by `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` passing
- [x] 5.3 Run `compagnon validate --strict`; verified by no error and no warning (the `[Unreleased]` notes gain this change's `Removed` item when it is archived, not before)
