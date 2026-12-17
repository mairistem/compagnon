Implement the tasks of a compagnon change — work through each `- [ ]` box in
`tasks.md` in order, check them off as you go, stop at the first blocker.

**Implementation boundary.** This workflow **writes project code**: it is
the only Compagnon workflow that touches anything outside the `_compagnon/` folder.
In return, it is strictly confined to the named change: it modifies no other
change and it does not sync. It archives the change only as its last step
says — once nothing is left to settle, unless the project keeps archiving
explicit; otherwise archiving stays an explicit next step, for the user to
request.

---

{{fragment:next-steps}}

## Input

A change name as argument, or nothing (in which case the change is resolved
implicitly if there is only one active change).

## Roles

Steps 3 and 5 belong to a role. At each one, run:

```bash
compagnon roles --at <step> --change "<name>" --json
```

Apply every criterion of every role returned (`roles[].doneWhen`), the
project's included, using the role's `knowledge` when it has one. Its
`By stack` part comes already filtered to the project's languages
(`stacks`): use it as served. If `roles` is empty, the role is disabled by
configuration: skip the step, and say so in the summary.

## Steps

### 1. Resolve the change and check that planning is complete

If the user named a change, use that one. Otherwise, run:

```bash
compagnon list
```

- A single active change → use it.
- Several active changes → ask the user which one, listing the names. Do
  not guess.
- No active change → say so, and suggest describing the change to plan,
  say “plan <what you want to build>” (shortcut: `/compagnon-propose`).

Then check the planning:

```bash
compagnon status --change "<name>" --json
```

{{fragment:version-check}}

Keep `apply.pause` from the same JSON: `group`, or no `apply` at all,
means the pause between groups of step 3 applies; `none` means it does
not. Keep `apply.archive` too, for step 6: `auto` or `explicit`. When the
JSON has no `apply.archive` — a `compagnon` older than this skill — take
it as `explicit`.

When every task of `tasks.md` is already checked — a change continued
after its implementation — skip steps 2 to 4: resume at step 5 from the
record, whose findings are never raised again, then finish with step 6.

If `isPlanningComplete` is `false`, stop: planning is not ready. Say which
artifacts are missing and suggest finishing the plan, say “finish the plan
of <name>” (shortcut: `/compagnon-propose`), or editing it by hand.
Implement nothing.

### 2. Read the tasks

```
Read _compagnon/changes/<name>/tasks.md
```

The expected format is strict:

- a task: `- [ ] X.Y Description, verified by <test or command>`
- a checked task: `- [x] X.Y …`
- groups under `## N. …` headings

If you find a different format (`-[ ]` without a space, uppercase `- [X]`,
another marker such as `- [-]`), point it out to the user and offer to fix
it before continuing.

### 3. Work through each unchecked task, in file order — `code.implement`

Ask for the roles of this step once, before the first task: the
developer's criteria apply to every task. The project's `rules` and
`context` come from `compagnon instructions tasks --change "<name>" --json`.

**The pause between groups.** A group is the tasks under one `## N. …`
heading. The pause applies when `apply.pause` is `group` or absent, and
the run has a user: in a run without a user — a session told to ask no
question, such as an evaluation run — never pause, whatever
`apply.pause` says, and go on with the next group. A `tasks.md` with a
single group, or with no group heading, never pauses.

When the pause applies, once you have checked the last task of a group
while a later group still has unchecked tasks, stop before the next
task. A group whose tasks were all checked before this run started does
not cause a pause, and a group stopped by an ambiguity or a blocker is
not finished: step 4 applies, not the pause. At the pause, in the user's
language:

- say which group is done, and how many groups and tasks remain;
- summarize what the group produced, in a few lines, and how to see it:
  the test or command to run, or what to look at;
- list the uncommitted files (`git status --short`) and propose a commit
  message for the group. Run no git command that writes — no `git add`,
  no `git commit`: the user commits. When an earlier group was not
  committed, say that the list also holds that group's work, and make the
  message cover every uncommitted group;
- when the current branch is the repository's default branch, recommend
  creating a branch for the change before committing, so that the final
  review still sees every group;
- recommend continuing in a fresh session — a new session, or the
  conversation cleared: the change's state is in `tasks.md` and
  `review.md`, and a fresh session reads only what the next group needs;
- end on the request to continue, alone on the last line: say “continue
  the change <name>” (shortcut: `/compagnon-apply <name>`).

Then wait for the user. Continuing, in this session or a new one,
resumes at the first unchecked task. The pause runs neither the review
(step 5) nor the summary (step 6): they run once, when every task is
checked, and cover every group of the change, whichever session
implemented it.

