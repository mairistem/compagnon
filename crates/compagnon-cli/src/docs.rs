//! `compagnon docs`: the embedded documentation, rendered as standalone HTML.
//!
//! Three forms:
//! - default: writes to `temp_dir()/compagnon-docs-<version>.html` and opens
//!   it in the system browser;
//! - `--write <PATH>`: writes to the given path, does not open;
//! - `--print`: prints the markdown source to stdout, the diagrams' drawings
//!   left out and their captions kept.
//!
//! Each form takes `--lang en|fr`. The chapters of a language are the ones
//! its `docs/<lang>/src/SUMMARY.md` lists — the same source the website is
//! built from — concatenated in order into a single page (see `build.rs`).
//!
//! The HTML is **standalone** — inline CSS, no CDN dependency, no required
//! JS, viewable offline. In line with the compagnon philosophy: the binary
//! embeds what it needs to work without assuming network access at
//! runtime.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

/// The English chapters, as `(path relative to docs/en/src, markdown)`.
const CHAPTERS_EN: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/docs_en.rs"));

/// The French chapters, same shape as [`CHAPTERS_EN`].
const CHAPTERS_FR: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/docs_fr.rs"));

/// The embedded CSS, injected inline into every rendered HTML page.
const CSS: &str = include_str!("../assets/docs.css");

/// The Compagnon mark, inline so the manual needs nothing beside itself.
/// Decorative: the visible word next to it names the product.
const MARK: &str = "<svg class=\"mark\" viewBox=\"0 0 250 250\" aria-hidden=\"true\" focusable=\"false\">\
<path d=\"M196.82,177.71 A82,82 0 1 1 92.56,54.24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"34\" stroke-linecap=\"round\"/>\
<circle cx=\"129.56\" cy=\"43.12\" r=\"16\" fill=\"#ff5331\"/>\
<circle cx=\"166.63\" cy=\"49.77\" r=\"16\" fill=\"#ffab03\"/>\
<circle cx=\"196.82\" cy=\"72.29\" r=\"16\" fill=\"#00c39b\"/></svg>";

/// A documentation language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Fr,
}

impl Lang {
    /// The BCP 47 tag, used for `<html lang>` and file names.
    pub fn tag(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
        }
    }

    pub(crate) fn chapters(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Lang::En => CHAPTERS_EN,
            Lang::Fr => CHAPTERS_FR,
        }
    }
}

/// The `<svg …>…</svg>` elements of `text`, each with its byte offset.
/// An unclosed one runs to the end.
pub(crate) fn svg_elements(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(start) = text[from..].find("<svg").map(|i| from + i) {
        let end = text[start..]
            .find("</svg>")
            .map_or(text.len(), |i| start + i + "</svg>".len());
        out.push((start, &text[start..end]));
        from = end;
    }
    out
}

/// `md` without its drawings: each `<svg>…</svg>` element is left out,
/// and the `<figcaption>` after it stays, so that a terminal or a tool
/// reading the markdown gets the caption instead of drawing instructions.
pub fn without_drawings(md: &str) -> String {
    let mut out = String::with_capacity(md.len());
    let mut from = 0;
    for (start, svg) in svg_elements(md) {
        out.push_str(&md[from..start]);
        from = start + svg.len();
    }
    out.push_str(&md[from..]);
    out
}

/// The text between `open` and the next `close` after it. (The checks have
/// their own copy: `docs_checks` exists only in tests.)
fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let start = text.find(open)? + open.len();
    let end = text[start..].find(close)? + start;
    Some(&text[start..end])
}

/// The words of the link that replaces a video: they say that it opens the
/// video, name it, give its duration, and in English say it is in French.
fn video_link_text(lang: Lang, name: &str, duration: Option<&str>) -> String {
    match (lang, duration) {
        (Lang::En, Some(d)) => format!("Watch the video: {name} ({d}, in French)"),
        (Lang::En, None) => format!("Watch the video: {name} (in French)"),
        (Lang::Fr, Some(d)) => format!("Voir la vidéo : {name} ({d})"),
        (Lang::Fr, None) => format!("Voir la vidéo : {name}"),
    }
}

/// The opening of a video card: a `<details>` block of its own class, which
/// plays a page's video in place.
pub const VIDEO_CARD_OPENING: &str = "<details class=\"video-card\"";

/// The title and duration of a video card's summary, which
/// `docs_checks::card_summary` defines ("Video: <title> · <duration>, in
/// French", « En vidéo : <titre> · <durée> »); the test
/// `the_manual_reads_back_each_card_summary` keeps the two in step.
/// `card` runs from the card's opening to its player.
fn card_title_and_duration(card: &str) -> (Option<&str>, Option<&str>) {
    let summary = between(card, "<summary>", "</summary>")
        .unwrap_or("")
        .trim();
    let line = summary
        .strip_prefix("Video: ")
        .or_else(|| summary.strip_prefix("En vidéo : "))
        .unwrap_or(summary);
    match line.split_once(" · ") {
        Some((title, duration)) => (
            Some(title.trim()).filter(|t| !t.is_empty()),
            Some(duration.trim_end_matches(", in French").trim()).filter(|d| !d.is_empty()),
        ),
        None => (Some(line).filter(|t| !t.is_empty()), None),
    }
}

