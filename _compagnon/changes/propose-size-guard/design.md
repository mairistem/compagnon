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
`apply` skill parses it itself. `apply-pause-per-group` adds the `apply:`
configuration section and the `unknown_config_value` warning; this change
follows the same pattern for `propose:`.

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

**Non-Goals**

- Creating the later changes of a split: the skill lists them; the user
  plans each one when ready.
- Blocking anything: `validate` and `archive` do not check the size. A
  change kept whole is the user's choice.
- Measuring the files touched: they are known only once the code exists.
  `files` is an estimate at planning time.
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
`files` estimates of real plans can be compared with their diffs. A project
sets its own with `propose: { split_above: { … } }`.

**Alternatives considered**:

- No default, opt-in limits. The users who need the check are those who
  do not know to ask for it, as for the pause between groups.

### Decision: An invalid limit warns and falls back to its default

Following decision 0013 and `apply-pause-per-group`, an unknown key under
`propose` is an `unknown_config_key` warning, and a limit that is not a
whole number of at least 1 is an `unknown_config_value` warning with the
default applied. No check depends on the limits: the worst case is one
question too many or too few.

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
  question per plan, only above the limits; `split_above` raises them.
- [The skill text grows] → One step and one summary item; decision 0010
  looks for savings elsewhere, and the saving here is the plan not
  written.

## Migration Plan

The key is optional: a project that does not set it gets the defaults
and nothing to migrate. The key ships in Compagnon 0.8, the next release,
with `apply-pause-per-group`. A project that sets it needs Compagnon 0.8:
Compagnon 0.6 and 0.7 warn `unknown_config_key`, which fails their
`validate --strict`, and Compagnon 0.5 and earlier reject the file. The
documentation says to raise `compagnon_version` to `">=0.8"` first.

The stop is a change of default behavior for a script or CI job that runs
`/compagnon-propose` without saying, in its prompt, to ask no question:
for a change above the limits, it now gets only the proposal and an
unanswered question. The release note marks it **BREAKING** with its two
ways out: tell the session to ask no question, or raise
`propose.split_above`. The
`size` object of `status --json` is additive. Rollback: remove the key;
the defaults apply.
