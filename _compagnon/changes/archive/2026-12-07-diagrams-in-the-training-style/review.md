# Review record: diagrams-in-the-training-style

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.
Summarized: mockup/index.html — 278 KB, most of it base64 fonts, above the review material's limit.

### skeptic

#### R-skeptic-1 Removing `--dg-on-you` breaks the home pages' step badges, and their contrast pairs are no longer checked

```yaml
severity: medium
confidence: high
location: "design.md#Decision: The tokens, and the one gradient"
evidence: |
  `--dg-file`, `--dg-you-text` and `--dg-on-you` go: nothing uses them once
  the drawings are redrawn (the training page's video figures use
  `--dg-bg` and `--dg-line-soft` only; checked when applying).
recommendation: "Both home pages' step badges (docs/site/index.html:243-245 and fr.html, `.n.you { background: var(--dg-you); color: var(--dg-on-you); }`, `.n.claude` and `.n.kept` with `--dg-box` text) sit outside the drawings. Keep `--dg-on-you`, and keep the pairs `--dg-on-you`/`--dg-you`, `--dg-box`/`--dg-claude` and `--dg-box`/`--dg-line` at 4.5:1 in task 1.2 (today docs_checks.rs:2146, 2153, 2154): the design also changes the dark `--dg-box` and `--dg-you`, and nothing would catch a badge digit under 4.5:1 (WCAG 1.4.3)."
raised_by: [skeptic, accessibility]
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "design.md#Decision: The tokens, and the one gradient (`--dg-on-you` kept, badge pairs kept); tasks.md 1.2, 2.3"
  - status: fixed
    by: skeptic
```

#### R-skeptic-2 Changing `--dg-bg` also restyles the video figures and video cards, which the Non-Goals exclude

```yaml
severity: medium
confidence: high
location: "design.md#Decision: The tokens, and the one gradient"
evidence: |
  | `--dg-bg` (panel's flat color) | `#f4f8f9` | `#004a63` |
recommendation: "`figure.video` (mairistem.css:1956) and the video cards' summaries (:2018) sit on `--dg-bg`. Give the diagram panel its own token and leave `--dg-bg` as it is, or state the change and check `--mx-heading` on the new value."
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "design.md#Decision: The tokens, and the one gradient (`--dg-bg` unchanged, new `--dg-plate`); tasks.md 2.1"
  - status: fixed
    by: skeptic
```

#### R-skeptic-3 The `neutral` kind has no pill or badge colors, but the plan diagram badges neutral nodes

```yaml
severity: medium
confidence: high
location: "design.md#Decision: Diagrams carry classes; the stylesheets carry the colors"
evidence: |
  | `num`, `num-text` | a round order badge | same tokens as the pill |
recommendation: Add `--dg-pill-neutral` and `--dg-on-pill-neutral` for both themes, check their pair in task 1.2, and say which color they take; otherwise task 1.4 cannot pass or the badges of the specs and design nodes get no color.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: architect
    ref: "design.md#Decision: The tokens, and the one gradient (neutral pill tokens); tasks.md 1.2"
  - status: fixed
    by: skeptic
```

#### R-skeptic-4 The spec requires round badges on ordered diagrams, but the approved mockup's five-step diagram has none

```yaml
severity: medium
confidence: high
location: "specs/docs/spec.md#Requirement: The documentation's diagrams are accessible in every rendering"
evidence: |
  its title in bold, its details below; a diagram whose nodes have a
  reading order numbers them with round badges, and a diagram with an
recommendation: "The mockup's five steps carry their order in the pills (\"1 · Vous\" … \"5 · Conservé\") and have no `num` circle. Say that a numbered pill counts as the order mark, and badges apply only where the pills carry no number."
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/docs/spec.md (order in the pills or by badges); proposal.md#What Changes; tasks.md 4.1"
  - status: fixed
    by: skeptic
