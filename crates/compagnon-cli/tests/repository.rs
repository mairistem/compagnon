//! Checks on the repository's own files: what the product ships besides
//! its code — sources, workflows, installers, documentation — read from
//! the checkout, never written.

use std::fs;
use std::path::{Path, PathBuf};

use compagnon_core::legacy;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/compagnon-cli sits two levels below the root")
        .to_path_buf()
}

fn read(relative: &str) -> String {
    fs::read_to_string(repo().join(relative)).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

/// Every `.rs` file under `dir`, as the paths `read_dir` gives.
fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("a readable directory") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The double-quoted string literals of a Rust source that look like a
/// JSON code: lowercase words joined by `_`.
fn code_like_literals(source: &str) -> Vec<String> {
    source
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|s| {
            s.contains('_')
                && !s.starts_with('_')
                && s.chars().all(|c| c.is_ascii_lowercase() || c == '_')
        })
        .map(str::to_string)
        .collect()
}

#[test]
fn no_json_code_contains_the_former_name() {
    let mut files = Vec::new();
    rust_sources(&repo().join("crates"), &mut files);
    assert!(files.len() > 20, "the sources were found: {}", files.len());
    let mut offenders = Vec::new();
    for file in files {
        if file.ends_with("legacy.rs") {
            continue;
        }
        let source = fs::read_to_string(&file).expect("a readable source");
        for literal in code_like_literals(&source) {
            if literal.contains(legacy::BINARY_STEM) {
                offenders.push(format!("{}: {literal}", file.display()));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "codes naming the former product: {offenders:#?}"
    );
}

#[test]
fn code_like_literals_finds_snake_case_codes() {
    let source = r#"let a = "no_compagnon_root"; let b = "a message, not a code";"#;
    assert_eq!(code_like_literals(source), ["no_compagnon_root"]);
}

#[test]
fn the_contract_lists_the_renamed_codes() {
    let contract = read("crates/compagnon-cli/src/contract.rs");
    for code in [
        "no_compagnon_root",
        "compagnon_version_unsatisfied",
        "legacy_root",
        "legacy_source",
    ] {
        assert!(
            contract.contains(code),
            "contract.rs does not list `{code}`"
        );
    }
}

/// The release workflow, whitespace collapsed to single spaces.
fn release_workflow() -> String {
    read(".github/workflows/release.yml")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn release_workflow_publishes_legacy_archives_only_for_0_7() {
    let flat = release_workflow();
    let former = legacy::ASSET_PREFIX;
    let stem = legacy::BINARY_STEM;
    assert_eq!(
        flat.matches("startsWith(github.ref_name, 'v0.7.')").count(),
        2,
        "both legacy packaging steps are limited to the 0.7 series"
    );
    for needle in [
        format!("legacy=\"{former}-${{version}}-${{target}}\""),
        format!("\"${{legacy}}/{stem}\""),
        format!("$legacy = \"{former}-$version-$target\""),
        format!("\"$legacy/{stem}.exe\""),
        format!(
            "{former}-${{{{ steps.version.outputs.version }}}}-${{{{ matrix.target }}}}.${{{{ matrix.ext }}}}"
        ),
        // Every archive, legacy ones included, is listed in the sums.
        "shasum -a 256 *.tar.gz *.zip > SHA256SUMS".to_string(),
    ] {
        assert!(
            flat.contains(&needle),
            "release.yml must contain `{needle}`"
        );
    }
}

#[test]
fn release_workflow_stages_compagnon_exe_with_the_documents_on_windows() {
    let flat = release_workflow();
    for needle in [
        "$stage = \"compagnon-$version-$target\"",
        "Copy-Item \"target/$target/release/compagnon.exe\" $stage",
        "Copy-Item README.md, README.fr.md, LICENSE, CHANGELOG.md $stage",
        "Compress-Archive -Path $stage -DestinationPath \"$stage.zip\"",
        "cargo build --release --bin compagnon",
    ] {
        assert!(flat.contains(needle), "release.yml must contain `{needle}`");
    }
}

#[test]
fn release_workflow_runs_only_on_version_tags() {
    let flat = release_workflow();
    assert!(
        flat.contains("on: push: tags: - \"v*.*.*\" permissions:"),
        "the only trigger is a version tag"
    );
    assert!(!flat.contains("branches:"), "no branch triggers a release");
}

#[test]
fn installers_honor_a_codev_pin() {
    let former = legacy::ASSET_PREFIX;
    let sh = read("install.sh");
    for needle in [
        "REPO=\"mairistem/compagnon\"".to_string(),
        "version=\"${COMPAGNON_VERSION:-}\"".to_string(),
        format!("version=\"${{{}}}\"", legacy::VERSION_ENV),
        format!("BIN_NAME=\"{}\"", legacy::BINARY_STEM),
        format!("0.[0-6].*) release_name=\"{former}\""),
        "archive=\"${release_name}-${version}-${target}.tar.gz\"".to_string(),
    ] {
        assert!(sh.contains(&needle), "install.sh must contain `{needle}`");
    }
    let ps1 = read("install.ps1");
    for needle in [
        "$repo = 'mairistem/compagnon'".to_string(),
        "$version = $env:COMPAGNON_VERSION".to_string(),
        format!("$env:{}", legacy::VERSION_ENV),
        "if ($version -match '^0\\.[0-6]\\.')".to_string(),
        format!("$releaseName = '{former}'"),
        "$archive     = \"$releaseName-$version-$target.zip\"".to_string(),
    ] {
        assert!(ps1.contains(&needle), "install.ps1 must contain `{needle}`");
    }
    assert!(
        ps1.is_ascii(),
        "install.ps1 stays pure ASCII for PowerShell 5.1"
    );
}

/// The colors an SVG paints with: every `fill="#…"` and `stroke="#…"`.
fn painted_colors(svg: &str) -> Vec<String> {
    ["fill=\"#", "stroke=\"#"]
        .iter()
        .flat_map(|attr| {
            svg.match_indices(attr).map(move |(i, _)| {
                svg[i + attr.len() - 1..]
                    .split('"')
                    .next()
                    .unwrap_or("")
                    .to_lowercase()
            })
        })
        .collect()
}

const MARKS: [&str; 5] = [
    "docs/assets/compagnon-mark.svg",
    "docs/assets/compagnon-mark-dark.svg",
    "docs/assets/compagnon-logo.svg",
    "docs/assets/compagnon-logo-dark.svg",
    "docs/theme/favicon.svg",
];

#[test]
fn compagnon_marks_use_only_the_mairistem_palette() {
    let palette = [
        "#ff5331", "#ffab03", "#004c66", "#00c39b", "#000000", "#ffffff",
    ];
    for file in MARKS {
        let svg = read(file);
        let colors = painted_colors(&svg);
        assert!(!colors.is_empty(), "{file} paints nothing");
        for color in colors {
            assert!(
                palette.contains(&color.as_str()),
                "{file} uses {color}, outside the palette"
            );
        }
        // The logos carry the byline, the marks the name alone.
        let title = if file.contains("-logo") {
            "<title id=\"t\">Compagnon by Mairistem</title>"
        } else {
            "<title id=\"t\">Compagnon</title>"
        };
        assert!(svg.contains(title), "{file} must hold `{title}`");
    }
}

#[test]
fn a_mark_outside_the_palette_is_rejected() {
    let colors = painted_colors(r##"<svg><circle fill="#123456"/><path stroke="#FF5331"/></svg>"##);
    assert_eq!(colors, ["#123456", "#ff5331"]);
}

/// The value of `name="…"` in an SVG tag.
fn svg_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let start = tag.find(&key)? + key.len();
    tag[start..].split('"').next()
}

/// The center of the C's circle on the mark's 250 grid.
const C_CENTER: (f64, f64) = (134.0, 125.0);

/// Where the master's stroke may end, in degrees on the C's circle: at the
/// upper left, leaving room for the three dots before the opening.
const STROKE_END_DEGREES: std::ops::RangeInclusive<f64> = 230.0..=250.0;

/// Past this angle a dot no longer continues the stroke: it stands in the
/// opening of the C, which runs on to the stroke's start at 40°.
const OPENING_STARTS_AT_DEGREES: f64 = 325.0;

/// Where a point of the mark's 250 grid sits on the C's circle, in degrees,
/// clockwise from the right as SVG draws: 0 to 360.
fn angle_on_the_c(x: f64, y: f64) -> f64 {
    (y - C_CENTER.1)
        .atan2(x - C_CENTER.0)
        .to_degrees()
        .rem_euclid(360.0)
}

/// What keeps a mark from reading as a C: the master's stroke runs from the
/// lower right through the bottom and the left, and the three compagnons —
/// coral, yellow, green — continue it up to the top right. A dot past that
/// stands in the opening, and the sign reads as an O.
fn opening_problems(svg: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let stroke_path = svg
        .find("<path ")
        .and_then(|i| svg_attr(&svg[i..], "d"))
        .unwrap_or("");
    // `M x0,y0 A82,82 0 1 1 x1,y1`: the stroke's end is its last pair.
    let end: Vec<f64> = stroke_path
        .rsplit(' ')
        .next()
        .unwrap_or("")
        .split(',')
        .filter_map(|n| n.parse().ok())
        .collect();
    let [end_x, end_y] = end[..] else {
        return vec![format!("no stroke end in `{stroke_path}`")];
    };
    let stroke_end = angle_on_the_c(end_x, end_y);
    if !STROKE_END_DEGREES.contains(&stroke_end) {
        problems.push(format!(
            "the stroke ends at {stroke_end:.1}°, not at the upper left"
        ));
    }
    let mut previous = stroke_end;
    let dots = svg.match_indices("<circle ").map(|(i, _)| &svg[i..]);
    for (tag, color) in dots.zip(["#ff5331", "#ffab03", "#00c39b"]) {
        let at = |name| svg_attr(tag, name).and_then(|v| v.parse::<f64>().ok());
        let (Some(x), Some(y)) = (at("cx"), at("cy")) else {
            problems.push(format!("the {color} dot has no center"));
            continue;
        };
        let angle = angle_on_the_c(x, y);
        if svg_attr(tag, "fill") != Some(color) {
            problems.push(format!("the dot at {angle:.1}° is not {color}"));
        }
        if angle > OPENING_STARTS_AT_DEGREES {
            problems.push(format!(
                "the {color} dot at {angle:.1}° stands in the opening of the C"
            ));
        } else if angle <= previous {
            problems.push(format!(
                "the {color} dot at {angle:.1}° does not follow the stroke and the dots before it"
            ));
        }
        previous = angle;
    }
    if svg.matches("<circle ").count() != 3 {
        problems.push("the mark holds other than three dots".into());
    }
    problems
}

#[test]
fn the_mark_leaves_the_opening_of_the_c_free() {
    let problems = opening_problems(&read("docs/assets/compagnon-mark.svg"));
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn a_mark_with_a_dot_in_the_opening_is_caught() {
    // The drawing before the C ended in its dots: its dots stood in the
    // opening and closed it. Its stroke is written in two halves so that the
    // former path is found nowhere in the product, archives aside.
    let stroke = ["M180.82,177.71", "A82,82 0 1 1 180.82,72.29"].join(" ");
    let old = format!(
        r##"<svg><path d="{stroke}"/><circle cx="214" cy="88" r="16" fill="#ff5331"/><circle cx="222" cy="125" r="16" fill="#ffab03"/><circle cx="214" cy="162" r="16" fill="#00c39b"/></svg>"##
    );
    let problems = opening_problems(&old);
    assert!(
        problems.iter().any(|p| p.contains("stands in the opening")),
        "{problems:?}"
    );
}

/// The tag that starts at `start` in `svg`, up to its closing `/>`.
fn svg_tag_at(svg: &str, start: usize) -> &str {
    let end = svg[start..].find("/>").expect("a closed tag") + 2;
    &svg[start..start + end]
}

/// What a copy of the mark lacks of the reference drawing
/// (`docs/assets/compagnon-mark.svg`). Each copy of the mark is one stroke
/// and its three dots, and a file may hold several copies (a mark and a
/// logo): every stroke must be the reference's, and every reference dot must
/// appear once per stroke. Rust sources hold the SVG with escaped quotes,
/// read back plain.
fn mark_copy_problems(text: &str, file: &str, reference: &str) -> Vec<String> {
    let text = text.replace("\\\"", "\"");
    let mut problems = Vec::new();
    let path = reference
        .find("<path ")
        .expect("the reference has a stroke");
    let reference_path = svg_attr(&reference[path..], "d").expect("the stroke has a path");
    // The mark's stroke is the only one 34 wide in these files: counting
    // them counts the copies of the mark.
    let mark_copies = text.matches("stroke-width=\"34\"").count();
    let reference_strokes = text.matches(&format!("d=\"{reference_path}\"")).count();
    if mark_copies == 0 || reference_strokes != mark_copies {
        problems.push(format!(
            "{file}: {reference_strokes} of its {mark_copies} strokes draw the reference `{reference_path}`"
        ));
    }
    for (i, _) in reference.match_indices("<circle ") {
        let dot = svg_tag_at(reference, i);
        if text.matches(dot).count() != mark_copies {
            problems.push(format!("{file}: lacks the reference dot `{dot}`"));
        }
    }
    problems
}

#[test]
fn every_copy_of_the_mark_draws_the_reference_shapes() {
    let reference = read("docs/assets/compagnon-mark.svg");
    for file in [
        "docs/assets/compagnon-mark-dark.svg",
        "docs/assets/compagnon-logo.svg",
        "docs/assets/compagnon-logo-dark.svg",
        "docs/theme/favicon.svg",
        "docs/theme/header.hbs",
        "docs/site/index.html",
        "docs/site/fr.html",
        "crates/compagnon-cli/src/docs.rs",
    ] {
        let problems = mark_copy_problems(&read(file), file, &reference);
        assert!(problems.is_empty(), "{problems:?}");
    }
}

#[test]
fn a_copy_of_the_mark_with_another_stroke_is_caught() {
    let reference = read("docs/assets/compagnon-mark.svg");
    let altered = reference.replace("A82,82 0 1 1 92.56,54.24", "A82,82 0 1 1 134,43");
    let problems = mark_copy_problems(&altered, "docs/site/index.html", &reference);
    assert!(
        problems
            .iter()
            .any(|p| p.starts_with("docs/site/index.html: 0 of its 1 strokes")),
        "{problems:?}"
    );
}

#[test]
fn both_readmes_show_the_light_and_dark_mark() {
    for readme in ["README.md", "README.fr.md"] {
        let text = read(readme);
        for needle in [
            "srcset=\"docs/assets/compagnon-logo-dark.svg\"",
            "src=\"docs/assets/compagnon-logo.svg\" alt=\"Compagnon by Mairistem\"",
        ] {
            assert!(text.contains(needle), "{readme} must contain `{needle}`");
        }
    }
}

/// Every inline use of the mark in the theme and on the site: either named
/// (`role="img"` with a label) or decorative (`aria-hidden="true"`), never
/// silent noise for a screen reader.
#[test]
fn inline_marks_are_named_or_decorative() {
    for file in [
        "docs/theme/index.hbs",
        "docs/site/index.html",
        "docs/site/fr.html",
    ] {
        let text = read(file);
        let uses: Vec<&str> = text
            .match_indices("<use href=\"#cp-")
            .filter(|(i, _)| {
                text[*i..].starts_with("<use href=\"#cp-mark\">")
                    || text[*i..].starts_with("<use href=\"#cp-logo\">")
            })
            .map(|(i, _)| {
                let start = text[..i].rfind("<svg").expect("inside an svg");
                &text[start..i]
            })
            .collect();
        assert!(
            !uses.is_empty(),
            "{file} shows neither the mark nor the logo"
        );
        for svg in uses {
            let named = svg.contains("role=\"img\"") && svg.contains("aria-label=\"Compagnon");
            let decorative = svg.contains("aria-hidden=\"true\"");
            assert!(
                named || decorative,
                "{file}: a mark is neither named nor decorative: {svg}"
            );
        }
    }
    let theme = read("docs/theme/index.hbs");
    assert!(
        theme.contains("Compagnon, by Mairistem — home"),
        "the English brand link names Compagnon"
    );
    assert!(
        theme.contains("Accueil du site Compagnon, par Mairistem"),
        "the French brand link names Compagnon"
    );
    let site = read("docs/site/index.html");
    assert!(
        site.contains("aria-label=\"Compagnon, by Mairistem — home\""),
        "the site's brand link names Compagnon"
    );
    let french = read("docs/site/fr.html");
    assert!(
        french.contains("aria-label=\"Accueil du site Compagnon, par Mairistem\""),
        "the French home page's brand link names Compagnon"
    );
}

#[test]
fn site_and_introductions_name_compagnon() {
    for file in ["docs/site/index.html", "docs/site/fr.html"] {
        let site = read(file);
        assert!(
            site.contains("<title>Compagnon — "),
            "{file}: the title names Compagnon"
        );
        assert!(
            site.contains("<meta name=\"description\" content=\"Compagnon "),
            "{file}: the description names Compagnon"
        );
    }
    for (lang, needle) in [("en", "compagnonnage"), ("fr", "compagnonnage")] {
        let intro = read(&format!("docs/{lang}/src/introduction.md"));
        assert!(
            intro.starts_with("# Compagnon "),
            "docs/{lang} introduction title"
        );
        assert!(
            intro.contains(needle),
            "docs/{lang} introduction explains the name"
        );
    }
}

/// The words of a README's prose: outside fenced code blocks (```` ``` ````
/// or `~~~`) and HTML lines (the mark's `<picture>`, the demo image).
/// Unlike the chapters' `prose_words`, which this integration test cannot
/// reach, every line starting with `<` is skipped: a README has no
/// `<details>` block, only HTML for its images.
fn readme_words(text: &str) -> usize {
    let mut fence = false;
    let mut words = 0;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence || trimmed.starts_with('<') {
            continue;
        }
        words += line
            .split_whitespace()
            .filter(|w| w.chars().any(char::is_alphanumeric))
            .count();
    }
    words
}

#[test]
fn both_readmes_stay_short_keep_the_one_liners_and_link_the_introduction() {
    for (file, heading, cap) in [
        ("README.md", "## Getting started", 600),
        ("README.fr.md", "## Démarrer", 750),
    ] {
        let text = read(file);
        let words = readme_words(&text);
        assert!(words <= cap, "{file}: {words} words, cap {cap}");
        let start = text
            .find(heading)
            .unwrap_or_else(|| panic!("{file} has no `{heading}`"));
        let rest = &text[start + heading.len()..];
        let section = &rest[..rest.find("\n## ").unwrap_or(rest.len())];
        for needle in [
            "curl -sSL https://raw.githubusercontent.com/mairistem/compagnon/main/install.sh | sh",
            "iwr -useb https://raw.githubusercontent.com/mairistem/compagnon/main/install.ps1 | iex",
            "compagnon init",
            "/compagnon-propose",
        ] {
            assert!(
                section.contains(needle),
                "{file}: `{heading}` lacks `{needle}`"
            );
        }
        let lang = if file.ends_with(".fr.md") { "fr" } else { "en" };
        let problems = readme_problems(&text, lang);
        assert!(problems.is_empty(), "{file}: {problems:?}");
    }
}

/// The five steps of the reading tunnel, per edition, each with the first
/// chapter it opens — the same words as `docs_checks::TUNNEL`, which this
/// integration test cannot reach.
fn steps(lang: &str) -> [(&'static str, &'static str); 5] {
    let chapters = [
        "introduction.html",
        "installation.html",
        "skills.html",
        "workflow.html",
        "guides/existing-project.html",
    ];
    let titles = if lang == "fr" {
        [
            "Découvrir",
            "Démarrer",
            "Au quotidien",
            "Comprendre",
            "Pour l'équipe",
        ]
    } else {
        [
            "Discover",
            "Get started",
            "Every day",
            "Understand",
            "For your team",
        ]
    };
    [0, 1, 2, 3, 4].map(|i| (titles[i], chapters[i]))
}

/// Where the link labelled `label` points, in Markdown (`[label](…)`) or
/// HTML (`href="…">label</a>`), and where the label stands.
fn link_for(text: &str, label: &str) -> Option<(usize, String)> {
    if let Some(i) = text.find(&format!("[{label}](")) {
        let rest = &text[i + label.len() + 3..];
        return Some((i, rest[..rest.find(')')?].to_string()));
    }
    let i = text.find(&format!(">{label}</a>"))?;
    let start = text[..i].rfind("href=\"")? + 6;
    let end = start + text[start..].find('"')?;
    Some((i, text[start..end].to_string()))
}

/// What is wrong with a README's way in: no link to its edition's
/// introduction, the start of the tunnel.
fn readme_problems(text: &str, lang: &str) -> Vec<String> {
    let target = format!("/{lang}/introduction.html");
    if text.contains(&format!("{target})")) {
        Vec::new()
    } else {
        vec![format!("no link to {target}")]
    }
}

/// What is wrong with a home page: a step missing, out of order or not
/// linking the first chapter of its step, the first step after the install
/// command, Jira named before the last step, or no link to its edition's
/// Origins for contributors.
fn home_page_problems(html: &str, lang: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut last = 0;
    for (title, chapter) in steps(lang) {
        let expected = format!("{lang}/{chapter}");
        match link_for(html, title) {
            None => problems.push(format!("no step \"{title}\"")),
            Some((at, target)) => {
                if target != expected {
                    problems.push(format!("\"{title}\" links {target}, not {expected}"));
                }
                if at < last {
                    problems.push(format!("\"{title}\" out of order"));
                }
                last = at;
            }
        }
    }
    if let (Some((first, _)), Some(install)) =
        (link_for(html, steps(lang)[0].0), html.find("curl -sSL"))
        && first > install
    {
        problems.push("the steps come after the install command".into());
    }
    if html.find("Jira").is_some_and(|jira| jira < last) {
        problems.push("Jira is named before the last step".into());
    }
    if !html.contains(&format!("href=\"{lang}/origins.html\"")) {
        problems.push(format!("no link to {lang}/origins.html"));
    }
    problems
}

/// A home page leading with the five steps, then `tail`.
fn home_with_steps(tail: &str) -> String {
    let mut html = String::new();
    for (title, chapter) in steps("en") {
        html.push_str(&format!("<a href=\"en/{chapter}\">{title}</a>\n"));
    }
    html.push_str("<a href=\"en/origins.html\">Origins</a>\n");
    html.push_str(tail);
    html
}

#[test]
fn a_readme_without_the_introduction_is_caught() {
    let text = "Read [the docs](https://mairistem.github.io/compagnon/en/quickstart.html).";
    assert_eq!(
        readme_problems(text, "en"),
        ["no link to /en/introduction.html"]
    );
}

#[test]
fn a_home_page_that_asks_after_installing_is_caught() {
    let html = format!(
        "<pre>curl -sSL https://x/install.sh | sh</pre>\n{}",
        home_with_steps("")
    );
    assert_eq!(
        home_page_problems(&html, "en"),
        ["the steps come after the install command"]
    );
}

#[test]
fn a_home_page_naming_jira_between_two_steps_is_caught() {
    let html = home_with_steps("").replace(
        "<a href=\"en/workflow.html\">",
        "<p>Start from a Jira ticket</p>\n<a href=\"en/workflow.html\">",
    );
    assert_eq!(
        home_page_problems(&html, "en"),
        ["Jira is named before the last step"]
    );
    assert!(home_page_problems(&home_with_steps("<p>Jira</p>"), "en").is_empty());
}

#[test]
fn both_home_pages_lead_with_the_five_steps() {
    for (file, lang) in [("docs/site/index.html", "en"), ("docs/site/fr.html", "fr")] {
        let html = read(file);
        let problems = home_page_problems(&html, lang);
        assert!(problems.is_empty(), "{file}: {problems:?}");
    }
    let english = read("docs/site/index.html");
    let french = read("docs/site/fr.html");
    assert!(
        french.contains("<html lang=\"fr\""),
        "fr.html is not declared French"
    );
    assert!(
        english.contains("href=\"fr.html\" hreflang=\"fr\" lang=\"fr\""),
        "index.html does not link fr.html in French"
    );
    assert!(
        french.contains("href=\"./\" hreflang=\"en\" lang=\"en\""),
        "fr.html does not link the English home page in English"
    );
    for page in [&english, &french] {
        for alternate in [
            "<link rel=\"alternate\" hreflang=\"en\" href=\"./\">",
            "<link rel=\"alternate\" hreflang=\"fr\" href=\"fr.html\">",
        ] {
            assert!(page.contains(alternate), "a home page lacks `{alternate}`");
        }
        assert_eq!(
            page.matches("rel=\"alternate\"").count(),
            2,
            "one alternate per language"
        );
    }
}

/// The header brand links of a page — the links whose opening tag holds
/// `marker` — that do not show the "Compagnon by Mairistem" logo, or still
/// show the Mairistem logo.
fn header_brand_problems(text: &str, marker: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut found = 0;
    for (i, _) in text.match_indices(marker) {
        let start = text[..i].rfind("<a ").unwrap_or(i);
        let end = text[i..].find("</a>").map_or(text.len(), |e| i + e);
        let link = &text[start..end];
        found += 1;
        if !link.contains("<use href=\"#cp-logo\">") {
            problems.push(format!(
                "brand link {found} lacks the Compagnon by Mairistem logo"
            ));
        }
        if link.contains("#mx-logo") {
            problems.push(format!("brand link {found} still shows the Mairistem logo"));
        }
    }
    if found == 0 {
        problems.push("no brand link".into());
    }
    problems
}

#[test]
fn headers_show_the_compagnon_by_mairistem_logo() {
    for (file, marker, count) in [
        ("docs/theme/index.hbs", "class=\"mx-brand-logo\"", 2),
        ("docs/site/index.html", "class=\"brand\"", 1),
        ("docs/site/fr.html", "class=\"brand\"", 1),
    ] {
        let text = read(file);
        assert_eq!(text.matches(marker).count(), count, "{file}: brand links");
        let problems = header_brand_problems(&text, marker);
        assert!(problems.is_empty(), "{file}: {problems:?}");
    }
}

#[test]
fn a_header_still_showing_the_mairistem_logo_is_caught() {
    let page = "<a class=\"brand\" href=\"./\" aria-label=\"Compagnon, by Mairistem — home\">\
                <svg class=\"logo\"><use href=\"#mx-logo\"/></svg></a>";
    assert_eq!(
        header_brand_problems(page, "class=\"brand\""),
        [
            "brand link 1 lacks the Compagnon by Mairistem logo",
            "brand link 1 still shows the Mairistem logo"
        ]
    );
}

/// The home pages' copy buttons sit in each code block's header, beside the
/// command: the script must find the command from the block, not from the
/// button's parent, or a click does nothing and announces nothing.
#[test]
fn home_page_copy_buttons_find_their_command() {
    for file in ["docs/site/index.html", "docs/site/fr.html"] {
        let page = read(file);
        let buttons = page.matches("<button class=\"copy\"").count();
        assert_eq!(buttons, 2, "{file}: two copy buttons");
        for (i, _) in page.match_indices("<button class=\"copy\"") {
            let block_start = page[..i]
                .rfind("<div class=\"codeblock\">")
                .expect("in a code block");
            let block_end = block_start + page[block_start..].find("</div>").expect("closed");
            assert!(
                page[block_start..block_end].contains("<pre"),
                "{file}: a copy button's block has no command"
            );
        }
        assert!(
            page.contains("button.closest('.codeblock')"),
            "{file}: the script finds the command from the button's code block"
        );
        assert!(
            !page.contains("button.parentNode.querySelector('pre')"),
            "{file}: the script looks for the command beside the button, where it is not"
        );
    }
}
