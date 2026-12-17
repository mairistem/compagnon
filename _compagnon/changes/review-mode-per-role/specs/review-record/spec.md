## MODIFIED Requirements

### Requirement: The record says how each step was reviewed

Under a step heading, before its first role, the record MAY hold the
line `Mode: inline.` or `Mode: isolated.`, and any number of lines
`Summarized: <what was summarized>`. Under a role heading, it MAY hold
one line `Reviewed: inline.` or `Reviewed: isolated.`, the mode the role
actually ran in when it differs from the step's, and one line `Fallback:
<why the role ran inline>`. A role set to `isolated` that fell back
inline in an inline step therefore writes `Fallback:` and no
`Reviewed:` line. A final period is
optional. Validation SHALL report as `review_invalid` a `Mode:` or
`Reviewed:` line whose value is neither `inline` nor `isolated`, naming
both, and a step or role holding two `Mode:`, two `Reviewed:` or two
`Fallback:` lines. These lines do not
change the role's state: a role still holds findings, `No finding.` or
`Disabled by configuration.`.

`compagnon review --json` SHALL give each step `mode` (`null` when not
written) and `summarized` (the texts, in file order), and each role
`reviewed` and `fallback` (`null` when not written). A Compagnon that
does not know the `Reviewed:` line ignores it, as any line of a role's
section it does not read. The human output SHALL print them.

#### Scenario: An isolated step with a summary and a fallback

- **GIVEN** a record whose `## code.review` starts with `Mode:
  isolated.` and `Summarized: src/big.rs, diff over the limit.`, and
  whose `### newcomer` says `Fallback: the sub-agent timed out twice.`
  then `No finding.`
- **WHEN** the user runs `compagnon review --json`
- **THEN** the step has `mode: "isolated"` and `summarized: ["src/big.rs,
  diff over the limit"]`
- **AND** the `newcomer` role has `fallback: "the sub-agent timed out
  twice"` and `state: "no-finding"`

#### Scenario: A record written before isolated review

- **GIVEN** a record without `Mode:`, `Summarized:` or `Fallback:` lines
- **WHEN** the user runs `compagnon review --json`
- **THEN** each step has `mode: null` and `summarized: []`, and each role
  `fallback: null` and `reviewed: null`

#### Scenario: An unknown mode in the record

- **GIVEN** a record whose `## plan.challenge` holds `Mode: parallel.`
- **WHEN** the user runs `compagnon validate <change>`
- **THEN** a `review_invalid` error at that line names `inline` and
  `isolated`

#### Scenario: A role reviewed in the other mode

- **GIVEN** a record whose `## code.review` says `Mode: inline.` and
  whose `### newcomer` says `Reviewed: isolated.` then `No finding.`
- **WHEN** the user runs `compagnon review --json`
- **THEN** the step has `mode: "inline"`, the `newcomer` role
  `reviewed: "isolated"` and `state: "no-finding"`

#### Scenario: An unknown mode for a role

- **GIVEN** a record whose `### skeptic` says `Reviewed: parallel.`
- **WHEN** the user runs `compagnon validate <change>`
- **THEN** a `review_invalid` error at that line names `inline` and
  `isolated`

#### Scenario: A role with two `Reviewed:` lines

- **GIVEN** a record whose `### newcomer` says `Reviewed: isolated.` then
  `Reviewed: inline.`
- **WHEN** the user runs `compagnon validate <change>`
- **THEN** a `review_invalid` error names the second line

#### Scenario: The human output names a role's mode

- **GIVEN** the record of "A role reviewed in the other mode"
- **WHEN** the user runs `compagnon review`
- **THEN** the `newcomer` line says it was reviewed isolated

#### Scenario: A role that fell back in a mixed step

- **GIVEN** a record whose `## code.review` says `Mode: inline.` and
  whose `### newcomer` says `Fallback: the sub-agent timed out twice.`
  then `No finding.`, with no `Reviewed:` line
- **WHEN** the user runs `compagnon review --json`
- **THEN** the `newcomer` role has `reviewed: null` and `fallback: "the
  sub-agent timed out twice"`
