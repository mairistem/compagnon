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

## code.review

Mode: isolated.
Summarized: crates/compagnon-cli/src/docs_checks.rs — its diff holds about 440 changed lines, over the two hundred a reviewer reads verbatim.

### accessibility

No finding.

### performance

No finding.

### newcomer

#### R-newcomer-1 `video_card_problems` grew into one long function, with a `filter` that guards on an unrelated condition

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:1091-1198"
evidence: |
        let players = card.block.matches("<video").count();
        let Some(start) = card.block.find("<video").filter(|_| players == 1) else {
recommendation: Move the per-card checks into a helper such as `card_content_problems`, leaving the loop to find the card, its chapter and its link target, and write the player-count guard as a plain `if`.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: fac7d4b
  - status: fixed
    by: newcomer
```

#### R-newcomer-2 The card summary wording is parsed in `docs.rs` and built again in `docs_checks.rs`, with nothing linking the copies

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs.rs:120-135"
evidence: |
    let line = summary
        .strip_prefix("Video: ")
        .or_else(|| summary.strip_prefix("En vidéo : "))
recommendation: Keep the summary wording in one place (`card_summary`), used by the check and the test helper, name the reader `card_title_and_duration`, and link the two.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "fac7d4b — card_summary in docs_checks.rs (the checks are compiled for tests only), read back by the test the_manual_reads_back_each_card_summary"
  - status: fixed
    by: newcomer
```

#### R-newcomer-3 In `without_videos`, the figure branch is inline next to a one-call card branch, and a doc line was patched rather than reflowed

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs.rs:137-176"
evidence: |
        let (title, duration) = match card_at {
            Some(c) if figure_at.is_none_or(|f| f < c) => card_title(&md[c..start]),
recommendation: Extract the figure arm into a function mirroring the card's, move the figcaption format onto it, say that the nearest opening wins, and reflow the doc comment.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "fac7d4b — figure_title_and_duration"
  - status: fixed
    by: newcomer
```

#### R-newcomer-4 One test's name covers two of its four scenarios, and `replacen(…, 3)` uses an unexplained count

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:3136-3188"
evidence: |
        build.1 = build.1.replacen("compagnon-c7.", "compagnon-c8.", 3);
recommendation: Split the test into one test per behavior, and limit the replacement to the card's player instead of a count.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "fac7d4b — four tests, the replacement limited to the first <video>…</video>"
  - status: fixed
    by: newcomer
```

#### R-newcomer-5 `the_theme_pauses_a_video_when_its_card_closes` depends on the script's formatting, not on its behavior

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:3101-3112"
evidence: |
        let handler = &handler[..handler.find("});\n  });").expect("a closed handler")];
recommendation: Say that the test is a source-text guard, and loosen it to the tokens that carry the behavior, found up to the next section comment.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "fac7d4b — the tokens 'toggle', .open and .pause() in the video-card section"
  - status: fixed
    by: newcomer
```