/// The title and duration of a training figure's `<figcaption>`, written
/// `<span class="video-title" …>TITLE</span> · NOTE, DURATION`: the
/// duration is the last item after a comma, once the title is past (a
/// title may hold a comma). `figure` runs from the figure's opening to its
/// player.
fn figure_title_and_duration(figure: &str) -> (Option<&str>, Option<&str>) {
    let caption = between(figure, "<figcaption>", "</figcaption>").unwrap_or("");
    let title = between(caption, "class=\"video-title\"", "</span>")
        .and_then(|t| t.split_once('>'))
        .map(|(_, title)| title.trim())
        .filter(|title| !title.is_empty());
    let after_title = caption
        .split_once("</span>")
        .map_or(caption, |(_, rest)| rest);
    let duration = after_title.rsplit_once(", ").map(|(_, d)| d.trim());
    (title, duration)
}

/// `md` with each training video turned into a link: every
/// `<video …>…</video>` element becomes a link to its file whose text says
/// that it opens the video, with the title and duration of the figure or
/// the video card that holds it. The manual stays self-contained — the
/// link is followed only on a click — and a terminal reader of `--print`
/// gets an address instead of a player. A player without its title is
/// named by the file.
pub fn without_videos(md: &str, lang: Lang) -> String {
    let mut out = String::with_capacity(md.len());
    let mut from = 0;
    while let Some(start) = md[from..].find("<video").map(|i| from + i) {
        let end = md[start..]
            .find("</video>")
            .map_or(md.len(), |i| start + i + "</video>".len());
        let element = &md[start..end];
        let src = between(element, " src=\"", "\"").unwrap_or("");
        let figure_at = md[..start].rfind("<figure");
        let card_at = md[..start].rfind(VIDEO_CARD_OPENING);
        // A player belongs to the nearest opening before it, a card or a
        // figure. A card's player is named by its card, which has no
        // figcaption: the figure before it would be another video's, or a
        // diagram.
        let (title, duration) = match card_at {
            Some(c) if figure_at.is_none_or(|f| f < c) => card_title_and_duration(&md[c..start]),
            _ => figure_title_and_duration(figure_at.map_or("", |f| &md[f..start])),
        };
        let name = title.unwrap_or_else(|| src.rsplit('/').next().unwrap_or(src));
        let text = video_link_text(lang, name, duration);
        out.push_str(&md[from..start]);
        out.push_str(&format!(
            "<a href=\"{src}\"><span aria-hidden=\"true\">▶</span> {text}</a>"
        ));
        from = end;
    }
    out.push_str(&md[from..]);
    out
}

/// The whole documentation of a language as one markdown document.
///
/// Links between chapters (`concepts.md#delta`, `../faq.md`) are rewritten
/// to in-page anchors, so they keep working once everything sits on a
/// single page.
pub fn markdown(lang: Lang) -> String {
    let chapters = lang.chapters();

    // The anchors of each chapter on the single page. Every heading goes
    // through one slugger, in page order, exactly as `render_html` will do:
    // a heading repeated across chapters ("Archive" in the glossary and in
    // the workflow) gets a `-N` suffix there, while mdBook, one page per
    // chapter, gives it the plain slug. Each chapter maps its own anchors,
    // as mdBook computes them, to the ones of the single page.
    let mut slugger = Slugger::default();
    let mut chapter_anchors: HashMap<&str, ChapterAnchors> = HashMap::new();
    for (path, source) in chapters {
        let mut local = Slugger::default();
        let mut anchors = ChapterAnchors::default();
        for (index, heading) in heading_texts(source).into_iter().enumerate() {
            let slug = slugger.slug(&heading);
            if index == 0 {
                anchors.title = slug.clone();
            }
            anchors.headings.insert(local.slug(&heading), slug);
        }
        chapter_anchors.insert(path, anchors);
    }

    let mut out = String::new();
    for (path, source) in chapters {
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str(&rewrite_links(source, path, &chapter_anchors));
    }
    out
}

/// A chapter's anchors on the single page: its title's, and each heading's,
/// keyed by the anchor mdBook gives it on the chapter's own page.
#[derive(Default)]
struct ChapterAnchors {
    title: String,
    headings: HashMap<String, String>,
}

/// Converts markdown into standalone HTML, wrapped in the HTML5 template
/// (doctype, `<head>`, inline CSS, version `<header>`).
///
/// Headings get `id` attributes computed like mdBook's, so the anchors that
/// work on the website work in the single-page HTML too.
pub fn render_html(md: &str, lang: Lang, version: &str) -> String {
    use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};

    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);

    // Collect events so each heading can receive the id computed from its
    // full text, which is only known once its end is reached.
    let mut events: Vec<Event> = Parser::new_ext(md, options).collect();
    let mut slugger = Slugger::default();
    let mut i = 0;
    while i < events.len() {
        if let Event::Start(Tag::Heading { .. }) = &events[i] {
            let mut text = String::new();
            let mut j = i + 1;
            while j < events.len() && !matches!(events[j], Event::End(TagEnd::Heading(_))) {
                if let Event::Text(t) | Event::Code(t) = &events[j] {
                    text.push_str(t);
                }
                j += 1;
            }
            let slug = slugger.slug(&text);
            if let Event::Start(Tag::Heading { id, .. }) = &mut events[i] {
                *id = Some(slug.into());
            }
            i = j;
        }
        i += 1;
    }

    let mut body_html = String::new();
    html::push_html(&mut body_html, events.into_iter());
    let body_html = mark_warning_callouts(&body_html);

    format!(
        "<!doctype html>\n\
         <html lang=\"{lang}\">\n\
         <head>\n\
         <meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>Compagnon — Documentation</title>\n\
         <style>\n{css}\n</style>\n\
         </head>\n\
         <body>\n\
         <header>\n\
         {mark}\n\
         <span class=\"title\">Compagnon</span>\n\
         <span class=\"version\">v{version}</span>\n\
         </header>\n\
         <main>\n\
         {body_html}\n\
         </main>\n\
         </body>\n\
         </html>\n",
        lang = lang.tag(),
        css = CSS,
        mark = MARK,
        version = version,
        body_html = body_html,
    )
}

