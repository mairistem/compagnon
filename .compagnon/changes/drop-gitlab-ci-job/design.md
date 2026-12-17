# Design: Stop printing a GitLab CI job from `compagnon init`

## Context

Three commands look at CI configuration, through the repository facts that
`compagnon-engine::integration::RepoFacts::probe` reads:

- `compagnon init` (`integration::plan_ci`): on GitHub it writes or
  refreshes `.github/workflows/compagnon.yml`; outside GitHub it currently
  branches on `is_gitlab` — set by a `.gitlab-ci.yml` file or a remote that
  `compagnon-core::detect::forge` recognizes as GitLab — and attaches a
  job (`render_gitlab_snippet`) to the skipped step, in the `snippet`
  field that `compagnon-cli::render::integration_line` prints. The snippet
  never reaches the JSON (`contract.rs` asserts it).
- `compagnon doctor`: the `ci` check passes when
  `RepoFacts::ci_files_running_validate` finds a file — a workflow or
  `.gitlab-ci.yml` — running `compagnon validate`; its fix has a GitLab
  branch ("add the job printed by `compagnon init` to .gitlab-ci.yml")
  that the `doctor` spec never described: the spec already says
  "otherwise add `compagnon validate --strict` to the pipeline".
- `compagnon migrate` (`migrate::unowned_ci`): lists, as
  `ci_pin_outdated` warnings, the CI files it does not rewrite that run
  Compagnon, `.gitlab-ci.yml` included.

`docs_checks.rs` forbids the word GitLab in every chapter except
`reference/cli.md` and `reference/json-output.md` (`GITLAB_EXCEPTIONS`).
Those two chapters name it in four places per edition: the `init` CI step,
the `migrate` warnings, the `doctor` `ci` row, and the human-only outputs
of `init`.

## Goals / Non-Goals

**Goals**

- Compagnon offers nothing specific to GitLab: no detection of the forge,
  no job, no GitLab-specific fix.
- A project that already pasted the job sees no regression: `doctor`
  still finds it, `migrate` still warns about its pinned version.
- No documentation chapter names GitLab, and the check enforces it
  without exception.

**Non-Goals**

- Supporting another CI service, or writing any CI file outside GitHub.
- Rewriting the `[Unreleased]` notes already generated in `CHANGELOG.md`
  from earlier archived changes, or the archived changes themselves: they
  are history, and `CHANGELOG.md` is not a chapter of the book.
- The `ops` role's trigger on `**/.gitlab-ci.yml` (`assets/roles/ops.md`):
  it suggests a reviewer when a user's diff touches a pipeline, offers
  nothing to paste, and stays.
- The test of git-source parsing that uses a `gitlab.example.com` URL
  (`config/inherit.rs`), and decision 0005's mention of self-hosted GitLab
  among git hosts: both are about any git host, not about CI.

## Decisions

### Decision: Keep recognizing a `.gitlab-ci.yml` that runs `compagnon validate`; drop everything else GitLab

`RepoFacts` keeps reading `.gitlab-ci.yml` (`gitlab_ci`) and
`ci_files_running_validate` keeps listing it, so `doctor` and `migrate`
behave as today for a project that pasted the job. `is_gitlab`, the GitLab
variant of `detect::forge::Forge`, `render_gitlab_snippet`, the `snippet`
field of `IntegrationStep` and its rendering are removed. `DoctorFacts`
loses `is_gitlab`; the `ci` fix outside GitHub becomes the one the spec
already states.

Reading a file the user wrote is not proposing a job: it is what lets
Compagnon tell the truth about the project. This follows decision 0001 —
`doctor`'s verdict stays a pure function of the facts, only with one fact
fewer.

**Alternatives considered**:

- Dropping the recognition too, so that the code names GitLab nowhere: a
  project that pasted the job would see `ci` turn `missing` with the fix
  "add `compagnon validate --strict` to your CI", which it already did, and
  `migrate` would stop warning about a pin that can break it after the
  move. Rejected: it breaks existing projects to tidy the code.
- Recognizing any CI file generically (scanning `*.yml` at the root):
  wider than the need, and a guess about files Compagnon does not know.
  Rejected.

### Decision: Outside GitHub, look for a running pipeline before giving the hint