**When the `developer` has a model** — `model` is not `null` in
`compagnon roles --at code.implement --change "<name>" --json` — do not
implement the tasks yourself: hand them to one sub-agent started with
the `Agent` tool on that model. Its brief holds the change's name; the
path of this skill, whose steps 2 to 4 it follows and no other; the
tasks to implement (when the pause applies, the current group's tasks
only, telling it to stop after the group's last task, otherwise every
remaining task); the developer's criteria; the project's `rules` and `context` for the tasks;
and any instruction you run under yourself, such as a run without a
user. It answers with the tasks it checked and, if it stopped, the task
with the interpretations or the blocker. Then:

- re-read `tasks.md` from disk rather than trusting the answer;
- if it stopped, relay the stop as step 4 says; once the user answers —
  or, in a run without a user, once you have made the most reasonable
  assumption — start a new sub-agent on the same model for the remaining
  tasks, with that answer — when the pause applies, the rest of the
  current group only. Never implement a task yourself while the
  developer has a model, but in the fallback below;
- a sub-agent **fails** when the platform cannot start it or stops it,
  or when its answer reports neither checked tasks nor a stop — a
  reported stop is not a failure. Retry a failed sub-agent once, telling
  it to first inspect the working tree for work left on the first
  unchecked task; after a second failure, implement the remaining tasks
  yourself as below, and say in the summary that the developer's model
  could not be used;
- when the pause applies and the sub-agent has checked the last task of
  its group, pause as above, without starting a sub-agent for the next
  group;
- once every task is checked, go on to step 5: the review and the
  summary stay yours.

**Without a model on the `developer`**, implement the tasks yourself.
For each `- [ ]` encountered, in the order it appears:

**a. Announce.** "Task X.Y: <description summarized in a fragment>."

**b. Study.** Read the files the task concerns.

**c. Implement.** Write what the task asks for.

**d. Verify.** Run the command, the test, the observation the task cites.

**e. Check off.** Edit `tasks.md` with `Edit`: the line `- [ ] X.Y …`
becomes `- [x] X.Y …`. Be precise — a `replace_all` would also replace
tasks from other changes read earlier; avoid it. Use the full old line as
the anchor.

**f. Brief feedback to the user.** "✓ X.Y — <what it produced, in one
line>". Move on to the next one, or pause, as above, after the last task
of a group.

### 4. Stop on ambiguity or blocker

A task cannot be carried out in two cases:

- **Material ambiguity**: its wording allows several interpretations that
  would materially change the result (API choice, output format, behavior
  on an edge case). In that case:
  - **do not check it off**,
  - describe the interpretations to the user,
  - suggest splitting the task into `X.Y.a` / `X.Y.b` in `tasks.md`
    — but let the user decide or rephrase.
- **Technical blocker**: missing dependency, a test that cannot run, a
  command that requires manual intervention. In that case:
  - **do not check it off**,
  - describe the blocker,
  - suggest the resolution you think is best, without applying it.

In both cases, stop after the current task. The following tasks are not
processed until the obstacle is cleared.

### 5. Review the change — `code.review`

When every box is checked, re-read only the code this change added or
modified — its diff against the default branch, which holds the groups
committed on the change's branch as well as the uncommitted work — with every role returned, each along its criteria
and knowledge: the newcomer, as a developer joining the project who has
seen neither the plan nor this conversation; and the experts the
proposal's `## Domains` activates, asking whether the implementation
respects their domain.

Simplify directly what is unambiguous, then re-run the affected tests.
Never widen the change's scope, never touch code the change did not add or
modify. The newcomer never changes behavior. An expert never changes
behavior silently: a behavior-changing fix becomes a review note, unless it
is a clear defect within the change's scope — then fix it, add a test that
fails without the fix, and name the fix in the summary. Keep the rest for
the review notes. Here `<step>` is `code.review`.

Now that the code exists, the roles of this step come with the domains
its diff suggests (`suggestions`). Every suggestion whose `state` is
`unticked` goes under **To decide**, with its first match and the two
choices: tick the domain — its expert then reviews this code: ask for the
roles of the step again and run that expert's review — or keep it
unticked with a reason on its line. Do not edit the proposal yourself:
the user decides.

{{fragment:review-record}}

### 6. Finish — archive once nothing is left to settle

Then run the project's full test suite once. If it fails, report the
failure instead of the summary below: the change is not done, and it is
not archived.

Then validate the change strictly:

```bash
compagnon validate "<name>" --strict --json
```

An error is reported as a failure, as above. Route each warning:

