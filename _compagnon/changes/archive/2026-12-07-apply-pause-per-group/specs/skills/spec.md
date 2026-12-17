## MODIFIED Requirements

### Requirement: The `apply` skill guides the implementation of a change

The Compagnon catalog SHALL expose an `apply` workflow — installed under
`.claude/skills/compagnon-apply/SKILL.md`, invocable as `/compagnon-apply` — whose
role is to process the unchecked tasks of a change's `tasks.md`, in file
order, checking each box as it goes.

When `compagnon roles --at code.implement` gives the `developer` a model, the
skill SHALL hand the tasks to one sub-agent started on that model, with
the change's name, the developer's criteria, the project's `rules` and
`context` for the tasks, and any instruction the session itself runs
under, such as a run without a user: the sub-agent works through the
tasks as the skill's own steps say — study, implement, verify, check
off, stop on a material ambiguity or a technical blocker — and reports
the tasks it checked and, if it stopped, the task with the
interpretations or the blocker. When the pause between groups applies,
the sub-agent's tasks SHALL be those of the current group only, and it
stops after the group's last task; otherwise they are all the remaining
tasks. The session re-reads `tasks.md`; it
relays a stop to the user as the skill says, and once the user answers —
or, in a run without a user, once the session has made the most
reasonable assumption — it starts a new sub-agent on the developer's
model, with that answer, for the rest of the current group when the
pause between groups applies, and for all the remaining tasks otherwise;
the session never
implements a task itself while the developer has a model, but in the
fallback below. When every task is checked, the session goes on to the
review and the summary itself. Without a model on the `developer`, the
skill implements in the session.

A sub-agent fails when the platform cannot start it or stops it, or when
its answer reports neither checked tasks nor a stop; a reported stop is
not a failure. A failed sub-agent is retried once, the new one first
inspecting the working tree for work left on the first unchecked task;
after a second failure the session implements the remaining tasks itself
and says so in its summary.

#### Scenario: Implementing a change when only one is active

- **GIVEN** a project with a single active change whose `tasks.md` carries
  two unchecked tasks
- **WHEN** the user types `/compagnon-apply`
- **THEN** the skill implicitly resolves the active change
- **AND** implements the first task, then checks it
- **AND** implements the second task, then checks it

#### Scenario: Resuming after an interruption

- **GIVEN** a `tasks.md` in which the first task is already checked `- [x]`
  and the second is not
- **WHEN** the user types `/compagnon-apply`
- **THEN** the skill skips the already checked task
- **AND** starts with the first unchecked task

#### Scenario: Ambiguity requires an explicit choice

- **GIVEN** two active changes
- **WHEN** the user types `/compagnon-apply` without a name
- **THEN** the skill asks which one to apply, listing both names

#### Scenario: The developer's model implements the tasks

- **GIVEN** a project with `roles: { developer: { model: sonnet } }` and a
  change with three unchecked tasks in a single group
- **WHEN** the user types `/compagnon-apply`
- **THEN** the skill starts one sub-agent on `sonnet` that implements and
  checks the three tasks
- **AND** the session reviews the change's code and writes the summary

#### Scenario: The developer's model implements one group at a time

- **GIVEN** a project with `roles: { developer: { model: sonnet } }`, no
  `apply` key, and a change whose `tasks.md` holds two groups of two
  unchecked tasks each
- **WHEN** the user types `/compagnon-apply`
- **THEN** the skill starts one sub-agent on `sonnet` for the two tasks
  of the first group only
- **AND** once it reports them checked, the session pauses as the pause
  between groups requires, without starting a sub-agent for the second
  group

#### Scenario: The sub-agent stops on an ambiguity

- **GIVEN** a project whose `developer` has a model and `apply: { pause:
  none }`, and a sub-agent that stops on task 2.1 with two
  interpretations
- **WHEN** the user picks one
- **THEN** the session starts a new sub-agent on the developer's model for
  task 2.1 and the tasks after it, with the user's choice

#### Scenario: The sub-agent stops on an ambiguity while the pause applies

- **GIVEN** a project whose `developer` has a model and no `apply` key, a
  change with groups 2 and 3, and a sub-agent that stops on task 2.1 with
  two interpretations
- **WHEN** the user picks one
- **THEN** the session starts a new sub-agent on the developer's model for
  task 2.1 and the rest of group 2 only, with the user's choice
- **AND** pauses after group 2

#### Scenario: The sub-agent cannot be started

- **GIVEN** a project whose `developer` has a model, and a platform that
  fails to start the sub-agent twice
- **WHEN** the user types `/compagnon-apply`
- **THEN** the session implements the remaining tasks itself and its
  summary says the developer's model could not be used

#### Scenario: Without a model, nothing changes

- **GIVEN** a project whose `developer` has no model
- **WHEN** the user types `/compagnon-apply`
- **THEN** the skill implements the tasks in the session, without a
  sub-agent

## ADDED Requirements

### Requirement: The `apply` skill pauses after each group of tasks

When `compagnon status --change <name> --json` gives `apply.pause` as
`group`, or gives no `apply` at all, the `apply` skill SHALL stop once it
has checked the last task of a group — the tasks under one `## N. …`
heading of `tasks.md` — while unchecked tasks remain in a later group. A
group whose tasks were all checked before the run started does not cause
a pause, and a `tasks.md` with a single group, or with no group heading,
never pauses. At the pause, the skill SHALL, in the user's language:

