# Design: Diagrams in the training's style

## Context

- Each edition holds 18 diagrams (`<figure class="diagram">`) in its
  chapters — the seventeen of the spec's table, the workflow drawn twice —
  and each home page 3 (the Jira ticket, the five steps, inside a plan):
  42 drawings, 21 drawn in English and copied to French with the same
  geometry. The three charts of `reliability.md` (`<figure
  class="rel-figure">`) are data charts with their own styles, out of
  scope.
- Today every part of a drawing writes its color inline
  (`style="fill:var(--dg-box)"`, `style="stroke:var(--dg-you)"`), and the
  tokens `--dg-*` are defined three times: in `docs/theme/mairistem.css`
  (`.light, html:not(.js)` and `.navy`), in
  `crates/compagnon-cli/assets/docs.css` (the light scheme and
  `prefers-color-scheme: dark`) and in each home page's `<style>` (the same
  two schemes).
- `docs_checks.rs` checks each diagram's markup (`diagram_problems`), the
  contrast of each theme's token pairs (`diagram_themes` then
  `contrast_problems`, on the three stylesheets), and bans `gradient(` in
  all of them (`design_system_problems`).
- The look to reach is the approved mockup, option B
  (`mockup/index.html`, rebuilt by `mockup/build.py`).

## Goals / Non-Goals

**Goals**: the 42 drawings in the mockup's style, colored by the theme
alone, in the books, the home pages and the offline manual; every new
text/fill pair checked for contrast.

**Non-Goals**: no change to what a diagram says — its nodes, its
`aria-label`, its `figcaption` and its `diagram-steps` stay as they are,
apart from the step labels moving into pills; no new diagram; no change
to the video cards or the training page's video figures.

## Decisions

### Decision: Diagrams carry classes; the stylesheets carry the colors

Each drawing names its parts with a closed vocabulary, and each of the
three stylesheets colors that vocabulary from its tokens:

