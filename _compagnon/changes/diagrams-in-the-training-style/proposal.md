# Proposal: Diagrams in the training's style

## Why

The documentation now plays the twelve training videos next to its
diagrams, and the two do not look alike: the videos draw teal screens
with coral pills, numbered badges and bold white titles, while the
diagrams are flat grey boxes with small capital labels. The reader moves
from one to the other on the same page; they should read as one product.
The user approved a mockup (option B, kept in `mockup/`).

## What Changes

- Every diagram of both editions (18 each) and of both home pages (3
  each) is redrawn with the training's shapes: a step label in a pill
  ("1 · You", "2 · Claude", "5 · Kept"), bold titles, the order shown
  in the pills or, where they do not number it, by round badges, a "Start here" pill where it
  has an entry point, file names in monospace without parentheses.
- In the light theme the diagram stays light: a pale panel with a coral
  rule at its top, white boxes outlined in coral (you), deep blue
  (Claude) or dashed grey (kept), coral and deep blue pills.
- In the dark theme the diagram is the training's screen: a teal
  gradient panel with the coral top rule, white bold titles, coral for
  you, light blue for Claude.
- The meaning of the colors does not change: coral is you, blue is
  Claude, dashed grey is what is kept.
- The diagrams draw no color of their own: each part carries a class
  (box, pill, title, badge, arrow…) and the theme colors it, so the
  books, the home pages and the offline manual share one drawing.
- The design system allows one gradient: the dark diagram panel, which
  is the training's screen. Everything else keeps the rule of no
  gradient.
- The contrast check covers the new pairs: pill text on its pill, badge
  digits on their badge, titles on the dark panel.

## Capabilities

### New Capabilities

### Modified Capabilities

- `docs`

### Removed Capabilities

## Impact

- `docs/en/src/**/*.md`, `docs/fr/src/**/*.md`: their 36 diagrams. The
  three data charts of `reliability.md` (bars and a meter) are not
  diagrams and keep their own style.
- `docs/site/index.html`, `docs/site/fr.html`: their 6 diagrams and
  diagram styles.
- `docs/theme/mairistem.css`, `crates/compagnon-cli/assets/docs.css`:
  diagram tokens and classes.
- `crates/compagnon-cli/src/docs_checks.rs`: the diagram, contrast and
  design-system checks.
- No change to the CLI's behavior, its JSON contract or the training
  videos.

## Domains

- [ ] security — documentation drawings only; no input, secret or dependency
- [ ] personal-data — no data is handled
- [x] user-interface
- [ ] performance — inline SVG and CSS of the same size; no request added
- [ ] operations — no runtime, log or deployment change
- [ ] migration — nothing consumes the diagrams' markup

## Release note

- Changed: The documentation's diagrams take the look of the training videos — step pills, numbered badges and, in the dark theme, the videos' teal screen — so the drawings and the videos beside them read as one.