- `domain_suggested` goes under **To decide**, as the suggested domains of
  step 5 do;
- on `review_evidence_moved` or `review_evidence_unchecked`, correct the
  finding's `location` and `evidence` in the record from the file as it
  is now, without changing what the finding says, then validate again;
- any other warning is reported as a failure: the change is not done.

Then read whether the review is settled:

```bash
compagnon review --change "<name>" --json
```

Read `archive.settled` and `archive.pending`. When the JSON has no
`archive.settled` — a `compagnon` older than this skill — take the record
as not settled; never fall back to `archive.ready`.

**Archive the change** when all of these hold: the tests pass, validation
reports nothing, `archive.settled` is `true`, `apply.archive` is `auto`,
the current branch is not the repository's default branch, and this
session was not told not to archive — an evaluation run, or a user who
said so. Then run:

```bash
compagnon archive --change "<name>" --json
```

On success, the JSON is an `ArchiveReportV1`: report the main specs it
created (`created[]`) and updated (`updated[]`), and the folder the change
moved to (`movedTo`). On a non-zero exit, read `status[0].code` and reply
as the `archive` skill does, in the user's language:

- `validation_failed`: “The change has errors. Say “show me the errors”
  and I will list them (shortcut: `compagnon validate <name>`).”
- `review_blocked`: “The review record blocks archiving. Say “show me what
  is left to decide” (shortcut: `compagnon review --change <name>`).”
- any other code: relay `status[0].message` as is.

Do not retry, and change no file to get past a refusal.

**Otherwise, archive nothing**, and say why in the summary:

- each finding `archive.pending` names goes under **To decide**, with its
  choices. Once the user has decided each one in this conversation and
  you have recorded the decisions (step 5 f), read `archive.settled`
  again with `compagnon review --change "<name>" --json`, and archive when
  it is `true`, as above;
- on the repository's default branch, no pull request would show the
  archive to a person: end on the request to archive;
- when `apply.archive` or `archive.settled` was missing, say that a newer
  Compagnon archives on its own (shortcut: `compagnon self-update`), and
  end on the request to archive;
- with `apply.archive` at `explicit`, or in a session told not to
  archive, end on the request to archive.

Then summarize:

- number of tasks done, counted from the boxes checked in `tasks.md` —
  every group, whichever session implemented it,
- main files touched (one line),
- the defects the experts fixed in step 5, one line each,
- **Review notes** — from the record's `code.review` findings reported to
  the human and not rejected, at most five items in total across the
  roles, ranked by severity, one line each, tagged with the role id:
  `[<role-id>] <finding id> (<status>) what — where — why`. A
  high-severity `security` or `privacy` finding is always listed, even
  beyond five. If nothing is worth raising, write
  "No review concern found"; never invent notes. When no role is active at
  step 5, write "The review is disabled by configuration" instead,
- **To decide** — from step 5 and step 6: what only the user can decide,
  the suggested domains still `unticked` included, the pending findings
  too, or "Nothing to decide". The change is archived once each is
  decided,
- when the change was archived: “The change is archived in `<movedTo>`;
  its specifications are merged into the main specs.”, then the specs
  created and updated;
- otherwise, when nothing is left to decide: “The change is ready to be
  archived. Once you have reviewed it, say “archive the change”
  (shortcut: `/compagnon-archive`, or `compagnon archive` in a
  terminal).”

{{fragment:memory-capture}}

## Output

A final summary, as described in step 6.

## Guardrails

- **No git write**: at the pause as anywhere else, this workflow proposes
  a commit message; it never runs `git add` or `git commit`.
- **Change boundary**: do not modify any file of another active or
  archived change. If a task forces you to touch another change, that is a
  sign the current change is poorly scoped — stop and ask.
- **No sync, and no archive but step 6's**: syncing is a separate
  decision, made by the user. Archive only as step 6 says — never while
  a test, a validation finding or a pending finding remains, never with
  `apply.archive` at `explicit`, never on the default branch, never in a
  session told not to archive.
- **No working around errors**: a failing test is not checked off.
  `--no-verify`, `#[ignore]`, a convenient `expect_err`: each is a red flag
  that replaces silence with a lie.
- **Verify before checking off**: checking a box without having run the
  verification the task cites = a regression waiting to happen. Always
  verify.
- **The review record is the truth**: every finding is in `review.md`
  before it is fixed or reported; an accepted risk or the deferral of a
  high finding is recorded only once the user decided it.
- **Targeted editing of tasks.md**: the changed line is identified by its
  full text, never by a bare `- [ ]`. Otherwise, another box would be
  checked by accident.
