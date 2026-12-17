# Design: Propose offers to split a change that is too large

## Context

`/compagnon-propose` (rendered from `assets/workflows/propose.md`) writes
the proposal, then the specs, the design and the tasks, in one pass
(steps 4 and 5), then traces and challenges the plan (steps 6 and 7).
Nothing looks at the plan's size. The proposal is the cheapest artifact;
the specs and the tasks are the expensive ones, and they set the cost of
the implementation.

The binary already parses delta specs (`compagnon-core::parser::delta`,
used by validation and merge). Nothing in it reads `tasks.md`: the
`apply` skill parses it itself. A schema (`schema.yaml`, built in or
under `_compagnon/schemas/<name>/`) declares the artifacts of a change and
is recorded in its `change.yaml`; a project schema of the same name
replaces the built-in one.

Decision 0001 keeps the binary free of orchestration and 0007 puts the
orchestration in the skill text: the binary serves data and checks.

## Goals / Non-Goals

**Goals**

- Stop before the expensive artifacts when the change is likely too
  large, and offer a concrete split the user can accept in one request.
- A measured size once the plan exists, so that an estimate that was
  wrong is still caught before implementation.
- Limits the project can set, with defaults above Compagnon's own
  changes and well below the 150-scenario plan that motivates the change.
- Limits that a schema declares, so that the coming `small`, `medium` and
  `large` schemas each say what size of change they accept.

**Non-Goals**

- Creating the later changes of a split: the skill lists them; the user
  plans each one when ready.
- Blocking anything: `validate` and `archive` do not check the size. A
  change kept whole is the user's choice.
- Measuring the files touched: they are known only once the code exists.
  `files` is an estimate at planning time.
- Choosing a schema by size: that belongs to the change that brings the
  `small`, `medium` and `large` schemas. This change only gives each
  schema the means to declare its limits.
- Checking size in `/compagnon-update`: a revision rarely multiplies the
  size of a plan, and the measured size in `status` is there if needed.

## Decisions

### Decision: The skill estimates and asks; the binary measures and serves the limits

The estimate before the specs is a judgement on a proposal and an
investigation, which only the skill can make (decision 0007). The binary
serves what it can compute exactly: the limits that apply and the
measured size of the written artifacts, in `compagnon status --json`,
built in `compagnon-cli::contract::v1` from a pure count in
`compagnon-core` (decision 0001). The skill already reads `status` after
each artifact (step 5), so no new command is needed.

**Alternatives considered**:

- Counting in the skill only. The count after the tasks would then depend
  on the model reading 150 scenarios correctly; a parser does it exactly
  and the same way for every model.
- A `compagnon size` command. One more command and contract for numbers
  `status` can carry.
- A `validate` warning `change_too_large`. It would fail
  `validate --strict` on every change kept whole on purpose, and on
  archived history.

### Decision: The limits belong to the schema, under `fits:`

A size limit says what one change of a given shape can carry: a schema
with four artifacts and two reviews is worth it for a change of 40
scenarios, and wasted on a one-line fix. The coming `small`, `medium`
and `large` schemas differ by exactly that, so each declares, in its own
file, the size it fits; the propose skill will pick the smallest whose
`fits:` hold, and offer a split above the largest. With the limits in
`config.yaml`, a project would hold one set of limits for every schema,
and the triage would need a second place to read from.

A project that wants other limits copies the schema into
`_compagnon/schemas/spec-driven/` and edits `fits:`: the existing way to
change a schema, with no new configuration key. The cost is a copy of the
whole schema for one number; the coming schemas make that copy the
normal way to tune a path, not an exception.

**Alternatives considered**:

