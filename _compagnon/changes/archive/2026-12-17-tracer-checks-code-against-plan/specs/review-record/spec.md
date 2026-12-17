## MODIFIED Requirements

### Requirement: `compagnon archive` refuses a change whose review is not settled

Before moving a change, and after the validation pre-flight, `compagnon
archive` SHALL refuse with the stable code `review_blocked`, writing and
moving nothing, when, for `plan.challenge` or `code.review`, at least one
role is active for the change and the record does not exist
(`review_record_missing`) or has no section for that step
(`review_step_missing`); or when a `high` finding's status is `open` or
`disputed` (`review_unresolved`); or when the record's format is newer
than this Compagnon reads (`review_format_unsupported`). The message names
each reason and points to `compagnon review`. A step with no active role
needs no section. `compagnon sync` is not affected.

#### Scenario: A high finding still open

- **GIVEN** a change whose record holds a `high` finding `open`
- **WHEN** the user runs `compagnon archive --change <change> --json`
- **THEN** the command fails with the code `review_blocked`
- **AND** the message names the finding and `compagnon review`
- **AND** the change is still in `_compagnon/changes/`

#### Scenario: An accepted risk lets the change go

- **GIVEN** a change whose only `high` finding is `accepted-risk` by
  `human` with a justification, and whose record has both steps
- **WHEN** the user runs `compagnon archive`
- **THEN** the change is archived with its `review.md`

#### Scenario: No record for a reviewed step

- **GIVEN** a change whose roles are active at `code.review` and that has
  no `review.md`
- **WHEN** the user runs `compagnon archive`
- **THEN** the command fails with `review_blocked`, naming
  `review_record_missing`

#### Scenario: Every review role turned off

- **GIVEN** a change whose `change.yaml` sets `skeptic`, `newcomer` and
  `tracer` to `never` and whose proposal ticks no domain, without
  `review.md`
- **WHEN** the user runs `compagnon archive`
- **THEN** the change is archived

#### Scenario: Sync does not look at the record

- **GIVEN** a change with a `high` finding `open`
- **WHEN** the user runs `compagnon sync`
- **THEN** the specs are merged

### Requirement: Every role active at a recorded step has its section

When the record has a step's section, validation SHALL report the error
`review_role_missing` for each role `compagnon roles --at <step> --change
<change>` returns that has no section under it, or whose section says
`Disabled by configuration.`. A role inactive at the step may have a
section or none.

#### Scenario: An active expert without a section

- **GIVEN** a change whose proposal ticks `security`, and whose record's
  `## plan.challenge` holds only `### skeptic`
- **WHEN** the user runs `compagnon validate <change>`
- **THEN** a `review_role_missing` error names `security` and
  `plan.challenge`

#### Scenario: A role disabled by configuration

- **GIVEN** a configuration with `roles: { newcomer: never }` and a record
  whose `## code.review` holds `### newcomer` saying
  `Disabled by configuration.`
- **WHEN** the user runs `compagnon validate <change>`
- **THEN** no review finding is reported

#### Scenario: A record written before the tracer reviewed the code

- **GIVEN** a change whose record's `## code.review` holds `### newcomer`
  and no `### tracer`, with the default configuration
- **WHEN** the user runs `compagnon validate <change>`
- **THEN** a `review_role_missing` error names `tracer` and `code.review`
- **AND** `compagnon archive` refuses the change through its validation
  pre-flight

#### Scenario: The way out for a change reviewed before the tracer

- **GIVEN** the same change, whose `change.yaml` now sets
  `roles: { tracer: never }`
- **WHEN** the user runs `compagnon validate <change>`, then
  `compagnon archive`
- **THEN** no review finding is reported, and the change is archived