- say which group it finished, and how many groups and tasks remain;
- summarize what the group produced, in a few lines, and how to see it:
  the test or command to run, or what to look at;
- propose a commit message for the group and list the uncommitted files,
  without running any git command that writes. When an earlier group was
  not committed, the skill says that the list also holds that group's
  work, and the message covers every uncommitted group;
- when the current branch is the repository's default branch, recommend
  creating a branch for the change before committing, so that the final
  review still sees every group;
- recommend continuing in a fresh session, because the change's state is
  in `tasks.md` and `review.md` and a fresh session reads only what the
  next group needs;
- end on one request, alone on the last line, quoted: the plain words to
  continue the change, with `/compagnon-apply <name>` as the shortcut.

The skill SHALL then wait for the user. Saying to continue, in this
session or in a new one, resumes at the first unchecked task. The pause
SHALL NOT run the review (`code.review`) or the final summary: they run
once, when every task is checked, as before. They SHALL cover every group
of the change, whichever session implemented it: the review reads the
change's diff, which holds the groups committed on the change's branch
as well as the uncommitted work, and the summary counts the tasks checked
in `tasks.md`, not those of the current session.

When `apply.pause` is `none`, the skill SHALL run through every task
without pausing, as before. In a run without a user — a session told to
ask no question, such as an evaluation run — the skill SHALL NOT pause
whatever `apply.pause` says, and goes on with the next group.

A stop on an ambiguity or a technical blocker keeps its own rules and
takes precedence: the skill does not pause on a group it could not
finish.

#### Scenario: A pause between two groups

- **GIVEN** a project with no `apply` key, and a change whose `tasks.md`
  holds `## 1. Parser` and `## 2. Command`, two unchecked tasks each
- **WHEN** the user asks Claude to implement the change
- **THEN** the skill implements and checks tasks 1.1 and 1.2
- **AND** stops before task 2.1, saying that group 1 is done and one
  group with two tasks remains
- **AND** proposes a commit message and the files changed, without
  committing
- **AND** recommends a fresh session, and its last line is the plain
  request to continue the change with `/compagnon-apply <name>` as the
  shortcut

#### Scenario: Continuing after the pause

- **GIVEN** the same change after the pause, tasks 1.1 and 1.2 checked
- **WHEN** the user, in a new session, asks Claude to continue the change
- **THEN** the skill starts with task 2.1
- **AND** after task 2.2, with every task checked, it runs the review and
  the final summary instead of pausing

#### Scenario: The final review covers a group committed in an earlier session

- **GIVEN** the same change on a branch `feat/parser`, group 1 committed
  there after the pause, and group 2 implemented in a fresh session
- **WHEN** the skill checks task 2.2
- **THEN** its review reads the files of group 1 and of group 2
- **AND** its summary counts four tasks done

#### Scenario: Pausing on the default branch

- **GIVEN** the same change, worked on directly on the repository's
  default branch
- **WHEN** the skill pauses after group 1
- **THEN** it recommends creating a branch for the change before
  committing

#### Scenario: The earlier group was not committed

- **GIVEN** the same change with three groups, the user continuing after
  the pause of group 1 without committing
- **WHEN** the skill pauses after group 2
- **THEN** it lists the uncommitted files of groups 1 and 2, says that
  the list also holds group 1's work, and proposes one message for both

#### Scenario: The project turns the pause off

- **GIVEN** a project with `apply: { pause: none }` and the same change
- **WHEN** the user asks Claude to implement the change
- **THEN** the skill implements the four tasks without pausing, then runs
  the review and the final summary

#### Scenario: A run without a user does not pause

- **GIVEN** a project with no `apply` key, the same change, and a session
  told to ask no question
- **WHEN** the session runs the skill on the change
- **THEN** the skill implements the four tasks without pausing, then runs
  the review and the final summary

#### Scenario: A blocker stops before the end of the group

- **GIVEN** the same change, and task 1.2 blocked by a missing dependency
- **WHEN** the user asks Claude to implement the change
- **THEN** the skill stops on task 1.2 as a blocker, without checking it
- **AND** does not present the pause of group 1

#### Scenario: The rendered skill carries the pause

- **GIVEN** the apply skill as Compagnon renders it
- **WHEN** the test suite of `compagnon-agents` runs
- **THEN** its body reads `apply.pause` from `compagnon status`, pauses
  after a group's last task, proposes a commit message without running
  `git commit`, recommends a fresh session, and does not pause in a run
  without a user

### Requirement: The `propose` skill recommends implementing in a fresh session

The summary of the `propose` skill SHALL say, before its last line, that
the plan is saved in the change's folder and that implementing it in a
fresh session — a new session, or the conversation cleared — avoids
carrying the planning's context into every step of the implementation.
The last line stays the plain request to build the plan, with
`/compagnon-apply` as the shortcut. A plan that stops before its summary
— on a question to the user, or an artifact it cannot write — writes no
summary, so it gives no such advice: there is no error case of its own.

#### Scenario: The summary of a plan

- **GIVEN** a planned change whose artifacts are complete
- **WHEN** the propose skill writes its summary
- **THEN** it recommends implementing the plan in a fresh session, before
  its last line
- **AND** its last line is the plain request to build the plan, with
  `/compagnon-apply` as the shortcut

#### Scenario: The rendered skill carries the recommendation

- **GIVEN** the propose skill as Compagnon renders it
- **WHEN** the test suite of `compagnon-agents` runs
- **THEN** its output section recommends a fresh session for the
  implementation
