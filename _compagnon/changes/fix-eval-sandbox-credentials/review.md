# Review record: fix-eval-sandbox-credentials

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 Task 1.3's dummy API key would break the model call the check depends on

```yaml
severity: medium
confidence: high
location: "tasks.md#1. The setting"
evidence: |
  1.3 Check that each version applies the entry: with a dummy `ANTHROPIC_API_KEY` in the environment, a sandboxed shell command run under the setting reports the variable as unset.
recommendation: Use the real key, with a sandboxed command that prints only whether the variable is set, never its value (for example `echo ${ANTHROPIC_API_KEY:+set}`), so that a version ignoring the entry leaks nothing into the transcript; state the exact command and the expected output.
raised_by: [skeptic, security]
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 1.3: the real key, a command that prints only `key:` or `key:set`, the expected output, and the user asked first"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 The design and the tasks disagree on what happens if 2.1.289 ignores the entry

```yaml
severity: low
confidence: high
location: "design.md#Risks / Trade-offs"
evidence: |
  readable by sandboxed commands] → task 1.3 checks it with a sandboxed
  command that prints whether the variable is set; if it is, the pin is
  raised to the first version that applies it, in its own task, and the
recommendation: Use one outcome in both files — stop and leave raising the pin to the user — and say the edit is not merged in that case.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "design.md#Risks / Trade-offs: stop, do not merge, raising the pin is the user's decision — as in tasks.md 1.3 and the Non-Goals"
  - status: fixed
    by: skeptic
```

#### R-skeptic-3 The Why claims no change can be measured, but the pinned version still works

```yaml
severity: low
confidence: high
location: "proposal.md#Why"
evidence: |
  string"), so no role change can be measured, as decision 0008 requires.
recommendation: Narrow the Why to runs on a Claude Code newer than the pin, which contributors cannot be expected to avoid, or say why installing the pinned version is not enough.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "proposal.md#Why: narrowed to a Claude Code newer than the pinned 2.1.289"
  - status: fixed
    by: skeptic
```

### security

No finding.
