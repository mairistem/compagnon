# Proposal: Stop printing a GitLab CI job from `compagnon init`

## Why

`compagnon init` still prints a job to paste into `.gitlab-ci.yml` on a
GitLab repository, so the command-line and JSON-output reference chapters
are the only pages of the documentation still allowed to name GitLab. The
rest of the documentation now speaks of GitHub only; dropping the job lets
the whole documentation, reference included, follow.

## What Changes

- `compagnon init` no longer detects GitLab and no longer prints a CI job
  to paste. On a repository without GitHub, the CI step is skipped with the
  same hint whatever the forge: add `compagnon validate --strict` to your
  CI. When a CI file of the project already runs `compagnon validate`, the
  step is skipped naming that file instead, on GitHub or not.
- `compagnon doctor` no longer gives a GitLab-specific fix for the `ci`
  check: outside GitHub, the fix is to add `compagnon validate --strict` to
  the CI pipeline. A `.gitlab-ci.yml` that already runs
  `compagnon validate` still satisfies the check, so a project that pasted
  the job sees no change.
- `compagnon migrate` keeps listing, as `ci_pin_outdated` warnings, every
  CI configuration it does not rewrite that runs Compagnon, a
  `.gitlab-ci.yml` included: the file belongs to the user and still pins a
  version.
- The documentation names GitLab nowhere: the exception that allowed the
  command-line and JSON-output reference chapters to name it is removed,
  and those chapters describe the CI step, the `ci` check and the
  migration warnings without naming a forge other than GitHub.

## Capabilities

### New Capabilities

### Modified Capabilities

- `init`
- `doctor`
- `docs`

### Removed Capabilities

## Impact

- `crates/compagnon-engine/src/integration.rs`: the GitLab detection, the
  job printed to the user and the `snippet` field of an integration step
  disappear; recognizing a `.gitlab-ci.yml` that runs `compagnon validate`
  stays, for `doctor` and `migrate`.
- `crates/compagnon-core/src/detect/forge.rs`: the GitLab forge is no
  longer recognized from the git remote.
- `crates/compagnon-core/src/doctor.rs`, `crates/compagnon-cli/src/commands.rs`:
  the `ci` check loses its GitLab branch.
- `crates/compagnon-cli/src/render.rs`: the snippet printed after the CI
  line disappears.
- `crates/compagnon-cli/src/docs_checks.rs`: the GitLab exception for the
  two reference chapters is removed.
- The JSON output keeps its shape: the snippet was human output only and
  `reason` is free text. One value changes: on a repository with a
  `.gitlab-ci.yml` or a GitLab remote, the skipped `ci` entry of
  `compagnon init --json` has `"path": null` where it had
  `".gitlab-ci.yml"`; `path` is already documented as possibly `null`.
- `compagnon migrate` (`crates/compagnon-engine/src/migrate.rs`) and its
  `migration` spec are unchanged.
- Documentation, both editions: `reference/cli.md` (init, migrate,
  doctor's `ci` row) and `reference/json-output.md` (the human-only
  outputs of `init`).
- Evaluation cases: none reads the output of `init` on a GitLab repository;
  the cases whose fixtures copy the `doctor` spec keep their frozen copy.

## Domains

- [ ] security
- [ ] personal-data
- [ ] user-interface
- [ ] performance
- [ ] operations — no CI file of the user is written or read differently; only a printed hint goes away
- [x] migration

## Release note

- Removed: `compagnon init` no longer prints a job to paste into `.gitlab-ci.yml`; outside GitHub it names the pipeline that already runs `compagnon validate`, or reminds you to add `compagnon validate --strict` to your CI. A job you already pasted keeps working, `compagnon doctor` still recognizes it, and `compagnon migrate` still lists it when its pinned version must be raised. A script reading `compagnon init --json` now gets `null` as the `path` of that skipped CI step.
