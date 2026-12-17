## ADDED Requirements

### Requirement: `compagnon review` says whether the record is settled

`compagnon review --json` SHALL carry, in its `archive` object,
`settled` and `pending`. `pending` SHALL list each finding reported to
the human — confidence `high`, last status not `rejected` — of severity
`medium` or `high` that still awaits someone, with its `id` and its `awaiting` (`author`, `reviewer` or
`human`), in record order. `settled` SHALL be `true` when the record
lets the change be archived (`archive.ready`) and `pending` is empty,
`false` otherwise. A finding with confidence `low`, or with severity
`low`, is never pending. The
human output SHALL say, after whether the record lets the change be
archived, whether it is settled, naming each pending finding. Both
fields are additive.

#### Scenario: A record whose findings are all settled

- **GIVEN** a record with both steps, one finding `fixed` and verified by
  its reviewer and one `rejected`
- **WHEN** the user runs `compagnon review --change <change> --json`
- **THEN** `archive.settled` is `true` and `archive.pending` is empty

#### Scenario: A medium finding still open

- **GIVEN** a record with both steps and one `medium` finding `open`,
  confidence `high`
- **WHEN** the user runs `compagnon review --change <change> --json`
- **THEN** `archive.ready` is `true`, `archive.settled` is `false`
- **AND** `archive.pending` holds that finding with `awaiting: author`

#### Scenario: A fix not yet verified

- **GIVEN** a record whose only finding, of severity `medium`, is `fixed`
  by the developer and not yet re-checked by its reviewer
- **WHEN** the user runs `compagnon review --change <change> --json`
- **THEN** `archive.settled` is `false` and the finding is pending with
  `awaiting: reviewer`

#### Scenario: A low-confidence finding is never pending

- **GIVEN** a record with both steps whose only finding is `open` with
  confidence `low`
- **WHEN** the user runs `compagnon review --change <change> --json`
- **THEN** `archive.settled` is `true`

#### Scenario: A low-severity finding is never pending

- **GIVEN** a record with both steps whose only finding is `open`, with
  severity `low` and confidence `high`
- **WHEN** the user runs `compagnon review --change <change> --json`
- **THEN** `archive.settled` is `true`
- **AND** the finding is still listed with `reported: true`

#### Scenario: A record that does not let the change be archived

- **GIVEN** a change whose roles are active at `code.review` and that has
  no `review.md`
- **WHEN** the user runs `compagnon review --change <change> --json`
- **THEN** `archive.ready` and `archive.settled` are `false`
