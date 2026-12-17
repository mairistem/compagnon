## MODIFIED Requirements

### Requirement: The `apply` skill respects the boundaries of the change

The `apply` workflow MUST confine itself to what is necessary to check off
the tasks of the named change: it MUST NOT modify other changes, MUST NOT
sync, MUST NOT archive but as its last step describes — once nothing is
left to settle, unless the project keeps archiving explicit — and MUST
stop as soon as a task is ambiguous or blocked rather than guess.

#### Scenario: Archiving stays a request when the project keeps it explicit

- **GIVEN** a project with `apply: { archive: explicit }`, and a change
  whose tasks are all checked and whose review is settled
- **WHEN** the user types `/compagnon-apply`
- **THEN** the skill reports that the change is ready to be archived
- **AND** invites the user to say "archive the change" as a separate next
  step, and archives nothing

#### Scenario: An ambiguous task interrupts the flow

- **GIVEN** a `tasks.md` containing a task whose wording admits several
  interpretations that would materially change the outcome
- **WHEN** the skill reaches that task
- **THEN** the skill asks the user for clarification before
  implementing
- **AND** does not check the task until the clarification is obtained

### Requirement: The `apply` skill tests by the project's conventions and verifies before checking off

When it implements a task, the `apply` skill SHALL write tests that follow
the project's existing test suite first, then the conventions of the
project's language and the project's `rules`. It MUST run the project's
test command, found from the project's `context` or `rules`, its manifest or
its CI configuration, and MUST NOT invent one. It MUST check a task off only
once the task's verification passes. Before reporting the change as done, it
MUST run the project's full test suite once and report a failure instead of
the completion summary.

#### Scenario: Tests follow the existing suite

- **GIVEN** a project whose tests live in a dedicated directory with a
  naming pattern
- **WHEN** `/compagnon-apply` implements a task that adds behavior
- **THEN** the new tests are placed and named like the existing ones

#### Scenario: A failing verification keeps the task unchecked

- **GIVEN** a task whose cited test fails after implementation
- **WHEN** `/compagnon-apply` verifies the task
- **THEN** the task stays `- [ ]` until the test passes

#### Scenario: The full suite runs before the change is reported done

- **GIVEN** a change whose tasks are all checked
- **WHEN** `/compagnon-apply` finishes
- **THEN** it has run the project's full test suite once
- **AND** a failure is reported instead of the completion summary, and
  the change is not archived

#### Scenario: No test command can be found

- **GIVEN** a project whose `context`, `rules`, manifest and CI
  configuration name no test command
- **WHEN** `/compagnon-apply` needs to run the tests
- **THEN** it asks the user for the command rather than guessing one

### Requirement: The skills suggest the next step in plain words first

Whenever the `propose`, `apply`, `update`, `sync`, `archive`, `configure`,
`explore` or `onboard` skill tells the user what to do next — the next step after it finishes, the
way out of a refusal, the fix for a problem it reports — it SHALL first give
the words to say to Claude, in plain language and in the language the user
writes in, then MAY give the slash command or the `compagnon` command as an
optional shortcut. Every command these skills named before this requirement
that exists — a skill of the catalog or a `compagnon` command — MUST still be
named, as the shortcut; a command that names no skill, such as
`/compagnon-continue`, is dropped. A command that is not a next step for
the user — a file marker such as `# written by /compagnon-configure`, or a
command the skill runs itself, or the `fix` of a line of `compagnon doctor`'s
output that `onboard` relays verbatim, after a few plain words of its own
saying what is missing — is not concerned.

#### Scenario: Apply suggests archiving in plain words

- **GIVEN** a project with `apply: { archive: explicit }`, and a change
  whose tasks are all checked
- **WHEN** the user asks Claude, in French, to implement the change
- **THEN** the final summary invites the user to say, in French, that the
  change can be archived
- **AND** gives `/compagnon-archive` after it, as a shortcut

#### Scenario: A refusal leads with a plain request

- **GIVEN** a change whose planning is not complete
- **WHEN** the user asks Claude to implement it
- **THEN** the refusal suggests asking Claude to finish the plan, in plain
  words
- **AND** names `/compagnon-propose` as the shortcut

#### Scenario: A diagnostic command stays, as the shortcut

- **GIVEN** a change that fails validation
- **WHEN** the user asks Claude to archive it
- **THEN** the reply offers to show the errors in plain words
- **AND** still names `compagnon validate <name>`

#### Scenario: Every slash command in the eight skills is a shortcut

- **GIVEN** the bodies of the eight skills, as Compagnon renders them
- **WHEN** the test suite of `compagnon-agents` runs
- **THEN** each includes the shared rule for suggesting next steps
- **AND** every line naming a `/compagnon-…` command presents it as a
  shortcut, apart from the `# written by /compagnon-configure` marker and
  the doctor fix lines `onboard` relays

#### Scenario: Onboard recommends configuring in plain words

- **GIVEN** an initialized project with a thin configuration and no
  active change
- **WHEN** the user asks Claude to show them around Compagnon
- **THEN** the recommended next action invites the user to ask Claude to
  configure Compagnon for the project, in their language
- **AND** gives `/compagnon-configure` after it, as a shortcut

#### Scenario: Explore offers to plan in plain words

- **GIVEN** an exploration that crystallizes into a change
- **WHEN** the explore skill concludes
- **THEN** it invites the user to ask Claude to plan that change, in
  their language
- **AND** gives `/compagnon-propose` after it, as a shortcut

## ADDED Requirements

### Requirement: The `apply` skill archives the change once nothing is left to settle

