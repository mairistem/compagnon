# Review record: c-ends-in-three-dots

<!-- compagnon-review: 1 -->

## plan.challenge

Mode: isolated.

### skeptic

#### R-skeptic-1 The grep checks of tasks 2.4 and 3.3 could never return nothing

```yaml
severity: medium
confidence: high
location: "tasks.md#3. The manual and the guard"
evidence: |
  - [ ] 3.3 Check that `M180.82,177.71 A82,82 0 1 1 180.82,72.29` no longer appears in the product, verified by `git grep -n 'M180.82,177.71' -- . ':!_compagnon/changes'` returning nothing (the archive and this change's own plan quote it on purpose)
recommendation: Scope both greps so they can pass — exclude `target/` and `_compagnon/changes/` (the change's own plan quotes the old path and 1188), and for 1188 list the files the grep covers (Cargo.lock holds a checksum with 1188). As first written, 3.3 grepped the whole tree outside the archive and 2.4 grepped `1188` outside the archive and `evals/`, both bound to match the plan itself.
history:
  - status: open
    by: skeptic
  - status: fixed
    by: lead
    ref: "tasks.md 2.4 and 3.3 use `git grep` scoped to the product files"
  - status: fixed
    by: skeptic
```

### accessibility

#### R-accessibility-1 The 16 px check does not render the favicon on the backgrounds it is shown on

```yaml
severity: low
confidence: low
location: "tasks.md#4. Release and verification"
evidence: |
  the favicon at 16 px on a light (#ffffff) and a dark (#202124) tab-bar background
recommendation: In task 4.2, also render `docs/theme/favicon.svg` at 16 px on a light tab-bar background and a dark one (about #202124), and record the result; if the C does not read on dark browser chrome, consider a `prefers-color-scheme: dark` rule inside the favicon turning the stroke white.
history:
  - status: open
    by: accessibility
  - status: fixed
    by: lead
    ref: "tasks.md 4.2 renders the favicon on both tab-bar backgrounds"
    note: The rendering is added. A dark-scheme rule in the favicon is not planned — the request asks for a favicon identical to the light mark, unchanged from today's single version; the result of 4.2 is reported to the user, who decides.
  - status: fixed
    by: accessibility
```

## code.review

Mode: isolated.
Summarized: docs/site/fr.html — over the material limit (59 KB, one-line sprite of SVG paths).
Summarized: docs/site/index.html — over the material limit (58 KB, one-line sprite of SVG paths).
Summarized: docs/theme/mairistem.css — over the material limit (48 KB).

### accessibility

No finding.

### newcomer

#### R-newcomer-1 `opening_problems` hides its geometry in bare numbers and gives two different failures the same message

```yaml
severity: medium
confidence: high
location: "crates/compagnon-cli/tests/repository.rs:258-304"
evidence: |
          if angle <= previous || angle > 325.0 {
recommendation: Name the bounds (stroke end 230..=250, opening from 325) and the circle's center as constants that say why they hold; split the combined condition so a dot out of order (coral, yellow, green) is reported as such and only a dot past 325° as standing in the opening; rename `d`, `ex`, `ey` to `stroke_path`, `end_x`, `end_y`.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "crates/compagnon-cli/tests/repository.rs — Constants C_CENTER, STROKE_END_DEGREES and OPENING_STARTS_AT_DEGREES; the opening and the order are two checks with their own messages; `stroke_path`, `end_x`, `end_y`."
  - status: fixed
    by: newcomer
```

#### R-newcomer-2 `mark_copy_problems` counts strokes through a proxy and slices dot tags in a dense one-liner

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/tests/repository.rs:327-352"
evidence: |
          let dot = &reference[i..i + reference[i..].find("/>").expect("closed") + 2];
recommendation: Say in the docstring that each copy of the mark is one stroke plus its three dots, so every reference dot appears once per stroke; name the count (`mark_copies`) with a comment that the mark's stroke is the only `stroke-width="34"` in these files; pull the tag slicing into a small helper.
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "crates/compagnon-cli/tests/repository.rs — Docstring says each copy is one stroke and three dots; `mark_copies` with a comment on the 34-wide stroke; `svg_tag_at` helper."
  - status: fixed
    by: newcomer
```

#### R-newcomer-3 The regression test rebuilds the old coordinate by trigonometry instead of writing it down

```yaml
severity: low
confidence: high
location: "crates/compagnon-cli/tests/repository.rs:313-325"
evidence: |
      let (x, y0, y1) = (118.0 + 82.0 * 40f64.to_radians().cos(), 177.71, 72.29);
recommendation: Write the old drawing as a literal, `M180.82,177.71 A82,82 0 1 1 180.82,72.29` with its three circles, so the test reads as "this former drawing is rejected".
history:
  - status: open
    by: newcomer
  - status: fixed
    by: developer
    ref: "crates/compagnon-cli/tests/repository.rs — The former stroke is written as literals, in two halves joined by a space, so the former path the request bans outside the archive is still not found verbatim; the comment says why."
  - status: fixed
    by: newcomer
```