- A configuration key `propose.split_above` (this change's first plan).
  One set of limits for all schemas, and a key to deprecate once the
  schemas carry their own.
- Both, the configuration overriding the schema. Two places to read and
  document for the same three numbers.

### Decision: The check runs once the proposal is written, before the specs

The proposal names the capabilities and what changes, and the
investigation has read the code: enough to estimate, while the cost so
far is one short file. Estimating before the proposal would be a guess
on the request alone; estimating after the specs would come after most
of the cost. The measure after `tasks.md` catches a wrong estimate before
implementation, as a **To decide** item rather than a second stop, so
that the plan the user waited for is presented.

**Alternatives considered**:

- Stopping again after the tasks. Two stops on one plan, the second
  after the cost is spent; a **To decide** item gives the same choice.

### Decision: A split keeps the current change for the first part

When the user splits, the current change narrows to the first part and
lists the others in its Impact, with name and scope. The planning cost
then goes to one part, and the user plans the next ones when the first
is built, possibly in a fresh session. Creating every change at once
would spend the cost the split is meant to defer, and plan later parts
before the first one has taught anything.

**Alternatives considered**:

- Creating empty change folders for the later parts. Empty changes fail
  `compagnon validate` (`zero_delta_without_marker`) until planned.

### Decision: Defaults of 60 scenarios, 10 groups and 40 files

Counted over Compagnon's 81 archived changes (scenario headings of their
delta specs, group headings of their `tasks.md`): the median change holds
14 scenarios and 6 groups, nine in ten stay at or under 54 scenarios and
8 groups, and the largest hold 88 scenarios (in 8 groups) and 12 groups
(with 10 or 11 scenarios). With 60 scenarios and 10 groups, 8 of the 81
changes would have stopped, about one in ten, against 12 with a limit of
8 groups, which would stop small changes with many short groups. The
150-scenario, 16-group plan stops well before its specs. The archive
records no files touched per change: 40 files is an assumption, of the
order of a change of 10 groups of a few files each, to revise once the
`files` estimates of real plans can be compared with their diffs. The
built-in `spec-driven` schema carries them under `fits:`.

**Alternatives considered**:

- No default, opt-in limits. The users who need the check are those who
  do not know to ask for it, as for the pause between groups.

### Decision: An invalid `fits` refuses the schema

A schema is already refused with `schema_invalid` for a structural defect
(an unknown required artifact, a cycle), so a `fits:` that is not a
mapping, or a limit that is not a whole number of at least 1, is refused
the same way: one rule for everything in `schema.yaml`. An unknown key
under `fits:` is a `schema_unknown_key` warning, as any unknown key of a
project schema (decision 0013): a newer Compagnon may add a size.

**Alternatives considered**:

- A warning and the default, as configuration values do. A schema has no
  default limits to fall back to once a project copies it, and a typo in
  a limit would silently remove the check.

### Decision: A run without a user never stops on size

The evaluation suite runs `plan.write` cases headlessly, and several of
its plans are large on purpose. A stop there would end the case without
a plan. The skill writes the plan whole and reports the size in its
summary, so that the measure of `plan.write` stays comparable with the
baseline (decision 0008).

## Risks / Trade-offs

- [The estimate is wrong] → The measure after `tasks.md` reports a size
  over its limit under **To decide**.
- [The split is arbitrary] → The skill proposes it from the capabilities
  and groups it expects; the user can rephrase it, keep the change whole,
  or set the project's limits.
- [The stop costs a turn on large changes that should stay whole] → One
  question per plan, only above the limits; a project schema raises
  them.
- [A project copies a whole schema to change one number] → The copy is
  the existing way to change a schema; `compagnon schemas` shows which
  one a change uses.
- [The skill text grows] → One step and one summary item; decision 0010
  looks for savings elsewhere, and the saving here is the plan not
  written.

## Migration Plan

Nothing to migrate: the built-in schema gains `fits:`, which a project
does not see. A project that copies a schema to set its own `fits:`
needs Compagnon 0.8: Compagnon 0.7 and earlier warn `schema_unknown_key`
on the key, which fails their `validate --strict`, and ignore the limits.
The documentation says to raise `compagnon_version` to `">=0.8"` first.

The stop is a change of default behavior for a user of
`/compagnon-propose`: for a change above the limits, the skill now asks
before writing the specs. A run told to ask no question never stops. The
release note marks it **BREAKING**. The `size` object of `status --json`
is additive. Rollback: a project schema without `fits:` removes the
check.