`plan_ci`, in `Init` mode without GitHub, first looks at
`ci_files_running_validate`: when a file already runs
`compagnon validate`, the step is skipped with `path: null` and the reason
"<file> already runs compagnon validate"; otherwise it is skipped with
`path: null` and "no GitHub repository detected — add
`compagnon validate --strict` to your CI". Today the GitLab branch prints
the job even when the pipeline already runs it; once the job is gone, a
project that pasted it would otherwise be told to add what it has.

**Alternatives considered**:

- The bare hint in every case outside GitHub: simpler by one condition,
  but it tells a project with a working pipeline to add it. Rejected.
- `path: ".gitlab-ci.yml"` on the skipped step, as today: the path names
  the file the step would write, and Compagnon writes none outside GitHub.
  Rejected; the file is named in the reason.

### Decision: The documentation check loses its exception

`GITLAB_EXCEPTIONS` is removed, and `the_documentation_names_github_only`
scans every chapter of both editions. The two reference chapters describe
the behavior without naming a forge other than GitHub:

- `init`: "Outside GitHub, Compagnon writes no CI file: the summary names
  the pipeline that already runs `compagnon validate`, or reminds you to
  add `compagnon validate --strict` to your CI."
- `migrate`: "the CI configurations that run Compagnon and that it does
  not rewrite — a workflow edited by hand or taken over, or the pipeline
  of another CI service —".
- `doctor`'s `ci` row: "a GitHub workflow, or another CI file of the
  project, runs `compagnon validate`"; fix "`compagnon init` on GitHub,
  otherwise add `compagnon validate --strict` to your CI".
- `json-output.md`: "The `compagnon doctor` hint is human output only."

**Alternatives considered**:

- Keeping the exception for the `migrate` warning, which still names
  `.gitlab-ci.yml` on screen: the reference describes the warning, not
  every file it can name. Rejected.

### Decision: The release note is a `Removed` item, not breaking

The removed job was human output only, and the JSON contract
(`compagnon-cli::contract::v1`) keeps its fields, codes and exit codes:
`snippet` was never serialized and `reason` is free text. One value
changes: on a GitLab repository the skipped `ci` entry's `path` becomes
`null` instead of `".gitlab-ci.yml"`. `path` is documented as "relative to
the project, or `null`", already `null` for a project with no forge, and
no skill in `assets/` reads `integration`; the note says it for scripts. No skill
reads the job. A user who relied on it loses a hint, not a behavior of
their pipeline, so the item is `Removed` without `**BREAKING**`. It is
written so that a GitLab user knows their job keeps working.

**Alternatives considered**:

- `**BREAKING**`: it would tell every user to act, when none has to.
  Rejected.
- `Changed`: the job disappears without replacement; `Removed` says so.

## Risks / Trade-offs

- [A project on GitLab that has not pasted the job yet loses the
  ready-made job] → the hint still names the command to run in CI
  (`compagnon validate --strict`), and the installer is documented in
  `installation.md`.
- [A skill or script matched the old reason text "no GitHub or GitLab
  repository detected"] → `reason` is documented as free text; the skills
  read `step` and `action`. A search of `assets/` finds no match before
  implementation.
- [The doctor spec keeps naming `.gitlab-ci.yml` while the documentation
  must not] → the spec describes behavior for the maintainers, the
  documentation describes it for users; the docs check only scans the
  book, the READMEs and the home pages.

## Migration Plan

Nothing to migrate: no file is written differently. A project that pasted
the job keeps it, and `doctor` and `migrate` keep seeing it. Rolling back
is reverting the commit.

## Evaluation

Decision 0008 applies to a change of what the agents read or do. This
change touches no skill, workflow or role, and leaves the JSON of `init`
and `doctor` identical except, for a project outside GitHub, the
`reason` and `fix` text and the `path` of `init`'s skipped `ci` entry — a case none of the evaluation cases covers.
The cases whose fixtures copy the `doctor` spec
(`archive-validation-failed`, `implement-forward-compatible-config`,
`sync-merges`, `sync-validation-failed`, `update-proposal-ripple`,
`update-specs-ripple-tasks`) keep their frozen copy: they test merging and
updating, not `doctor`. No paid evaluation run is planned; if the reviewer
of the pull request wants one, it needs the person's explicit agreement.
