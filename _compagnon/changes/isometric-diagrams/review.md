# Review record: isometric-diagrams
<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 The requirement demanded contrast for the grid while the scenario and design exempt it

```yaml
severity: medium
confidence: high
location: "specs/docs/spec.md#Requirement: The documentation's diagrams are accessible in every rendering"
evidence: |
  outlines — in both themes; the grid and the shadow are decoration, carry
recommendation: Make the requirement agree with the scenario and the design — text on faces at 4.5:1, outlines and rails at 3:1, grid and shadow exempt as decoration, faces not treated as lines.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "specs/docs/spec.md — the requirement now lists faces, accents, rails and outlines, and exempts the grid and the shadow"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 The isometric-style requirement was mostly unverifiable; only a class name was checked

```yaml
severity: medium
confidence: high
location: "specs/docs/spec.md#Requirement: The documentation's diagrams are accessible in every rendering"
evidence: |
  can observe is required of every diagram: its `<svg>` declares a grid
recommendation: Keep as MUST what a check can observe (family class, grid pattern, isometric transform, no gradient/blur/filter) and tie the subjective parts to the approved mockup.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/docs/spec.md, design.md#Decision: The checks follow the spec, not the drawing, tasks.md 2.2 — grid pattern and matrix(0.866 face are now required and checked; the look is held by the mockup"
  - status: fixed
    by: skeptic
```

#### R-skeptic-3 Tasks 2.2, 3.1 and 3.2 could not meet their own verification

```yaml
severity: medium
confidence: high
location: "tasks.md#2. Tokens and checks"
evidence: |
  while group 3 is under way, the family check skips the pages of a `NOT_YET_ISOMETRIC` list
recommendation: Make each task's verification pass when the task is done, by a temporary allow-list emptied by group 3 or by moving the corpus-wide check after 3.3.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: developer
    ref: "tasks.md 2.2, 3.1, 3.3 — NOT_YET_ISOMETRIC list emptied page by page and removed in 3.3"
  - status: fixed
    by: skeptic
```

#### R-skeptic-4 A missing --dg-grid or --dg-shadow token would not be caught

```yaml
severity: medium
confidence: high
location: "design.md#Decision: The checks follow the spec, not the drawing"
evidence: |
  A new `missing_tokens` check reads each theme of the four sources and
recommendation: Check that every --dg-* token is defined in each theme of the four sources, with a unit test where a theme without --dg-shadow fails.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "design.md, specs/docs/spec.md (scenario on missing colors), tasks.md 2.1 — missing_tokens with its unit test"
  - status: fixed
    by: skeptic
```

#### R-skeptic-5 The proposal called the shadow "soft" while the spec requires a flat one

```yaml
severity: low
confidence: high
location: "proposal.md#What Changes"
evidence: |
  rounded pills for named items, and a flat drop shadow
recommendation: Write "a flat drop shadow" in the proposal.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "proposal.md — a flat drop shadow (no blur)"
  - status: fixed
    by: skeptic
```

### accessibility

#### R-accessibility-1 Nothing checked that a face's label uses the text color made for that face

```yaml
severity: medium
confidence: low
location: "design.md#Decision: The checks follow the spec, not the drawing"
evidence: |
  group `<g class="face coral|yellow|green">` not filled with
recommendation: Tie each label to its face in diagram_problems (on-accent on coral, yellow, green; on-navy on navy), with a unit test where a navy face holds an ink label.
history:
  - status: open
    by: accessibility
  - status: fixed
    by: architect
    ref: "design.md, specs/docs/spec.md, tasks.md 2.2 — face-label rule and its unit test"
  - status: fixed
    by: accessibility
```

#### R-accessibility-2 Yellow, green and filled or hollow markers had no meaning stated in words

```yaml
severity: medium
confidence: low
location: "design.md#Decision: A family per diagram, chosen by what it shows"
evidence: |
  Yellow, green and the filled or hollow rail markers are decoration unless
recommendation: State that these codes are decoration, or that any meaning they carry is also a visible word and in the aria-label and figcaption, and apply it on the mockup first.
history:
  - status: open
    by: accessibility
  - status: fixed
    by: architect
    ref: "design.md, specs/docs/spec.md (meaning also said in words), tasks.md 1.1"
  - status: fixed
    by: accessibility
```

#### R-accessibility-3 Slanted small-capital labels had no minimum rendered size

```yaml
severity: low
confidence: low
location: "design.md#Decision: Faces are drawn flat in three fixed isometric transforms"
evidence: |
  Node names (the word that identifies a step, a file or a crate) stay
recommendation: Keep node names upright, set a minimum size for slanted cap labels, and check legibility at 360 px in the Playwright screenshots.
history:
  - status: open
    by: accessibility
  - status: fixed
    by: architect
    ref: "design.md (upright names at 15 units, cap labels at 13), tasks.md 1.1 (legible at 360 px)"
  - status: fixed
    by: accessibility
```