/// Titles that turn a blockquote into a warning callout, in both languages —
/// the same set the website's theme recognizes.
const WARNING_TITLES: &[&str] = &["Warning", "Attention"];

/// Gives `class="warning"` to the blockquotes that open on a warning title
/// (`> **Warning**`, `> **Attention**`), so the stylesheet can tell them apart
/// from notes. Other blockquotes are left as they are.
fn mark_warning_callouts(html: &str) -> String {
    let mut out = html.to_string();
    for title in WARNING_TITLES {
        out = out.replace(
            &format!("<blockquote>\n<p><strong>{title}</strong>"),
            &format!("<blockquote class=\"warning\">\n<p><strong>{title}</strong>"),
        );
    }
    out
}

/// Default path to write the HTML to — in the system temp directory, with
/// the version in the name to tell apart several binaries installed side by
/// side. Non-English pages also carry their language.
pub fn default_output_path(lang: Lang, version: &str) -> PathBuf {
    let name = match lang {
        Lang::En => format!("compagnon-docs-{version}.html"),
        other => format!("compagnon-docs-{version}-{}.html", other.tag()),
    };
    std::env::temp_dir().join(name)
}

/// Writes the HTML to the given path. The path's parent must exist — we do
/// not create a deep directory tree on the user's behalf.
pub fn write_to(path: &Path, lang: Lang, version: &str) -> io::Result<()> {
    let html = render_html(&without_videos(&markdown(lang), lang), lang, version);
    std::fs::write(path, html)
}

/// Writes to `default_output_path(lang, version)`, then delegates to
/// `open::that(...)` to open it in the system browser.
///
/// Returns the written path — the CLI shows it to the user so they know
/// where to find it if they want to share it again.
pub fn open_default(lang: Lang, version: &str) -> io::Result<PathBuf> {
    let path = default_output_path(lang, version);
    write_to(&path, lang, version)?;
    open::that(&path)?;
    Ok(path)
}

/// The text of every ATX heading of a chapter, outside code fences, with
/// inline code and emphasis markers removed — the text the HTML renderer
/// sees.
pub(crate) fn heading_texts(source: &str) -> Vec<String> {
    let mut in_fence = false;
    let mut out = Vec::new();
    for line in source.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let hashes = line.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') {
            out.push(line[hashes..].replace(['`', '*'], "").trim().to_string());
        }
    }
    out
}

