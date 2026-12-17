# Design: The C ends in its three dots

## Context

The mark exists in nine copies today, all drawing the same path
`M180.82,177.71 A82,82 0 1 1 180.82,72.29` (an arc of center 118,125 from 40°
to 320°) and three dots at (214,88), (222,125), (214,162) — in the opening:

| Copy | Ink of the stroke |
|---|---|
| `docs/assets/compagnon-mark.svg`, `docs/theme/favicon.svg` | `#004c66` |
| `docs/assets/compagnon-mark-dark.svg` | `#ffffff` |
| `docs/assets/compagnon-logo.svg` / `-dark.svg` | `#004c66` / `#ffffff`, in `<g transform="scale(1.20202) translate(-19,-26)">` |
| `docs/theme/header.hbs`, symbol `cp-mark` | `var(--cp-mark-ink)` |
| `docs/theme/header.hbs`, symbol `cp-logo`; `docs/site/index.html`, `fr.html`, inline `cp-logo` | `var(--cp-logo-c)` |
| `crates/compagnon-cli/src/docs.rs`, `MARK` | `currentColor` |

The logo's word and byline are three outlined paths written only with
absolute commands (`M`, `L`, `Q`, `H`, `V`, `Z`), generated once by
`_compagnon/changes/archive/2026-11-25-accessible-docs/logo-draft/generate-logo.py`
from the Outfit font, which is not in the repository. The archive is not
touched.

The 1188 × 250 ratio is repeated in `docs/theme/index.hbs` (two
`viewBox="0 0 1188 250"`), `docs/theme/mairistem.css` (`aspect-ratio: 1188 / 250`,
and `min-width: 133px` = 28 × 1188 / 250 on phones), and
`docs/site/index.html`, `fr.html` (`aspect-ratio`, `viewBox`). The READMEs
show the logo at `width="420"`.

No decision in `_compagnon/decisions/` bears on the drawing; 0014 (the
product is named Compagnon) gives the master and compagnons metaphor the
comments use.

## Goals / Non-Goals

Goals: one drawing everywhere, taken verbatim from the reference given with
the request; the logo's word unchanged in shape and size; a test that keeps
the copies in step.

Non-goals: regenerating the word from the font; changing the palette, the
Mairistem logo, the theme's colors or any markup other than the logo's
geometry and ratio.

## Decisions

### Decision: The reference SVG's numbers are copied as given

The stroke is `M196.82,177.71 A82,82 0 1 1 92.56,54.24`, the dots
(129.56,43.12) coral, (166.63,49.77) yellow, (196.82,72.29) green, radius 16.
Every copy takes these exact strings, only the stroke's ink changing per copy
(table above). The end point 92.56,54.24 lies at about 239.6° rather than the
239.5° quoted; the reference file wins, so that Compagnon and Mairistem
Atelier draw the same pixels.

**Alternatives considered**: recomputing the points from the angles — it
would differ from the sister product by a tenth of a unit for no gain.

### Decision: The word is shifted, not regenerated

A small script (in the session scratchpad, not committed) parses each of the
three word paths of `compagnon-logo.svg` and subtracts 48.30 from every x
coordinate (`M`, `L`, `Q` pairs, `H`), leaving `V` and `Z` alone, and writes
numbers with two decimals. The same shifted paths go into both logo files,
the `cp-logo` symbol of `header.hbs` and the two landing pages, each keeping
its own fill (`#000000` / `#ffffff` / `style="fill:var(--cp-logo-ink,#000)"`).
The icon group becomes `<g transform="scale(1.20202) translate(-35,-26)">`
and the viewBox `0 0 1140 250`.

**Alternatives considered**: regenerating with `generate-logo.py` — the font
is not in the repository and the script lives in the archive; wrapping the
word in `<g transform="translate(-48.3,0)">` — smaller diff, but leaves the
paths' own coordinates off the visible grid, which the next reader of the
file has to work out.

### Decision: Sizes derived from the ratio follow it, heights stay

Every `1188 / 250` and `viewBox="0 0 1188 250"` becomes `1140`. The phone
`min-width` becomes `128px` (28 × 1140 / 250 = 127.7). The READMEs' width
becomes `403` (420 × 1140 / 1188), so the logo keeps its height of about
88 px and the word its size.

**Alternatives considered**: keeping `width="420"` — the whole logo would
grow by 4 %.

### Decision: One test compares every copy with the reference

A new test in `crates/compagnon-cli/tests/repository.rs` reads the path `d`
and the three circles of `docs/assets/compagnon-mark.svg` and requires each
other copy (the dark mark, both logos, the favicon, `header.hbs`, both landing
pages, `src/docs.rs`) to contain that same `d` and those same circles. A
second assertion checks the reference itself: measured on the circle of
center 134,125, the stroke ends between 230° and 250° and each dot's center
lies between that end and 325° — after the stroke, in the order coral, yellow,
green — so none stands in the opening, which runs from about 325° round to
the stroke's start at 40°. The old drawing (dots at about 330°, 0° and 30°)
fails it.

**Alternatives considered**: grepping for the old path only — it stops a
regression to that one drawing, not a drift between copies.

## Risks / Trade-offs

- [The narrower icon makes the gap to the word look wider] → The gap is the
  grid's (59 units before scaling), unchanged; checked on the rendering.
- [Legibility at 16 px] → Rendered at 16, 32 and 250 px, light and dark,
  with Playwright before committing; the dots stay 32 units wide on a 250
  grid, as before.
- [Two-decimal rounding alters the word] → At most 0.005 unit on a
  1140-unit grid, invisible.
