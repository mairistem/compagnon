# Review record: embed-training-videos
<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 The new French wording contradicts the lexicon requirement, left unmodified

```yaml
severity: medium
confidence: high
location: "specs/docs/spec.md#Requirement: The French edition uses the training's words"
evidence: |
  change as the training says them: « Le plan est bon, implémente-le. » and
  « Le changement est terminé, archive-le. ». They MUST NOT give the earlier
recommendation: The main requirement "The French edition speaks French" maps change → « modification » and gives « réalise la modification » as the example request, which this requirement now bans. Add a MODIFIED version of that requirement stating that « changement » is French and replacing the example with « Le plan est bon, implémente-le. », and correct the design's sentence on the lexicon.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/docs/spec.md#Requirement: The French edition speaks French (MODIFIED), design.md#Decision: The French wording follows the videos"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 Each video's section is required by the spec, but no task checks it

```yaml
severity: low
confidence: high
location: "design.md#Decision: The checks read the placement table from one constant"
evidence: |
  without becoming brittle, the section is checked by reading.
recommendation: Add the reading of the 24 placements (chapter and section) to a task's verification, or make the section guidance rather than a SHALL.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "tasks.md 7.1 lists the 24 placements against the table"
  - status: fixed
    by: skeptic
```

### accessibility

#### R-accessibility-1 The video's title is not tied to its figure or its player

```yaml
severity: medium
confidence: high
location: "design.md#Decision: One static figure per video, written in the chapter"
evidence: |
  <figcaption>Vidéo · 1 min 54</figcaption>
recommendation: A figure takes its name from its figcaption, which holds only the duration, and the video element has no name; a screen reader on review-a-plan hears "Vidéo · 1 min 54" then "Vidéo · 1 min 06". Put the title in the figcaption with the duration (and the "in French" note), give it an id, add aria-labelledby on the video, name the video in the fallback link, and update video_problems and without_videos accordingly.
history:
  - status: open
    by: accessibility
  - status: fixed
    by: architect
    ref: "design.md#Decision: One static figure per video, written in the chapter; specs/docs/spec.md; tasks.md 2.1"
  - status: fixed
    by: accessibility
```

#### R-accessibility-2 A short summary is presented as the videos' text alternative, with no transcript

```yaml
severity: medium
confidence: low
location: "design.md#Goals / Non-Goals"
evidence: |
  text alternative); changing the wording of the skills themselves.
recommendation: With burned-in subtitles, a 40-120 word summary is not an equivalent media alternative where the narration does not describe the on-screen actions (WCAG 1.2.3). Either confirm the narration describes every action, or give each video a full transcript from its subtitles with the on-screen actions added.
history:
  - status: open
    by: accessibility
```

#### R-accessibility-3 The verification does not check keyboard or screen-reader use of the video figure

```yaml
severity: low
confidence: high
location: "tasks.md#7. Verification"
evidence: |
  each video figure renders, the `<video>` element loads nothing before play
recommendation: Add to 7.1 a keyboard pass (Tab reaches each player in order, focus visible in light and dark, Space plays), an accessibility-tree check (each figure and video named by its title, English video lang="fr"), and the contrast of the figure's text against its frame in both themes.
history:
  - status: open
    by: accessibility
  - status: fixed
    by: lead
    ref: "tasks.md 7.1"
  - status: fixed
    by: accessibility
```

#### R-accessibility-4 The manual's link text starts with a bare "▶" and does not say the video is in French

```yaml
severity: low
confidence: high
location: "design.md#Decision: The renderer turns `<video>` into a link, for the HTML manual and `--print`"
evidence: |
  `<video …>…</video>` element becomes `<a href="SRC">▶ TITLE (DURATION)</a>`,
recommendation: >-
  Hide the symbol from assistive technology and put words in the link, "Watch the video: TITLE (DURATION, in French)" in English and « Voir la vidéo : TITRE (DURÉE) » in French.
history:
  - status: open
    by: accessibility
  - status: fixed
    by: architect
    ref: "design.md#Decision: The renderer turns `<video>` into a link; specs/docs/spec.md; tasks.md 3.1"
  - status: fixed
    by: accessibility
```

### ops

#### R-ops-1 No size budget for the videos against the GitHub Pages limits

```yaml
severity: medium
confidence: low
location: "design.md#Decision: The site copies the release's files at build time and serves them from its own address"
evidence: |
  `gh release download formation-v1 --dir site/videos` for the twelve videos
recommendation: Record the release's total size, set a budget under the Pages limits (1 GB site, 100 GB/month soft bandwidth), check the site's size after the download and fail with the measured size and the budget, and add the risk.
history:
  - status: open
    by: ops
  - status: fixed
    by: architect
    ref: "design.md#Risks / Trade-offs; tasks.md 1.1 and 6.2"
  - status: fixed
    by: ops
```
