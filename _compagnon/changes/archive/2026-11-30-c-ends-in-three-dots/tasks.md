# Tasks

## 1. The reference mark

- [x] 1.1 Replace the stroke and the three dots of `docs/assets/compagnon-mark.svg` (stroke `#004c66`), `docs/assets/compagnon-mark-dark.svg` (stroke `#ffffff`) and `docs/theme/favicon.svg` (identical to the light mark) with the reference drawing, keeping `<title id="t">Compagnon</title>`, verified by `cargo test -p compagnon-cli --test repository compagnon_marks_use_only_the_mairistem_palette` and `a_mark_outside_the_palette_is_rejected`
- [x] 1.2 In `crates/compagnon-cli/tests/repository.rs`, put the angle check in a helper taking the SVG text (the stroke ends between 230° and 250°, the dots follow it in order up to 325°) and add the tests `the_mark_leaves_the_opening_of_the_c_free` (on `docs/assets/compagnon-mark.svg`) and `a_mark_with_a_dot_in_the_opening_is_caught` (on the old drawing, as a fixture) — scenario "The opening of the C stays free" — verified by both passing

## 2. The logo

- [x] 2.1 In `docs/assets/compagnon-logo.svg` and `-dark.svg`: new mark in `<g transform="scale(1.20202) translate(-35,-26)">`, word and byline paths shifted by −48.30 in x (scratchpad script), viewBox and width `1140`, titles kept, verified by `cargo test -p compagnon-cli --test repository compagnon_marks_use_only_the_mairistem_palette` and a rendering at 250 px height
- [x] 2.2 In `docs/theme/header.hbs`: the `cp-mark` symbol takes the new drawing, the `cp-logo` symbol takes the new logo shapes (viewBox `0 0 1140 250`) with their custom-property inks; rewrite both comments (the master's stroke extends into the three compagnons, the letter whole only with them; `viewBox="0 0 1140 250"`), verified by `grep` showing no `1188` and no old path in the file
- [x] 2.3 In `docs/site/index.html` and `docs/site/fr.html`: the inline `cp-logo` symbol recopied from `header.hbs` (and the inline `cp-mark` symbol, which the guard of 3.2 found), the brand `viewBox` and `aspect-ratio` set to `1140`, verified by `cargo test -p compagnon-cli --test repository inline_marks_are_named_or_decorative`, `headers_show_the_compagnon_by_mairistem_logo`, `a_header_still_showing_the_mairistem_logo_is_caught` and the `grep` of 3.3
- [x] 2.4 In `docs/theme/index.hbs` (two `viewBox`) and `docs/theme/mairistem.css` (`aspect-ratio: 1140 / 250`, phone `min-width: 128px`); in `README.md` and `README.fr.md` the logo's `width="403"`, verified by `cargo test -p compagnon-cli --test repository both_readmes_show_the_light_and_dark_mark`, `headers_show_the_compagnon_by_mairistem_logo` and `git grep -n 1188 -- docs README.md README.fr.md crates` returning nothing

## 3. The manual and the guard

- [x] 3.1 In `crates/compagnon-cli/src/docs.rs`, `MARK` takes the new drawing in `currentColor`; update the comment of `crates/compagnon-cli/assets/docs.css` (the C's stroke and the dots that end it), verified by `cargo test -p compagnon-cli offline_manual_inlines_the_mark_without_external_images` and `compagnon docs --write` rendering the new mark
- [x] 3.2 In `crates/compagnon-cli/tests/repository.rs`, add a helper `mark_copy_problems(text, file)` that reports a copy lacking the reference path `d` or circles of `docs/assets/compagnon-mark.svg`, naming the file, and the tests `every_copy_of_the_mark_draws_the_reference_shapes` (the dark mark, both logos, the favicon, `header.hbs`, both landing pages and `src/docs.rs`) and `a_copy_of_the_mark_with_another_stroke_is_caught` (an altered copy yields a problem naming its file) — scenario "A copy of the mark that differs from the reference is caught" — verified by both passing
- [x] 3.3 Check that `M180.82,177.71 A82,82 0 1 1 180.82,72.29` no longer appears in the product, verified by `git grep -n 'M180.82,177.71 A82,82 0 1 1 180.82,72.29' -- . ':(exclude)_compagnon/changes'` returning nothing (the archive and this change's own plan quote it on purpose; the regression test of 1.2 writes it in two halves)

## 4. Release and verification

- [x] 4.1 `CHANGELOG.md`'s `## [Unreleased]` is generated from the archived changes: its entry comes from the proposal's `## Release note`, written by `compagnon changelog --write` once the change is archived (an explicit step on the user's side), verified then by `compagnon doctor` reporting the changelog up to date; before that, verified by `compagnon validate` accepting the release note
- [x] 4.2 Render the light and dark marks at 16, 32 and 250 px, the favicon at 16 px on a light (#ffffff) and a dark (#202124) tab-bar background, and both logos with Playwright into the scratchpad, and look at them: the C reads as a C at 16 px and its opening is free — a manual check, since legibility cannot be asserted by a test
- [x] 4.3 No documentation chapter describes the drawing (checked by `grep` in `docs/en` and `docs/fr`), so no chapter changes; run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and `compagnon validate`, all passing
