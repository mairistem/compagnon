# Tasks

## 1. The reference mark

- [ ] 1.1 Replace the stroke and the three dots of `docs/assets/compagnon-mark.svg` (stroke `#004c66`), `docs/assets/compagnon-mark-dark.svg` (stroke `#ffffff`) and `docs/theme/favicon.svg` (identical to the light mark) with the reference drawing, keeping `<title id="t">Compagnon</title>`, verified by `cargo test -p compagnon-cli --test repository compagnon_marks_use_only_the_mairistem_palette`
- [ ] 1.2 Add the test `the_mark_leaves_the_opening_of_the_c_free` in `crates/compagnon-cli/tests/repository.rs` (scenario "The opening of the C stays free": the stroke ends between 230° and 250°, the dots follow it in order up to 325°), verified by it passing on the new mark and failing on the old drawing (checked once by hand on the previous file contents)

## 2. The logo

- [ ] 2.1 In `docs/assets/compagnon-logo.svg` and `-dark.svg`: new mark in `<g transform="scale(1.20202) translate(-35,-26)">`, word and byline paths shifted by −48.30 in x (scratchpad script), viewBox and width `1140`, titles kept, verified by `cargo test -p compagnon-cli --test repository compagnon_marks_use_only_the_mairistem_palette` and a rendering at 250 px height
- [ ] 2.2 In `docs/theme/header.hbs`: the `cp-mark` symbol takes the new drawing, the `cp-logo` symbol takes the new logo shapes (viewBox `0 0 1140 250`) with their custom-property inks; rewrite both comments (the master's stroke extends into the three compagnons, the letter whole only with them; `viewBox="0 0 1140 250"`), verified by `grep` showing no `1188` and no old path in the file
- [ ] 2.3 In `docs/site/index.html` and `docs/site/fr.html`: the inline `cp-logo` symbol recopied from `header.hbs`, the brand `viewBox` and `aspect-ratio` set to `1140`, verified by `cargo test -p compagnon-cli --test repository inline_marks_are_named_or_decorative` and the `grep` of 3.3
- [ ] 2.4 In `docs/theme/index.hbs` (two `viewBox`) and `docs/theme/mairistem.css` (`aspect-ratio: 1140 / 250`, phone `min-width: 128px`); in `README.md` and `README.fr.md` the logo's `width="403"`, verified by `cargo test -p compagnon-cli --test repository both_readmes_show_the_light_and_dark_mark` and `grep -rn 1188` returning nothing outside the archive and `evals/`

## 3. The manual and the guard

- [ ] 3.1 In `crates/compagnon-cli/src/docs.rs`, `MARK` takes the new drawing in `currentColor`; update the comment of `crates/compagnon-cli/assets/docs.css` (the C's stroke and the dots that end it), verified by `cargo test -p compagnon-cli` (docs tests) and `compagnon docs --write` rendering the new mark
- [ ] 3.2 Add the test `every_copy_of_the_mark_draws_the_reference_shapes` in `crates/compagnon-cli/tests/repository.rs` (scenario "A copy of the mark that differs from the reference is caught": the dark mark, both logos, the favicon, `header.hbs`, both landing pages and `src/docs.rs` contain the reference path `d` and circles, failure names the file), verified by it passing, and failing when one copy is altered (checked once by hand)
- [ ] 3.3 Check that `M180.82,177.71 A82,82 0 1 1 180.82,72.29` no longer appears outside `_compagnon/changes/archive`, verified by `grep -rn` returning nothing

## 4. Release and verification

- [ ] 4.1 Add the release note under `## [Unreleased]` of `CHANGELOG.md`, verified by `compagnon validate`
- [ ] 4.2 Render the light and dark marks at 16, 32 and 250 px and both logos with Playwright into the scratchpad, and look at them: the C reads as a C at 16 px and its opening is free — a manual check, since legibility cannot be asserted by a test
- [ ] 4.3 No documentation chapter describes the drawing (checked by `grep` in `docs/en` and `docs/fr`), so no chapter changes; run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and `compagnon validate`, all passing
