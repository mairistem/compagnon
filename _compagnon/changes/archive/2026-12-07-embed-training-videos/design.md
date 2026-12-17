# Design: Embed the Compagnon training videos in the documentation

## Context

The documentation is two mdBooks (`docs/en`, `docs/fr`) built by
`.github/workflows/docs.yml` into `site/en` and `site/fr`, with the home pages
of `docs/site/` copied to the root and deployed to GitHub Pages
(`https://mairistem.github.io/compagnon/`). The same chapters are embedded in
the binary and rendered by `compagnon-cli/src/docs.rs`: `render_html`
passes raw HTML through pulldown-cmark, and `without_drawings` strips the
`<svg>` elements for `--print`. `docs_checks.rs` holds the checks the test
suite runs on both editions: word caps that leave figures out
(`without_figures`), the French lexicon, the `<details>` rules, the Claude
Ship order (whose French archiving request is the constant
`ARCHIVE_REQUESTS`, today « archive-la »).

The videos (1920×1080, H.264, about 16 min 40 in all) are not in the
repository and must not enter its history. The maintainer chose to publish
them as files of a GitHub release.

## Goals / Non-Goals

**Goals:** a reader follows the whole training on one page, and finds
each video from the page it illustrates, in either edition, without a
third-party player; a reader who does not play it gets
the content from the text; the offline manual stays self-contained; the
French pages say what the videos say.

**Non-Goals:** redrawing the diagrams in the videos' style (a follow-up
change, once a mockup is approved, as the existing rule on the design
requires); WebVTT files (the subtitles are burned in and the summary is the
text alternative); changing the wording of the skills themselves.

## Decisions

### Decision: The site copies the release's files at build time and serves them from its own address

`docs.yml` gains a step, before the Pages upload, that runs
`gh release download formation-v1 --dir site/videos` for the twelve videos,
their twelve title cards (`compagnon-cN.jpg`) and
`compagnon-aide-memoire.pdf`, with the workflow's default `GITHUB_TOKEN`
(read access to the repository's contents is enough), then checks that each
of the twenty-five expected files is there and fails naming the first missing
one. The pages reference
`https://mairistem.github.io/compagnon/videos/compagnon-cN.mp4`: an
absolute address works from every chapter depth, in `mdbook serve`, and as a
link in the offline manual.

**Alternatives considered**: linking the release download URL directly —
GitHub serves release files as `application/octet-stream` with
`Content-Disposition: attachment` through a redirect, which Safari does not
play in a `<video>` element; committing the files, or Git LFS — the
maintainer ruled out growing the repository by several hundred megabytes;
a video platform — a third-party player and its cookies on the site, ruled
out by the maintainer.

### Decision: One training page holds the players; the other pages hold a card

The twelve videos live in one chapter, `training.md`, second in Discover:
it is the address to give a newcomer, the training reads in its order,
and the cheat sheet closes it. Where a video helps a page, the page holds
a card instead of a player:

```markdown
<div class="video-card">

[En vidéo : Lire le plan · 1 min 54](../training.md#5-lire-le-plan)

</div>
```

The link is markdown, so mdBook turns it into `training.html#…` and the
offline manual's `rewrite_links` into an anchor of the single page, as for
any link between chapters; it targets the video's `### ` heading, whose
anchor the existing check of the manual's links already verifies. The
theme draws the card as a short button-like line with a ▶ drawn by CSS.

**Alternatives considered**: a player in each page (this change's first
version) — the training could not be followed in order, there was no one
address to share, and nine pages each carried a player; a training page
alone — a reader of "Reviewing a plan" would not learn that a video shows
it; a single video with time ranges (`#t=503,582`) — every later range
moves when one chapter is re-cut, and the player's bar shows the full 16
minutes.

### Decision: One static figure per video, written in the training page

Each video is plain HTML in the chapter's markdown, so mdBook passes it
through unchanged and no preprocessor is added:

```html
<figure class="video" aria-labelledby="video-c5">
<figcaption><span class="video-title" id="video-c5">Lire le plan</span> · vidéo, 1 min 54</figcaption>
<p>Les quatre fichiers du plan, à qui chacun s'adresse, et comment repérer un cas qui manque.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c5" poster="https://mairistem.github.io/compagnon/videos/compagnon-c5.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c5.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c5.mp4">Télécharger la vidéo « Lire le plan »</a></video>
<p class="video-summary">…</p>
</figure>
```

The title lives in the figcaption, with an id that names both the figure
and the player (`aria-labelledby`): a screen reader moving through a page
holding two videos hears "Reading the plan" and "Correcting, then
approving", not two durations. The English figcaption adds "in French,
French subtitles", and the fallback link carries `hreflang="fr"`: a `lang`
on the `<video>` would declare its English name and fallback text French,
not the media. `preload="none"` keeps the page
light: a browser fetches no video until the reader plays. Without a
poster such a player is an empty black box, which invites no one to
play it; the `poster` is the video's title card (« Chapitre 5 — Lire le
plan »), a 1280×720 JPEG of about 30 KB, taken from the video's first
seconds and published in the release beside it.
The summary is in the figure, so the word caps (which leave figures out)
are unchanged, and it is not a `<details>` block, whose summary the
existing rule reserves for "Under the hood". The theme gives
`figure.video` the diagrams' frame, a 16:9 box (`aspect-ratio`,
`width: 100%`) and no horizontal scroll at 320 px.

