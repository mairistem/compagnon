# Review record: collapsible-video-cards

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 A card's player copied as it is would be named by an id that exists only on the training page

```yaml
severity: medium
confidence: high
location: "design.md#Decision: The card is a native `<details>`, holding the same player as the training page"
evidence: |
  The player's attributes and fallback link are those of the video's player
  on `training.md`, copied as they are (in English, the fallback link keeps
  `hreflang="fr"`).
recommendation: Name the card's player one way in design.md, task 1.1 and task 3.1 — `aria-label="<title>"`, as the example shows — and have the extracted check take the expected name as a parameter (the figure's title id on the training page, the title in a card), with a check case for a card player that keeps the training page's `aria-labelledby`. Otherwise two cards of one page (c5 and c6) are unnamed players a screen reader cannot tell apart (WCAG 4.1.2).
raised_by: [skeptic, accessibility]
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "design.md#Decision: The card is a native `<details>`, holding the same player as the training page; tasks.md 1.1, 1.2, 3.1; specs/docs/spec.md (aria-label)"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 Task 2.1 relies on a manual test that the change makes fail

```yaml
severity: medium
confidence: high
location: "tasks.md#2. The manual"
evidence: |
  and by `the_manual_links_to_each_video_and_holds_no_video_element` still passing
recommendation: Update that test to expect two links per video, the training figure's and the card's, and to check on both real editions that each card's link is named by its own title and duration and that the card keeps its training link.
raised_by: [skeptic, tracer]
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 2.1; specs/docs/spec.md scenario The manual holds a link instead of each video"
  - status: fixed
    by: skeptic
```

#### R-skeptic-3 The operations reason says the published files do not change, while the published theme and pages do

```yaml
severity: low
confidence: high
location: "proposal.md#Domains"
evidence: |
  - [ ] operations — the deployment and the published files do not change
recommendation: Name what stays the same — `.github/workflows/docs.yml` and the release's files — here and in Impact.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: product
    ref: "proposal.md#Domains and #Impact"
  - status: fixed
    by: skeptic
```

### accessibility

#### R-accessibility-1 Two cards of one page would have the same training link text for different targets

```yaml
severity: medium
confidence: low
location: "specs/docs/spec.md#Requirement: Each page points to its video where it helps"
evidence: |
  leads to the video's summary and to the whole training: "Summary and the
  whole training" in English, « Le résumé et toute la formation » in
  French.
recommendation: "Put the video's title in the link text (« Lire le plan : le résumé et toute la formation ») and check that text, so a links list tells the two cards of review-a-plan and build-and-file apart (WCAG 2.4.4)."
history:
  - status: open
    by: accessibility
  - status: fixed
    by: qa
    ref: "specs/docs/spec.md requirement Each page points to its video where it helps; design.md example; tasks.md 1.2"
  - status: fixed
    by: accessibility
```

#### R-accessibility-2 The card's state and name are checked only on screen, not in the accessibility tree

```yaml
severity: low
confidence: low
location: "tasks.md#4. Verification"
evidence: |
  the card opens with Enter and Space from the keyboard; the video plays; closing the card, by click and by keyboard, pauses it
recommendation: Have 4.1 check that each summary is a collapsed then expanded control named by its line, the Tab order summary → player → training link once open, and the summary's focus outline in both themes.
history:
  - status: open
    by: accessibility
  - status: fixed
    by: lead
    ref: "tasks.md 4.1"
  - status: fixed
    by: accessibility
```

### performance

#### R-performance-1 The browser check covers only the video file, not the title card being the only file a card adds

```yaml
severity: low
confidence: high
location: "tasks.md#4. Verification"
evidence: |
  route the video URLs to a local file and see: no request for `compagnon-c5.mp4` before play;
recommendation: List every request before play and assert each closed card adds exactly one, for its own `compagnon-cN.jpg`, printing its size, and none for any `.mp4`.
history:
  - status: open
    by: performance
  - status: fixed
    by: lead
    ref: "tasks.md 4.1"
  - status: fixed
    by: performance
```
