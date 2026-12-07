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

**Goals:** a reader plays each video on the page it illustrates, in either
edition, without a third-party player; a reader who does not play it gets
the content from the text; the offline manual stays self-contained; the
French pages say what the videos say.

**Non-Goals:** redrawing the diagrams in the videos' style (a follow-up
change, once a mockup is approved, as the existing rule on the design
requires); WebVTT files (the subtitles are burned in and the summary is the
text alternative); changing the wording of the skills themselves.

## Decisions

### Decision: The site copies the release's files at build time and serves them from its own address

`docs.yml` gains a step, before the Pages upload, that runs
`gh release download formation-v1 --dir site/videos` for the twelve videos
and `compagnon-aide-memoire.pdf`, with the workflow's default `GITHUB_TOKEN`
(read access to the repository's contents is enough), then checks that each
of the thirteen expected files is there and fails naming the first missing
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

### Decision: One static figure per video, written in the chapter

Each video is plain HTML in the chapter's markdown, so mdBook passes it
through unchanged and no preprocessor is added:

```html
<figure class="video">
<p class="video-title">Lire le plan</p>
<p>Les quatre fichiers du plan, à qui chacun s'adresse, et comment repérer un cas qui manque.</p>
<video controls preload="none" width="1920" height="1080" src="https://mairistem.github.io/compagnon/videos/compagnon-c5.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c5.mp4">Télécharger la vidéo</a></video>
<figcaption>Vidéo · 1 min 54</figcaption>
<p class="video-summary">…</p>
</figure>
```

The English figure adds "Video in French, French subtitles." in its
figcaption and `lang="fr"` on the `<video>`. `preload="none"` keeps each page
at its current weight: a browser fetches nothing until the reader plays.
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
`<video …>…</video>` element becomes `<a href="SRC">▶ TITLE (DURATION)</a>`,
the title and duration read from the figure's `video-title` and
`<figcaption>`. `markdown(lang)` stays the raw source; `render_html`'s caller
and `--print` apply `without_videos` (and `--print` still applies
`without_drawings`). The figure's other lines stay. A link is followed only on
a click, so the manual stays self-contained as its spec requires. The
function is pure, string in, string out, following decision 0001; it lives
in `compagnon-cli` with the rest of the manual's rendering (decision 0002).

**Alternatives considered**: embedding the videos in the manual — hundreds of
megabytes in a file meant to be shared; dropping the figure entirely — the
reader of the manual would lose the summary.

### Decision: The checks read the placement table from one constant

`docs_checks.rs` gains `TRAINING_VIDEOS: [(file, chapter, duration); 12]`
and `video_problems(md)` returning, for each `<figure class="video">`, what
is missing: title, `<video` with `controls` and `preload="none"`, a `src`
under the site's `videos/`, a fallback link, a figcaption with the duration,
a summary of 40 words or more, and in English the "in French" note. A test
walks both editions: each file of the table appears exactly once per
edition, in its chapter, and nowhere else. Another checks the cheat sheet
link in both quickstarts, and one checks that `render_html` and `--print`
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
« Le changement » is French and allowed by the lexicon, which bans only
the English « change ». The English edition already says "The plan is good,
implement it" and "The change is done, archive it".

**Alternatives considered**: keeping the documentation's wording — the
maintainer chose to align on the videos, which are fixed.

## Risks / Trade-offs

- [The release is not published when the change is merged: every docs
  deployment fails] → The first task checks that `formation-v1` holds the
  thirteen files and stops, asking the maintainer, if it does not; the docs
  workflow change is merged only after.
- [A video is replaced in the release under the same name: the site keeps
  serving the previous one until the next deployment] → The release is
  versioned by its tag; a new cut is a new tag (`formation-v2`) and a
  one-line change of the tag in `docs.yml`.
- [The videos say things the documentation does not: a `.compagnon` or
  `compagnon` folder where Compagnon creates `_compagnon/`, and plans
  "attached to the Jira ticket" while Compagnon only reads Jira] → The
  summaries describe the product as it is, and the gaps are reported to the
  maintainer to fix in the videos; the pages are not changed to match an
  error.
- [The skills still suggest « réalise la modification » while the French
  pages teach « implémente-le »] → Both requests work, Claude reading the
  intent; changing the skills' text is a workflow change that decision 0008
  wants evaluated, so it is left to its own change.
- [A long summary makes a page read twice the same content] → Summaries are
  short (40 to 120 words) and say what the video shows, not the page's text
  again.

## Migration Plan

1. The maintainer publishes the `formation-v1` release with the thirteen
   files.
2. The pages, the theme, the renderer and the checks land together; the
   docs workflow downloads the files on its next run.
3. Rollback: revert the commit; the release can stay, nothing points to it.

## Open Questions

- Whether to add WebVTT files later, generated from the burned-in subtitles:
  it adds a `<track>` per video and changes nothing in this design.