**Alternatives considered**: an mdBook preprocessor or a `{{#video c5}}`
include — new tooling for twelve figures, and the offline manual would need
to expand it too; a folded transcript in `<details>` — needs an exception to
the "Under the hood" rule for no gain over a short visible summary.

### Decision: The renderer turns `<video>` into a link, for the HTML manual and `--print`

`docs.rs` gains `without_videos(md)`, next to `without_drawings`: each
`<video …>…</video>` element becomes a link whose text says what it does,
`<a href="SRC"><span aria-hidden="true">▶</span> Watch the video: TITLE (DURATION, in French)</a>`
in English and « Voir la vidéo : TITRE (DURÉE) » in French, the title and
duration read from the figure's `<figcaption>`; when the figcaption is
missing (which the checks already reject), the link is named by the file. `markdown(lang)` stays the raw source; `render_html`'s caller
and `--print` apply `without_videos` (and `--print` still applies
`without_drawings`). The figure's other lines stay. A link is followed only on
a click, so the manual stays self-contained as its spec requires. The
function is pure, string in, string out, following decision 0001; it lives
in `compagnon-cli` with the rest of the manual's rendering (decision 0002).

**Alternatives considered**: embedding the videos in the manual — hundreds of
megabytes in a file meant to be shared; dropping the figure entirely — the
reader of the manual would lose the summary.

### Decision: The checks read the placement table from one constant

`docs_checks.rs` gains `TRAINING_VIDEOS: [(file, duration); 12]`, the
training page's order, `VIDEO_CARDS: [(file, chapter); 12]`, the cards'
places, and `video_problems(md)` returning, for each `<figure class="video">`, what
is missing: title, `<video` with `controls` and `preload="none"`, a `src`
under the site's `videos/`, a fallback link, a figcaption with the duration,
a summary of 40 words or more, a `poster` under the site's `videos/`, and in
English the "in French" note. A test walks both editions: the training
page holds the twelve files in order, each under a `### ` heading, and no
other chapter holds a `<video`; each card appears once, in its chapter,
names its video and duration, and links the heading above its video on
the training page. Another checks the cheat sheet link in the training
page and the quickstart, and one checks that `render_html` and `--print`
hold no `<video`.

**Alternatives considered**: checking the section too — the section titles
differ per edition and some will move; the chapter is what a test can hold
without becoming brittle, the section is checked by reading.

### Decision: The French wording follows the videos