/// Rewrites the inline links of one chapter to anchors of the single page.
///
/// `other.md#anchor` and `#anchor` become the anchor that heading gets on
/// the single page; `other.md` becomes the anchor of that chapter's title.
/// Paths are resolved relative to the current chapter, like mdBook does.
/// External links, and anchors no heading produces, are left alone.
fn rewrite_links(source: &str, chapter: &str, anchors: &HashMap<&str, ChapterAnchors>) -> String {
    let base = Path::new(chapter).parent().unwrap_or(Path::new(""));
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(start) = rest.find("](") {
        out.push_str(&rest[..start + 2]);
        rest = &rest[start + 2..];
        let Some(end) = rest.find(')') else { break };
        let target = &rest[..end];
        out.push_str(&rewrite_target(target, chapter, base, anchors));
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn rewrite_target(
    target: &str,
    chapter: &str,
    base: &Path,
    anchors: &HashMap<&str, ChapterAnchors>,
) -> String {
    if target.contains("://") || target.starts_with("mailto:") {
        return target.to_string();
    }
    let on_page = |path: &str, fragment: &str| {
        anchors
            .get(path)
            .and_then(|a| a.headings.get(fragment))
            .map_or_else(|| format!("#{fragment}"), |slug| format!("#{slug}"))
    };
    if let Some(fragment) = target.strip_prefix('#') {
        return on_page(chapter, fragment);
    }
    let (path, fragment) = match target.split_once('#') {
        Some((p, f)) => (p, Some(f)),
        None => (target, None),
    };
    if !path.ends_with(".md") {
        return target.to_string();
    }
    let resolved = normalize(&base.join(path));
    match (fragment, anchors.get(resolved.as_str())) {
        (Some(f), _) => on_page(&resolved, f),
        (None, Some(chapter)) => format!("#{}", chapter.title),
        // A link to a file outside the book (e.g. the repository README):
        // there is no page to point to, keep it as written.
        (None, None) => target.to_string(),
    }
}

/// Resolves `.` and `..` components without touching the file system.
fn normalize(path: &Path) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for component in path.to_str().unwrap_or_default().split(['/', '\\']) {
        match component {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

/// Heading ids in the style of mdBook: lowercase, alphanumerics kept,
/// spaces turned into `-`, other punctuation dropped, and a `-N` suffix on
/// repeats.
#[derive(Default)]
pub(crate) struct Slugger {
    seen: HashMap<String, usize>,
}

impl Slugger {
    pub(crate) fn slug(&mut self, text: &str) -> String {
        let base: String = text
            .trim()
            .chars()
            .filter_map(|c| {
                if c.is_alphanumeric() || c == '_' || c == '-' {
                    Some(c.to_lowercase().next().unwrap_or(c))
                } else if c.is_whitespace() {
                    Some('-')
                } else {
                    None
                }
            })
            .collect();
        let count = self.seen.entry(base.clone()).or_insert(0);
        let slug = if *count == 0 {
            base
        } else {
            format!("{base}-{count}")
        };
        *count += 1;
        slug
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_embeds_a_non_empty_manual_starting_with_the_title() {
        for lang in [Lang::En, Lang::Fr] {
            let md = markdown(lang);
            assert!(
                md.len() > 1000,
                "{} docs are only {} bytes — they look empty",
                lang.tag(),
                md.len()
            );
            assert!(
                md.starts_with("# Compagnon"),
                "{} docs must start with the `# Compagnon` title",
                lang.tag()
            );
        }
    }

    #[test]
    fn both_languages_have_the_same_chapters() {
        let en: Vec<&str> = CHAPTERS_EN.iter().map(|(p, _)| *p).collect();
        let fr: Vec<&str> = CHAPTERS_FR.iter().map(|(p, _)| *p).collect();
        assert_eq!(en, fr, "docs/en and docs/fr must list the same chapters");
    }

    /// `(id, row)` for each row of the built-in roles table of a Roles
    /// chapter: the first table whose header starts with `| Id |`.
    fn built_in_role_rows(chapter: &str) -> Vec<(String, String)> {
        chapter
            .lines()
            .skip_while(|line| !line.starts_with("| Id |"))
            .skip(2) // the header and its separator
            .take_while(|line| line.starts_with('|'))
            .map(|row| {
                let id = row
                    .split('|')
                    .nth(1)
                    .unwrap_or_default()
                    .trim()
                    .trim_matches('`')
                    .to_string();
                (id, row.to_string())
            })
            .collect()
    }

    fn roles_chapter(lang: Lang) -> &'static str {
        lang.chapters()
            .iter()
            .find(|(path, _)| *path == "roles.md")
            .map(|(_, source)| *source)
            .expect("a roles.md chapter")
    }

    #[test]
    fn roles_chapters_list_exactly_the_catalog() {
        use compagnon_engine::ports::MemoryFileSystem;
        let fs = MemoryFileSystem::new();
        let layout = compagnon_core::Layout::new("/p");
        let schema = compagnon_engine::schemas::resolve(&fs, &layout, "spec-driven").unwrap();
        let catalog = compagnon_core::roles::catalog(schema.graph.schema(), "spec-driven");

        for lang in [Lang::En, Lang::Fr] {
            let rows = built_in_role_rows(roles_chapter(lang));
            for role in &catalog {
                let (_, row) = rows
                    .iter()
                    .find(|(id, _)| id == &role.id)
                    .unwrap_or_else(|| {
                        panic!(
                            "{}: role `{}` is missing from roles.md",
                            lang.tag(),
                            role.id
                        )
                    });
                let name = role.name(lang.tag());
                assert!(
                    row.contains(&format!("| {name} |")),
                    "{}: role `{}` must show its name `{name}`: {row}",
                    lang.tag(),
                    role.id
                );
                for domain in &role.domains {
                    assert!(
                        row.contains(&format!("`{domain}`")),
                        "{}: expert `{}` must name its domain `{domain}`: {row}",
                        lang.tag(),
                        role.id
                    );
                }
            }
            for (id, _) in &rows {
                assert!(
                    catalog.iter().any(|role| &role.id == id),
                    "{}: roles.md lists `{id}`, which is not a role of the catalog",
                    lang.tag()
                );
            }
        }
    }

    #[test]
    fn both_languages_document_the_review_record() {
        for chapters in [CHAPTERS_EN, CHAPTERS_FR] {
            assert!(
                chapters
                    .iter()
                    .any(|(path, _)| *path == "guides/review-record.md"),
                "guides/review-record.md must be in both tables of contents"
            );
        }
    }

    /// What a language's `roles.md` and `reference/configuration.md` fail
    /// to document about triggers and the stack filter.
    fn missing_trigger_docs(roles: &str, configuration: &str) -> Vec<String> {
        let mut missing: Vec<String> = [
            "`paths`",
            "`manifests`",
            "`patterns`",
            "`domain_suggested`",
            "--all-stacks",
        ]
        .into_iter()
        .filter(|needle| !roles.contains(needle))
        .map(|needle| format!("roles.md: {needle}"))
        .collect();
        if !configuration
            .lines()
            .any(|line| line.trim_end() == "## triggers")
        {
            missing.push("reference/configuration.md: a `## triggers` section".into());
        }
        missing
    }

    #[test]
    fn roles_chapters_document_triggers_and_the_stack_filter() {
        for lang in [Lang::En, Lang::Fr] {
            let configuration = lang
                .chapters()
                .iter()
                .find(|(path, _)| *path == "reference/configuration.md")
                .map(|(_, source)| *source)
                .expect("a configuration chapter");
            let missing = missing_trigger_docs(roles_chapter(lang), configuration);
            assert!(missing.is_empty(), "{lang:?}: missing {missing:?}");
        }
        // A chapter that forgets the flag is caught, and named.
        let french = roles_chapter(Lang::Fr).replace("--all-stacks", "--toutes");
        assert_eq!(
            missing_trigger_docs(&french, "## triggers\n"),
            ["roles.md: --all-stacks"]
        );
    }

    /// What a language's chapters fail to say about the review modes.
    fn missing_review_mode_docs(lang: Lang) -> Vec<String> {
        let chapter = |name: &str| {
            lang.chapters()
                .iter()
                .find(|(path, _)| *path == name)
                .map(|(_, source)| *source)
                .unwrap_or_default()
        };
        let mut missing = Vec::new();
        for name in ["roles.md", "reference/configuration.md"] {
            let text = chapter(name);
            for needle in ["review", "mode", "`inline`", "`isolated`"] {
                if !text.contains(needle) {
                    missing.push(format!("{name}: {needle}"));
                }
            }
        }
        let configuration = chapter("reference/configuration.md");
        let review = configuration
            .split("\n## review\n")
            .nth(1)
            .and_then(|rest| rest.split("\n## ").next())
            .unwrap_or_default();
        if !review.contains("review:\n  mode:") {
            missing.push("reference/configuration.md: `review.mode` in `## review`".into());
        }
        if !review.contains("compagnon_version") {
            missing.push("reference/configuration.md: `compagnon_version` in `## review`".into());
        }
        if !chapter("skills.md").contains("`Agent`") {
            missing.push("skills.md: `Agent`".into());
        }
        missing
    }

    #[test]
    fn both_languages_document_the_review_modes() {
        for lang in [Lang::En, Lang::Fr] {
            let missing = missing_review_mode_docs(lang);
            assert!(missing.is_empty(), "{lang:?}: missing {missing:?}");
        }
    }

    /// What a language's chapters fail to say about the role models.
    fn missing_role_model_docs(lang: Lang) -> Vec<String> {
        let chapter = |name: &str| {
            lang.chapters()
                .iter()
                .find(|(path, _)| *path == name)
                .map(|(_, source)| *source)
                .unwrap_or_default()
        };
        let roles_section = chapter("reference/configuration.md")
            .split("\n## roles\n")
            .nth(1)
            .and_then(|rest| rest.split("\n## ").next())
            .unwrap_or_default();
        let checks: [(&str, &str, &[&str]); 3] = [
            (
                "roles.md",
                chapter("roles.md"),
                &[
                    "Sonnet",
                    "Opus",
                    // The measured cost of the isolated mode, quoted in both
                    // editions.
                    "73",
                    "`inherit`",
                    "`invalid_role_model`",
                    "`role_model_unused`",
                    "`invalid_role_review`",
                    "`role_review_unused`",
                ],
            ),
            (
                "reference/configuration.md#roles",
                roles_section,
                &[
                    "| `model` |",
                    "| `review` |",
                    "`inherit`",
                    "`invalid_role_model`",
                    "`role_model_unused`",
                    "`invalid_role_review`",
                    "`role_review_unused`",
                    "[`compagnon_version`](#compagnon_version)",
                    "[`inherits`](#inherits)",
                ],
            ),
            (
                "reference/json-output.md",
                chapter("reference/json-output.md"),
                &[
                    "`roles[].model`, `roles[].modelOrigin`",
                    "\"modelOrigin\"",
                    "`roles[].reviewMode`, `roles[].reviewModeOrigin`",
                    "`steps[].roles[].reviewed`",
                ],
            ),
        ];
        checks
            .iter()
            .flat_map(|(name, text, needles)| {
                needles
                    .iter()
                    .filter(|needle| !text.contains(*needle))
                    .map(move |needle| format!("{name}: {needle}"))
            })
            .collect()
    }

    #[test]
    fn both_languages_document_the_role_models() {
        for lang in [Lang::En, Lang::Fr] {
            let missing = missing_role_model_docs(lang);
            assert!(missing.is_empty(), "{lang:?}: missing {missing:?}");
        }
    }

    #[test]
    fn both_languages_document_search_and_show() {
        for lang in [Lang::En, Lang::Fr] {
            for path in ["reference/cli.md", "reference/json-output.md"] {
                let source = lang
                    .chapters()
                    .iter()
                    .find(|(p, _)| *p == path)
                    .map(|(_, source)| *source)
                    .unwrap_or_else(|| panic!("{lang:?}: no chapter {path}"));
                for command in ["compagnon search", "compagnon show"] {
                    assert!(
                        source.contains(command),
                        "{lang:?}: {path} must name `{command}`"
                    );
                }
            }
        }
    }

    #[test]
    fn both_languages_document_the_related_requirements() {
        for lang in [Lang::En, Lang::Fr] {
            let chapter = |path: &str| {
                lang.chapters()
                    .iter()
                    .find(|(p, _)| *p == path)
                    .map(|(_, source)| *source)
                    .unwrap_or_else(|| panic!("{lang:?}: no chapter {path}"))
            };
            assert!(
                chapter("reference/json-output.md").contains("| `related` |"),
                "{lang:?}"
            );
            assert!(
                chapter("reference/cli.md").contains("`spec_unreadable`"),
                "{lang:?}"
            );
            let skills = chapter("skills.md");
            assert!(
                !skills.contains("compagnon search"),
                "{lang:?}: skills.md still says the skill searches"
            );
        }
    }

    #[test]
    fn both_languages_document_the_keyword_language() {
        for lang in [Lang::En, Lang::Fr] {
            let chapter = |path: &str| {
                lang.chapters()
                    .iter()
                    .find(|(p, _)| *p == path)
                    .map(|(_, source)| *source)
                    .unwrap_or_else(|| panic!("{lang:?}: no chapter {path}"))
            };
            let json = chapter("reference/json-output.md");
            for field in ["| `keywordLanguage` |", "| `keywords` |"] {
                assert!(json.contains(field), "{lang:?}: {field}");
            }
            let guide = chapter("guides/artifact-language.md");
            assert!(guide.contains("`keywordLanguage`"), "{lang:?}");
            assert!(guide.contains("`### Exigence :`"), "{lang:?}");
            assert!(
                guide.contains("pt-BR"),
                "{lang:?}: a language without catalog"
            );
            for path in [
                "guides/artifact-language.md",
                "reference/configuration.md",
                "quickstart.md",
                "skills.md",
            ] {
                let text = chapter(path);
                for stale in [
                    "always stay in English",
                    "template keywords stay in English",
                    "prose only",
                    "structure** of the files in English",
                    "mots-clés structurels en anglais",
                ] {
                    assert!(
                        !text.contains(stale),
                        "{lang:?}: {path} still says `{stale}`"
                    );
                }
            }
            assert!(
                chapter("quickstart.md").contains("prose and structural keywords in"),
                "{lang:?}"
            );
        }
    }

    #[test]
    fn both_languages_document_the_corrections() {
        for (lang, skills_heading) in [
            (Lang::En, "## The author's corrections"),
            (Lang::Fr, "## Les corrections de l'auteur"),
        ] {
            let chapter = |path: &str| {
                lang.chapters()
                    .iter()
                    .find(|(p, _)| *p == path)
                    .map(|(_, source)| *source)
                    .unwrap_or_else(|| panic!("{lang:?}: no chapter {path}"))
            };
            assert!(chapter("skills.md").contains(skills_heading), "{lang:?}");
            let formats = chapter("reference/file-formats.md");
            assert!(formats.contains("## corrections.md"), "{lang:?}");
            for code in [
                "corrections_invalid",
                "corrections_unknown_field",
                "corrections_too_long",
                "corrections_format_unsupported",
            ] {
                assert!(
                    formats.contains(&format!("| `{code}` |")),
                    "{lang:?}: {code}"
                );
            }
            let json = chapter("reference/json-output.md");
            assert!(json.contains("| `correctionsIssues` |"), "{lang:?}");
            assert!(
                chapter("reference/cli.md").contains("file-formats.md#correctionsmd"),
                "{lang:?}"
            );
        }
    }

    #[test]
    fn roles_chapters_carry_the_review_scales() {
        use compagnon_core::review::{Confidence, Severity};
        let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let english = flat(roles_chapter(Lang::En));
        for definition in Severity::ALL
            .map(Severity::definition)
            .into_iter()
            .chain(Confidence::ALL.map(Confidence::definition))
        {
            assert!(
                english.contains(&flat(definition)),
                "en: roles.md must give the definition `{definition}`"
            );
        }
        let french = roles_chapter(Lang::Fr);
        for level in Severity::ALL.map(Severity::as_str) {
            assert!(
                french.contains(&format!("| `{level}` |")),
                "fr: roles.md must list the severity `{level}`"
            );
        }
        // `high` and `low` are both a severity and a confidence: each row
        // appears once per table.
        for level in Confidence::ALL.map(Confidence::as_str) {
            assert!(
                french.matches(&format!("| `{level}` |")).count() >= 2,
                "fr: roles.md must list the confidence `{level}`"
            );
        }
    }

    #[test]
    fn every_chapter_has_exactly_one_top_level_title() {
        for (lang, chapters) in [("en", CHAPTERS_EN), ("fr", CHAPTERS_FR)] {
            for (path, source) in chapters {
                let mut in_fence = false;
                let mut titles = 0;
                for line in source.lines() {
                    if line.trim_start().starts_with("```") {
                        in_fence = !in_fence;
                    } else if !in_fence && line.starts_with("# ") {
                        titles += 1;
                    }
                }
                assert_eq!(titles, 1, "{lang}/{path} must have exactly one `# ` title");
            }
        }
    }

    fn titled(title: &str) -> ChapterAnchors {
        ChapterAnchors {
            title: title.to_string(),
            headings: HashMap::new(),
        }
    }

    #[test]
    fn links_between_chapters_become_in_page_anchors() {
        let mut anchors = HashMap::new();
        anchors.insert("concepts.md", titled("concepts"));
        anchors.insert("reference/cli.md", titled("cli-reference"));
        let source = "See [deltas](concepts.md#delta), [the CLI](../reference/cli.md), \
                      [the site](https://example.com/a.md) and [above](#top).";
        let out = rewrite_links(source, "guides/mcp.md", &anchors);
        assert_eq!(
            out,
            "See [deltas](#delta), [the CLI](#cli-reference), \
             [the site](https://example.com/a.md) and [above](#top)."
        );
    }

    #[test]
    fn a_heading_repeated_across_chapters_keeps_its_links() {
        // "Archive" is a glossary entry and a workflow section: on the
        // single page, the workflow's gets `archive-1`.
        let mut slugger = Slugger::default();
        let mut anchors = HashMap::new();
        for (path, headings) in [
            ("glossary.md", ["Glossary", "Archive"]),
            ("workflow.md", ["The workflow", "Archive"]),
        ] {
            let mut chapter = ChapterAnchors::default();
            let mut local = Slugger::default();
            for (i, h) in headings.iter().enumerate() {
                let slug = slugger.slug(h);
                if i == 0 {
                    chapter.title = slug.clone();
                }
                chapter.headings.insert(local.slug(h), slug);
            }
            anchors.insert(path, chapter);
        }
        let workflow = rewrite_links(
            "See [Archive](#archive) and [the term](glossary.md#archive).",
            "workflow.md",
            &anchors,
        );
        assert_eq!(
            workflow,
            "See [Archive](#archive-1) and [the term](#archive)."
        );
        let glossary = rewrite_links("See [it](workflow.md#archive).", "glossary.md", &anchors);
        assert_eq!(glossary, "See [it](#archive-1).");
    }

    fn percent_decoded(text: &str) -> String {
        let bytes = text.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%'
                && i + 2 < bytes.len()
                && let Ok(b) = u8::from_str_radix(&text[i + 1..i + 3], 16)
            {
                out.push(b);
                i += 3;
                continue;
            }
            out.push(bytes[i]);
            i += 1;
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    #[test]
    fn the_offline_manual_links_land_on_their_heading() {
        // Every in-page link of the manual points to an id a heading gets.
        for lang in [Lang::En, Lang::Fr] {
            let md = markdown(lang);
            let html = render_html(&md, lang, "0.0.0");
            let mut missing = Vec::new();
            let mut rest = html.as_str();
            while let Some(i) = rest.find("href=\"#") {
                rest = &rest[i + 7..];
                let end = rest.find('"').unwrap_or(0);
                // The renderer percent-encodes accents in an href, as the
                // browser decodes them before matching the id.
                let id = percent_decoded(&rest[..end]);
                if !html.contains(&format!("id=\"{id}\"")) {
                    missing.push(id);
                }
            }
            missing.sort();
            missing.dedup();
            assert!(missing.is_empty(), "{lang:?}: {missing:?}");
        }
    }

    #[test]
    fn slugs_follow_mdbook_and_deduplicate() {
        let mut s = Slugger::default();
        assert_eq!(s.slug("Getting started"), "getting-started");
        assert_eq!(
            s.slug("`compagnon init` — what it does"),
            "compagnon-init--what-it-does"
        );
        assert_eq!(s.slug("Getting started"), "getting-started-1");
    }

    #[test]
    fn print_turns_each_video_into_a_link() {
        let md = "<figure class=\"video\" aria-labelledby=\"video-c5\">\n\
                  <figcaption><span class=\"video-title\" id=\"video-c5\">Reading the plan</span> \
                  · video in French, French subtitles, 1 min 54</figcaption>\n\
                  <video controls preload=\"none\" src=\"https://x/compagnon-c5.mp4\">\
                  <a href=\"https://x/compagnon-c5.mp4\">Download</a></video>\n</figure>\n";
        let printed = without_videos(md, Lang::En);
        assert!(!printed.contains("<video"), "{printed}");
        assert!(
            printed.contains(
                "<a href=\"https://x/compagnon-c5.mp4\"><span aria-hidden=\"true\">▶</span> \
                 Watch the video: Reading the plan (1 min 54, in French)</a>"
            ),
            "{printed}"
        );
        assert!(printed.contains("<figcaption>"), "{printed}");
    }

    #[test]
    fn a_video_without_title_still_becomes_a_link() {
        let md = "<figure class=\"video\">\n<video controls src=\"https://x/compagnon-c7.mp4\"></video>\n</figure>\n";
        let printed = without_videos(md, Lang::Fr);
        assert!(!printed.contains("<video"), "{printed}");
        assert!(
            printed.contains("Voir la vidéo : compagnon-c7.mp4</a>"),
            "{printed}"
        );
    }

    #[test]
    fn the_manual_links_to_each_video_and_holds_no_video_element() {
        for lang in [Lang::En, Lang::Fr] {
            let md = without_videos(&markdown(lang), lang);
            let html = render_html(&md, lang, "0.0.0");
            assert!(!html.contains("<video"), "{}", lang.tag());
            // Each video is played twice in the book: on the training page
            // and in its card. Each player becomes a link.
            for (file, _) in crate::docs_checks::TRAINING_VIDEOS {
                let link = format!("<a href=\"{}{file}\">", crate::docs_checks::VIDEOS_BASE);
                assert_eq!(html.matches(&link).count(), 2, "{} {file}", lang.tag());
            }
            // A card's link is named by its own title and duration, and the
            // card keeps its line and its link to the training, now an
            // in-page anchor.
            let cards = crate::docs_checks::video_cards(&md);
            assert_eq!(cards.len(), crate::docs_checks::VIDEO_CARDS.len());
            for card in cards {
                let (title, duration) = card_title_and_duration(card.block);
                let (title, duration) = (title.unwrap(), duration.unwrap());
                let text = video_link_text(lang, title, Some(duration));
                assert!(card.block.contains(&text), "{}: {}", lang.tag(), card.block);
                assert!(
                    html.contains(card.summary),
                    "{}: {}",
                    lang.tag(),
                    card.summary
                );
                assert!(
                    card.target.starts_with('#') && !card.target.contains(".md"),
                    "{}: {}",
                    lang.tag(),
                    card.target
                );
            }
            assert_eq!(
                html.matches("<p class=\"video-summary\">").count(),
                crate::docs_checks::TRAINING_VIDEOS.len(),
                "{}",
                lang.tag()
            );
        }
    }

    #[test]
    fn the_manual_reads_back_each_card_summary() {
        for lang in [Lang::En, Lang::Fr] {
            let summary = crate::docs_checks::card_summary("Lire, le plan", "1 min 54", lang);
            let card = format!("<details class=\"video-card\">\n<summary>{summary}</summary>\n");
            assert_eq!(
                card_title_and_duration(&card),
                (Some("Lire, le plan"), Some("1 min 54")),
                "{summary}"
            );
        }
    }

    #[test]
    fn a_card_video_link_is_named_by_its_card() {
        let src = format!("{}compagnon-c5.mp4", crate::docs_checks::VIDEOS_BASE);
        let md = format!(
            "<figure class=\"diagram\">\n<svg></svg>\n<figcaption>Le plan.</figcaption>\n</figure>\n\n\
             <details class=\"video-card\">\n<summary>En vidéo : Lire le plan · 1 min 54</summary>\n\n\
             <video controls preload=\"none\" src=\"{src}\" aria-label=\"Lire le plan\">\
             <a href=\"{src}\">Lire le plan (vidéo)</a></video>\n\n\
             [Lire le plan : le résumé et toute la formation](../training.md#5-lire-le-plan)\n\n</details>\n"
        );
        let out = without_videos(&md, Lang::Fr);
        assert!(!out.contains("<video"), "{out}");
        assert!(
            out.contains("Voir la vidéo : Lire le plan (1 min 54)</a>"),
            "{out}"
        );
        let en = md.replace(
            "En vidéo : Lire le plan · 1 min 54",
            "Video: Reading the plan · 1 min 54, in French",
        );
        assert!(
            without_videos(&en, Lang::En)
                .contains("Watch the video: Reading the plan (1 min 54, in French)</a>")
        );
    }

    #[test]
    fn print_leaves_out_drawings_and_keeps_captions() {
        let md = "Text.\n\n<figure class=\"diagram\">\n<svg role=\"img\" aria-label=\"x\">\n\
                  <text>Ask</text>\n</svg>\n<figcaption>The workflow.</figcaption>\n</figure>\n";
        let printed = without_drawings(md);
        assert!(!printed.contains("<svg"), "{printed}");
        assert!(
            printed.contains("<figcaption>The workflow.</figcaption>"),
            "{printed}"
        );
        assert!(printed.starts_with("Text."), "{printed}");
        for lang in [Lang::En, Lang::Fr] {
            assert!(!without_drawings(&markdown(lang)).contains("<svg"));
        }
    }

    #[test]
    fn offline_manual_styles_diagrams_in_both_schemes() {
        let html = render_html("# Compagnon\n\nText.\n", Lang::En, "0.7.0");
        let themes = crate::docs_checks::diagram_themes(&html);
        assert_eq!(themes.len(), 2, "a light and a dark diagram theme");
        let dark = html.rfind("@media (prefers-color-scheme: dark)").unwrap();
        let last_ink = html.rfind("--dg-ink:").unwrap();
        assert!(dark < last_ink, "the dark theme sits in the dark scheme");
    }

    #[test]
    fn offline_manual_inlines_the_mark_without_external_images() {
        let html = render_html("# Compagnon\n\nText.\n", Lang::En, "0.7.0");
        assert!(html.contains("<svg class=\"mark\""), "{html}");
        assert!(
            html.contains("<svg class=\"mark\" viewBox=\"0 0 250 250\" aria-hidden=\"true\""),
            "the mark beside the word is decorative: {html}"
        );
        assert!(
            html.contains("<span class=\"title\">Compagnon</span>"),
            "the visible word names the product: {html}"
        );
        for external in ["<img", "src=", "href=\"http", "url("] {
            assert!(
                !html.contains(external),
                "the manual references `{external}`"
            );
        }
    }

    #[test]
    fn render_html_produces_standalone_html5() {
        let out = render_html("# Title\n\nParagraph.", Lang::En, "9.9.9");
        assert!(out.starts_with("<!doctype html>"));
        assert!(out.contains("<html lang=\"en\">"));
        assert!(out.contains("compagnon"));
        assert!(out.contains("v9.9.9"));
        assert!(out.contains("<h1 id=\"title\">Title</h1>"));
        assert!(out.contains("<p>Paragraph.</p>"));
        // Standalone: no reference to an external URL (http://, https://).
        // URLs in the rendered docs body are still tolerated — the test
        // specifically targets `<link>` and `<script src>` tags.
        assert!(
            !out.contains("<link href=\"http"),
            "no external <link> expected (standalone HTML)"
        );
        assert!(
            !out.contains("<script src=\"http"),
            "no external <script src> expected"
        );
    }

    #[test]
    fn warning_callouts_get_their_own_class() {
        let md =
            "> **Warning**\n> Careful.\n\n> **Attention**\n> Prudence.\n\n> **Note**\n> Fine.\n";
        let out = render_html(md, Lang::En, "0.1.0");
        assert_eq!(
            out.matches("<blockquote class=\"warning\">").count(),
            2,
            "{out}"
        );
        assert_eq!(
            out.matches("<blockquote>").count(),
            1,
            "the note stays a plain blockquote"
        );
    }

    #[test]
    fn render_html_marks_the_page_language() {
        let out = render_html("# Titre", Lang::Fr, "0.1.0");
        assert!(out.contains("<html lang=\"fr\">"));
    }

    #[test]
    fn the_reliability_chapter_renders_its_charts() {
        for lang in [Lang::En, Lang::Fr] {
            let html = render_html(&markdown(lang), lang, "0.0.0");
            assert_eq!(
                html.matches("<svg class=\"rel-chart\"").count(),
                3,
                "the three charts — false positives, recall, where the tokens go — pass through as HTML ({lang:?})"
            );
            assert_eq!(html.matches("</svg>").count(), html.matches("<svg").count());
            assert!(!html.contains("&lt;svg"), "a chart was escaped ({lang:?})");
            assert!(html.contains("<dl class=\"rel-tiles\">"), "{lang:?}");
            assert!(CSS.contains(".rel-chart .rel-bar"), "the charts are styled");
        }
    }

    #[test]
    fn render_html_handles_tables_and_code() {
        let md = "\
| A | B |\n\
|---|---|\n\
| 1 | 2 |\n\
\n\
```\n\
let x = 1;\n\
```\n";
        let out = render_html(md, Lang::En, "0.1.0");
        assert!(out.contains("<table>"));
        assert!(out.contains("<code>"));
    }

    #[test]
    fn write_to_writes_the_html_file() {
        let dir = std::env::temp_dir().join("compagnon-docs-test-write");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("docs.html");
        write_to(&path, Lang::En, "0.1.0").unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.starts_with("<!doctype html>"));
        assert!(content.contains("compagnon"));
        // Cleanup.
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn default_output_path_carries_the_version_in_its_name() {
        let p = default_output_path(Lang::En, "1.2.3");
        let name = p.file_name().unwrap().to_string_lossy();
        assert_eq!(name, "compagnon-docs-1.2.3.html");
        let p = default_output_path(Lang::Fr, "1.2.3");
        let name = p.file_name().unwrap().to_string_lossy();
        assert_eq!(name, "compagnon-docs-1.2.3-fr.html");
    }
}
