# Tasks

## 1. Prerequisite

- [ ] 1.1 Check that the `formation-v1` release of `mairistem/compagnon` holds `compagnon-c0.mp4` to `compagnon-c11.mp4` and `compagnon-aide-memoire.pdf`; if it does not, stop and ask the maintainer to publish it before going on, verified by `gh api repos/mairistem/compagnon/releases/tags/formation-v1` listing the thirteen asset names, and their total size recorded in the change (it must stay well under the 900 MB budget of 6.2)

## 2. Checks first (they fail until the pages are done)

- [ ] 2.1 In `docs_checks.rs`, add `TRAINING_VIDEOS` (file, chapter, duration for the twelve videos, as the spec's table gives them) and `video_problems(md, lang)`: for each `<figure class="video">`, report a missing figcaption title, a figure or `<video` not named by that title (`aria-labelledby`), `<video` without `controls` or `preload="none"`, a fallback link not naming the video, a `src` outside `https://mairistem.github.io/compagnon/videos/`, no fallback link, no duration in the figcaption, a summary under 40 words, and in English no "in French" note or no `lang="fr"`; with unit tests `a_video_without_its_summary_or_autoloading_is_caught`, `an_english_video_not_said_in_french_is_caught` and `a_complete_video_figure_passes`, verified by `cargo test -p compagnon-cli video`
- [ ] 2.2 Add the suite test `every_video_is_in_its_place_in_both_editions` (each file exactly once per edition, in its chapter, no `video_problems`) and the unit test `a_video_missing_from_one_edition_is_caught`, plus `the_cheat_sheet_sits_beside_the_last_video` (both quickstarts link `https://mairistem.github.io/compagnon/videos/compagnon-aide-memoire.pdf`), verified by these tests failing on the current pages with the names of the missing videos
- [ ] 2.3 Change `ARCHIVE_REQUESTS` to `["archive it", "archive-le"]` and update `the_french_archiving_request_is_recognised`; add `the_french_edition_holds_the_trainings_requests` (no « Le plan me va », « réalise-le », « réalise la modification », « archive-la » in the French chapters, `docs/site/fr.html`, `README.fr.md`; the introduction's diagram names Approuver and Réaliser, not Valider and Construire) and its unit test `an_earlier_wording_is_caught`, verified by `cargo test -p compagnon-cli archiv` and the new test failing on the current French edition
- [ ] 2.4 Make the tunnel table and the tests expect the French title « Réaliser et classer » for `guides/build-and-file.md` (`both_editions_read_as_the_tunnel`, `each_tunnel_page_leads_to_the_next`), verified by them failing on the current French `SUMMARY.md`

## 3. Offline manual

- [ ] 3.1 In `docs.rs`, add `without_videos(md)`, turning each `<video …>…</video>` into a link reading « Voir la vidéo : TITRE (DURÉE) » / "Watch the video: TITLE (DURATION, in French)", its ▶ hidden from assistive technology, from the figure's `<figcaption>`, and apply it in the HTML manual and in `--print` (after `without_drawings`), with unit tests `print_turns_each_video_into_a_link` and `the_manual_links_to_each_video_and_holds_no_video_element` (no `<video`, twelve links with their summaries, for both languages) and `a_video_without_title_still_becomes_a_link` (the link then named by its file), verified by `cargo test -p compagnon-cli docs::`
- [ ] 3.2 Say in the `--print` help (`main.rs`) and in the `compagnon docs` section of `reference/cli.md`, in both editions, that each video becomes a link, verified by `compagnon docs --help` showing it and `grep -n video docs/*/src/reference/cli.md`

## 4. Pages, French edition

- [ ] 4.1 Write the twelve French video figures (title, sentence, `<video controls preload="none">` with its fallback link, figcaption « Vidéo · m min ss », summary of 40 to 120 words drawn from the brief, following the lexicon: « spécifications », « compétences », « enregistrement », `_compagnon/`) in `introduction.md`, `installation.md` (c1, c3), `workflow.md`, `guides/mcp.md`, `guides/review-a-plan.md` (c5, c6), `guides/build-and-file.md` (c7, c8), `faq.md` (new section « Quand ça coince »), `skills.md`, `quickstart.md` (c11 with the PDF link), verified by `every_video_is_in_its_place_in_both_editions` and `the_french_book_holds_no_anglicism` passing for French
- [ ] 4.2 Align the French wording: the introduction diagram and its `aria-label` (Approuver, Réaliser), the four requests in `introduction.md`, `quickstart.md`, `skills.md`, `guides/build-and-file.md`, `docs/site/fr.html`, `README.fr.md`; retitle `guides/build-and-file.md` « Réaliser et classer » in its heading, `SUMMARY.md` and every « Étape suivante » or link text naming it, verified by `the_french_edition_holds_the_trainings_requests`, `both_editions_read_as_the_tunnel` and `each_tunnel_page_leads_to_the_next`

## 5. Pages, English edition

- [ ] 5.1 Write the twelve English video figures at the same places, with an English title, sentence and summary, `lang="fr"` on the `<video>` and "Video in French, French subtitles" in the figcaption; add the FAQ section "When it gets stuck" and the cheat sheet link in `quickstart.md`, verified by `every_video_is_in_its_place_in_both_editions` and `the_cheat_sheet_sits_beside_the_last_video` passing

## 6. Theme and site

- [ ] 6.1 Style `figure.video` in `docs/theme/mairistem.css` (the diagrams' frame, title in the heading color, 16:9 `aspect-ratio`, `width: 100%`, light and dark), without gradient or another font, verified by `the_look_follows_the_mairistem_design_system` passing and a Playwright screenshot of `guides/review-a-plan.html` at 320 px and 1280 px, light and dark, showing no horizontal scroll
- [ ] 6.2 In `.github/workflows/docs.yml`, before the Pages upload, download the `formation-v1` files into `site/videos` with `gh release download` (`GH_TOKEN: ${{ github.token }}`) fail naming the first of the thirteen expected files that is missing, then fail printing the measured size and the budget when `site/` exceeds 900 MB, verified by running the step locally against the release into a scratch directory, then with one name removed from the expected list to see it fail naming that file and by reading `docs.yml`: the step comes before `upload-pages-artifact` and the `deploy` job, so a failure leaves the published site as it was (a manual check: the step needs GitHub's network and token, which the test suite does not have)

## 7. Verification

- [ ] 7.0 After the first deployment, run `curl -sfI` on the thirteen URLs under `https://mairistem.github.io/compagnon/videos/` and see each answer 200 with `Content-Type: video/mp4` (or `application/pdf`), verified by the command's output (manual: it needs the deployed site)

- [ ] 7.1 Build both books (`mdbook build docs/en`, `mdbook build docs/fr`) and open `fr/introduction.html` and `en/guides/review-a-plan.html` with Playwright: each video figure renders, the `<video>` element loads nothing before play (no request to `videos/` in the page's network log); in light and dark, Tab reaches each player in reading order with visible focus and Space starts it; the accessibility tree names each figure and player by its title, the English `<video>` has `lang="fr"`; the figure's text reaches 4.5:1 against its frame; and a list of each video with the `## ` heading above it matches the spec's table for both editions (24 placements), verified by the script's output
- [ ] 7.2 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `compagnon validate`, verified by all four passing
- [ ] 7.3 Report to the maintainer the gaps between the videos and the product, which the pages do not follow: the `.compagnon` / `compagnon` folder where Compagnon creates `_compagnon/`, and plans "attached to the Jira ticket" while Compagnon reads Jira only, verified by the report in the final summary
