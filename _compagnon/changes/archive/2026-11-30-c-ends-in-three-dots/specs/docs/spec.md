## MODIFIED Requirements

### Requirement: Compagnon's mark identifies the product in every documentation surface

The repository SHALL hold the Compagnon mark as SVG files under
`docs/assets/`: a color version for light backgrounds and a version for
dark backgrounds, drawn only in the Mairistem palette (`#ff5331`,
`#ffab03`, `#004c66`, `#00c39b`, plus black or white). It SHALL also hold
the "Compagnon by Mairistem" logo — the mark, the word "Compagnon" and
the line "BY MAIRISTEM" — in the same two versions. The logo MUST be
shown:

- at the top of `README.md` and `README.fr.md`, with the variant matching
  the reader's color scheme;
- in the header of the mdBook documentation, in both languages, in place
  of the Mairistem logo and the word "Compagnon" beside it;
- in the header of the landing pages `docs/site/index.html` and
  `docs/site/fr.html`, in place of the Mairistem logo and the word
  "Compagnon" beside it.

The Mairistem logo stays in the footer of the landing pages. The mark
MUST be shown:

- as the favicon of the documentation and of the landing pages;
- in the self-contained HTML file written by `compagnon docs`, inline, with
  no external asset.

A mark or logo that stands alone carries a text alternative naming
Compagnon: `alt` on an image, `role="img"` with `aria-label` on inline SVG
— a `<title>` inside the SVG file is not enough. A mark placed next to the
visible word "Compagnon", or a logo inside a link that has its own
accessible name, is decorative (`aria-hidden="true"`). The brand links
name Compagnon ("Compagnon, by Mairistem — home"; "Accueil du site
Compagnon" in French). The header logo switches to its dark-background
version in the dark themes.

The mark SHALL be drawn as the letter C whose stroke ends in the three
dots: the master's stroke runs clockwise from the lower right, through the
bottom and the left, and stops at the upper left; the three compagnons —
coral, yellow, green, in that order — continue it on the same circle, so
the letter is whole only with them. The opening of the C, on the right,
stays free: no dot stands in it, and the sign does not read as an O, down
to a 16-pixel favicon. Every copy of the mark — the asset files, the
favicon, the header symbols, the landing pages and the manual written by
`compagnon docs` — SHALL draw the same shapes as
`docs/assets/compagnon-mark.svg`, and the logo SHALL hold that mark.

#### Scenario: The offline manual shows the mark without fetching anything

- **WHEN** the user runs `compagnon docs --write manual.html`
- **THEN** `manual.html` holds the Compagnon mark as inline SVG with a text
  alternative naming Compagnon
- **AND** it references no external image

#### Scenario: Both READMEs show the mark

- **GIVEN** the repository's `README.md` and `README.fr.md`
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** it fails unless both reference the light and dark variants of
  the mark under `docs/assets/`, with a non-empty `alt` naming Compagnon

#### Scenario: A mark outside the palette is rejected

- **GIVEN** a mark file under `docs/assets/` using a fill outside the
  Mairistem palette, black and white
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** it fails naming the file and the color

#### Scenario: The headers show the Compagnon by Mairistem logo

- **GIVEN** `docs/theme/index.hbs` (the sidebar brand and the menu bar
  brand), `docs/site/index.html` and `docs/site/fr.html`
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** each header brand link holds the "Compagnon by Mairistem"
  logo, and no Mairistem logo
- **AND** each brand link keeps its accessible name naming Compagnon

#### Scenario: A header still showing the Mairistem logo is caught

- **GIVEN** a home page whose header brand link uses the Mairistem logo
- **WHEN** the check runs on it
- **THEN** it fails naming the page

#### Scenario: The opening of the C stays free

- **GIVEN** `docs/assets/compagnon-mark.svg`
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** it fails if one of the three dots stands in the opening of the
  C, on the right of the mark, rather than at the end of the stroke

#### Scenario: A copy of the mark that differs from the reference is caught

- **GIVEN** a copy of the mark — an asset file, the favicon, the header
  symbols, a landing page or the manual written by `compagnon docs` —
  whose stroke or dots differ from `docs/assets/compagnon-mark.svg`
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** it fails naming the file
