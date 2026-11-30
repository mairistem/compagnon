# Design: The planning root becomes the hidden `.compagnon/` folder

## Context

- The planning root is one constant, `layout::PLANNING_DIR = "_compagnon"`
  (`crates/compagnon-core/src/layout.rs`), but its name also appears as a
  literal in about forty source files (mostly tests and doc comments), in
  `assets/` (skills, schema instructions, templates), in the managed
  sections Compagnon writes (`CLAUDE.md`, the pull request template, the
  CI workflow's comment), in 64 documentation files and in 314 lines of
  this repository's main specs.
- The move from codev built everything a second move needs:
  `root::discover` refuses a former root with `legacy_root`; the sources
  loader refuses a former source with `legacy_source`; `compagnon migrate`
  (`compagnon-core::migrate::plan`, pure, and `compagnon-engine::migrate`,
  its shell) moves the root and refreshes skills and managed sections from
  what is still present; `compagnon changelog` reads `_codev/` at old
  refs. Its design (`changes/archive/2026-11-25-rename-to-tandem/design.md`)
  is the precedent this one follows.
- Decision 0014 named the root `_compagnon/` and kept 0003's rationale:
  "one visible folder, `_`-prefixed". 0003 itself is superseded.

## Goals / Non-Goals

**Goals**: every command works on `.compagnon/`; a project on `_compagnon/`
or `_codev/` reaches `.compagnon/` with one `compagnon migrate`; nothing
reads a former root silently; Claude still finds the specs, which an
evaluation proves.

**Non-Goals**: no change to what the folder holds or to its inner layout;
no change to the skills' names or prefix (a separate exploration); no
automatic migration on the first command (refused for codev, for the same
reason); no `.gitignore` written by Compagnon.

## Decisions

### Decision: A new decision supersedes 0014 on the folder's name

Task 1 records `compagnon decision new "The planning root is .compagnon/,
hidden"`, accepted, superseding 0014 on the planning root's name only (the
product, the binary, the lock, the key and the skills keep their names).
Its context states what changed since 0003: Claude Code's Grep and Glob
tools list files under hidden directories, so the deciding argument is
gone; what remains, the folder hidden from `ls` and from `rg` without
`--hidden`, is answered by the documentation and the doctor check below.
0014's body is not rewritten: it is the record of the choice made then.

