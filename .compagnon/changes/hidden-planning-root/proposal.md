# Proposal: The planning root becomes the hidden `.compagnon/` folder

## Why

The owner wants the planning root to be a dot folder, beside `.claude/` and
`.github/`, so that a project's root lists its code first. Decision 0003
rejected `.codev/` for one deciding reason, kept by 0014: search tools
ignore hidden directories, so Claude would not find the specs. That reason
no longer holds for Claude Code: its Grep and Glob tools list files under
hidden directories (checked: both find `.claude/skills/compagnon-apply/SKILL.md`).
The move is cheaper now, with one migration already built
(`compagnon migrate`), than after more projects adopt the visible name.

## What Changes

- **BREAKING** The planning root is `.compagnon/` instead of `_compagnon/`.
  A new decision supersedes 0014 on the folder's name; the single constant
  `PLANNING_DIR` changes.
- **BREAKING** A project still holding `_compagnon/` and no `.compagnon/`
  is refused by every command that needs a project, with the existing code
  `legacy_root`, naming `compagnon migrate`, exactly as a codev project is.
  Nothing reads or writes the former folder silently.
- `compagnon migrate` converts `_compagnon/` to `.compagnon/`, and a codev
  project straight to `.compagnon/`, in one run: it moves the folder, then
  refreshes the skills, the managed section of `CLAUDE.md` and the
  managed section of the pull request template, whose texts name the
  folder, and the generated CI workflow, whose pinned version must be
  one that knows `.compagnon/`. A directory holding two planning roots fails
  with `migration_conflict`.
- An inherited source still holding `_compagnon/` and no `.compagnon/` is
  refused with `legacy_source`, naming its fix; it is never modified.
- `compagnon changelog` reads, at a ref whose tree holds no `.compagnon/`,
  `_compagnon/changes/archive/`, then `_codev/changes/archive/`, so that a
  change archived before the move is never listed again.
- `compagnon doctor` gains a check, `planning_root`: it is `missing` when
  git ignores `.compagnon/` (a `.*` pattern in `.gitignore` would silently
  keep the plans out of the repository).
- The documentation, the READMEs, the home pages, the skills, the schema's
  instructions and templates, `CLAUDE.md` and this repository's own files
  name `.compagnon/`; Installation tells readers who do not see the folder
  how to show hidden files.
- An evaluation case guards that Claude still finds and modifies a spec
  in the hidden folder, and every skill text change is compared with its baseline,
  as decision 0008 requires.

## Capabilities

### New Capabilities

### Modified Capabilities

- `migration`
- `changelog`
- `doctor`
- `docs`
- `planning-evaluation`

### Removed Capabilities

## Impact

- `crates/compagnon-core/src/layout.rs` (`PLANNING_DIR`), a new
  `former_roots` list beside `legacy.rs`; `crates/compagnon-engine/src/root.rs`,
  `migrate.rs`, `sources/`, `changelog.rs`, `integration.rs`;
  `crates/compagnon-core/src/migrate.rs`, `doctor.rs`; every literal
  `"_compagnon"` in the code and the tests.
- `assets/` (skills, schema instructions and templates), `CLAUDE.md`,
  `.github/` (PR and issue templates, CI comment), `docs/en`, `docs/fr`,
  `README.md`, `README.fr.md`, the home pages and their generator.
- This repository's planning tree, moved by `compagnon migrate` itself; the
  main specs, decisions and archives swept from `_compagnon/` to
  `.compagnon/` (only their paths: the decisions re-sealed for that alone).
- `evals/`: the fixtures' planning root, one new planning case, and a paid
  comparison of every step, run only with the owner's agreement.
- Version 0.8.0.

## Domains

<!-- No code diff yet (only this plan): domains ticked by judgement. -->

- [ ] security — no input, secret or dependency changes; the folder keeps its content
- [ ] personal-data — no personal data handled
- [x] user-interface
- [ ] performance — one more name tested per ancestor during discovery
- [x] operations
- [x] migration

## Release note

- Changed: **BREAKING** The planning folder is now `.compagnon/`, hidden like `.claude/` and `.github/`. Run `compagnon migrate` once in each project: it moves `_compagnon/` and refreshes the skills, `CLAUDE.md`, the pull request template and the CI workflow. Until then, commands refuse the project and name the fix.
- Changed: **BREAKING** Everyone working on a project must update to this version before pulling its move to `.compagnon/`: an older version does not find the folder. CI jobs that install a pinned Compagnon and that `compagnon migrate` does not manage (a pasted GitLab job, a workflow edited by hand) must be raised too; `compagnon migrate` lists them. It refuses to move the folder while `.gitignore` would ignore `.compagnon/`.
- Changed: **BREAKING** An inherited source still on `_compagnon/` is refused until its maintainers run `compagnon migrate` in it, or, for a git source pinned before its migration, until you run `compagnon sources update`. Maintainers of a shared source migrate it once its consumers run this version, or keep a pre-move ref for them until then.
- Added: `compagnon doctor` reports the plans as missing when git ignores `.compagnon/` (a `.*` pattern in `.gitignore`), so that they never stay out of the repository by accident.