The French edition replaces « Valider » and « Construire » in the
introduction's diagram (and its `aria-label`) by « Approuver » and
« Réaliser », « Le plan me va, réalise-le / réalise la modification » by
« Le plan est bon, implémente-le. », « La modification est terminée,
archive-la » by « Le changement est terminé, archive-le. », and titles
`guides/build-and-file.md` « Réaliser et classer » in its heading, its
`SUMMARY.md` entry and every link text that names it. `ARCHIVE_REQUESTS`
becomes `["archive it", "archive-le"]`, and a check lists the earlier
wordings as banned in the French edition, `fr.html` and `README.fr.md`.
The lexicon requirement maps change → « modification » and gave
« réalise la modification » as its example request: the change modifies it
to give « Le plan est bon, implémente-le. » as the example and to allow
« changement », a French word, in the training's request, so that the two
requirements do not contradict each other. The English edition already says "The plan is good,
implement it" and "The change is done, archive it".

**Alternatives considered**: keeping the documentation's wording — the
maintainer chose to align on the videos, which are fixed.

## Risks / Trade-offs

- [The release is not published when the change is merged: every docs
  deployment fails] → The pages are written before the release, at the
  maintainer's request, pointing to the files' final addresses; the branch is
  merged to `main` only once `formation-v1` holds the twenty-five files, and a
  merge made too early only stops the deployment, the published site staying
  as it was.
- [The twelve files are cut from the training's single full video
  (`formation.mp4`, 16 min 41): a cut in the wrong place shows the end of
  one chapter at the start of the next] → Each cut falls in the empty
  background between a chapter's « À retenir » card and the next chapter's
  title card, where the voice is silent; the durations, measured with
  `ffprobe` on the cut files, are those of the brief, and the five files
  received earlier, which carried 2 to 13 seconds more, are not used.
- [A video is replaced in the release under the same name: the site keeps
  serving the previous one until the next deployment] → The release is
  versioned by its tag; a new cut is a new tag (`formation-v2`) and a
  one-line change of the tag in `docs.yml`.
- [The videos show the planning folder as `.compagnon/`: they film
  Compagnon 0.8.0, whose change `hidden-planning-root` (not yet merged)
  moves `_compagnon/` there, while `main` still says `_compagnon/`] → The
  summaries name no folder ("le dossier de Compagnon"), so the pages hold
  before and after the move; whichever change merges second only moves its
  own paths.
- [A video says what the product does not do: plans "attached to the Jira
  ticket" while Compagnon only reads Jira] → The summaries describe the
  product as it is, and the gap is reported to the maintainer.
- [The skills still suggest « réalise la modification » while the French
  pages teach « implémente-le »] → Both requests work, Claude reading the
  intent; changing the skills' text is a workflow change that decision 0008
  wants evaluated, so it is left to its own change.
- [Twelve 1080p videos push the published site towards the GitHub Pages
  limits (1 GB per site, a soft 100 GB of bandwidth per month): a deployment
  over the limit fails for every page, not only the videos] → Task 1.1
  records the release's total size (the twelve files weigh 82 MB in all, the
  cheat sheet aside); the deployment step measures `site/`
  after the download and fails, printing the size and the budget, above
  900 MB; if the videos come near it, they are re-encoded at a lower bitrate
  for a new release tag. Bandwidth is watched in the repository's Pages
  usage; past the soft limit the fallback is a video platform, which the
  maintainer would have to choose again.
- [A long summary makes a page read twice the same content] → Summaries are
  short (40 to 120 words) and say what the video shows, not the page's text
  again.

## Migration Plan

1. The maintainer publishes the `formation-v1` release with the twenty-five
   files: the twelve videos, cut from the full training video, their
   title cards and the PDF. This session cannot upload a release file
   (its GitHub access takes JSON only), so the files are handed to the
   maintainer, who uploads them.
2. The pages, the theme, the renderer and the checks land together; the
   docs workflow downloads the files on its next run.
3. Rollback: revert the commit; the release can stay, nothing points to it.

## Open Questions

- Whether to add WebVTT files later, generated from the burned-in subtitles:
  it adds a `<track>` per video and changes nothing in this design.
