# Design: Apply pauses after each group of tasks

## Context

`/compagnon-apply` (rendered from `assets/workflows/apply.md`) reads
`compagnon status --change <name> --json` in its step 1, then works through
every unchecked task (step 3), stops only on an ambiguity or a blocker
(step 4), then reviews (`code.review`, step 5) and summarizes (step 6). When
the `developer` has a model, one sub-agent implements all the remaining
tasks (decision 0012). `tasks.md` is already split into groups by
`## N. …` headings, a format the skill checks in step 2.

The configuration has one section the skills follow, `review:`, read by
`compagnon-engine` (`config.rs`) and served to the skills as JSON. Decision
0001 keeps the binary free of orchestration, and decision 0007 puts the
orchestration in the skill text: the binary serves data and checks.

## Goals / Non-Goals

**Goals**

- A pause after each group, on by default, that the project can turn off.
- At the pause, a clear way out: what was done, how to see it, a commit
  message, and the advice to continue in a fresh session.
- No change for runs without a user, so the evaluation suite's
  `code.implement` measure stays comparable.

**Non-Goals**

- Committing: `/compagnon-apply` runs no git command that writes (the
  user's choice for this change).
- Reviewing per group: `code.review` runs once, at the end.
- Clearing the conversation: a skill cannot do it. It recommends it.
- Claiming a token saving: see the last decision.

## Decisions

### Decision: The skill pauses; the binary only serves the setting

The pause is written in the skill text, as a new step between the end of
a group and the next task. `compagnon status --json` serves the setting
that applies: `apply: { pause, origin }`, built in `compagnon-cli::contract::v1`
from the engine's configuration, never derived directly from the domain.
The skill does not read `config.yaml` itself. This follows decision 0001
(no orchestration in the binary) and decision 0007 (data and checks in
Compagnon, orchestration in the skill).

**Alternatives considered**:

- Serving it in `compagnon roles --at code.implement`, next to
  `review.mode`. The pause is not a role property, and `apply` already
  reads `status` before its first task, so no extra call is needed.
- A `compagnon next-group` command that computes the group boundary. The
  skill already parses `tasks.md` in step 2. A command would add a contract
  for a judgement the skill makes with the file in front of it.

### Decision: `group` by default, `none` to opt out

The pause is the default, because the feedback that motivates the change
came from a user who did not know to ask for steps. A project that wants
the previous behavior sets `apply: { pause: none }`. Decision 0011, kept by
0012, says a model has no built-in default because a model is a cost and
quality choice. The pause is not a model, so that rule does not apply.

**Alternatives considered**:

- Opt-in (`pause: group` to enable). The users who need the pause most are
  the ones who do not know it exists.
- A pause after every task. Too many interruptions on a plan of 40 tasks,
  and decision 0012 already rejected one sub-agent per task for re-reading
  the plan each time.

### Decision: An unknown value warns and falls back to `group`

Following decision 0013 (point 1), an unknown key under `apply:` is an
`unknown_config_key` warning (`apply.<key>`). An unknown `pause` value, or
an `apply` that is not a mapping, is a new `unknown_config_value` warning,
and `group` applies. Ignoring the value does not weaken a check: no gate
reads it, and the worst case is one pause too many. `compagnon validate
--strict` still fails on it, so a typo is caught in CI.

**Alternatives considered**:

- Failing the command, as an invalid `review.mode` does. Decision 0013
  says a hand-written file tolerates what it does not know, unless
  ignoring it weakens a check. `review.mode` predates that decision, and
  this change leaves it as it is.

### Decision: The developer's sub-agent works one group at a time

When the pause applies and the `developer` has a model, the brief of the
sub-agent names the current group only (decision 0012 keeps one sub-agent
for the tasks, the session keeps the review). Without a pause, nothing
changes: one sub-agent for all the remaining tasks.

**Alternatives considered**:

- One sub-agent for all the tasks, the session pausing after it returns.
  The pause would come only at the end, which defeats it.

### Decision: A run without a user never pauses

The skill already knows the notion of "a run without a user", such as the
evaluation runner's prompt that says to ask no question. The pause follows
it: no pause, the next group starts. So `compagnon-evals compare` on
`code.implement` measures the same run as the baseline. A pause there would
end the run before the review and fail every case.

**Alternatives considered**:

- An environment variable read by the binary. It would add a second
  signal for what the prompt already says.

### Decision: The fresh-session advice is a recommendation, not a claimed saving

Decision 0010 says token savings are sought in the model and the
organization of passes, and decision 0008 says a saving is shipped only
once measured. The suite runs each case as one headless session, so it
cannot measure a user continuing in a new session. The change is shipped
for control and readability, with its cost checked not to rise on
`code.implement` and `plan.write`. The field logs (a main session reading
about 430,000 tokens per call over 2.5 days) motivate the advice. They do
not measure it.

**Alternatives considered**:

- Presenting the pause as a token saving in the release note. That would
  be an unmeasured claim.

## Risks / Trade-offs

- [The agent ignores the pause and goes on with the next group] →
  Mitigation: the rendered skill states it as a step with a stop condition,
  and `compagnon-agents` tests assert the text. The user can always say
  "stop".
- [The agent pauses in an evaluation run and the case fails] →
  Mitigation: `compagnon-evals compare --step code.implement` against the
  baseline before merging. A drop in completed cases is a blocking
  regression.
- [A user who liked one long run now has to answer at every group] →
  Mitigation: `apply: { pause: none }`, named in the release note and in the
  configuration reference.
- [A proposed commit message that misdescribes the group] → Mitigation: it
  is only proposed; the user commits, or not.

## Migration Plan

- The key ships in Compagnon 0.8, the next release (CHANGELOG
  `[Unreleased]` after 0.7.0). A project that does not set `apply` is
  unchanged for every version.
- A project that sets `apply:` is read differently by older versions. On
  Compagnon 0.6 and 0.7, every command warns (`unknown_config_key`) and the
  skills never pause, but `compagnon validate --strict` fails, CI included.
  Compagnon 0.5 and earlier reject the file. The release note and the
  configuration reference therefore say: raise `compagnon_version` to
  `">=0.8"`, and any CI pin, before setting the key (decision 0013, point
  5). This follows what the `review:` and `triggers:` keys did.
- Scripted runs of `/compagnon-apply` whose prompt does not say to ask no
  question would now stop after the first group, without the review. The
  release note marks this **BREAKING** and gives the two ways out: say so
  in the prompt, or set `apply: { pause: none }`. The evaluation runner's
  prompts already say it.
- A group committed on the default branch would fall outside the final
  review's diff (merge-base of `HEAD` and the default branch). The pause
  recommends a branch when it runs on the default branch.
- Skills rendered before this change ignore the new `apply` object of
  `compagnon status --json` (additive field). `compagnon update` re-renders
  them.
- Rollback: set `apply: { pause: none }`, or revert the skill text. No data
  is written.
