# Design: Choose the review mode role by role

## Context

The review mode is read in `compagnon-engine/src/config.rs`
(`read_review_mode`) for the project and the change, and served by
`compagnon roles` as one `review` object per step (`mode`, `origin`,
`material`). A role's settings are `RoleSetting` in
`compagnon-core/src/roles.rs` (`when`, `done_when`, `model`), with
`ROLE_SETTING_KEYS` listing the keys a role knows; an unknown key is an
`unknown_config_key` warning (decision 0013). `model` already follows the
path this change takes: a project setting, no built-in default, a
`role_model_unused` warning, two JSON fields.

The skills' permission to start sub-agents is rendered by
`compagnon-agents/src/claude.rs` from `RenderCtx` (decision 0007), today
from the project's mode alone. The record's parser
(`compagnon-core/src/review/parse.rs`) reads `Mode:` as the current
step's line wherever it stands: a `Mode:` line under a role would be read
by every existing Compagnon as a second line for the step, an error.

## Goals / Non-Goals

**Goals**: a project chooses each reviewing role's mode; a step may mix
both; the record says which role ran how; nothing changes for a project
that sets no role's mode.

**Non-Goals**: no built-in role's mode; no per-role mode in a change's
`change.yaml` (its `review.mode` stays all-or-nothing); no change to how
the isolated brief, the retry or the meeting work.

## Decisions

### Decision: `review` beside `model` under each role

The key is `review: inline | isolated` in a role's mapping, resolved
change → role → project → `inline`. The change wins because its
`review.mode` is an explicit choice for that one change, often to save a
small change the cost of isolation; letting a role's setting override it
would make that choice unreliable.

**Alternatives considered**: `mode:` as the key — shorter, but it reads as
the role's activation next to `when:`. A role's setting winning over the
change's: a change could not ask for an all-inline review any more. A
per-role mode in `change.yaml`: no need was shown, and it adds a second
place to look.

### Decision: Two additive JSON fields per role

`compagnon roles --json` gives each role `reviewMode` and
`reviewModeOrigin`; the step's `review` object keeps its meaning (the
step's mode, its material). Installed skills of an older release keep
reading `review.mode` and stay correct for a project that sets no role's
mode.

**Alternatives considered**: replacing the step's `review.mode`: it would
break the installed skills' contract.

### Decision: A `Reviewed:` line, not a second `Mode:` line

The step's `Mode:` line keeps the step's mode; a role whose mode differs
carries `Reviewed: inline.` or `Reviewed: isolated.`. Every existing
Compagnon skips a line of a role's section it does not know, so an older
release reads such a record without error.

**Alternatives considered**: `Mode:` under the role — older releases
report it as a second `Mode:` for the step. A step value `Mode: mixed.`:
older releases reject the value, and it would not say which role ran
how.

### Decision: The sub-agent tool is granted from the configuration

The rendering grants `Agent` when the project's mode is `isolated` or any
reviewing role sets `review: isolated` in `_compagnon/config.yaml`, as
it does when the `developer` has a model (decision 0007: the binary only
renders the permission). A change that turns isolation on through its
`change.yaml` in an inline project gets no permission, as today: the
procedure falls back inline, recorded.

**Alternatives considered**: always granting `Agent` — it widens every
project's permissions for a mode most do not use.

### Decision: Measured as decision 0008 requires

The skills' review procedure changes, so the review steps are evaluated:
`compagnon-evals run --step review --repeat 3` in the default inline mode,
compared with `compare --quality-only` to the baseline, shows the text
change does not lower any role's quality; one mixed run, through
`--fixture-config` setting `roles: { newcomer: { review: isolated } }`,
shows a mixed step records both modes and keeps the newcomer's scores.
The user is asked before anything is spent.

This change adds a setting; it does not itself aim at consumption, so
decision 0008's cost clause does not judge it, as decision 0011 shipped
the model setting before any saving. The mixed session of task 3.3
reports its cost, as a first figure for the teams that will use the
setting.

**Alternatives considered**: no evaluation — decision 0008 makes it a
condition of merging a change to the skills.

Decision 0010 is followed: it names the review mode per role as where
savings are sought. Decisions 0011 and 0012 set the pattern: no built-in
default, the project chooses.

## Risks / Trade-offs

- [An older Compagnon warns about `review` under a role, and
  `compagnon validate --strict` fails in CI] → the release note says to
  raise `compagnon_version` before using the key, as for `model`.
- [Installed skills not refreshed ignore `reviewMode`] → they keep the
  step's mode, which is the project's: correct, only less fine-grained;
  `compagnon doctor` reports them outdated and the note says to run
  `compagnon update`.
- [An inline role in a mixed step reads what isolated roles returned and
  loses its independence] → the procedure has the skill review its inline
  roles before reading the sub-agents' answers.

## Migration Plan

Additive: nothing changes until a project sets `review` under a role.
Before setting it, a project raises `compagnon_version` to this release
and the CI workflow's `COMPAGNON_VERSION=` pin, as the release note says,
so that no older Compagnon warns about the key in `compagnon validate
--strict`. To
roll back, remove the keys; records with `Reviewed:` lines stay readable
by any release.
