## ADDED Requirements

### Requirement: The `propose` skill offers to split a change that is too large

Once the proposal is written, and before it writes the specs, the
`propose` skill SHALL estimate three sizes of the change from the
proposal and its investigation of the code: the scenarios its delta
specs will hold, the groups of tasks of its `tasks.md`, and the files of
the project its implementation will touch. It SHALL compare each
estimate with the limit `compagnon status --change <name> --json` gives
under `size.limits`, the limits the change's schema declares under
`fits:`. A size whose limit is `null` is not compared, and when
`size.limits` is `null` the skill SHALL NOT check the size at all.

When at least one estimate exceeds its limit, the skill SHALL stop before
writing the specs and, in the user's language:

- give each estimate that exceeds its limit, with the limit;
- propose a split into two or more parts, in the order to build them,
  each with its scope in one or two sentences and its estimated size,
  each under every limit when the scope allows it: the first part is the
  current change, under its existing name; each later part gets a new
  kebab-case name;
- end on one request, alone on the last line, quoted: the plain words to
  split the change as proposed; name keeping the change whole as the
  other choice, before that line.

When the user chooses to split, the skill SHALL rewrite the proposal so
that the current change covers the first part only, list the other parts
under its Impact as later changes, each with its name and scope, and go
on writing the plan of the first part. It SHALL NOT create the other
changes. When the user chooses to keep the change whole, the skill SHALL
go on, and its summary SHALL say that the change was kept whole above
its limits.

Once `tasks.md` is written, the skill SHALL read the measured size of
the change, `size` in `compagnon status --change <name> --json`. When a
measured size exceeds its limit and the user did not choose to keep the
change whole, the summary SHALL list it under **To decide**, with the
split it would suggest.

In a run without a user — a session told to ask no question, such as an
evaluation run — the skill SHALL NOT stop on size: it goes on writing
the plan whole, and its summary reports each estimate or measure that
exceeds its limit.

When every estimate and every measure is within its limit, the summary
SHALL NOT mention the size, its limits or that it is within them; it MAY
say into how many groups of tasks the work is split, once `tasks.md` is
written.

#### Scenario: A change within its limits

- **GIVEN** a change using the built-in `spec-driven` schema, and a
  request whose proposal leads the skill to estimate 20 scenarios,
  4 groups and 12 files
- **WHEN** the user asks Claude to plan it
- **THEN** the skill writes the specs, the design and the tasks without
  stopping on size
- **AND** its summary mentions neither the size, nor the limits, nor that
  the change is within them
- **AND** its summary may say that the work is split into 4 groups of
  tasks

#### Scenario: A change estimated too large

- **GIVEN** a change using the built-in `spec-driven` schema, and a
  request whose proposal leads the skill to estimate 150 scenarios
  and 16 groups
- **WHEN** the user asks Claude to plan it
- **THEN** the skill writes the proposal, then stops before writing the
  specs
- **AND** gives the estimates of 150 scenarios and 16 groups against the
  limits of 60 and 10
- **AND** proposes at least two changes, each with a name, a scope and an
  estimated size
- **AND** its last line is the plain request to split the change as
  proposed

#### Scenario: Only the files exceed their limit

- **GIVEN** a change using the built-in `spec-driven` schema, and a
  request whose proposal leads the skill to estimate 30 scenarios,
  6 groups and 55 files
- **WHEN** the user asks Claude to plan it
- **THEN** the skill stops before writing the specs, gives the estimate
  of 55 files against the limit of 40, and proposes a split

#### Scenario: The user splits the change

- **GIVEN** the skill stopped on the change `debt-v2` estimated too large,
  proposing the summary screens as its first part, under the name
  `debt-v2`, then the detail screens as `debt-detail-v2`
- **WHEN** the user asks to split it as proposed
- **THEN** the proposal of `debt-v2` covers the summary screens only, and
  lists `debt-detail-v2` under its Impact as a later change, with its
  scope
- **AND** the skill writes the plan of that first part
- **AND** creates no other change folder

#### Scenario: The user keeps the change whole

- **GIVEN** the skill stopped on a change estimated too large
- **WHEN** the user asks to keep it whole
- **THEN** the skill writes the whole plan
- **AND** its summary says that the change was kept whole above its
  limits, and lists no size item under **To decide**

#### Scenario: The measure exceeds a limit the estimate did not

- **GIVEN** a change estimated at 40 scenarios, whose written specs hold
  72 scenarios, with the default limits
- **WHEN** the skill writes its summary
- **THEN** **To decide** lists the 72 scenarios against the limit of 60,
  with the split the skill would suggest

#### Scenario: A run without a user does not stop on size

- **GIVEN** a session told to ask no question, and a request estimated at
  150 scenarios
- **WHEN** the session runs the propose skill
- **THEN** the skill writes the whole plan without stopping
- **AND** its summary reports the estimate against its limit

#### Scenario: A schema without limits

- **GIVEN** a change using a project schema without `fits:`, and a
  request whose proposal leads the skill to estimate 150 scenarios
- **WHEN** the user asks Claude to plan it
- **THEN** the skill writes the whole plan without stopping on size, and
  its summary does not mention the size

#### Scenario: The rendered skill carries the size check

- **GIVEN** the propose skill as Compagnon renders it
- **WHEN** the test suite of `compagnon-agents` runs
- **THEN** its body estimates the size after the proposal and before the
  specs, compares it with `size.limits`, offers a split with a plain
  request on the last line, reads the measured `size` once the tasks are
  written, and does not stop in a run without a user
