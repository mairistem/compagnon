# Tasks

## 1. The checks

- [ ] 1.1 Extract the player checks of `video_problems` into a function that checks one `<video>` element (`controls`, `preload="none"`, `src` and `poster` on the site, `aria-label`, fallback link, `hreflang="fr"` and no `lang` in English), and keep `video_problems` calling it, verified by the existing tests `each_missing_part_of_a_video_figure_is_caught` and `the_training_page_holds_every_video_in_order` passing unchanged
- [ ] 1.2 Rewrite `video_cards` and `video_card_problems` for the `<details class="video-card">` card: closed (no `open`), its `<summary>` text, its single player checked by 1.1's function and playing the card's own video, then its link to `training.md#<slug>` with the text "Summary and the whole training" / « Le résumé et toute la formation »; update the fixture helper `card_chapters` and the tests `complete_cards_pass`, `a_card_leading_to_another_video_is_caught`, `a_card_in_another_chapter_is_caught`, `an_english_card_that_omits_in_french_is_caught`, verified by those tests and a new test `a_card_playing_another_video_or_loading_it_early_is_caught` (an English "Video: Building" card playing `compagnon-c8.mp4`, a French card without `preload="none"`)
- [ ] 1.3 Let `video_placement_problems` accept a `<video` outside `training.md` only inside a video card, verified by `a_player_outside_the_training_page_or_out_of_order_is_caught` extended with a card that passes and a bare player outside a card that fails
- [ ] 1.4 Make `details_problems` skip the `<details class="video-card">` blocks, verified by a new test `a_video_card_is_not_taken_for_an_under_the_hood_block`

## 2. The manual

- [ ] 2.1 In `docs.rs::without_videos`, name a video's link from the card's summary when a `<details class="video-card">` opens after the last `<figure` before it, verified by a new unit test `a_card_video_link_is_named_by_its_card` (a page with a diagram figure, then a card: the link reads « Voir la vidéo : Lire le plan (1 min 54) ») and by `the_manual_links_to_each_video_and_holds_no_video_element` still passing
- [ ] 2.2 Draw the card in the manual's stylesheet (`crates/compagnon-cli/assets/docs.css`): the summary as the framed line with the coral triangle, the link to the video beneath it once open, verified by `compagnon docs --write` on a scratch path and the card shown closed, then open, in a browser

## 3. The pages

- [ ] 3.1 Replace the twelve cards of each edition (`introduction.md`, `installation.md`, `workflow.md`, `guides/mcp.md`, `guides/review-a-plan.md`, `guides/build-and-file.md`, `faq.md`, `skills.md`, `quickstart.md`) with the `<details>` card, its player copied from the video's player on `training.md`, verified by `every_card_leads_to_its_video` and `the_training_page_holds_every_video_in_order`
- [ ] 3.2 Draw the closed and open card in `docs/theme/mairistem.css`, light and dark: the summary as today's framed button with its coral triangle turning down when open, a `focus-visible` outline, the player at the text column's width in 16:9, verified by screenshots of a closed and an open card in both themes at 1280 px and 390 px
- [ ] 3.3 In `docs/theme/mairistem.js`, pause each `<video>` of a `details.video-card` when it closes, and say so in the file's header comment, verified by a new test `the_theme_pauses_a_video_when_its_card_closes` reading the script for the `toggle` listener on `details.video-card`, and by 4.1

## 4. Verification

- [ ] 4.1 Build both books with mdBook and, with Playwright on `guides/review-a-plan.html` (French) and `guides/build-and-file.html` (English), route the video URLs to a local file and see: no request for `compagnon-c5.mp4` before play; the card opens with Enter and Space from the keyboard; the video plays; closing the card, by click and by keyboard, pauses it; the training link opens `training.html#5-lire-le-plan`, verified by the script's output (manual: the Rust test suite has no browser, so the playing and pausing of a video cannot be tested there)
- [ ] 4.2 Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and `compagnon validate --strict`, verified by each passing (the `compagnon-evals` tests that fail identically on `main` in a shallow clone excepted)

No other documentation is affected: the cards are the documentation, and the README, the home pages and the reference do not describe them.
