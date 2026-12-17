# Proposal: The C ends in its three dots

## Why

The three dots of the Compagnon mark close the opening of the C: at a glance
the sign reads as an O. Mairistem Atelier, the sister product, now follows a
shared rule — the blue stroke stops earlier and ends in the three dots, which
are part of the letter, and the opening of the C stays free on the right. The
two products should carry the same rule.

## What Changes

- The mark is redrawn on its unchanged 250 × 250 grid: the stroke (circle of
  center 134,125, radius 82, width 34, round caps) runs clockwise from 40° to
  about 239.5°, through the bottom and the left; the three dots (radius 16,
  coral, yellow, green) sit on the same circle at 266.8°, 293.4° and 320°,
  6 units apart from each other and from the stroke. The opening on the right
  stays empty.
- The dark version keeps the same shapes, the stroke turning white.
- The "Compagnon by Mairistem" logo takes the new mark. The icon is narrower:
  its own frame becomes x 35 → 213.82, y 26 → 224, so the word and the byline
  move 48.30 units to the left and the logo's grid shrinks from 1188 × 250 to
  1140 × 250. The word, the byline, their font and sizes do not change.
- Every copy of the mark and of the logo follows: the asset files, the
  favicon, the mdBook header symbols, the landing pages, the manual written
  by `compagnon docs`, and every size or viewBox derived from the 1188 × 250
  ratio.
- The comments that describe "an open C completed by the three compagnons"
  now say that the master's stroke extends into the three compagnons, the
  letter being whole only with them.
- A test checks that every copy of the mark draws the same shapes as
  `docs/assets/compagnon-mark.svg`.

## Capabilities

### New Capabilities

### Modified Capabilities

- docs

### Removed Capabilities

## Impact

- `docs/assets/compagnon-mark.svg`, `compagnon-mark-dark.svg`,
  `compagnon-logo.svg`, `compagnon-logo-dark.svg`.
- `docs/theme/favicon.svg`, `docs/theme/header.hbs` (symbols `cp-mark`,
  `cp-logo`), `docs/theme/index.hbs` and `docs/theme/mairistem.css` (logo
  viewBox and ratio).
- `docs/site/index.html`, `docs/site/fr.html` (inline `cp-logo` symbol, logo
  viewBox and ratio).
- `crates/compagnon-cli/src/docs.rs` (inline mark of the manual) and the
  comment of `crates/compagnon-cli/assets/docs.css`.
- `README.md`, `README.fr.md`: the logo's width, so its height stays the same.
- `crates/compagnon-cli/tests/repository.rs`: one new test.
- `CHANGELOG.md`.
- No code behavior, CLI output or JSON contract changes.

## Domains

- [ ] security — no input, secret or dependency involved
- [ ] personal-data — no personal data involved
- [x] user-interface
- [ ] performance — static SVG of the same size
- [ ] operations — nothing to run or monitor
- [ ] migration — no configuration, data or consumer depends on the drawing

## Release note

- Changed: The Compagnon mark is redrawn: the C's stroke now ends in the three dots, which leave the opening of the C free, so the sign no longer reads as an O. The logo, the favicon, the documentation and the manual written by `compagnon docs` show the new mark.