**Alternatives considered**: keeping `_compagnon/` (the owner asked for a
dot folder); `compagnon/` without a prefix (blends with code folders,
0003's second argument still holds).

### Decision: Former roots are a list, refused the same way

`layout.rs` gets `PLANNING_DIR = ".compagnon"` and
`FORMER_PLANNING_DIRS: [&str; 2] = ["_compagnon", legacy::PLANNING_DIR]`,
the order in which they are tested. `root::discover` keeps its rule: at
each ancestor, `.compagnon/` first; otherwise the first former root found
returns `EngineError::LegacyRoot { dir, former }`, whose message names the
folder found. The JSON code stays `legacy_root` (the contract is unchanged:
a consumer already handles it). `init` refuses on any former root. The
sources loader applies the same list and fails with `legacy_source`; its
message drops "codev" for the folder found. `_compagnon` is not a former
*name* of the product, so it lives in `layout.rs`, not in `legacy.rs`,
whose rule (the only place the former name appears) stays true.

**Alternatives considered**: reading `_compagnon/` with a warning during a
transition period — two layouts in every command, and contrary to the rule
kept from the codev move: nothing happens on a former layout unasked.

### Decision: `compagnon migrate` gains one move and one staleness test

`Facts` replaces `former_root: bool` with `former_root: Option<&'static
str>` (the folder found, from `FORMER_PLANNING_DIRS`), and `plan` moves it
to `.compagnon/`. The codev-only operations (lock, key, markers, `codev-*`
skills, `codev.yml`) stay conditional on what is present, so a codev
project crosses both moves in one run. Since the skills, the managed
sections and the CI workflow name the folder, the refresh that follows
the move (the code of `compagnon update`) rewrites them; the "already
migrated" test adds one fact: a generated skill, managed section or
workflow whose text still names a former root. Two roots among the three
fail with `migration_conflict`, naming them. The version check reads
`compagnon_version`, or `codev_version` in a codev project.

**Alternatives considered**: a separate `compagnon migrate --hidden-root`
— a second command for the same act; moving the folder with `git mv` —
Compagnon does not run git for writes, and a plain rename keeps the files,
which git records as a move.

### Decision: `compagnon changelog` reads the former archives in order

At a ref whose tree has no `.compagnon/changes/archive/`, `ls_tree` tries
`_compagnon/changes/archive/`, then `_codev/changes/archive/`. This is
history read from git, as in the codev move.

### Decision: `compagnon doctor` checks that git keeps the folder

A dot folder is ignored by a `.*` pattern, common in `.gitignore` files.
The new first check, `planning_root`, runs
`git check-ignore -v --no-index .compagnon/config.yaml` (read-only, local,
as the `changelog` check's queries): ignored → `missing`,
`planning_root_ignored`, the fix naming `!.compagnon/` and the pattern git
reports. Outside a git repository it passes.

**Alternatives considered**: writing `!.compagnon/` into `.gitignore` —
Compagnon does not edit files it does not own.

### Decision: The repository moves by dogfooding, then a sweep

As for codev: implement the code under the current layout (tests green),
build, run `compagnon migrate` on this repository (this change's folder
moves to `.compagnon/changes/hidden-planning-root/`), then sweep the
remaining text files for `_compagnon/` → `.compagnon/`: main specs,
decisions but 0014 (re-sealed with `compagnon decision seal <id> --force`
for the path alone, the new decision saying so), archives, `docs/`, READMEs, the
home pages' generator, `assets/`, `.github/`, tests. The prose of the
archived changes that describe `_compagnon/` as the current layout is swept
too, like the codev archives were. Left alone, on purpose: this change's
folder (it describes the former folder), `CHANGELOG.md` (past release
notes are history), decision 0014's body and the new decision's context.
Then `rg -F _compagnon` must list only: `layout.rs`'s former roots; the
tests and fixtures that build a former layout (root, init, doctor,
sources, migrate, changelog, `docs_checks.rs` and the evaluation runner's
migration of pre-move cases); the `compagnon migrate` section of the
command-line reference; `CHANGELOG.md`; decision 0014 and the new
decision; this change's folder.

The main specs are converted by the sweep, not by `MODIFIED` deltas (as
the codev move did, for the same reason: 314 lines across 20 specs). The
deltas keep the headings they modify verbatim, and their texts already
name `.compagnon/`.

### Decision: The documentation checks name the folder

`docs_checks.rs` gains `lines_naming(text, "_compagnon")` over every
chapter but the `### compagnon migrate` section of `reference/cli.md`,
the READMEs and the home pages, and a check that Installation's beginner
text names `.compagnon/`, Cmd + Shift + ., "Hidden items" and `ls -a`. `reference/cli.md`
gets back a `### compagnon migrate` section describing the move from
`_compagnon/` (no codev), checked by a test.

### Decision: An evaluation case proves the search, and 0008's comparison runs

Every skill text changes (it names the folder), so 0008 requires
`compagnon-evals compare` for each step; and the owner asked for proof
that Claude finds specs in the hidden folder. A new planning case, built
on a past state of this repository after the move, asks for a change in
plain words that modifies one existing requirement, the request naming no
path. A plan that modifies it proves the search found it; a duplicate
fails. Both runs are paid: they wait for the owner's agreement, task 5.2.
The fixtures' planning root follows the runner: a case built from a ref
before the move runs `compagnon migrate` on its directory, as for codev.

**Alternatives considered**: a unit test — cannot exercise Claude Code's
search; trusting the manual check alone — the decision would rest on one
observation.

## Risks / Trade-offs

- [People do not see `.compagnon/` in a file browser] → Installation says
  how to show hidden files; GitHub shows it in the browser, where plans
  are reviewed.
- [A `.*` pattern in `.gitignore` keeps the plans out of git] → the
  `planning_root` check of `compagnon doctor`, which `compagnon status`
  already hints at when something is missing.
- [Projects and CI jobs pinned to 0.7 keep `_compagnon/`] → the CI
  workflow is pinned to the version that wrote it; `compagnon migrate`
  rewrites it with the new pin. A project only moves when someone runs
  migrate: until then, 0.8 refuses it with the fix.
- [Shared sources lag behind] → `legacy_source` names both fixes; a git
  source pinned before its migration is fixed by `compagnon sources update`.
- [Claude finds the specs less often] → the evaluation case; the skills
  already name the folder and call the CLI, which never searches.
- [Large diff] → the sweep is mechanical and comes last, after the code
  and its tests are green on the old layout.

## Migration Plan

Released as 0.8.0, its release note marked BREAKING with the one command
to run. Rollback for a user: `compagnon self-update --version 0.7.0`, then
rename `.compagnon/` back to `_compagnon/` (`compagnon update` with 0.7
rewrites the skills and sections). Rollback for the repository: revert
the merge.