| Class | Part | Colored by |
|---|---|---|
| `st you` / `st claude` / `st kept` / `st neutral` | group of one node | sets the kind for the parts below |
| `box` | the node's rounded box | fill `--dg-box`; stroke `--dg-you`, `--dg-claude`, `--dg-line` dashed (kept) or `--dg-line` (neutral) |
| `pill`, `pill-text` | the label on the box's top edge | `--dg-pill-<kind>` / `--dg-on-pill-<kind>` |
| `num`, `num-text` | a round order badge | same tokens as the pill |
| `title` | bold title, 17 px, 700 | `--dg-ink` |
| `sub`, `note` | details (an audience line, such as "for testers", is a `sub`); a note drawn on the panel | `--dg-muted` |
| `file` | a file name, monospace 600 | `--dg-file-ink` |
| `arrow`, `arrowhead` | a link and its marker | stroke / fill `--dg-line` |
| `ring` | a matrix marker drawn as a ring (the roles matrix's "reviews" and "reviews if ticked") | stroke-width 3, so a dashed ring stays distinct from a solid one; color from its group's kind |
| `mono` | any other monospace text | font only; its color is the base `figure.diagram svg { fill: var(--dg-ink) }`, inherited, so no text is left to the SVG's default black |

The kind is set once on the node's group, so the coral/blue meaning is
written once per node. Each node keeps today's kind: where today's
drawing outlines a node in `--dg-line` it becomes `neutral`, even where
the mockup drew it blue (the mockup's specs and design boxes were drawn
as Claude's; they stay neutral). A line of text drawn on the panel
outside any box, such as the plan diagram's "Read them left to right"
footer, is kept as a `note`. Markers are defined per drawing
(`<marker id="…">`, unique per page) with an `arrowhead` path.

**Alternatives considered**: keep inline `style="…var(--dg-…)"` on each
part — every drawing would repeat the B rules (pill colors per kind,
white titles in dark) and a fix would touch 42 drawings; draw each
theme's colors in the SVG with `prefers-color-scheme` inside it — the
books switch theme by class, not by media query, so it would not follow
the theme picker.

### Decision: The tokens, and the one gradient

The tokens become (light / dark):

| Token | Light | Dark |
|---|---|---|
| `--dg-bg` (page behind the figures; unchanged) | `#ffffff` | `#00394d` |
| `--dg-plate` (the panel's flat color) | `#f4f8f9` | `#004a63` |
| `--dg-glow`, `--dg-edge` (gradient stops) | `#f4f8f9`, `#f4f8f9` | `#0c6280`, `#00303f` |
| `--dg-panel` | `var(--dg-plate)` | `radial-gradient(ellipse 70% 90% at 50% 45%, var(--dg-glow), var(--dg-plate) 55%, var(--dg-edge))` |
| `--dg-rule` (top rule) | `#ff5331` | `#ff5331` |
| `--dg-box` | `#ffffff` | `#0d5369` (white at 5.5 % over the panel, made solid) |
| `--dg-ink` | `#00394d` | `#ffffff` |
| `--dg-muted` | `#4f6670` | `#c9dbe1` |
| `--dg-file-ink` | `#004c66` | `#b3e2f2` |
| `--dg-line` | `#567079` | `#a7c6d1` |
| `--dg-you` | `#e0421f` | `#ff9478` |
| `--dg-claude` | `#004c66` | `#7cc8e2` |
| `--dg-pill-you` / `--dg-on-pill-you` | `#ff5331` / `#1a0a05` | `#ff5331` / `#1a0a05` |
| `--dg-pill-claude` / `--dg-on-pill-claude` | `#004c66` / `#ffffff` | `#7cc8e2` / `#00263a` |
| `--dg-pill-kept` / `--dg-on-pill-kept` | `#dce5e8` / `#00263a` | `#c9dbe1` / `#00263a` |
| `--dg-pill-neutral` / `--dg-on-pill-neutral` | `#567079` / `#ffffff` | `#a7c6d1` / `#00263a` |
| `--dg-on-you` (home pages' step badges; unchanged) | `#1a0a05` | `#1a0a05` |

`--dg-file` and `--dg-you-text` go: only today's drawings use them.
`--dg-bg` keeps its value, since the video figures and the video cards'
summaries sit on it; the diagram panel takes the new `--dg-plate`.
`--dg-on-you` stays, for the home pages' step badges (`.n.you`,
`.n.claude`, `.n.kept`), which also put `--dg-box` on `--dg-claude` and
on `--dg-line`. The neutral pill takes the line's grey, the mockup's
color for a node that is neither yours nor Claude's. The panel
(`figure.diagram > .scroll`) takes `background: var(--dg-panel)`, a 3 px
`--dg-rule` bar over the left third of its top edge (`::before`), and the
mockup's padding.

The light panel is flat: the mockup's light gradient (`#f4f8f9` to white)
is barely visible, and keeping it would widen the exception. The only
gradient is `--dg-panel` in a dark theme. `design_system_problems` allows
`gradient(` only as the value of a `--dg-panel:` declaration inside a
dark block (`.navy`, or `@media (prefers-color-scheme: dark)`); any other
`gradient(` stays a problem.

`contrast_problems` checks, at 4.5:1: `--dg-ink`, `--dg-muted` and
`--dg-file-ink` on `--dg-box`, `--dg-plate`, `--dg-glow` and `--dg-edge`
(text in a box, or drawn on the panel); each `--dg-on-pill-<kind>` on its
`--dg-pill-<kind>`; and the home pages' badges, kept from today's list:
`--dg-on-you` on `--dg-you`, `--dg-box` on `--dg-claude` and on
`--dg-line`. At 3:1: `--dg-line`, `--dg-you` and `--dg-claude` on
`--dg-box`, `--dg-bg`, `--dg-plate`, `--dg-glow` and `--dg-edge`. All the values above pass; the lowest are `--dg-you` on
`--dg-glow` in dark (3.2:1), `--dg-muted` on `--dg-glow` (4.8:1) and the
dark `.n.claude` badge (4.6:1). The dark file ink is lighter than the
mockup's `#9fd8ec`, which reaches only 4.4:1 on the glow. The
training's coral `#ff5331` stays the pills' fill in both themes, but as
the dark outline it reaches only 2.1:1 on the panel's glow: the dark
outline is the lighter coral `#ff9478`, as the mockup's check showed.

**Alternatives considered**: a flat teal panel in dark too — no change
to the design-system rule, but the approved mockup is the training's
screen, whose gradient is what makes it recognizable; allowing gradients
in every diagram rule — the exception would no longer be checkable.

### Decision: Redraw each drawing by hand, English first, French from it

A converter cannot place pills and badges: the B layout moves the labels
out of the boxes and onto their edge, and adds badges where an order
exists and the pills do not number it. A node whose drawing labels it
today ("YOU", "CLAUDE", a kind) gets that label in a pill; a diagram
whose nodes carry no label keeps a pill only on its entry node ("Start
here"), as the mockup's plan diagram does. Each of the 21 English drawings is redrawn once, following the
mockup's measures (boxes `rx="14"` from `y="30"`, pill 24 px high at
`y="18"`, title baseline 58 px under the box top, arrows at the boxes'
mid-height), then copied to French with only its words changed, so both
editions keep the same geometry. The `viewBox` grows by the pill's
overhang (about 14 px) where needed. Pills read "<n> · You",
"<n> · Claude", "<n> · Kept" on the five-step diagrams; on the others the
pill names the node's actor or kind as today's small-capital label does.

A contact sheet — a page of all 42 drawings in light and dark, rendered
by Playwright at 1280 px and 390 px — is produced while applying and
looked at before each commit, and shown to the user.

**Alternatives considered**: a generator (Rust or Python) producing the
SVG from a description of each diagram — a new tool to maintain for 21
drawings that rarely change, and the drawings would no longer be
editable where they live.

### Decision: The checks

- `diagram_problems` adds, for a drawing inside `<figure class="diagram">`
  (the `rel-figure` charts are left as they are): a `style=` inside the drawing, or a `fill=` /
  `stroke=` other than `none`, is "writes its own color"; a class outside
  the vocabulary is named; a drawing with no `class="pill"` is "has no
  pill"; a `file` text holding `(` or `)` is "puts a file name in
  parentheses"; a `<text>` with no class of its own nor a parent group
  class among `title`, `sub`, `note`, `file`, `pill-text`, `num-text`,
  `mono` is "draws an unstyled text".
- A new test reads the three stylesheets and both home pages and checks
  that each styles every class of the vocabulary (a selector naming
  `.pill`, `.pill-text`, … under `figure.diagram`), that the kinds
  `you`, `claude`, `kept`, `neutral` each set the box stroke and the pill,
  and that every color those rules set (`fill`, `stroke`, `background`,
  `color`) is a `var(--dg-…)`, and that the base `figure.diagram svg`
  rule sets `fill: var(--dg-ink)`: the themes then differ only by their
  tokens, which `every_diagram_theme_is_contrasted_enough` requires in
  both.
- `contrast_problems` takes the pairs above, so the existing test that
  walks every theme of the three stylesheets covers them.

**Alternatives considered**: a browser test computing every rendered
color — slower and needs Chromium in CI; the token check is enough since
the drawings hold no color.

## Risks / Trade-offs

- [The redraw changes a word or a node by mistake] → each drawing's
  `aria-label` and `figcaption` stay untouched, and the contact sheet is
  compared to today's drawings, one by one, before committing.
- [A pill overflows its box or the viewBox, in French above all] → pill
  widths are measured from the text (7.4 px per character at 12.5 px,
  plus 18), and the contact sheet is checked at both widths.
- [The `min-width: 560px` scroll and the 320 px layout] → unchanged; the
  panel keeps `overflow-x: auto`, and the existing no-horizontal-scroll
  check of the page body still runs.
- [The dark gradient fades the text at the panel's edge] → text on the
  panel is checked against both stops, not only the middle color.
- [mdBook's other themes (`rust`, `coal`, `ayu`)] → they are not offered
  by the theme picker today; the tokens stay on `.light`/`html:not(.js)`
  and `.navy` as now.
- [The removed tokens are used elsewhere] → a grep for `--dg-file`,
  `--dg-you-text` and `--dg-on-you` across `docs/` and `crates/` before
  removing them; any user keeps its token.

## Migration Plan

Documentation only: the next docs deploy publishes it; reverting the
commit restores the previous drawings.