```

#### R-skeptic-5 The spec puts a pill on every node, the mockup's plan diagram does not, and the check only asks for one pill

```yaml
severity: medium
confidence: high
location: "specs/docs/spec.md#Requirement: The documentation's diagrams are accessible in every rendering"
evidence: |
  approved mockup (option B) shows it: each step or node is a box with
  rounded corners whose label sits in a pill on its top edge ("1 · You",
recommendation: "In the mockup's plan diagram only node 1 has a pill (\"Commencez ici\"), and its audience line uses the class `who`, outside the vocabulary. State which nodes carry a pill, map `who` to `sub`, and align the scenario and task 1.1."
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/docs/spec.md (a node labeled by its actor or kind carries a pill); design.md#Decision: Redraw each drawing by hand, English first, French from it; design.md vocabulary table (`who` is a `sub`); tasks.md 4.1"
  - status: fixed
    by: skeptic
```

#### R-skeptic-6 The "has no pill" and parenthesis failures have no failing scenario

```yaml
severity: low
confidence: high
location: "specs/docs/spec.md#Scenario: A diagram drawing its own colors is caught"
evidence: |
  - **THEN** the first fails saying the diagram writes its own color
recommendation: Add the "has no pill" and "puts a file name in parentheses" failures to the scenario, and cover the no-pill case in task 1.1's test.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: qa
    ref: "specs/docs/spec.md#Scenario: A diagram drawing its own colors is caught; tasks.md 1.1"
  - status: fixed
    by: skeptic
```

### accessibility

#### R-accessibility-1 Nothing gives a diagram text a color: text marked only `mono` renders black on the dark panel

```yaml
severity: medium
confidence: high
location: "design.md#Decision: Diagrams carry classes; the stylesheets carry the colors"
evidence: |
  | `mono` | any other monospace text | font only |
recommendation: "Today texts such as quickstart.md's `<g class=\"mono\" font-size=\"13\" style=\"fill:var(--dg-ink)\">` take their color from an inline style the change bans. A text with only `mono`, or no class, would fall back to black: 2.16:1 on the dark panel (WCAG 1.4.3). Add a base `figure.diagram text { fill: var(--dg-ink); }` in every stylesheet and make `diagram_problems` catch a text with no text class, with a case in `a_diagram_drawing_its_own_colors_is_caught`."
history:
  - status: open
    by: accessibility
  - status: fixed
    by: architect
    ref: "design.md vocabulary table and #Decision: The checks; specs/docs/spec.md (every text takes a color; unstyled text scenario); tasks.md 1.1, 1.4"
  - status: fixed
    by: accessibility
```

#### R-accessibility-2 File names drawn on the panel are not checked, and the dark file-ink is 4.39:1 on the glow

```yaml
severity: low
confidence: low
location: "design.md#Decision: The tokens, and the one gradient"
evidence: |
  `contrast_problems` checks, at 4.5:1: `--dg-ink`, `--dg-muted` and
  `--dg-file-ink` on `--dg-box`; `--dg-ink` and `--dg-muted` on `--dg-bg`,
recommendation: "Check `--dg-file-ink` on the panel's colors too, with a lighter dark file ink, or restrict `file` to boxes: dark `#9fd8ec` on `--dg-glow` `#0c6280` is 4.39:1, and today's drawings put monospace names on the panel (inherited-sources)."
history:
  - status: open
    by: accessibility
  - status: fixed
    by: architect
    ref: "design.md#Decision: The tokens, and the one gradient (`--dg-file-ink` dark `#b3e2f2`, 4.9:1 on the glow; checked on plate, glow and edge); tasks.md 1.2"
  - status: fixed
    by: accessibility
```

## code.review

Mode: isolated.
Summarized: crates/compagnon-cli/src/docs_checks.rs — its diff is 567 lines.
Summarized: docs/theme/mairistem.css — its diff is 239 lines.
Summarized: crates/compagnon-cli/assets/docs.css — its diff is 239 lines.
Summarized: docs/site/index.html — its diff is 262 lines.
Summarized: docs/site/fr.html — its diff is 262 lines.

### accessibility

#### R-accessibility-3 The stylesheet thins the role-matrix rings, so "reviews" and "reviews if ticked" are hard to tell apart

```yaml
severity: low
confidence: high
location: "docs/theme/mairistem.css:1950-1954"
evidence: |
  figure.diagram .box {
    fill: var(--dg-box);
    stroke: var(--dg-line);
    stroke-width: 1.5;
  }
recommendation: "A CSS rule outranks an SVG presentation attribute, so `.box` draws the role matrix's rings (`stroke-width=\"3\"`, radius 6-7) at 1.5 px, in docs/en/src/roles.md and docs/fr/src/roles.md. The legend tells a solid ring (reviews) from a dashed one (reviews if its domain is ticked) by shape alone, and at 1.5 px the 3/2.5 dashes look almost solid (WCAG 1.4.11). The aria-label still spells it out. Give the rings their own class with `stroke-width: 3` in the four stylesheets."
history:
  - status: open
    by: accessibility
  - status: fixed
    by: developer
    ref: "class `ring` added to DIAGRAM_CLASSES and styled `stroke-width: 3` in mairistem.css, assets/docs.css, docs/site/index.html and fr.html; the 7 rings of each roles.md carry `box ring`; diagram_vocabulary_problems reports \"`.ring` sets no `stroke-width: 3`\", tested in a_stylesheet_missing_a_diagram_class_is_caught; spec and design list `ring`"
  - status: fixed
    by: accessibility
```

### newcomer

#### R-newcomer-1 `style_problems` keeps a stack of unnamed booleans that is hard to read

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/src/docs_checks.rs:2075-2076"
evidence: |
      let mut unstyled = false;
      let mut in_parentheses = false;
recommendation: "Name the group stack after what each entry means (whether an open `<g>` gives its texts a color) or comment it, so `!groups.contains(&true)` reads as \"no enclosing group colors this text\"; possibly move the unstyled-text check into its own helper."
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "commit 659b40c: `groups` renamed `group_colors_text`, with a comment on its entries and on the unstyled-text condition; the single loop is kept, one pass over the tags"
  - status: fixed
    by: newcomer
```

#### R-newcomer-2 check-diagrams.js uses an unexplained divisor and an unexplained sibling assumption

```yaml
severity: low
confidence: high
location: "_compagnon/changes/diagrams-in-the-training-style/checks/check-diagrams.js:43"
evidence: |
                  const pill = t.previousElementSibling;
recommendation: "Compute the divisor from the theme and width loops instead of the literal 4, and say why the pill check uses `previousElementSibling`: each `rect.pill` comes right before its `text.pill-text`."
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "commit 659b40c: `themes` and `widths` arrays drive the loops and the divisor; a comment states the pill-before-text convention"
  - status: fixed
    by: newcomer
```

#### R-newcomer-3 contact-sheet.js writes an extra HTML file that its usage line does not mention

```yaml
severity: low
confidence: high
location: "_compagnon/changes/diagrams-in-the-training-style/checks/contact-sheet.js:22-23"
evidence: |
  const htmlPath = out.replace(/\.png$/, '.html');
  fs.writeFileSync(htmlPath, html);
recommendation: "Say in the header comment that the script also writes `<out>.html` beside the PNG, the page the browser loads for the screenshot."
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "commit 659b40c: header comment names the `<out>.html` file and why"
  - status: fixed
    by: newcomer
```
