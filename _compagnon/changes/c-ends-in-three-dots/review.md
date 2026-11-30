# Review record: c-ends-in-three-dots

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 The grep checks of tasks 2.4 and 3.3 could never return nothing

```yaml
severity: medium
confidence: high
location: "tasks.md#3. The manual and the guard"
evidence: |
  - [ ] 3.3 Check that `M180.82,177.71 A82,82 0 1 1 180.82,72.29` no longer appears in the product, verified by `git grep -n 'M180.82,177.71' -- . ':!_compagnon/changes'` returning nothing (the archive and this change's own plan quote it on purpose)
recommendation: Scope both greps so they can pass — exclude `target/` and `_compagnon/changes/` (the change's own plan quotes the old path and 1188), and for 1188 list the files the grep covers (Cargo.lock holds a checksum with 1188). As first written, 3.3 grepped the whole tree outside the archive and 2.4 grepped `1188` outside the archive and `evals/`, both bound to match the plan itself.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 2.4 and 3.3 use `git grep` scoped to the product files"
  - status: fixed
    by: skeptic
```

### accessibility

#### R-accessibility-1 The 16 px check does not render the favicon on the backgrounds it is shown on

```yaml
severity: low
confidence: low
location: "tasks.md#4. Release and verification"
evidence: |
  the favicon at 16 px on a light (#ffffff) and a dark (#202124) tab-bar background
recommendation: In task 4.2, also render `docs/theme/favicon.svg` at 16 px on a light tab-bar background and a dark one (about #202124), and record the result; if the C does not read on dark browser chrome, consider a `prefers-color-scheme: dark` rule inside the favicon turning the stroke white.
history:
  - status: open
    by: accessibility
  - status: fixed
    by: lead
    ref: "tasks.md 4.2 renders the favicon on both tab-bar backgrounds"
    note: The rendering is added. A dark-scheme rule in the favicon is not planned — the request asks for a favicon identical to the light mark, unchanged from today's single version; the result of 4.2 is reported to the user, who decides.
  - status: fixed
    by: accessibility
```