Once every task of the change is checked and its review (`code.review`)
has run, the `apply` skill SHALL run the project's full test suite and
`compagnon validate <change> --strict`, then read `archive.settled` in
`compagnon review --change <change> --json` and `apply.archive` in
`compagnon status --change <change> --json`. When the tests pass,
validation reports nothing, the record is settled, `apply.archive` is
`auto` and the current branch is not the repository's default branch,
the skill SHALL run `compagnon archive --change <change>
--json` and report, from its `ArchiveReportV1`, the main specs created
and updated and the folder the change moved to; its summary then
replaces "ready to be archived" with the archive's outcome. When
`compagnon archive` refuses, the skill SHALL report the refusal from its
stable code as the `archive` skill does, and fix nothing on its own.

When something is not settled, the skill SHALL archive nothing:

- a test failure, or a validation error, is reported instead of the
  summary: the change is not done;
- among validation warnings, each `domain_suggested` goes under **To
  decide**; on `review_evidence_moved` or `review_evidence_unchecked`,
  the skill corrects the finding's location and evidence in the record,
  without changing what it says, and validates again; any other warning
  is reported as a failure;
- on the repository's default branch, the summary ends with the request
  to archive, since no pull request would show the archive to a person;
- when `status --json` carries no `apply.archive`, or `review --json` no
  `archive.settled`, as from a Compagnon older than the skill, the skill
  takes archiving as `explicit` and the record as not settled, never
  falling back to `archive.ready`, and says that a newer Compagnon
  archives on its own;
- each finding `archive.pending` names goes under **To decide**, with
  its choices; once the user has decided each one in the same
  conversation and the skill has recorded the decisions, the skill reads
  `archive.settled` again and archives when it is `true`;
- with `apply.archive` at `explicit`, the summary ends with the request
  to archive, as before.

When the skill starts on a change whose tasks are all checked, it SHALL
resume at the review, from the record, then end as above. A session told
not to archive, such as an evaluation run, SHALL NOT archive: its
summary says the change is ready to be archived.

#### Scenario: A settled change is archived at the end of apply

- **GIVEN** a project with no `apply` key, and a change whose last task
  the skill checks, whose tests and `compagnon validate --strict` pass,
  and whose review records only findings `fixed` and verified
- **WHEN** the skill finishes the review
- **THEN** it runs `compagnon archive --change <change> --json`
- **AND** its summary names the main specs merged and the archive folder

#### Scenario: A finding left to decide holds the archive

- **GIVEN** a change whose review leaves a `medium` finding `disputed` by
  the developer and maintained by its reviewer
- **WHEN** the skill finishes the review
- **THEN** the change is not archived
- **AND** the finding is listed under **To decide**

#### Scenario: Deciding the last finding archives the change

- **GIVEN** the skill stopped on one finding under **To decide**
- **WHEN** the user defers it to an issue in the same conversation
- **THEN** the skill records the deferral, reads `archive.settled`, and
  archives the change

#### Scenario: A low-confidence finding does not hold the archive

- **GIVEN** a change whose review leaves only a finding `open` with
  confidence `low`
- **WHEN** the skill finishes the review
- **THEN** it archives the change

#### Scenario: A low-severity note does not hold the archive

- **GIVEN** a change whose review leaves only a `low`-severity finding
  `open` with confidence `high`
- **WHEN** the skill finishes the review
- **THEN** it archives the change, and the finding is among its review
  notes

#### Scenario: A suggested domain left unticked is a decision

- **GIVEN** a settled change for which `compagnon validate --strict`
  reports only a `domain_suggested` warning
- **WHEN** the skill validates it
- **THEN** the domain goes under **To decide**, and the change is not
  archived until the user decides

#### Scenario: Evidence moved by the review's fixes is corrected

- **GIVEN** a settled change for which `compagnon validate --strict`
  reports only `review_evidence_moved` on a `deferred` finding
- **WHEN** the skill validates it
- **THEN** it corrects that finding's location and evidence in the
  record, validates again, and archives the change

#### Scenario: On the default branch, archiving stays a request

- **GIVEN** a project with no `apply` key, and a settled change
  implemented on the repository's default branch
- **WHEN** the skill finishes
- **THEN** it archives nothing, and its summary ends with the request to
  archive

#### Scenario: A binary older than the skill does not archive

- **GIVEN** a skill rendered by this Compagnon, run with a `compagnon`
  binary whose `status --json` has no `apply.archive` and whose
  `review --json` has no `archive.settled`
- **WHEN** the skill finishes on a change whose `archive.ready` is `true`
- **THEN** it archives nothing, ends with the request to archive, and
  says a newer Compagnon archives on its own

#### Scenario: A failing test suite holds the archive

- **GIVEN** a change whose tasks are all checked and whose test suite
  fails
- **WHEN** the skill runs it
- **THEN** it reports the failure, and does not archive

#### Scenario: Continuing a change whose tasks are all checked

- **GIVEN** a change whose tasks are all checked and whose record leaves
  one finding to decide, in a new session
- **WHEN** the user says "continue the change" and decides that finding
- **THEN** the skill resumes at the review from the record, without
  raising its findings again, and archives the change once settled

#### Scenario: A refused archive is reported, not worked around

- **GIVEN** a settled change for which `compagnon archive --json` refuses
  with `validation_failed`
- **WHEN** the skill runs it
- **THEN** it says the change has errors and offers to show them, with
  `compagnon validate <change>`, and changes no file to get past it

#### Scenario: A run told not to archive does not archive

- **GIVEN** a session told to ask no question and not to archive, and a
  settled change
- **WHEN** the skill finishes
- **THEN** the change stays in `_compagnon/changes/`, and the summary says
  it is ready to be archived
