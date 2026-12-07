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

## code.review

Mode: isolated.
Summarized: none — each of the fifteen files the material marked to summarize had a diff short enough (57 KB in all) to be handed to the reviewers verbatim, which is what a summary would have returned.

### accessibility

#### R-accessibility-5 The English player is declared French, so its English name and fallback link are too

```yaml
severity: low
confidence: low
location: "docs/en/src/introduction.md:36"
evidence: |
  <video controls preload="none" width="1920" height="1080" lang="fr" aria-labelledby="video-c0" src="https://mairistem.github.io/compagnon/videos/compagnon-c0.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c0.mp4">Download the video “Introduction”</a></video>
recommendation: >-
  `lang` on `<video>` sets the language of the element's own text (its fallback and the name it takes), not of the media: a screen reader may read the English title with a French voice (WCAG 3.1.2). Remove `lang="fr"` from the eleven English players, the figcaption already saying the video is in French; carry the media's language as `hreflang="fr"` on the fallback link.
history:
  - status: open
    by: accessibility
  - status: fixed
    by: developer
    ref: "a445af5"
  - status: fixed
    by: accessibility
```

### ops

#### R-ops-2 The release download step has no timeout

```yaml
severity: low
confidence: low
location: ".github/workflows/docs.yml:51"
evidence: |
        - name: Add the training's videos from the formation-v1 release
recommendation: >-
  Add `timeout-minutes` (for example 10) to the step: a stalled download of about 100 MB then fails fast with a clear cause instead of holding the job until the runner's 360-minute default, the deployment silently blocked.
history:
  - status: open
    by: ops
  - status: fixed
    by: developer
    ref: "a445af5"
  - status: fixed
    by: ops
```

#### R-ops-3 The pre-merge release check still lists thirteen files, not the twenty-five the deployment now requires

```yaml
severity: low
confidence: high
location: "tasks.md#1. Prerequisite"
evidence: |
  Check that the `formation-v1` release of `mairistem/compagnon` holds `compagnon-c0.mp4` to `compagnon-c11.mp4` and `compagnon-aide-memoire.pdf`
recommendation: >-
  List the twelve compagnon-c*.jpg title cards too in task 1.1 and 6.2 (twenty-five files), or a maintainer can pass a release without posters and every main deployment then stops on "missing from formation-v1: compagnon-c0.jpg".
history:
  - status: open
    by: ops
  - status: fixed
    by: developer
    ref: "tasks.md 1.1 and 6.2 name the twenty-five files"
  - status: fixed
    by: ops
```

### newcomer

#### R-newcomer-1 without_videos parses the figure with long split_once chains and never states the caption layout it relies on

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs.rs:113-124"
evidence: |
          let duration = caption.rsplit_once(", ").map(|(_, d)| d.trim());
recommendation: >-
  Add a private `between(text, open, close)` helper in docs.rs (docs_checks.rs is test-only, so its helper cannot be shared), read src, caption and title with it one line each, move the wording into `video_link_text(lang, name, duration)`, and state in a comment that the duration is the caption's last item after a comma.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "a445af5"
  - status: fixed
    by: newcomer
```

#### R-newcomer-2 Test helper video_figure takes a bare boolean

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:2484"
evidence: |
      fn video_figure(file: &str, title: &str, duration: &str, english: bool) -> String {
recommendation: Pass the `Lang` instead of a boolean, and let the doc comment name every parameter.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "a445af5"
  - status: fixed
    by: newcomer
```

#### R-newcomer-3 The test's name lists two of the four defects it checks

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:2513"
evidence: |
      fn a_video_without_its_summary_or_autoloading_is_caught() {
recommendation: Rename it after every case it checks, for example `each_missing_part_of_a_video_figure_is_caught`.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "a445af5"
  - status: fixed
    by: newcomer
```

#### R-newcomer-4 video_card_problems hides "card in the wrong chapter" behind a ("", "") placeholder, and strips the heading's number without saying so

```yaml
severity: medium
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:987"
evidence: |
            .map(|(path, card)| if path == home { card } else { ("", "") })
recommendation: >-
  Collect (path, text, link) and report a card in another chapter as "its card is in {path}, expected in {home}"; move the heading-to-title step into a named helper saying that training headings read "5. Lire le plan".
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "docs_checks.rs: cards collected as (path, text, link), a card in another chapter reported as such, title_without_number, test a_card_in_another_chapter_is_caught"
  - status: fixed
    by: newcomer
```

#### R-newcomer-5 video_anchors returns an unnamed triple and cuts each body at "\n## " without saying why

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:911"
evidence: |
  pub fn video_anchors(page: &str) -> Vec<(&'static str, String, String)> {
recommendation: >-
  Return a small VideoAnchor struct, match `[file]` on the files, and say in comments why the body is cut at the next `## ` and why slugs are computed over every heading of the page.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "docs_checks.rs: VideoAnchor struct, `[file]` match, comments on the cut and the slugs"
  - status: fixed
    by: newcomer
```

#### R-newcomer-6 The test's name still describes the old per-chapter check

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:2767"
evidence: |
      fn a_video_missing_from_one_edition_is_caught() {
recommendation: Rename it after what it checks, a video missing from the training page, and move the clean card baseline into the card test.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "docs_checks.rs: a_video_missing_from_the_training_page_is_caught; baseline moved to complete_cards_pass"
  - status: fixed
    by: newcomer
```

#### R-newcomer-7 One test checks two unrelated card defects under a name that covers one

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:2813"
evidence: |
      fn a_card_leading_to_another_video_is_caught() {
recommendation: Split the English label case into its own test, named after it.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "docs_checks.rs: an_english_card_that_omits_in_french_is_caught split out"
  - status: fixed
    by: newcomer
```

#### R-newcomer-8 The card_chapters fixture relies on the two tables sharing an order, with a bare assert and a hand-built slug

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:2744"
evidence: |
              let duration = duration_label(TRAINING_VIDEOS[i].1);
recommendation: Look the duration up by file, drop the assert, and say in a comment which heading the hand-built slug belongs to.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "docs_checks.rs: duration looked up by file, assert dropped, slug commented"
  - status: fixed
    by: newcomer
```

#### R-newcomer-9 training_link_problems infers language and page kind from substrings of the name, and its test uses a magic index

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:3286"
evidence: |
          let (name, home) = ENTRY_POINTS[3];
recommendation: Name the home-page rule (is_home_page) with a comment, and pick the French home page by name in the test.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "docs_checks.rs: is_home_page named and commented, French home page found by name"
  - status: fixed
    by: newcomer
```
