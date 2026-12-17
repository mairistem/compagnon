# Review record: review-mode-per-role

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 The planned mixed run never puts both modes in one step

```yaml
severity: medium
confidence: high
location: "tasks.md#3. The skills"
evidence: |
  one mixed run with `--fixture-config` setting `roles: { newcomer: { review: isolated } }` on the newcomer's cases
recommendation: "The eval runner turns every other role off, so the newcomer reviews alone and no step mixes both modes; check the mixed step where two roles are active, and say what the record must show for each."
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 3.3: a manual check of a mixed step in a session, with the newcomer isolated and security inline, and what each role's section must show; 3.2 keeps the quality comparison"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 `Reviewed:` with a fallback is unspecified and can mislead

```yaml
severity: medium
confidence: high
location: "specs/review-record/spec.md#Requirement: The record says how each step was reviewed"
evidence: |
  one line `Reviewed: inline.` or `Reviewed: isolated.`, the role's mode
recommendation: "Say whether `Reviewed:` records the configured mode or the mode the role ran in, and add scenarios for a fallback inside a mixed step."
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/review-record and specs/skills: `Reviewed:` records the mode the role ran in; a role that fell back inline in an inline step writes `Fallback:` and no `Reviewed:`; scenario 'A role that fell back in a mixed step'"
  - status: fixed
    by: skeptic
```

#### R-skeptic-3 Security left unticked though the plan widens when the Agent tool is pre-approved

```yaml
severity: medium
confidence: high
location: "proposal.md#Domains"
evidence: |
  - [ ] security
recommendation: "Tick security: a role's `review: isolated` becomes a new trigger for pre-approving the sub-agent tool."
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "proposal.md#Domains: security ticked"
  - status: fixed
    by: skeptic
```

#### R-skeptic-4 The Why is a cost saving, but the measure checks quality only

```yaml
severity: low
confidence: low
location: "design.md#Decision: Measured as decision 0008 requires"
evidence: |
  compared with `compare --quality-only` to the baseline, shows the text
recommendation: "Record the mixed step's cost, or say this change only adds a setting and does not itself aim at consumption."
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "design.md#Decision: Measured as decision 0008 requires: the change adds a setting and does not aim at consumption, as decision 0011 did; task 3.3 reports a mixed session's cost"
  - status: fixed
    by: skeptic
```

#### R-skeptic-5 Performance left unticked though the change exists to cut review cost

```yaml
severity: low
confidence: low
location: "proposal.md#Domains"
evidence: |
  - [ ] performance
recommendation: "Tick performance, or say why that domain is not touched."
history:
  - status: open
    by: skeptic
  - status: disputed
    by: product
    note: "The performance domain is the product's speed under data and load; this change leaves it untouched, and token cost changes only when a project opts in, reported in the pull request. The reason is now on the domain's line."
  - status: rejected
    by: skeptic
```

### security

No finding.

### migration

#### R-migration-1 The release note does not say which `compagnon_version` to require

```yaml
severity: low
confidence: high
location: "proposal.md#Release note"
evidence: |
  others. An older Compagnon warns about the new key: raise
  `compagnon_version` before using it, and run `compagnon update` so
recommendation: "Name the minimum version (this release) and the CI pin, in the note and the design's Migration Plan."
history:
  - status: open
    by: migration
  - status: fixed
    by: product
    ref: "proposal.md#Release note and design.md#Migration Plan: raise `compagnon_version` to this release and the CI `COMPAGNON_VERSION=` pin"
  - status: fixed
    by: migration
```
