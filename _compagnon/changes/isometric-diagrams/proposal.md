# Proposal: Isometric diagrams in the Mairistem style

## Why

The sixteen diagrams of the documentation are flat rounded boxes linked by
arrows, a look that no longer matches the Mairistem visual identity, whose
reference illustration ("La pile Mairistem Atelier") draws the stack in
isometric volumes, colored rails and pills. The documentation is the first
contact with the product: its diagrams should look like the rest of the
brand, now that the mark and the home pages already follow it.

## What Changes

- Every diagram of the documentation (the sixteen listed by the docs spec,
  in both editions, on both home pages and in the offline manual) is
  redrawn in an isometric style: a 30° axonometric view over a faint
  background grid, volumes with light faces and a thin navy outline,
  colored faces in the Mairistem palette, small capital labels set along
  the slanted edges, flow rails with round markers (filled or hollow) and
  rounded pills for named items, and a flat drop shadow
  (no blur).
- The style is adapted to what each diagram shows rather than applied
  uniformly, following four figure families: a stack of slabs for layers
  and dependencies, rails for flows and life cycles, floor tiles for
  ordered steps, and volumes of folders and files for plans and folders.
- The color convention of the diagrams is kept: the steps that are yours
  stay coral, Claude's stay navy blue (light blue in the dark theme), and
  what is kept for later stays neutral; yellow and green join as accent
  faces.
- In the dark theme, faces become shades of navy with light outlines, and
  the accent colors are lightened so that every contrast requirement still
  holds.
- The diagram color check covers the new colors that carry meaning (faces,
  accents, rails, outlines; the grid and the shadow are decoration):
  every text color it draws on a face, and every rail and outline, is
  checked in both themes of the books, the home pages and the offline
  manual.
- A mockup page showing the style on four representative diagrams, one
  per family, is validated before the sixteen diagrams are redrawn.
- The accessibility requirements are unchanged: inline SVG in a
  `<figure>`, `role="img"`, an `aria-label` naming every node in reading
  order, a `<figcaption>`, text drawn as text, no external file, French
  words only in the French edition.

## Capabilities

### New Capabilities

### Modified Capabilities

- docs

### Removed Capabilities

## Impact

- Documentation: the chapters of `docs/en/src/` and `docs/fr/src/` that
  hold a diagram, the home pages `docs/site/index.html` and
  `docs/site/fr.html`.
- Styles: `docs/theme/mairistem.css` (shared by both books through the
  `theme/` symlinks) and `crates/compagnon-cli/assets/docs.css` (offline
  manual) gain the new diagram color tokens for both themes; the home
  pages carry the same tokens inline.
- Tests: `crates/compagnon-cli/src/docs_checks.rs`, whose contrast check
  lists the token pairs to verify, gains the new pairs.
- No change to the CLI, its output contract or the skills.

## Domains

- [ ] security — no input, authorization, secret or dependency is involved
- [ ] personal-data — no personal data is involved
- [x] user-interface
- [ ] performance — inline SVG of similar size; no script added
- [ ] operations — no log, metric or runtime behavior is involved
- [ ] migration — no configuration, data or consumer changes

## Release note

- Changed: The documentation's diagrams are redrawn in the Mairistem
  isometric style, each one adapted to what it shows, in light and dark
  themes, with the same text alternatives as before.
