//! Checks on the documentation's shape — the Start here path, its word
//! caps, the glossary, the profiles, the folded blocks, the plain-words
//! requests. Pure functions returning what they find wrong, tested on
//! synthetic inputs, then applied to the embedded chapters of both
//! editions.

use crate::docs::Lang;

/// The fence languages that run commands in a terminal.
const SHELL_LANGS: &[&str] = &["bash", "sh", "shell", "console", "powershell", "pwsh"];

/// The skills, as their commands name them.
pub const SKILLS: [&str; 8] = [
    "compagnon-propose",
    "compagnon-explore",
    "compagnon-onboard",
    "compagnon-configure",
    "compagnon-apply",
    "compagnon-update",
    "compagnon-sync",
    "compagnon-archive",
];

/// One line of a chapter with what surrounds it: inside a fenced block
/// (and its language), inside a `<details>` block.
struct Line<'a> {
    text: &'a str,
    fence: Option<&'a str>,
    details: bool,
}

/// A fence line: its character (a backtick or `~`), how many of them, and
/// the language it names, empty when none.
#[derive(Clone, Copy)]
struct Fence<'a> {
    ch: char,
    len: usize,
    lang: &'a str,
}

/// The fence a line opens or closes, `None` for any other line.
fn fence_marker(trimmed: &str) -> Option<Fence<'_>> {
    let ch = trimmed.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = trimmed.chars().take_while(|c| *c == ch).count();
    (len >= 3).then(|| Fence {
        ch,
        len,
        lang: trimmed[len..].trim(),
    })
}

/// Moves the fence state past one line: `open` is the fence the walk is in.
/// As in CommonMark, only a bare fence of the same character, at least as
/// long, closes it, so a four-backtick block may quote a three-backtick
/// one. Returns whether the line was a fence that opened or closed.
fn step_fence<'a>(open: &mut Option<Fence<'a>>, trimmed: &'a str) -> bool {
    let Some(fence) = fence_marker(trimmed) else {
        return false;
    };
    match *open {
        None => {
            *open = Some(fence);
            true
        }
        Some(o) if fence.ch == o.ch && fence.len >= o.len && fence.lang.is_empty() => {
            *open = None;
            true
        }
        Some(_) => false,
    }
}

/// Walks a chapter, line by line, keeping track of fences and `<details>`.
/// Fence lines and `<details>`/`</details>` lines themselves are skipped.
fn lines(md: &str) -> Vec<Line<'_>> {
    let mut out = Vec::new();
    let mut open: Option<Fence> = None;
    let mut details = 0usize;
    for text in md.lines() {
        let trimmed = text.trim_start();
        if step_fence(&mut open, trimmed) {
            continue;
        }
        let fence = open.map(|f| f.lang);
        if fence.is_none() {
            if trimmed.starts_with("<details") {
                details += 1;
                continue;
            }
            if trimmed.starts_with("</details>") {
                details = details.saturating_sub(1);
                continue;
            }
        }
        out.push(Line {
            text,
            fence,
            details: details > 0,
        });
    }
    out
}

/// The words of a chapter's prose: outside fenced code and `<details>`
/// blocks, a word being a run of non-space characters holding a letter or
/// a digit.
pub fn prose_words(md: &str) -> usize {
    lines(md)
        .iter()
        .filter(|l| l.fence.is_none() && !l.details)
        .flat_map(|l| l.text.split_whitespace())
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count()
}

/// The parts of a `SUMMARY.md`: each `# ` heading but the first (the
/// summary's own title), with the chapter paths listed under it.
pub fn parts(summary: &str) -> Vec<(String, Vec<String>)> {
    let mut parts: Vec<(String, Vec<String>)> = Vec::new();
    let mut seen_title = false;
    for line in summary.lines() {
        if let Some(title) = line.strip_prefix("# ") {
            if seen_title {
                parts.push((title.trim().to_string(), Vec::new()));
            }
            seen_title = true;
            continue;
        }
        if let (Some(start), Some(part)) = (line.find("]("), parts.last_mut()) {
            let path = &line[start + 2..];
            if let Some(end) = path.find(')') {
                part.1.push(path[..end].to_string());
            }
        }
    }
    parts
}

/// What is wrong with an annotated example: one of `parts` (`## ` headings)
/// missing or out of order, or a part without a quoted `markdown` block, or
/// without its `### note` heading after that block.
pub fn example_problems(md: &str, parts: &[&str], note: &str) -> Vec<String> {
    // The quoted plan holds `## ` headings of its own: a part runs from its
    // heading to the next part's, not to the next `## `.
    let starts: Vec<Option<usize>> = parts
        .iter()
        .map(|p| md.find(&format!("## {p}\n")))
        .collect();
    parts
        .iter()
        .enumerate()
        .filter_map(|(i, part)| {
            let Some(start) = starts[i] else {
                return Some(format!("no part \"{part}\""));
            };
            // The part ends where the next part present begins.
            let end = starts[i + 1..].iter().find_map(|s| *s).unwrap_or(md.len());
            if end < start {
                return Some(format!("\"{part}\" comes after the part that follows it"));
            }
            let body = &md[start..end];
            let Some(fence) = body.find("```markdown") else {
                return Some(format!("\"{part}\" quotes no plan"));
            };
            (!body[fence..].contains(&format!("### {note}")))
                .then(|| format!("\"{part}\" has no \"{note}\" after its quoted plan"))
        })
        .collect()
}

/// The text of the first fenced `markdown` block under the `## part`
/// heading of a chapter.
pub fn quoted_block<'a>(md: &'a str, part: &str) -> Option<&'a str> {
    let start = md.find(&format!("## {part}\n"))?;
    let rest = &md[start..];
    let open = rest.find("```markdown\n")? + "```markdown\n".len();
    let close = rest[open..].find("\n```")?;
    Some(&rest[open..open + close])
}

/// The explanations of everyday developer words that pages read by
/// developers leave out.
const GLOSSES: [&str; 4] = [
    "the window where you type commands",
    "a small program that checks",
    "la fenêtre où l'on tape des commandes",
    "un petit programme qui vérifie",
];

/// The glosses of [`GLOSSES`] a chapter holds.
pub fn developer_glosses(md: &str) -> Vec<&'static str> {
    let flat = md
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    GLOSSES.into_iter().filter(|g| flat.contains(g)).collect()
}

/// The five steps of the reading tunnel, in order: each step's title in
/// English and in French, and its chapters.
pub const TUNNEL: [(&str, &str, &[&str]); 5] = [
    ("Discover", "Découvrir", &["introduction.md", "training.md"]),
    (
        "Get started",
        "Démarrer",
        &["installation.md", "quickstart.md"],
    ),
    (
        "Every day",
        "Au quotidien",
        &[
            "skills.md",
            "guides/mcp.md",
            "guides/review-a-plan.md",
            "guides/approve-a-plan.md",
            "guides/build-and-file.md",
        ],
    ),
    (
        "Understand",
        "Comprendre",
        &[
            "workflow.md",
            "concepts.md",
            "guides/decisions.md",
            "roles.md",
            "guides/review-record.md",
        ],
    ),
    (
        "For your team",
        "Pour l'équipe",
        &[
            "guides/existing-project.md",
            "guides/team-rollout.md",
            "guides/inherited-sources.md",
            "guides/artifact-language.md",
            "guides/release-notes.md",
            "guides/custom-schemas.md",
        ],
    ),
];

/// The appendices, read apart from the tunnel.
pub const APPENDICES: (&str, &str, &[&str]) = (
    "Appendices",
    "Annexes",
    &[
        "reference/cli.md",
        "reference/configuration.md",
        "reference/file-formats.md",
        "reference/json-output.md",
        "reference/errors.md",
        "glossary.md",
        "faq.md",
        "guides/example-plan.md",
    ],
);

/// The chapters for contributors, last.
pub const CONTRIBUTING: (&str, &str, &[&str]) = (
    "Contributing",
    "Contribuer",
    &[
        "origins.md",
        "contributing.md",
        "architecture.md",
        "reliability.md",
    ],
);

/// The steps of [`TUNNEL`] written for beginners: Discover, Get started,
/// Every day. Their chapters are capped and show an example.
pub const BEGINNER_STEPS: usize = 3;

/// The index of Every day in [`TUNNEL`].
pub const EVERY_DAY_STEP: usize = 2;

/// The steps of [`TUNNEL`] whose chapters each draw a diagram: all but
/// For your team.
pub const DIAGRAM_STEPS: usize = 4;

/// The chapters of the beginner steps, in reading order.
pub fn beginner_chapters() -> impl Iterator<Item = &'static str> {
    TUNNEL[..BEGINNER_STEPS]
        .iter()
        .flat_map(|(_, _, chapters)| chapters.iter().copied())
}

/// The word cap of a beginner chapter, `(English, French)`: the
/// introduction and the quickstart keep their own.
pub fn chapter_cap(path: &str) -> (usize, usize) {
    match path {
        "introduction.md" => (450, 560),
        "quickstart.md" => (500, 625),
        _ => (1200, 1500),
    }
}

/// A chapter's prose (code, `<details>` and figures not counted) over `cap`
/// words.
pub fn word_cap_problems(md: &str, cap: usize) -> Vec<String> {
    let words = prose_words(&without_figures(md));
    if words > cap {
        vec![format!("{words} words, cap {cap}")]
    } else {
        Vec::new()
    }
}

/// The tunnel's chapters, in reading order.
pub fn tunnel_chapters() -> impl Iterator<Item = &'static str> {
    TUNNEL
        .iter()
        .flat_map(|(_, _, chapters)| chapters.iter().copied())
}

/// How a `SUMMARY.md` departs from the tunnel, the appendices and
/// Contributing, in that order: a part missing or misnamed, a chapter in
/// the wrong part, a missing one, a part out of order, a nested chapter.
pub fn toc_problems(summary: &str, lang: Lang) -> Vec<String> {
    let found = parts(summary);
    let expected: Vec<(&str, &[&str])> = TUNNEL
        .iter()
        .chain([&APPENDICES, &CONTRIBUTING])
        .map(|(en, fr, chapters)| (if lang == Lang::En { *en } else { *fr }, *chapters))
        .collect();
    let mut problems = Vec::new();
    if found.len() != expected.len() {
        problems.push(format!("{} parts, not {}", found.len(), expected.len()));
    }
    for (i, (title, chapters)) in expected.iter().enumerate() {
        let before = problems.len();
        let Some((found_title, listed)) = found.get(i) else {
            problems.push(format!("part \"{title}\" is missing"));
            continue;
        };
        if found_title != title {
            problems.push(format!(
                "part {} is \"{found_title}\", not \"{title}\"",
                i + 1
            ));
        }
        for c in listed {
            if !chapters.contains(&c.as_str()) {
                problems.push(format!("{c} does not belong in \"{title}\""));
            }
        }
        for c in *chapters {
            if !listed.iter().any(|l| l == c) {
                problems.push(format!("{c} is missing from \"{title}\""));
            }
        }
        if problems.len() == before
            && listed
                .iter()
                .map(String::as_str)
                .ne(chapters.iter().copied())
        {
            problems.push(format!("\"{title}\" is out of order: {listed:?}"));
        }
    }
    for line in summary.lines() {
        if line.starts_with(char::is_whitespace) && line.trim_start().starts_with("- [") {
            problems.push(format!("nested: {}", line.trim()));
        }
    }
    problems
}

/// The pages the tunnel removed, without extension: their addresses
/// disappear, with no redirect.
pub const REMOVED_PAGES: [&str; 8] = [
    "choose-your-path",
    "paths/review",
    "paths/build",
    "paths/develop",
    "paths/team",
    "guides/start-from-nothing",
    "guides/repository-integration",
    "guides/moving-from-codev",
];

/// Whether `text` names `page` (a path without extension) as a `.md` or
/// `.html` file: a chapter of the same name in another folder does not
/// count — `guides/review.md` is not `paths/review.md`.
fn names_page(text: &str, page: &str) -> bool {
    let (folder, name) = page.rsplit_once('/').unwrap_or(("", page));
    [".md", ".html"].iter().any(|ext| {
        text.match_indices(&format!("{name}{ext}"))
            .any(|(i, _)| folder.is_empty() || text[..i].ends_with(&format!("{folder}/")))
    })
}

/// What in a text — a chapter, a `SUMMARY.md`, a README, a home page, a
/// `book.toml` — still lists, links or redirects a removed page.
pub fn removed_pages_problems(text: &str) -> Vec<String> {
    let mut problems: Vec<String> = REMOVED_PAGES
        .iter()
        .filter(|page| names_page(text, page))
        .map(|page| format!("names the removed page {page}"))
        .collect();
    if text.contains("[output.html.redirect]") {
        problems.push("redirects an address".into());
    }
    problems
}

/// The chapter path a link written in chapter `from` opens, anchor left
/// out: `../roles.md#x` from `guides/mcp.md` is `roles.md`.
pub fn resolve(from: &str, target: &str) -> String {
    let target = target.split('#').next().unwrap_or_default();
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for segment in target.split('/') {
        match segment {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            s => parts.push(s),
        }
    }
    parts.join("/")
}

/// The links of a text as `(text, target)`, the text with its inner
/// whitespace collapsed (a link may wrap across lines).
fn link_pairs(text: &str) -> Vec<(String, String)> {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    links(&flat)
        .into_iter()
        .map(|(range, target)| (flat[range].to_string(), target))
        .collect()
}

/// The title of a tunnel chapter's last section, per edition.
pub fn next_step_heading(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Next step",
        Lang::Fr => "Étape suivante",
    }
}

/// What is wrong with the end of tunnel chapter `from`: its last `## `
/// section (outside code) is not "Next step", or its first link does not
/// open `next` with `next_title` as its text.
pub fn next_step_problems(
    md: &str,
    from: &str,
    lang: Lang,
    next: &str,
    next_title: &str,
) -> Vec<String> {
    let heading = next_step_heading(lang);
    let all = lines(md);
    let last = all
        .iter()
        .rposition(|l| l.fence.is_none() && l.text.starts_with("## "));
    let Some(at) = last else {
        return vec![format!("has no \"{heading}\" section")];
    };
    let title = all[at].text[3..].trim();
    if title != heading {
        return vec![format!("ends with \"{title}\", not \"{heading}\"")];
    }
    let body: String = all[at + 1..]
        .iter()
        .map(|l| l.text)
        .collect::<Vec<_>>()
        .join("\n");
    match link_pairs(&body).first() {
        None => vec![format!("\"{heading}\" links nothing")],
        Some((text, target)) => {
            let opened = resolve(from, target);
            let mut problems = Vec::new();
            if opened != next {
                problems.push(format!("\"{heading}\" opens {opened}, not {next}"));
            }
            if text != next_title {
                problems.push(format!(
                    "\"{heading}\" reads \"{text}\", not \"{next_title}\""
                ));
            }
            problems
        }
    }
}

/// What is wrong with the skip button of tunnel chapter `from`, if it has
/// one: not right under the title, before the first paragraph; not one
/// link alone; a text that does not read "<who>? Skip to <title>"
/// (« <qui> ? Passez à <titre> ») with the title of the chapter it opens
/// (`title_of`); or a chapter that does not come later in the tunnel
/// (`position_of`, `here` being the chapter's own position).
pub fn skip_problems(
    md: &str,
    from: &str,
    lang: Lang,
    here: usize,
    position_of: impl Fn(&str) -> Option<usize>,
    title_of: impl Fn(&str) -> Option<String>,
) -> Vec<String> {
    const OPEN: &str = "<div class=\"skip-step\">";
    let count = md.matches(OPEN).count();
    if count == 0 {
        return Vec::new();
    }
    let mut problems = Vec::new();
    if count > 1 {
        problems.push(format!("{count} skip buttons"));
    }
    let start = md.find(OPEN).unwrap_or_default();
    // Only the title line may come before the button.
    let mut before = md[..start].lines().filter(|l| !l.trim().is_empty());
    let before_is_title = matches!(
        (before.next(), before.next()),
        (Some(line), None) if line.starts_with("# ") && md.starts_with(line)
    );
    if !before_is_title {
        problems.push("the skip button is not right under the title".into());
    }
    let inner = &md[start + OPEN.len()..];
    let inner = &inner[..inner.find("</div>").unwrap_or(inner.len())];
    let pairs = link_pairs(inner);
    let [(text, target)] = pairs.as_slice() else {
        problems.push(format!("{} links in the skip button", pairs.len()));
        return problems;
    };
    let opened = resolve(from, target);
    let word = match lang {
        Lang::En => "? Skip to ",
        Lang::Fr => " ? Passez à ",
    };
    match (title_of(&opened), text.split_once(word)) {
        (None, _) => problems.push(format!("the skip button opens {opened}, no chapter")),
        (Some(title), Some((who, rest))) if !who.is_empty() && rest == title => {}
        (Some(title), _) => problems.push(format!(
            "the skip button reads \"{text}\", not \"…{}{title}\"",
            word.trim_start()
        )),
    }
    if position_of(&opened).is_none_or(|p| p <= here) {
        problems.push(format!("the skip button leads back or out, to {opened}"));
    }
    problems
}

/// The fenced blocks a beginner sees outside "Under the hood" blocks that
/// are neither a shell block that installs or initializes, nor a
/// `markdown` or `text` excerpt, named by their language.
pub fn beginner_block_problems(md: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for l in lines(md) {
        let Some(lang) = l.fence else { continue };
        if l.details || ["markdown", "text"].contains(&lang) || SHELL_LANGS.contains(&lang) {
            continue;
        }
        let name = if lang.is_empty() { "unnamed" } else { lang };
        let problem = format!("a `{name}` block outside \"Under the hood\"");
        if !found.contains(&problem) {
            found.push(problem);
        }
    }
    found.extend(
        stray_commands(md)
            .into_iter()
            .map(|c| format!("the command `{c}` outside \"Under the hood\"")),
    );
    found
}

/// What a tunnel chapter lacks: a diagram, when `diagram`, and an example
/// block titled "Example" (« Exemple »), when `example`.
pub fn show_and_tell_problems(md: &str, lang: Lang, diagram: bool, example: bool) -> Vec<String> {
    let mut problems = Vec::new();
    if diagram && !md.contains("<figure class=\"diagram\"") {
        problems.push("no diagram".to_string());
    }
    let title = match lang {
        Lang::En => "<p class=\"example-title\">Example</p>",
        Lang::Fr => "<p class=\"example-title\">Exemple</p>",
    };
    let has_example = md.match_indices("<div class=\"example\">").any(|(i, _)| {
        md[i..]
            .trim_start_matches("<div class=\"example\">")
            .trim_start()
            .starts_with(title)
    });
    if example && !has_example {
        problems.push("no example block".to_string());
    }
    problems
}

/// The entries of a `SUMMARY.md`, as `(title, target)`, in order.
pub fn summary_entries(summary: &str) -> impl Iterator<Item = (&str, &str)> {
    summary.lines().filter_map(|line| {
        let rest = line.trim_start().strip_prefix("- [")?;
        let (title, target) = rest.split_once("](")?;
        Some((title, target.trim_end_matches(')')))
    })
}

/// The entries of a `SUMMARY.md` whose title is not the `# ` heading of
/// their chapter, as `path: entry ≠ heading`.
pub fn title_problems(summary: &str, heading_of: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut problems = Vec::new();
    for (title, path) in summary_entries(summary) {
        match heading_of(path) {
            Some(h) if h == title => {}
            Some(h) => problems.push(format!("{path}: entry \"{title}\" ≠ heading \"{h}\"")),
            None => problems.push(format!("{path}: no `# ` heading")),
        }
    }
    problems
}

/// `md` without its `<figure>…</figure>` blocks: a diagram's words are
/// not the chapter's prose.
pub fn without_figures(md: &str) -> String {
    let mut out = String::with_capacity(md.len());
    let mut rest = md;
    while let Some(start) = rest.find("<figure") {
        out.push_str(&rest[..start]);
        match rest[start..].find("</figure>") {
            Some(end) => rest = &rest[start + end + "</figure>".len()..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// The chapters allowed to name GitLab: they describe literally what
/// `compagnon init` prints on a GitLab repository.
pub const GITLAB_EXCEPTIONS: [&str; 2] = ["reference/cli.md", "reference/json-output.md"];

/// The lines of a text naming `word`, in any case: the documentation names
/// neither codev, the product's former name, nor GitLab.
pub fn lines_naming(text: &str, word: &str) -> Vec<String> {
    text.lines()
        .filter(|line| line.to_lowercase().contains(word))
        .map(|line| line.trim().to_string())
        .collect()
}

/// What keeps an entry point from putting Jira forward: it must name Jira
/// and link the Jira guide (`guides/mcp.md`, or `guides/mcp.html` once
/// published).
pub fn jira_problems(text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if !text.contains("Jira") {
        problems.push("never names Jira".to_string());
    }
    if !text.contains("guides/mcp.md") && !text.contains("guides/mcp.html") {
        problems.push("does not link the Jira guide".to_string());
    }
    problems
}

/// Whether a home page names Jira only after the last of `names` (its
/// reading cards), so that the way in still comes first.
pub fn jira_after_last(page: &str, names: &[&str]) -> bool {
    let last = names.iter().filter_map(|l| page.find(l)).max();
    match (last, page.find("Jira")) {
        (Some(last), Some(jira)) => jira > last,
        _ => false,
    }
}

/// What is wrong with the Jira guide's shape: its diagram must come before
/// its first `## ` heading — what the reader gets before how to set it up.
pub fn jira_guide_problems(md: &str) -> Vec<String> {
    let figure = md.find("<figure class=\"diagram\"");
    let heading = md.find("\n## ");
    match (figure, heading) {
        (None, _) => vec!["has no diagram".to_string()],
        (Some(f), Some(h)) if h < f => {
            vec!["shows its first `## ` section before its diagram".to_string()]
        }
        _ => Vec::new(),
    }
}

/// The request that archives a change, as each edition's build guide words
/// it: English "archive it", French « archive-le », as the training says it.
const ARCHIVE_REQUESTS: [&str; 2] = ["archive it", "archive-le"];

/// Where the documentation site serves the training's videos and its cheat
/// sheet. The files live in a GitHub release, not in the repository: the
/// docs deployment copies them here.
pub const VIDEOS_BASE: &str = "https://mairistem.github.io/compagnon/videos/";

/// The one-page cheat sheet shown next to the last video.
pub const CHEAT_SHEET: &str = "compagnon-aide-memoire.pdf";

/// The chapter that holds the training's players, in both editions.
pub const TRAINING_PAGE: &str = "training.md";

/// The training's videos, in the order the training page shows them: file
/// and duration.
pub const TRAINING_VIDEOS: [(&str, &str); 12] = [
    ("compagnon-c0.mp4", "1:04"),
    ("compagnon-c1.mp4", "1:20"),
    ("compagnon-c2.mp4", "1:50"),
    ("compagnon-c3.mp4", "1:27"),
    ("compagnon-c4.mp4", "2:05"),
    ("compagnon-c5.mp4", "1:54"),
    ("compagnon-c6.mp4", "1:06"),
    ("compagnon-c7.mp4", "1:15"),
    ("compagnon-c8.mp4", "1:13"),
    ("compagnon-c9.mp4", "1:14"),
    ("compagnon-c10.mp4", "1:09"),
    ("compagnon-c11.mp4", "1:06"),
];

/// Where each page points to its video: the video, the chapter whose card
/// opens it on the training page.
pub const VIDEO_CARDS: [(&str, &str); 12] = [
    ("compagnon-c0.mp4", "introduction.md"),
    ("compagnon-c1.mp4", "installation.md"),
    ("compagnon-c2.mp4", "workflow.md"),
    ("compagnon-c3.mp4", "installation.md"),
    ("compagnon-c4.mp4", "guides/mcp.md"),
    ("compagnon-c5.mp4", "guides/review-a-plan.md"),
    ("compagnon-c6.mp4", "guides/review-a-plan.md"),
    ("compagnon-c7.mp4", "guides/build-and-file.md"),
    ("compagnon-c8.mp4", "guides/build-and-file.md"),
    ("compagnon-c9.mp4", "faq.md"),
    ("compagnon-c10.mp4", "skills.md"),
    ("compagnon-c11.mp4", "quickstart.md"),
];

/// The fewest words a video's summary holds: below that, a reader who does
/// not play the video does not get its content.
const VIDEO_SUMMARY_MIN_WORDS: usize = 40;

/// A duration as the figures write it: "1:04" → "1 min 04".
pub fn duration_label(duration: &str) -> String {
    duration.replacen(':', " min ", 1)
}

/// The `<figure class="video">…</figure>` blocks of `md`, in order.
pub fn video_figures(md: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(start) = md[from..].find("<figure class=\"video\"").map(|i| from + i) {
        let end = md[start..]
            .find("</figure>")
            .map_or(md.len(), |i| start + i + "</figure>".len());
        out.push(&md[start..end]);
        from = end;
    }
    out
}

/// The text between `open` and the next `close` after it in `text`.
fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let start = text.find(open)? + open.len();
    let end = text[start..].find(close)? + start;
    Some(&text[start..end])
}

/// The value of attribute `name` in the first `<tag …>` of `text`.
fn tag_attribute<'a>(text: &'a str, tag: &str, name: &str) -> Option<&'a str> {
    let start = text.find(&format!("<{tag}"))?;
    let end = text[start..].find('>')? + start;
    attribute(&text[start..end], name)
}

/// The files of the `<video>` elements of `md`, in order.
pub fn video_files(md: &str) -> Vec<&str> {
    video_figures(md)
        .into_iter()
        .filter_map(|figure| tag_attribute(figure, "video", "src"))
        .filter_map(|src| src.strip_prefix(VIDEOS_BASE))
        .collect()
}

/// How a player must be named, so that a screen reader tells the videos of
/// a page apart.
#[derive(Debug, Clone, Copy)]
enum PlayerName<'a> {
    /// On the training page, by the title in its figure's caption, whose id
    /// `aria-labelledby` names.
    LabelledBy(&'a str),
    /// In a card, whose page holds no such caption, by its own
    /// `aria-label`.
    Label(&'a str),
}

/// What is wrong with one player, `video` running from `<video` to
/// `</video>`, titled `title`: what makes it a player that waits to be
/// played, shows its title card, carries its name, offers its file to a
/// browser that cannot play it, and in English says the file is French.
fn player_problems(video: &str, name: PlayerName, title: &str, lang: Lang) -> Vec<String> {
    let mut problems = Vec::new();
    let video_tag = &video[..video.find('>').unwrap_or(video.len())];
    let src = attribute(video_tag, "src").unwrap_or("");
    if !src.starts_with(VIDEOS_BASE) {
        problems.push("its src is not on the documentation site".to_string());
    }
    if !video_tag.split_whitespace().any(|w| w == "controls") {
        problems.push("the player has no controls".to_string());
    }
    if attribute(video_tag, "preload") != Some("none") {
        problems.push("the player does not wait to be played (preload=\"none\")".to_string());
    }
    let poster = format!("{}.jpg", src.strip_suffix(".mp4").unwrap_or(src));
    if attribute(video_tag, "poster") != Some(poster.as_str()) {
        problems.push(format!("the player shows no poster, {poster}"));
    }
    let named = match name {
        PlayerName::LabelledBy(id) => attribute(video_tag, "aria-labelledby") == Some(id),
        PlayerName::Label(label) => {
            attribute(video_tag, "aria-label") == Some(label)
                && attribute(video_tag, "aria-labelledby").is_none()
        }
    };
    if !named {
        problems.push("the player is not named by its title".to_string());
    }
    let fallback = between(video, "<a ", "</a>").unwrap_or("");
    if !fallback.contains(&format!("href=\"{src}\"")) || !fallback.contains(title) {
        problems.push(
            "no link to the file naming the video, for a browser that cannot play it".to_string(),
        );
    }
    // The media's language goes on the link to it: a `lang` on the player
    // would declare its English name and fallback French.
    if lang == Lang::En
        && (!fallback.contains("hreflang=\"fr\"") || attribute(video_tag, "lang").is_some())
    {
        problems.push(
            "it does not say that the video is in French \
             (hreflang=\"fr\" on its link, no lang on the player)"
                .to_string(),
        );
    }
    problems
}

/// What is wrong with each video figure of `md`: what a reader needs is
/// missing — the title naming the figure and the player, the duration, the
/// summary, a player that loads nothing before it is played, a link for a
/// browser that cannot play it, and in English the note that the video is
/// in French. Each problem names its video.
pub fn video_problems(md: &str, lang: Lang) -> Vec<String> {
    let mut problems = Vec::new();
    for figure in video_figures(md) {
        let src = tag_attribute(figure, "video", "src").unwrap_or("");
        let file = src.strip_prefix(VIDEOS_BASE).unwrap_or(src);
        let name = if file.is_empty() {
            "a video figure"
        } else {
            file
        };
        let mut problem = |what: &str| problems.push(format!("{name}: {what}"));
        let Some(start) = figure.find("<video") else {
            problem("no <video> element");
            continue;
        };
        let end = figure[start..]
            .find("</video>")
            .map_or(figure.len(), |i| start + i);
        let video = &figure[start..end];
        let caption = between(figure, "<figcaption>", "</figcaption>").unwrap_or("");
        let id = between(caption, "class=\"video-title\" id=\"", "\"");
        let title = between(caption, "class=\"video-title\"", "</span>")
            .and_then(|t| t.split_once('>'))
            .map(|(_, t)| t.trim())
            .filter(|t| !t.is_empty());
        let Some((id, title)) = id.zip(title) else {
            problem("its figcaption gives no title");
            continue;
        };
        let figure_tag = &figure[..figure.find('>').unwrap_or(figure.len())];
        if attribute(figure_tag, "aria-labelledby") != Some(id) {
            problem("the figure is not named by its title");
        }
        for what in player_problems(video, PlayerName::LabelledBy(id), title, lang) {
            problem(&what);
        }
        match TRAINING_VIDEOS.iter().find(|(f, _)| *f == file) {
            Some((_, duration)) if caption.contains(&duration_label(duration)) => {}
            Some((_, duration)) => {
                problem(&format!(
                    "its figcaption does not give its duration, {duration}"
                ));
            }
            None => problem("not a video of the training"),
        }
        let summary = between(figure, "<p class=\"video-summary\">", "</p>").unwrap_or("");
        if prose_words(summary) < VIDEO_SUMMARY_MIN_WORDS {
            problem(&format!(
                "its summary holds fewer than {VIDEO_SUMMARY_MIN_WORDS} words"
            ));
        }
        if lang == Lang::En && !caption.contains("in French") {
            problem("its figcaption does not say that the video is in French");
        }
    }
    problems
}

/// Where the players depart from the training page: the twelve videos must
/// be in `training.md` of the edition, in the training's order, each under
/// a `### ` heading of its own, and no other chapter holds a player outside
/// a video card. `chapters` is the edition's `(path, markdown)` list.
pub fn video_placement_problems(chapters: &[(&str, &str)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (path, md) in chapters {
        if *path != TRAINING_PAGE && without_video_cards(md).contains("<video") {
            problems.push(format!(
                "{path} holds a video player outside a video card, \
                 which belongs in {TRAINING_PAGE}"
            ));
        }
    }
    let Some((_, page)) = chapters.iter().find(|(path, _)| *path == TRAINING_PAGE) else {
        problems.push(format!("{TRAINING_PAGE} is missing"));
        return problems;
    };
    let expected: Vec<&str> = TRAINING_VIDEOS.iter().map(|(file, _)| *file).collect();
    let shown = video_files(page);
    if shown != expected {
        for file in expected.iter().filter(|f| !shown.contains(f)) {
            problems.push(format!("{file} is missing from {TRAINING_PAGE}"));
        }
        if expected.iter().all(|f| shown.contains(f)) {
            problems.push(format!(
                "{TRAINING_PAGE} shows the videos as {shown:?}, expected once each in the training's order"
            ));
        }
    }
    let headed: Vec<&str> = video_anchors(page).into_iter().map(|a| a.file).collect();
    for file in shown.iter().filter(|f| !headed.contains(f)) {
        problems.push(format!(
            "{file} has no `### ` heading of its own in {TRAINING_PAGE}"
        ));
    }
    problems
}

/// A video of the training page and the `### ` heading right above it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoAnchor {
    /// The video's file, as `TRAINING_VIDEOS` names it.
    pub file: &'static str,
    /// The heading's text, "5. Lire le plan".
    pub heading: String,
    /// The anchor mdBook gives that heading, "5-lire-le-plan".
    pub slug: String,
}

/// Each video of the training page with the `### ` heading right above it.
/// A heading holding several videos, or none of the training's, gives no
/// anchor: a card could not tell which video it opens.
pub fn video_anchors(page: &str) -> Vec<VideoAnchor> {
    // Slugs come from every heading of the page, in order, through one
    // slugger: mdBook numbers a repeated heading ("-1"), so a `### ` slug
    // depends on the headings before it.
    let mut slugger = crate::docs::Slugger::default();
    let slugs: Vec<(String, String)> = crate::docs::heading_texts(page)
        .into_iter()
        .map(|h| {
            let slug = slugger.slug(&h);
            (h, slug)
        })
        .collect();
    let mut out = Vec::new();
    for (heading, body) in sections(page, "### ") {
        // `sections` runs a `### ` body up to the next `### `: a `## ` part
        // that follows belongs to the next heading, not to this video.
        let body = body.split("\n## ").next().unwrap_or("");
        let [file] = video_files(body)[..] else {
            continue;
        };
        let Some((file, _)) = TRAINING_VIDEOS.iter().find(|(f, _)| *f == file) else {
            continue;
        };
        let heading = heading.replace(['`', '*'], "");
        if let Some((_, slug)) = slugs.iter().find(|(h, _)| *h == heading) {
            out.push(VideoAnchor {
                file,
                slug: slug.clone(),
                heading,
            });
        }
    }
    out
}

/// A training heading's title without its chapter number: the training page
/// heads its videos "5. Lire le plan", the cards say « Lire le plan ». The
/// introduction, chapter 0, has no number.
fn title_without_number(heading: &str) -> &str {
    heading
        .split_once(". ")
        .filter(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        .map_or(heading, |(_, title)| title)
}

/// The opening of a video card, as the manual renderer reads it: the
/// "Under the hood" checks leave these `<details>` blocks alone.
pub const VIDEO_CARD_OPENING: &str = crate::docs::VIDEO_CARD_OPENING;

/// A video card of a chapter, as `video_cards` reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoCard<'a> {
    /// The whole block, from `<details` to `</details>`.
    pub block: &'a str,
    /// The `<summary>` text, the card's line when closed.
    pub summary: &'a str,
    /// The text of the link that follows the player.
    pub text: &'a str,
    /// The target of that link.
    pub target: &'a str,
}

/// The video cards of `md`, in order.
pub fn video_cards(md: &str) -> Vec<VideoCard<'_>> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(start) = md[from..].find(VIDEO_CARD_OPENING).map(|i| from + i) {
        let end = md[start..]
            .find("</details>")
            .map_or(md.len(), |i| start + i + "</details>".len());
        let block = &md[start..end];
        let summary = between(block, "<summary>", "</summary>")
            .unwrap_or("")
            .trim();
        // The training link comes after the player, whose fallback link is
        // HTML, not Markdown.
        let after = block.split_once("</video>").map_or(block, |(_, rest)| rest);
        let text = between(after, "[", "](").unwrap_or("");
        let target = between(after, "](", ")").unwrap_or("");
        out.push(VideoCard {
            block,
            summary,
            text,
            target,
        });
        from = end;
    }
    out
}

/// A video card's summary line: "Video: <title> · <duration>, in French",
/// « En vidéo : <titre> · <durée> ». The manual renderer reads it back
/// (`docs::card_title_and_duration`).
pub fn card_summary(title: &str, duration: &str, lang: Lang) -> String {
    match lang {
        Lang::En => format!("Video: {title} · {duration}, in French"),
        Lang::Fr => format!("En vidéo : {title} · {duration}"),
    }
}

/// The sentence a card holds before its player, placing video
/// `compagnon-c<chapter>.mp4` in the training: chapter 0, the introduction,
/// has no exercise.
pub fn card_context(chapter: &str, lang: Lang) -> String {
    match (lang, chapter) {
        (Lang::En, "0") => {
            "The introduction of the Compagnon training: it presents its eleven chapters."
                .to_string()
        }
        (Lang::Fr, "0") => {
            "L'introduction de la formation Compagnon : elle présente ses onze chapitres."
                .to_string()
        }
        (Lang::En, n) => format!(
            "Chapter {n} of 11 of the Compagnon training. Like each chapter, it ends \
             with an exercise to do yourself and what to remember."
        ),
        (Lang::Fr, n) => format!(
            "Chapitre {n} sur 11 de la formation Compagnon. Comme chaque chapitre, il \
             se termine par un exercice à faire vous-même et par ce qu'il faut retenir."
        ),
    }
}

/// `md` without its video cards.
fn without_video_cards(md: &str) -> String {
    let mut out = md.to_string();
    for card in video_cards(md) {
        out = out.replacen(card.block, "", 1);
    }
    out
}

/// Where the video cards depart from the table: each video has exactly one
/// card in the edition, in the chapter `VIDEO_CARDS` gives it, closed, whose
/// summary gives the video's title and duration ("Video: <title> ·
/// <duration>, in French", « En vidéo : <titre> · <durée> »), whose single
/// player plays that video as the training page does, named by its title,
/// and whose link, naming the video, opens the heading above it on the
/// training page. Each problem names its video.
pub fn video_card_problems(chapters: &[(&str, &str)], lang: Lang) -> Vec<String> {
    let mut problems = Vec::new();
    let page = chapters
        .iter()
        .find(|(path, _)| *path == TRAINING_PAGE)
        .map_or("", |(_, md)| md);
    let anchors = video_anchors(page);
    for (file, home) in VIDEO_CARDS {
        let Some(anchor) = anchors.iter().find(|a| a.file == file) else {
            problems.push(format!(
                "{file}: no heading on the training page for a card to open"
            ));
            continue;
        };
        let opens = format!("{TRAINING_PAGE}#{}", anchor.slug);
        let cards: Vec<(&str, VideoCard)> = chapters
            .iter()
            .flat_map(|(path, md)| {
                video_cards(md)
                    .into_iter()
                    .filter(|card| card.target.ends_with(&opens))
                    .map(move |card| (*path, card))
            })
            .collect();
        let [(path, card)] = cards.as_slice() else {
            problems.push(format!(
                "{file}: {} card(s) open it, expected one in {home}",
                cards.len()
            ));
            continue;
        };
        let mut problem = |what: String| problems.push(format!("{file}: {what}"));
        if path != &home {
            problem(format!("its card is in {path}, expected in {home}"));
            continue;
        }
        // The link is relative to the chapter, as mdBook resolves it.
        let target = format!("{}{opens}", "../".repeat(home.matches('/').count()));
        if card.target != target {
            problem(format!("its card links {}, expected {target}", card.target));
            continue;
        }
        let title = title_without_number(&anchor.heading);
        let duration = TRAINING_VIDEOS
            .iter()
            .find(|(f, _)| *f == file)
            .map_or(String::new(), |(_, d)| duration_label(d));
        for what in card_content_problems(card, file, title, &duration, lang) {
            problems.push(format!("{file}: {what}"));
        }
    }
    problems
}

/// What is wrong with the content of `card`, the card of video `file`:
/// its sentence placing the video in the training, closed by default, its
/// summary line, its training link's text, and its single player, which
/// plays `file` as the training page does, named by `title`.
fn card_content_problems(
    card: &VideoCard,
    file: &str,
    title: &str,
    duration: &str,
    lang: Lang,
) -> Vec<String> {
    let mut problems = Vec::new();
    // Chapters 1 to 11 each end on an exercise for the trainee: the card
    // says so before the reader plays it.
    let chapter = file
        .strip_prefix("compagnon-c")
        .and_then(|n| n.strip_suffix(".mp4"))
        .unwrap_or("");
    let context = card_context(chapter, lang);
    let before_player = card.block.split("<video").next().unwrap_or("");
    if !before_player.contains(&context) {
        problems.push(format!(
            "its card does not place it in the training, “{context}”"
        ));
    }
    let opening = &card.block[..card.block.find('>').unwrap_or(card.block.len())];
    if opening
        .split_whitespace()
        .any(|w| w == "open" || w.starts_with("open="))
    {
        problems.push("its card is open by default".to_string());
    }
    let summary = card_summary(title, duration, lang);
    if card.summary != summary {
        problems.push(format!(
            "its card reads “{}”, expected “{summary}”",
            card.summary
        ));
    }
    let text = match lang {
        Lang::En => format!("{title}: summary and the whole training"),
        Lang::Fr => format!("{title} : le résumé et toute la formation"),
    };
    if card.text != text {
        problems.push(format!(
            "its card's link reads “{}”, expected “{text}”",
            card.text
        ));
    }
    let players = card.block.matches("<video").count();
    if players != 1 {
        problems.push(format!("its card holds {players} player(s), expected one"));
        return problems;
    }
    let start = card.block.find("<video").unwrap_or(0);
    let end = card.block[start..]
        .find("</video>")
        .map_or(card.block.len(), |i| start + i);
    let video = &card.block[start..end];
    let src = tag_attribute(video, "video", "src").unwrap_or("");
    if src != format!("{VIDEOS_BASE}{file}") {
        problems.push(format!("its card plays {src}"));
    }
    for what in player_problems(video, PlayerName::Label(title), title, lang) {
        problems.push(format!("its card's player: {what}"));
    }
    problems
}

/// The wordings the French edition gave before it took the training's
/// words: no longer to be offered as a request to say to Claude.
pub const EARLIER_FRENCH_REQUESTS: [&str; 4] = [
    "Le plan me va",
    "réalise-le",
    "réalise la modification",
    "archive-la",
];

/// The earlier wordings `text` still holds, whatever their case: « Archive-la »
/// opening a step is the same request.
pub fn earlier_requests(text: &str) -> Vec<&'static str> {
    let lower = text.to_lowercase();
    EARLIER_FRENCH_REQUESTS
        .iter()
        .copied()
        .filter(|w| lower.contains(&w.to_lowercase()))
        .collect()
}

/// Stems of the verbs that would claim `CODEOWNERS` prevents a push, in
/// English and French; a stem also matches its inflections ("stops",
/// "blocked", « bloquent »).
const BLOCKING_VERBS: [&str; 4] = ["block", "stop", "bloque", "empêche"];

/// What is wrong with the build guide's Claude Ship section — the `## `
/// section that names `/ship`: a name it must hold is missing, it has no
/// archiving request, or `/ship` and `@claude stop` do not both come before
/// that request. Archiving last keeps the specs and the review record in
/// step with what PR Steward pushed.
pub fn claude_ship_problems(md: &str) -> Vec<String> {
    let Some((_, body)) = sections(md, "## ")
        .into_iter()
        .find(|(_, body)| body.contains("/ship"))
    else {
        return vec!["no section names `/ship`".to_string()];
    };
    let mut problems: Vec<String> = ["compagnon validate --strict", "PR Steward", "review.md"]
        .iter()
        .filter(|name| !body.contains(*name))
        .map(|name| format!("the Claude Ship section does not name {name}"))
        .collect();
    // Matched on the lowercased body, so "Archive it" counts too; the first
    // request in either language is the one the steps must precede.
    let lower = body.to_lowercase();
    let archive = ARCHIVE_REQUESTS
        .iter()
        .filter_map(|request| lower.find(request))
        .min();
    let Some(archive) = archive else {
        problems.push("the Claude Ship section has no archiving request".to_string());
        return problems;
    };
    for step in ["/ship", "@claude stop"] {
        match lower.find(step) {
            Some(at) if at < archive => {}
            Some(_) => problems.push(format!("the archiving request comes before {step}")),
            None => problems.push(format!("the Claude Ship section does not name {step}")),
        }
    }
    problems
}

/// What is wrong with the rollout guide's "Who approves what" section: a
/// name the Claude Ship rules need is missing, or a sentence says that
/// `CODEOWNERS` blocks or stops something — it only decides whose approval
/// a pull request needs, not who may push.
pub fn approval_rules_problems(md: &str) -> Vec<String> {
    let Some((_, body)) = sections(md, "## ")
        .into_iter()
        .find(|(h, _)| h == "Who approves what" || h == "Qui approuve quoi")
    else {
        return vec!["no \"Who approves what\" section".to_string()];
    };
    let mut problems: Vec<String> = [
        "Claude Approvals",
        "PR Steward",
        "_compagnon/changes/",
        "_compagnon/decisions/",
        "review.md",
    ]
    .iter()
    .filter(|name| !body.contains(*name))
    .map(|name| format!("\"Who approves what\" does not name {name}"))
    .collect();
    // A rough sentence split, enough for prose: lines are joined, then cut
    // at ". ". Only the sentences naming `CODEOWNERS` are looked at.
    let joined = body.replace('\n', " ");
    for sentence in joined.split(". ") {
        let names_codeowners = sentence.contains("CODEOWNERS");
        let lower = sentence.to_lowercase();
        let claims_blocking = BLOCKING_VERBS.iter().any(|verb| lower.contains(verb));
        if names_codeowners && claims_blocking {
            problems.push(format!(
                "says `CODEOWNERS` blocks or stops: {}",
                sentence.trim()
            ));
        }
    }
    problems
}

/// The error codes still headed in the FAQ, and those `codes` the errors
/// chapter does not head with `### \`code\``.
pub fn faq_code_problems(faq: &str, errors: &str, codes: &[&str]) -> Vec<String> {
    let mut problems = Vec::new();
    for line in faq.lines() {
        let Some(title) = line.strip_prefix("### ") else {
            continue;
        };
        let title = title.trim();
        if title.starts_with('`') && title.ends_with('`') && !title.contains(' ') {
            problems.push(format!("the FAQ still explains {title}"));
        }
    }
    for code in codes {
        let heading = format!("### `{code}`");
        if !errors.lines().any(|l| l.trim() == heading) {
            problems.push(format!("the errors chapter has no {heading}"));
        }
    }
    problems
}

/// The commands of shell blocks outside `<details>` that neither install
/// Compagnon nor run `compagnon init`.
pub fn stray_commands(md: &str) -> Vec<String> {
    lines(md)
        .iter()
        .filter(|l| !l.details && l.fence.is_some_and(|f| SHELL_LANGS.contains(&f)))
        .map(|l| l.text.trim())
        .filter(|t| !t.is_empty() && !t.starts_with('#'))
        .filter(|t| {
            !(t.contains("install.sh")
                || t.contains("install.ps1")
                || *t == "compagnon init"
                || t.starts_with("compagnon init "))
        })
        .map(str::to_string)
        .collect()
}

/// The sections of a chapter opened by headings starting with `level`
/// (`"## "`, `"### "`): heading and body. A deeper heading stays in the
/// body; text before the first heading is dropped.
fn sections(md: &str, level: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in md.lines() {
        if let Some(h) = line.strip_prefix(level) {
            out.push((h.trim().to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

/// What is wrong with a glossary: a required term without its `## `
/// section, or a definition over `cap` words.
pub fn glossary_problems(md: &str, terms: &[&str], cap: usize) -> Vec<String> {
    let sections = sections(md, "## ");
    let mut problems = Vec::new();
    for term in terms {
        match sections.iter().find(|(h, _)| h.eq_ignore_ascii_case(term)) {
            None => problems.push(format!("missing {term}")),
            Some((_, body)) => {
                let words = prose_words(body);
                if words > cap {
                    problems.push(format!("{term}: {words} words"));
                }
            }
        }
    }
    problems
}

/// The shell languages of a chapter's fenced blocks, one entry per block,
/// fences recognised as in [`lines`].
pub fn shell_blocks(md: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut open: Option<Fence> = None;
    for line in md.lines() {
        let was_open = open.is_some();
        if step_fence(&mut open, line.trim_start())
            && !was_open
            && let Some(f) = open
            && SHELL_LANGS.contains(&f.lang)
        {
            out.push(f.lang.to_string());
        }
    }
    out
}

/// What is wrong with a chapter's `<details>` blocks: open by default, a
/// summary not starting with `prefix`, or a summary used twice.
pub fn details_problems(md: &str, prefix: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut summaries: Vec<String> = Vec::new();
    // A video card is a `<details>` block too, with its own summary, which
    // `video_card_problems` checks.
    let mut in_card = false;
    for line in md.lines() {
        let t = line.trim();
        if t.starts_with(VIDEO_CARD_OPENING) {
            in_card = true;
            continue;
        }
        if t.starts_with("</details>") {
            in_card = false;
        }
        if in_card {
            continue;
        }
        if t.starts_with("<details") && t.contains("open") {
            problems.push(format!("open by default: {t}"));
        }
        if let Some(rest) = t.strip_prefix("<summary>") {
            let summary = rest.trim_end_matches("</summary>").trim().to_string();
            if !summary.starts_with(prefix) {
                problems.push(format!(
                    "summary \"{summary}\" does not start with \"{prefix}\""
                ));
            }
            if summaries.contains(&summary) {
                problems.push(format!("summary \"{summary}\" used twice"));
            }
            summaries.push(summary);
        }
    }
    problems
}

/// What is wrong with a "How to ask" section: a skill whose `### `
/// subsection holds fewer than two quoted example requests (list items
/// starting with `"` or `«`).
pub fn how_to_ask_problems(section: &str) -> Vec<String> {
    let subsections = sections(section, "### ");
    SKILLS
        .iter()
        .filter_map(|skill| {
            let examples = subsections
                .iter()
                .find(|(h, _)| h.contains(&format!("/{skill}`")))
                .map(|(_, body)| {
                    body.lines()
                        .filter(|l| {
                            let l = l.trim_start();
                            l.starts_with("- \"") || l.starts_with("- «")
                        })
                        .count()
                })
                .unwrap_or(0);
            (examples < 2).then(|| format!("{skill}: {examples} example(s)"))
        })
        .collect()
}

/// The sections of a quickstart that name a skill in their heading but do
/// not quote a plain request (a `> ` line) before naming the command in
/// their body.
pub fn requests_after_commands(md: &str) -> Vec<String> {
    sections(md, "## ")
        .into_iter()
        .filter(|(h, _)| h.contains("/compagnon-"))
        .filter(|(_, body)| {
            let request = body.lines().position(|l| l.trim_start().starts_with("> "));
            let command = body.lines().position(|l| l.contains("/compagnon-"));
            match (request, command) {
                (Some(r), Some(c)) => r > c,
                (None, _) => true,
                (Some(_), None) => false,
            }
        })
        .map(|(h, _)| h)
        .collect()
}

/// The glossary's required terms, per edition.
pub fn glossary_terms(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::En => &[
            "Agent",
            "Archive",
            "Capability",
            "Change",
            "Claude Code",
            "Decision",
            "Delta",
            "Design",
            "MCP",
            "Plan",
            "Proposal",
            "Requirement",
            "Review",
            "Role",
            "Scenario",
            "Skill",
            "Spec",
            "Tasks",
            "Artifact",
            "Schema",
            "Workflow",
            "Frontmatter",
            "Kebab-case",
        ],
        Lang::Fr => &[
            "Agent",
            "Archive",
            "Capacité",
            "Modification",
            "Claude Code",
            "Compétence",
            "Conception",
            "Décision",
            "Delta",
            "Exigence",
            "MCP",
            "Plan",
            "Proposition",
            "Relecture",
            "Rôle",
            "Scénario",
            "Spécification",
            "Tâches",
            "Artefact",
            "Schéma",
            "Déroulé",
            "Frontmatter",
            "Kebab-case",
        ],
    }
}

/// The technical terms an everyday chapter links to the glossary on first
/// use, each with the forms it takes, per edition.
pub fn explained_terms(lang: Lang) -> &'static [(&'static str, &'static [&'static str])] {
    match lang {
        Lang::En => &[
            ("delta", &["delta", "deltas"]),
            ("artifact", &["artifact", "artifacts"]),
            ("capability", &["capability", "capabilities"]),
            ("schema", &["schema", "schemas"]),
            ("workflow", &["workflow", "workflows"]),
            ("frontmatter", &["frontmatter"]),
            ("kebab-case", &["kebab-case"]),
        ],
        Lang::Fr => &[
            ("delta", &["delta", "deltas"]),
            ("artefact", &["artefact", "artefacts"]),
            ("capacité", &["capacité", "capacités"]),
            ("schéma", &["schéma", "schémas"]),
            ("déroulé", &["déroulé", "déroulés"]),
            ("frontmatter", &["frontmatter"]),
            ("kebab-case", &["kebab-case"]),
        ],
    }
}

/// The phrase an everyday chapter never uses: the project's specs say it
/// in everyday words.
fn banned_phrase(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "main spec",
        Lang::Fr => "specs principales",
    }
}

/// Whether [`prose_paragraphs`] keeps the heading lines.
#[derive(Clone, Copy, PartialEq)]
enum Headings {
    Keep,
    Skip,
}

/// The paragraphs of a chapter's prose, outside fenced code and `<details>`
/// blocks, with inline code blanked out; with [`Headings::Keep`], each
/// heading line is a paragraph of its own.
fn prose_paragraphs(md: &str, headings: Headings) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let flush = |current: &mut String, out: &mut Vec<String>| {
        if !current.trim().is_empty() {
            out.push(std::mem::take(current));
        }
        current.clear();
    };
    for line in lines(md) {
        if line.fence.is_some() || line.details {
            flush(&mut current, &mut out);
            continue;
        }
        let text = without_inline_code(line.text);
        if text.trim().is_empty() {
            flush(&mut current, &mut out);
        } else if text.trim_start().starts_with('#') {
            flush(&mut current, &mut out);
            if headings == Headings::Keep {
                out.push(text);
            }
        } else {
            current.push_str(&text);
            current.push(' ');
        }
    }
    flush(&mut current, &mut out);
    out
}

/// `text` with every inline code span replaced by spaces of the same
/// length, so that positions are kept.
fn without_inline_code(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_code = false;
    for c in text.chars() {
        if c == '`' {
            in_code = !in_code;
            out.push(' ');
        } else if in_code {
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    out
}

/// The words of `text`, lowercased, with their byte offsets; a word keeps
/// its letters, digits and inner hyphens.
fn words(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    // A trailing space closes the last word; a hyphen is kept inside a word
    // ("kebab-case") and dropped at its end.
    for (i, c) in text
        .char_indices()
        .chain(std::iter::once((text.len(), ' ')))
    {
        let part = c.is_alphanumeric() || (c == '-' && start.is_some());
        match (part, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                let word = text[s..i].trim_end_matches('-').to_lowercase();
                out.push((s, word));
                start = None;
            }
            _ => {}
        }
    }
    out
}

/// The links of a paragraph: the byte range of their text and their
/// target. A simple scanner for single-level `[text](target)` links: no
/// `[` inside the text, no `)` inside the target.
fn links(text: &str) -> Vec<(std::ops::Range<usize>, String)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(open) = text[from..].find('[').map(|i| i + from) {
        let Some(close) = text[open..].find("](").map(|i| i + open) else {
            break;
        };
        let Some(end) = text[close..].find(')').map(|i| i + close) else {
            break;
        };
        out.push((open + 1..close, text[close + 2..end].to_string()));
        from = end;
    }
    out
}

/// The anchors the `## ` headings of a glossary produce, as mdBook writes
/// them.
pub fn glossary_anchors(glossary: &str) -> Vec<String> {
    let mut slugger = crate::docs::Slugger::default();
    glossary
        .lines()
        .filter_map(|l| l.strip_prefix("## "))
        .map(|h| slugger.slug(h))
        .collect()
}

/// Whether the word at byte `at` of a paragraph sits in the text of a link
/// to one of the glossary's entries (`anchors`).
fn links_to_glossary_entry(
    links: &[(std::ops::Range<usize>, String)],
    at: usize,
    anchors: &[String],
) -> bool {
    links.iter().any(|(range, target)| {
        range.contains(&at)
            && target.split_once('#').is_some_and(|(path, anchor)| {
                path.ends_with("glossary.md") && anchors.iter().any(|a| a == anchor)
            })
    })
}

/// What is wrong with the vocabulary of an everyday chapter: a technical
/// term whose first use in prose is not a link to its own glossary entry
/// (one of `anchors`), and the banned phrase ("main specs") wherever it
/// appears. Headings are skipped: a heading cannot hold a link.
pub fn vocabulary_problems(md: &str, lang: Lang, anchors: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    let banned = banned_phrase(lang);
    for paragraph in prose_paragraphs(md, Headings::Skip) {
        let lower = paragraph.to_lowercase();
        if lower.contains(banned) && !problems.iter().any(|p: &String| p == banned) {
            problems.push(banned.to_string());
        }
        let links = links(&paragraph);
        // The offsets match `links`: the targets are blanked to the same
        // length, only so that a path such as `workflow.md` is not prose.
        for (at, word) in words(&prose_without_links(&paragraph)) {
            for (term, forms) in explained_terms(lang) {
                if seen.contains(term) || !forms.contains(&word.as_str()) {
                    continue;
                }
                seen.push(term);
                if !links_to_glossary_entry(&links, at, anchors) {
                    problems.push((*term).to_string());
                }
            }
        }
    }
    problems
}

/// `text` with every link blanked to spaces of the same length, so that
/// offsets are kept: the target always (a path such as `workflow.md` is
/// not prose), and the visible text of every link except one to the
/// glossary — a link elsewhere names a page as its title does ("The
/// workflow"), while a link to the glossary holds the term it explains.
fn prose_without_links(text: &str) -> String {
    let mut out = text.to_string();
    for (range, target) in links(text) {
        let start = range.end + 2;
        let end = start + target.len();
        out.replace_range(start..end, &" ".repeat(target.len()));
        if !target.contains("glossary.md") {
            out.replace_range(range.clone(), &" ".repeat(range.len()));
        }
    }
    out
}

/// The words after which "change" is the English noun, not the verb
/// *changer*: determiners, adjectives that come before a noun (premier,
/// nouveau…), and the elided articles d' and l', which [`words`] leaves as
/// "d" and "l".
const DETERMINERS: &[&str] = &[
    "le", "la", "les", "un", "une", "des", "du", "au", "aux", "ce", "cet", "cette", "ces",
    "chaque", "votre", "vos", "son", "sa", "ses", "leur", "leurs", "quel", "quelle", "d", "l",
    "mon", "ma", "mes", "notre", "nos", "premier", "dernier", "nouveau", "autre",
];

/// The anglicisms of a French chapter: the English words of the lexicon in
/// prose and headings, outside code, `<details>` blocks, `<svg>` blocks,
/// identifier headings and parentheses. "change" counts only as a noun:
/// after a determiner or a word of [`NOUN_MARKERS`], or as a heading's
/// first word.
pub fn anglicisms(md: &str) -> Vec<String> {
    const ENGLISH: &[&str] = &[
        "skill",
        "skills",
        "spec",
        "specs",
        "workflow",
        "workflows",
        "review",
        "reviews",
        "commit",
        "commits",
        "design",
        "template",
        "templates",
    ];
    let mut found: Vec<String> = Vec::new();
    let add = |w: &str, found: &mut Vec<String>| {
        if !found.iter().any(|f| f == w) {
            found.push(w.to_string());
        }
    };
    // Headings count: a French heading must be French too.
    for paragraph in prose_paragraphs(&with_diagrams_as_words(md), Headings::Keep) {
        let heading = paragraph.trim_start().starts_with('#');
        if heading && is_identifier_heading(&paragraph) {
            continue;
        }
        let text = without_parentheses(&paragraph);
        let words: Vec<String> = words(&text).into_iter().map(|(_, w)| w).collect();
        for (i, word) in words.iter().enumerate() {
            let parts: Vec<&str> = word.split('-').collect();
            // A product's name is not an anglicism: "Spec Kit".
            let product = word == "spec" && words.get(i + 1).is_some_and(|n| n == "kit");
            for part in &parts {
                if ENGLISH.contains(part) && !product {
                    add(part, &mut found);
                }
            }
            if is_noun_change(&words, i, heading) {
                add(word, &mut found);
            }
            for (first, name) in [("pull", "pull request"), ("merge", "merge request")] {
                if word == first && words.get(i + 1).is_some_and(|n| n.starts_with("request")) {
                    add(name, &mut found);
                }
            }
        }
    }
    found
}

/// Words after which "change" is a noun, beyond [`DETERMINERS`]: numerals,
/// quantifiers and the plural adjectives that come before a noun.
const NOUN_MARKERS: &[&str] = &[
    "aucun",
    "seul",
    "seuls",
    "deux",
    "trois",
    "plusieurs",
    "nombre",
    "de",
    "autres",
    "tous",
    "certains",
    "quelques",
    "nouveaux",
    "derniers",
    "premiers",
    "différents",
];

/// Whether `words[i]` is "change(s)" used as a noun: a heading's first word,
/// or after a determiner or a word of [`NOUN_MARKERS`]. « ce qui change »
/// stays a verb.
fn is_noun_change(words: &[String], i: usize, heading: bool) -> bool {
    let word = words[i].as_str();
    if word != "change" && word != "changes" {
        return false;
    }
    if heading && i == 0 {
        return true;
    }
    i > 0 && {
        let before = words[i - 1].as_str();
        DETERMINERS.contains(&before) || NOUN_MARKERS.contains(&before)
    }
}

/// Whether a heading names an identifier rather than saying something: a
/// file name (`## design.md`), a configuration key alone in lower case
/// (`## review`), or a command (`### compagnon review`).
fn is_identifier_heading(heading: &str) -> bool {
    let text = heading.trim().trim_start_matches('#').trim();
    // A file or a folder: the diagrams name `proposal.md` and `specs/`
    // without parentheses.
    let file =
        !text.contains(' ') && (text.contains('.') || (text.len() > 1 && text.ends_with('/')));
    let key = !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '_' || c == '-');
    file || key || text.starts_with("compagnon ")
}

/// `md` with each `<svg>` block replaced by what it says in words (its
/// `aria-label` and its `<text>`), each as its own paragraph: a French
/// diagram speaks French too.
fn with_diagrams_as_words(md: &str) -> String {
    let mut out = String::with_capacity(md.len());
    let mut from = 0;
    for (start, svg) in crate::docs::svg_elements(md) {
        out.push_str(&md[from..start]);
        out.push_str("\n\n");
        out.push_str(&svg_words(svg));
        out.push_str("\n\n");
        from = start + svg.len();
    }
    out.push_str(&md[from..]);
    out
}

/// The value of attribute `name` in the opening tag `tag`.
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let start = tag.find(&key)? + key.len();
    let len = tag[start..].find('"')?;
    Some(&tag[start..start + len])
}

/// What a diagram says in words: its `aria-label` and the contents of its
/// `<text>` elements, one per line.
fn svg_words(svg: &str) -> String {
    let open = &svg[..svg.find('>').unwrap_or(svg.len())];
    let mut out: Vec<String> = attribute(open, "aria-label")
        .map(|l| l.to_string())
        .into_iter()
        .collect();
    let mut rest = svg;
    while let Some(i) = rest.find("<text") {
        let after = &rest[i..];
        let Some(gt) = after.find('>') else { break };
        let body = &after[gt + 1..];
        let end = body.find("</text>").unwrap_or(body.len());
        let inner = &body[..end];
        // Strip nested tags such as <tspan>.
        let mut plain = String::new();
        let mut in_tag = false;
        for c in inner.chars() {
            match c {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => plain.push(c),
                _ => {}
            }
        }
        // A label that is an identifier — a token source, a command — is
        // not prose, as an identifier heading is not.
        if !is_identifier_heading(&plain) {
            out.push(plain);
        }
        rest = &body[end..];
    }
    out.join("\n\n")
}

/// The problems of the diagrams of a page — a chapter's markdown or a
/// home page's HTML. A diagram is any `<svg>` that is neither hidden from
/// assistive technology (`aria-hidden="true"`, the sprites and the marks
/// beside a visible name) nor a logo (`class="logo"`). Each must sit in a
/// `<figure>`, carry `role="img"` and a name (`aria-label`, or
/// `aria-labelledby` pointing at its `<title>`), be followed by a
/// `<figcaption>` before its figure closes, point at no other file, and
/// hold no blank line — a blank line ends a markdown HTML block, and the
/// rest of the drawing would be printed as text.
pub fn diagram_problems(text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for (n, (start, svg)) in crate::docs::svg_elements(text).into_iter().enumerate() {
        let open = &svg[..svg.find('>').map_or(svg.len(), |i| i + 1)];
        if attribute(open, "aria-hidden") == Some("true")
            || attribute(open, "class").is_some_and(|c| c.split(' ').any(|c| c == "logo"))
        {
            continue;
        }
        let name = attribute(open, "aria-label")
            .filter(|l| !l.trim().is_empty())
            .or_else(|| attribute(open, "aria-labelledby"));
        let label = name.map_or_else(
            || format!("diagram {}", n + 1),
            |l| {
                let short: String = l.chars().take(40).collect();
                format!("diagram \"{short}\"")
            },
        );
        let before = &text[..start];
        let in_figure = before
            .rfind("<figure")
            .is_some_and(|f| before.rfind("</figure>").is_none_or(|c| c < f));
        if !in_figure {
            problems.push(format!("{label} is not inside a <figure>"));
        }
        if attribute(open, "role") != Some("img") {
            problems.push(format!("{label} lacks role=\"img\""));
        }
        if name.is_none() {
            problems.push(format!("{label} has no aria-label"));
        }
        let after = &text[start + svg.len()..];
        let closes = after.find("</figure>").unwrap_or(after.len());
        if in_figure && !after[..closes].contains("<figcaption") {
            problems.push(format!("{label} is not followed by a <figcaption>"));
        }
        if points_outside(svg) {
            problems.push(format!("{label} points at another file"));
        }
        if svg.lines().any(|l| l.trim().is_empty()) {
            problems.push(format!("{label} holds a blank line"));
        }
        let figure = before.rfind("<figure").map_or("", |f| {
            let tag = &before[f..];
            &tag[..tag.find('>').unwrap_or(tag.len())]
        });
        if in_figure && attribute(figure, "class") == Some("diagram") {
            problems.extend(
                style_problems(svg)
                    .into_iter()
                    .map(|p| format!("{label} {p}")),
            );
        }
    }
    problems
}

/// The classes a diagram may use. The stylesheets color them from the
/// `--dg-*` tokens, so a drawing holds no color of its own and follows
/// the theme: the books', the home pages' and the offline manual's.
pub const DIAGRAM_CLASSES: [&str; 18] = [
    "st",
    "you",
    "claude",
    "kept",
    "neutral",
    "box",
    "pill",
    "pill-text",
    "title",
    "sub",
    "file",
    "num",
    "num-text",
    "arrow",
    "arrowhead",
    "ring",
    "note",
    "mono",
];

/// The classes that give a `<text>` its color, on itself or on a group
/// around it. A text with none would be drawn in the SVG's default black,
/// unreadable on the dark panel.
const TEXT_CLASSES: [&str; 7] = [
    "title",
    "sub",
    "note",
    "file",
    "pill-text",
    "num-text",
    "mono",
];

/// How a drawing of a `<figure class="diagram">` departs from the
/// training's style: a color of its own, a class outside the vocabulary,
/// no pill, a file name in parentheses, or a text no class colors.
fn style_problems(svg: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut own_color = svg.contains(" style=\"");
    for attr in [" fill=\"", " stroke=\""] {
        own_color |= svg
            .match_indices(attr)
            .any(|(i, _)| !svg[i + attr.len()..].starts_with("none\""));
    }
    if own_color {
        problems.push("writes its own color".to_string());
    }
    let mut unknown: Vec<&str> = Vec::new();
    let mut pill = false;
    // One entry per open `<g>`: whether that group gives its texts a color.
    let mut group_colors_text: Vec<bool> = Vec::new();
    let mut unstyled = false;
    let mut in_parentheses = false;
    for (i, _) in svg.match_indices('<') {
        let rest = &svg[i..];
        let tag = &rest[..rest.find('>').map_or(rest.len(), |e| e + 1)];
        if tag.starts_with("</g") {
            group_colors_text.pop();
            continue;
        }
        let classes: Vec<&str> = attribute(tag, "class")
            .map(|c| c.split_whitespace().collect())
            .unwrap_or_default();
        for c in &classes {
            if !DIAGRAM_CLASSES.contains(c) && !unknown.contains(c) {
                unknown.push(c);
            }
        }
        pill |= classes.contains(&"pill");
        let colors_text = classes.iter().any(|c| TEXT_CLASSES.contains(c));
        if tag.starts_with("<g") && !tag.ends_with("/>") {
            group_colors_text.push(colors_text);
        } else if tag.starts_with("<text") {
            // Colored by its own class, or by an enclosing group's.
            if !colors_text && !group_colors_text.contains(&true) {
                unstyled = true;
            }
            if classes.contains(&"file") {
                let body = &rest[tag.len()..];
                let body = &body[..body.find("</text>").unwrap_or(body.len())];
                in_parentheses |= body.contains(['(', ')']);
            }
        }
    }
    problems.extend(
        unknown
            .into_iter()
            .map(|c| format!("uses the class `{c}`, outside the diagram vocabulary")),
    );
    if !pill {
        problems.push("has no pill".to_string());
    }
    if in_parentheses {
        problems.push("puts a file name in parentheses".to_string());
    }
    if unstyled {
        problems.push("draws an unstyled text".to_string());
    }
    problems
}

/// Whether a drawing points at another file: an `href` or `src` that is
/// not an in-page reference (`#marker`).
fn points_outside(svg: &str) -> bool {
    ["href=\"", "src=\""].iter().any(|attr| {
        svg.match_indices(attr)
            .any(|(i, _)| !svg[i + attr.len()..].starts_with('#'))
    })
}

/// The selector of the rule whose `{` ends `head`: the text since the
/// previous rule or declaration, comment lines left out, on one line.
fn selector_before(head: &str) -> String {
    head.rsplit(['}', ';', '{'])
        .next()
        .unwrap_or(head)
        .lines()
        .filter(|l| !l.trim().starts_with("/*") && !l.trim().starts_with('*'))
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The relative luminance of a `#rrggbb` color (WCAG 2.2).
fn luminance(hex: &str) -> Option<f64> {
    let hex = hex.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let channel = |i: usize| -> Option<f64> {
        let v = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).ok()?) / 255.0;
        Some(if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        })
    };
    Some(0.2126 * channel(0)? + 0.7152 * channel(2)? + 0.0722 * channel(4)?)
}

/// The contrast ratio of two `#rrggbb` colors, from 1 to 21.
pub fn contrast(a: &str, b: &str) -> Option<f64> {
    let (la, lb) = (luminance(a)?, luminance(b)?);
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    Some((hi + 0.05) / (lo + 0.05))
}

/// The diagram themes of a style sheet: each rule block that declares
/// `--dg-ink`, as its selector and its `--dg-*` declarations.
pub fn diagram_themes(css: &str) -> Vec<(String, Vec<(String, String)>)> {
    token_themes(css, "--dg-ink:", "--dg-")
}

/// The rules of a stylesheet that define `marker`, each with its selector
/// and its custom properties starting with `prefix`.
pub fn token_themes(css: &str, marker: &str, prefix: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(open) = css[from..].find('{').map(|i| from + i) {
        let close = css[open..].find('}').map_or(css.len(), |i| open + i);
        let body = &css[open + 1..close];
        if body.contains(marker) && !body.contains('{') {
            let head = &css[from..open];
            let selector = selector_before(head);
            let tokens = body
                .split(';')
                .filter_map(|d| {
                    let (k, v) = d.split_once(':')?;
                    let k = k.trim();
                    k.starts_with(prefix)
                        .then(|| (k.to_string(), v.trim().to_string()))
                })
                .collect();
            out.push((selector, tokens));
        }
        from = open + 1;
    }
    out
}

/// How a stylesheet or home page departs from the Mairistem design
/// system: a gradient, a blur, or a `font-family` other than IBM Plex
/// Sans, a monospace stack, a variable or `inherit`.
pub fn design_system_problems(css: &str) -> Vec<String> {
    let mut problems: Vec<String> = ["blur(", "backdrop-filter"]
        .into_iter()
        .filter(|banned| css.contains(banned))
        .map(|banned| format!("uses `{banned}`"))
        .collect();
    if css
        .match_indices("gradient(")
        .any(|(i, _)| !is_dark_diagram_panel(css, i))
    {
        problems.insert(0, "uses `gradient(`".to_string());
    }
    for (i, _) in css.match_indices("font-family:") {
        let rest = &css[i + "font-family:".len()..];
        let value = rest[..rest.find([';', '}']).unwrap_or(rest.len())].trim();
        let allowed = value == "inherit"
            || value.starts_with("var(")
            || value.contains("IBM Plex Sans")
            || value.ends_with("monospace");
        if !allowed {
            problems.push(format!("uses the font `{value}`"));
        }
    }
    problems
}

/// The rules of a stylesheet that style a diagram — whose selector names
/// `figure.diagram` — each as its selector and its declarations. A block
/// that holds other blocks (`@media`) is not a rule: its inner rules are.
fn diagram_rules(css: &str) -> Vec<(String, &str)> {
    let mut rules = Vec::new();
    for (open, _) in css.match_indices('{') {
        let body = &css[open + 1..];
        let Some(close) = body.find('}') else {
            continue;
        };
        let body = &body[..close];
        if body.contains('{') {
            continue;
        }
        let selector = selector_before(&css[..open]);
        if selector.contains("figure.diagram") {
            rules.push((selector, body));
        }
    }
    rules
}

/// Whether a selector names the class `class` (`.pill`, not `.pill-text`).
fn names_class(selector: &str, class: &str) -> bool {
    let dotted = format!(".{class}");
    selector.match_indices(&dotted).any(|(i, _)| {
        !selector[i + dotted.len()..]
            .starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    })
}

/// How a stylesheet fails to draw the diagram vocabulary: a class no rule
/// styles, a kind that does not color its box outline or its pill, a
/// color that is not a `--dg-*` token (the themes must differ only by
/// their tokens), or no base color for the diagrams' text (set on the
/// `svg`, so that a text inherits it unless its group gives another).
pub fn diagram_vocabulary_problems(css: &str) -> Vec<String> {
    let rules = diagram_rules(css);
    let mut problems = Vec::new();
    for class in DIAGRAM_CLASSES {
        if !rules.iter().any(|(s, _)| names_class(s, class)) {
            problems.push(format!("no rule styles `.{class}`"));
        }
    }
    for kind in ["you", "claude", "kept", "neutral"] {
        for (part, property) in [("box", "stroke:"), ("pill", "fill:")] {
            let set = rules.iter().any(|(s, body)| {
                s.split(',')
                    .any(|one| names_class(one, kind) && names_class(one, part))
                    && body.contains(property)
            });
            if !set {
                problems.push(format!("`.{kind} .{part}` sets no `{property}`"));
            }
        }
    }
    // A ring tells "reviews" (solid) from "reviews if ticked" (dashed)
    // by its dashes alone: at the boxes' 1.5 px they blur together.
    let thick = rules.iter().any(|(s, body)| {
        s.split(',').any(|one| one.trim() == "figure.diagram .ring")
            && body.contains("stroke-width: 3")
    });
    if !thick {
        problems.push("`.ring` sets no `stroke-width: 3`".to_string());
    }
    // The drawing's own rules: its panel, its `svg` and its parts. A
    // caption is page text and takes the page's colors.
    let drawing = |s: &str| {
        s.contains("svg")
            || s.contains(".scroll")
            || DIAGRAM_CLASSES.iter().any(|c| names_class(s, c))
    };
    for (selector, body) in rules.iter().filter(|(s, _)| drawing(s)) {
        for declaration in body.split(';') {
            let Some((property, value)) = declaration.split_once(':') else {
                continue;
            };
            let property = property.trim();
            let value = value.trim();
            let colors = ["fill", "stroke", "background", "color"].contains(&property);
            let token = value.starts_with("var(--dg-") || ["none", "transparent"].contains(&value);
            if colors && !token {
                problems.push(format!("{selector} sets `{property}: {value}`"));
            }
        }
    }
    let base = rules.iter().any(|(s, body)| {
        s.split(',').any(|one| one.trim() == "figure.diagram svg")
            && body.contains("fill: var(--dg-ink)")
    });
    if !base {
        problems.push("no `figure.diagram svg` rule sets `fill: var(--dg-ink)`".to_string());
    }
    problems
}

/// Whether the `gradient(` at `at` is the one the design system allows:
/// the value of `--dg-panel`, the diagram panel's background, in a dark
/// theme — a `.navy` rule or a `prefers-color-scheme: dark` block. It is
/// the training videos' screen.
fn is_dark_diagram_panel(css: &str, at: usize) -> bool {
    let before = &css[..at];
    let declaration = before.rsplit([';', '{', '}']).next().unwrap_or(before);
    if !declaration.trim_start().starts_with("--dg-panel:") {
        return false;
    }
    let Some(brace) = before.rfind('{') else {
        return false;
    };
    if selector_before(&before[..brace]).contains(".navy") {
        return true;
    }
    // Inside a dark media block: its `{` opens before `at` and no `}`
    // closes it in between.
    before
        .match_indices("prefers-color-scheme: dark")
        .any(|(m, _)| {
            let Some(open) = before[m..].find('{').map(|o| m + o) else {
                return false;
            };
            let mut depth = 0i32;
            for c in before[open..].chars() {
                match c {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    return false;
                }
            }
            depth > 0
        })
}

/// The tunnel's color pairs of one theme that miss their contrast: the
/// skip link's text on the page and on its focus background (4.5:1), its
/// focus outline against the page (3:1).
pub fn tunnel_contrast_problems(theme: &str, tokens: &[(String, String)]) -> Vec<String> {
    let get = |name: &str| {
        tokens
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    };
    let mut problems = Vec::new();
    for (fg, bg, min) in [
        ("--tn-skip", "--tn-page", 4.5),
        ("--tn-skip", "--tn-focus-bg", 4.5),
        ("--tn-focus", "--tn-page", 3.0),
    ] {
        match (get(fg), get(bg)) {
            (Some(a), Some(b)) => match contrast(a, b) {
                Some(c) if c >= min => {}
                Some(c) => {
                    problems.push(format!("{theme}: {fg} on {bg} is {c:.2}:1, under {min}:1"))
                }
                None => problems.push(format!("{theme}: {fg} or {bg} is not a color")),
            },
            _ => problems.push(format!("{theme}: {fg} or {bg} is missing")),
        }
    }
    problems
}

/// The diagram color pairs of one theme that miss their contrast: text
/// (ink, muted, the digits on a step's dot) at least 4.5:1 on what it is
/// drawn on, lines, borders and dots at least 3:1 against the page and the
/// boxes.
pub fn contrast_problems(theme: &str, tokens: &[(String, String)]) -> Vec<String> {
    // Text: in a box, or drawn on the panel, whose dark gradient runs from
    // `--dg-glow` through `--dg-plate` to `--dg-edge`; each pill's text on
    // its pill; and the home pages' step badges (`.n.you`, `.n.claude`,
    // `.n.kept`), which sit outside the drawings.
    const TEXT: [(&str, &str); 19] = [
        ("--dg-ink", "--dg-box"),
        ("--dg-muted", "--dg-box"),
        ("--dg-file-ink", "--dg-box"),
        ("--dg-ink", "--dg-plate"),
        ("--dg-muted", "--dg-plate"),
        ("--dg-file-ink", "--dg-plate"),
        ("--dg-ink", "--dg-glow"),
        ("--dg-muted", "--dg-glow"),
        ("--dg-file-ink", "--dg-glow"),
        ("--dg-ink", "--dg-edge"),
        ("--dg-muted", "--dg-edge"),
        ("--dg-file-ink", "--dg-edge"),
        ("--dg-on-pill-you", "--dg-pill-you"),
        ("--dg-on-pill-claude", "--dg-pill-claude"),
        ("--dg-on-pill-kept", "--dg-pill-kept"),
        ("--dg-on-pill-neutral", "--dg-pill-neutral"),
        ("--dg-on-you", "--dg-you"),
        ("--dg-box", "--dg-claude"),
        ("--dg-box", "--dg-line"),
    ];
    // Lines and outlines: against the boxes, the page and the panel.
    const LINES: [(&str, &str); 15] = [
        ("--dg-line", "--dg-box"),
        ("--dg-you", "--dg-box"),
        ("--dg-claude", "--dg-box"),
        ("--dg-line", "--dg-bg"),
        ("--dg-you", "--dg-bg"),
        ("--dg-claude", "--dg-bg"),
        ("--dg-line", "--dg-plate"),
        ("--dg-you", "--dg-plate"),
        ("--dg-claude", "--dg-plate"),
        ("--dg-line", "--dg-glow"),
        ("--dg-you", "--dg-glow"),
        ("--dg-claude", "--dg-glow"),
        ("--dg-line", "--dg-edge"),
        ("--dg-you", "--dg-edge"),
        ("--dg-claude", "--dg-edge"),
    ];
    let value = |k: &str| tokens.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
    let mut problems = Vec::new();
    for (pairs, min) in [(&TEXT[..], 4.5), (&LINES[..], 3.0)] {
        for (fg, bg) in pairs {
            match (value(fg), value(bg)) {
                (Some(a), Some(b)) => match contrast(a, b) {
                    Some(r) if r >= min => {}
                    Some(r) => problems.push(format!(
                        "{theme}: {fg} {a} on {bg} {b} is {r:.2}:1, under {min}:1"
                    )),
                    None => problems.push(format!("{theme}: {fg} or {bg} is not a #rrggbb color")),
                },
                _ => problems.push(format!("{theme}: {fg} or {bg} is missing")),
            }
        }
    }
    problems
}

/// `text` without what stands between parentheses.
fn without_parentheses(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_outside_code_and_under_the_hood_are_counted() {
        let prose = "word ".repeat(480);
        let folded = format!(
            "<details>\n<summary>Under the hood: x</summary>\n\n{}\n</details>\n",
            "hidden ".repeat(400)
        );
        let code = format!("```bash\n{}\n```\n", "code ".repeat(100));
        assert_eq!(prose_words(&format!("{prose}\n{folded}{code}")), 480);
        let figure = format!(
            "<figure class=\"diagram\">\n{}</figure>\n",
            "drawn ".repeat(200)
        );
        assert_eq!(
            prose_words(&without_figures(&format!(
                "{prose}\n{folded}{code}{figure}"
            ))),
            480
        );
    }

    const TUNNEL_SUMMARY: &str = include_str!("../../../docs/en/src/SUMMARY.md");

    #[test]
    fn a_chapter_out_of_its_step_is_caught() {
        assert!(toc_problems(TUNNEL_SUMMARY, Lang::En).is_empty());
        let moved = TUNNEL_SUMMARY
            .replace("- [Glossary](glossary.md)\n", "")
            .replace(
                "- [Compagnon in two minutes](introduction.md)\n",
                "- [Compagnon in two minutes](introduction.md)\n- [Glossary](glossary.md)\n",
            );
        let problems = toc_problems(&moved, Lang::En);
        assert!(
            problems
                .iter()
                .any(|p| p == "glossary.md does not belong in \"Discover\""),
            "{problems:?}"
        );
        assert!(
            problems
                .iter()
                .any(|p| p == "glossary.md is missing from \"Appendices\""),
            "{problems:?}"
        );
    }

    #[test]
    fn a_nested_or_misnamed_part_is_caught() {
        let nested = TUNNEL_SUMMARY.replace("- [Concepts]", "  - [Concepts]");
        assert!(
            toc_problems(&nested, Lang::En)
                .iter()
                .any(|p| p.starts_with("nested:"))
        );
        let renamed = TUNNEL_SUMMARY.replace("# Every day", "# Everyday use");
        assert!(
            toc_problems(&renamed, Lang::En)
                .iter()
                .any(|p| p.contains("\"Everyday use\", not \"Every day\""))
        );
    }

    #[test]
    fn a_link_or_redirect_to_a_removed_page_is_caught() {
        assert_eq!(
            removed_pages_problems("See [Review](paths/review.md)."),
            ["names the removed page paths/review"]
        );
        assert!(removed_pages_problems("See [Review](guides/review-a-plan.md).").is_empty());
        let book = "[output.html.redirect]\n\"/choose-your-path.html\" = \"introduction.html\"\n";
        assert_eq!(
            removed_pages_problems(book),
            [
                "names the removed page choose-your-path",
                "redirects an address"
            ]
        );
    }

    fn tunnel_title(path: &str) -> Option<String> {
        summary_entries(TUNNEL_SUMMARY)
            .find_map(|(title, target)| (target == path).then(|| title.to_string()))
    }

    fn tunnel_position(path: &str) -> Option<usize> {
        tunnel_chapters().position(|c| c == path)
    }

    #[test]
    fn a_chapter_leading_to_the_wrong_page_is_caught() {
        let good = "# Concepts\n\nText.\n\n## Next step\n\n[Decisions](guides/decisions.md)\n";
        assert!(
            next_step_problems(
                good,
                "concepts.md",
                Lang::En,
                "guides/decisions.md",
                "Decisions"
            )
            .is_empty()
        );
        let roles = "# Concepts\n\nText.\n\n## Next step\n\n[Roles](roles.md)\n";
        assert_eq!(
            next_step_problems(
                roles,
                "concepts.md",
                Lang::En,
                "guides/decisions.md",
                "Decisions"
            ),
            [
                "\"Next step\" opens roles.md, not guides/decisions.md",
                "\"Next step\" reads \"Roles\", not \"Decisions\""
            ]
        );
        let ends = "# Concepts\n\n## Seal\n\n```text\n## Next step\n```\n";
        assert_eq!(
            next_step_problems(
                ends,
                "concepts.md",
                Lang::En,
                "guides/decisions.md",
                "Decisions"
            ),
            ["ends with \"Seal\", not \"Next step\""]
        );
    }

    #[test]
    fn a_misplaced_backward_or_misworded_skip_button_is_caught() {
        let button = |target: &str, text: &str| {
            format!("<div class=\"skip-step\">\n\n[{text}]({target})\n\n</div>\n")
        };
        let check = |md: &str| {
            skip_problems(
                md,
                "guides/mcp.md",
                Lang::En,
                tunnel_position("guides/mcp.md").unwrap_or_default(),
                tunnel_position,
                tunnel_title,
            )
        };
        let good = format!(
            "# Start from a Jira ticket\n\n{}\nText.\n",
            button("review-a-plan.md", "No Jira? Skip to Reviewing a plan")
        );
        assert!(check(&good).is_empty(), "{:?}", check(&good));
        let back = format!(
            "# Start from a Jira ticket\n\n{}\nText.\n",
            button("../skills.md", "No Jira? Skip to Asking Claude")
        );
        assert_eq!(
            check(&back),
            ["the skip button leads back or out, to skills.md"]
        );
        let late = format!(
            "# Start from a Jira ticket\n\nText.\n\n## Set it up\n\n{}",
            button("review-a-plan.md", "No Jira? Skip to Reviewing a plan")
        );
        assert_eq!(
            check(&late),
            ["the skip button is not right under the title"]
        );
        let worded = format!(
            "# Start from a Jira ticket\n\n{}\nText.\n",
            button("review-a-plan.md", "No Jira? Skip to the review")
        );
        assert_eq!(
            check(&worded),
            [
                "the skip button reads \"No Jira? Skip to the review\", not \"…? Skip to Reviewing a plan\""
            ]
        );
    }

    #[test]
    fn configuration_shown_to_a_beginner_is_caught() {
        let md = "# Start from a Jira ticket\n\n```yaml\nmcp:\n  jira_tool: x\n```\n\n<details>\n<summary>Under the hood: set it up</summary>\n\n```yaml\nmcp: {}\n```\n\n</details>\n\n```text\n> Prepare a plan\n```\n";
        assert_eq!(
            beginner_block_problems(md),
            ["a `yaml` block outside \"Under the hood\""]
        );
    }

    #[test]
    fn a_page_without_diagram_or_example_is_caught() {
        let skills = "# Asking Claude\n\n<div class=\"example\">\n<p class=\"example-title\">Example</p>\n\n```text\n> Plan it\n```\n\n</div>\n";
        assert_eq!(
            show_and_tell_problems(skills, Lang::En, true, true),
            ["no diagram"]
        );
        let install = "# Installation\n\n<figure class=\"diagram\">…</figure>\n";
        assert_eq!(
            show_and_tell_problems(install, Lang::En, true, true),
            ["no example block"]
        );
    }

    #[test]
    fn a_long_every_day_chapter_is_caught() {
        let md = format!("# Asking Claude\n\n{}\n", "word ".repeat(1300));
        let (en, _) = chapter_cap("skills.md");
        assert_eq!(word_cap_problems(&md, en), ["1302 words, cap 1200"]);
    }

    #[test]
    fn a_gradient_or_another_font_is_caught() {
        let css = ".hero { background: linear-gradient(160deg, #00263a, #004c66); }\n\
                   body { font-family: \"IBM Plex Sans\", sans-serif; }\n\
                   pre { font-family: ui-monospace, Menlo, monospace; }\n\
                   h1 { font-family: Georgia, serif; }\n";
        assert_eq!(
            design_system_problems(css),
            ["uses `gradient(`", "uses the font `Georgia, serif`"]
        );
        let panel = "radial-gradient(ellipse, var(--dg-glow), var(--dg-plate) 55%, var(--dg-edge))";
        let navy = format!(".navy {{\n  --dg-plate: #004a63;\n  --dg-panel: {panel};\n}}\n");
        let media = format!(
            "@media (prefers-color-scheme: dark) {{\n  :root {{\n    --dg-panel: {panel};\n  }}\n}}\n"
        );
        for dark in [&navy, &media] {
            assert!(design_system_problems(dark).is_empty(), "{dark}");
        }
        let light = ".light {\n  --dg-panel: linear-gradient(#f4f8f9, #ffffff);\n}\n";
        assert_eq!(design_system_problems(light), ["uses `gradient(`"]);
        let elsewhere = ".navy {\n  --dg-box: linear-gradient(#000, #fff);\n}\n";
        assert_eq!(design_system_problems(elsewhere), ["uses `gradient(`"]);
        let after_media = format!("{media}.hero {{ --dg-panel: linear-gradient(#000, #fff); }}\n");
        assert_eq!(design_system_problems(&after_media), ["uses `gradient(`"]);
    }

    #[test]
    fn a_skip_link_under_its_contrast_is_caught() {
        let tokens = |skip: &str| {
            vec![
                ("--tn-page".to_string(), "#ffffff".to_string()),
                ("--tn-skip".to_string(), skip.to_string()),
                ("--tn-focus".to_string(), "#ff5331".to_string()),
                ("--tn-focus-bg".to_string(), "#f4f8f9".to_string()),
            ]
        };
        assert!(tunnel_contrast_problems("light", &tokens("#004c66")).is_empty());
        assert_eq!(
            tunnel_contrast_problems("light", &tokens("#b9cdd3")).len(),
            2
        );
    }

    #[test]
    fn a_terminal_command_outside_under_the_hood_is_caught() {
        let md = "Step.\n\n```bash\ncompagnon validate\n```\n\n<details>\n<summary>Under the hood: y</summary>\n\n```bash\ncompagnon status\n```\n</details>\n";
        assert_eq!(stray_commands(md), ["compagnon validate"]);
    }

    #[test]
    fn installing_and_initializing_are_allowed_outside_the_blocks() {
        let md = "```bash\ncurl -sSL https://example.test/install.sh | sh\ncompagnon init\n```\n";
        assert!(stray_commands(md).is_empty());
    }

    #[test]
    fn a_missing_or_overlong_glossary_entry_is_caught() {
        let md = format!(
            "# Glossary\n\n## Spec\n\n{}\n\n## Plan\n\nA plan.\n",
            "word ".repeat(90)
        );
        assert_eq!(
            glossary_problems(&md, &["Delta", "Spec", "Plan"], 60),
            ["missing Delta", "Spec: 90 words"]
        );
    }

    #[test]
    fn a_part_of_the_example_without_its_note_is_caught() {
        let parts = ["The proposal", "The specs", "The design", "The tasks"];
        let mut md = String::from("# Example\n");
        for part in parts {
            md.push_str(&format!(
                "\n## {part}\n\n```markdown\n## Why\n```\n\n### What to check here\n\nCheck.\n"
            ));
        }
        assert!(example_problems(&md, &parts, "What to check here").is_empty());
        let bare = md.replacen(
            "## The design\n\n```markdown\n## Why\n```\n\n### What to check here",
            "## The design\n\n```markdown\n## Why\n```\n\n### Elsewhere",
            1,
        );
        assert_eq!(
            example_problems(&bare, &parts, "What to check here"),
            ["\"The design\" has no \"What to check here\" after its quoted plan"]
        );
    }

    #[test]
    fn a_command_in_a_page_for_non_developers_is_caught() {
        assert_eq!(shell_blocks("```bash\ncompagnon status\n```\n"), ["bash"]);
        assert_eq!(
            stray_commands("```bash\ncompagnon validate\n```\n"),
            ["compagnon validate"]
        );
    }

    #[test]
    fn a_gloss_for_developers_is_caught() {
        assert_eq!(
            developer_glosses("a terminal (the window where you\ntype commands)"),
            ["the window where you type commands"]
        );
        assert!(developer_glosses("a [terminal](glossary.md#terminal)").is_empty());
    }

    #[test]
    fn a_shell_block_in_review_a_plan_is_caught() {
        assert_eq!(
            shell_blocks("```markdown\n## Why\n```\n\n```bash\nls\n```\n"),
            ["bash"]
        );
        assert!(shell_blocks("```text\nWHEN the user…\n```\n").is_empty());
        assert_eq!(shell_blocks("~~~sh\nls\n~~~\n"), ["sh"]);
    }

    #[test]
    fn a_malformed_under_the_hood_block_is_caught() {
        let md = "<details open>\n<summary>Sous le capot : a</summary>\n\nx\n</details>\n<details>\n<summary>Details</summary>\n\ny\n</details>\n";
        let problems = details_problems(md, "Sous le capot");
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].starts_with("open by default"));
        assert!(problems[1].contains("\"Details\""));
    }

    #[test]
    fn two_blocks_with_the_same_name_are_caught() {
        let block = "<details>\n<summary>Under the hood</summary>\n\nx\n</details>\n";
        assert_eq!(
            details_problems(&block.repeat(2), "Under the hood"),
            ["summary \"Under the hood\" used twice"]
        );
    }

    #[test]
    fn a_skill_without_examples_is_caught() {
        let mut md = String::new();
        for skill in SKILLS {
            let examples = if skill == "compagnon-sync" { 1 } else { 2 };
            md.push_str(&format!("### X (`/{skill}`)\n\n"));
            for i in 0..examples {
                md.push_str(&format!("- \"ask {i}\"\n"));
            }
        }
        assert_eq!(how_to_ask_problems(&md), ["compagnon-sync: 1 example(s)"]);
    }

    #[test]
    fn a_step_naming_the_command_before_the_request_is_caught() {
        let md = "## 1. Propose (`/compagnon-propose`)\n\n> \"Add a dark mode\"\n\nOr `/compagnon-propose`.\n\n## 2. Apply (`/compagnon-apply`)\n\nRun `/compagnon-apply`.\n\n> \"Implement it\"\n";
        assert_eq!(
            requests_after_commands(md),
            ["2. Apply (`/compagnon-apply`)"]
        );
    }

    fn anchors() -> Vec<String> {
        glossary_anchors("## Delta\n\nThe part…\n\n## Schema\n\nThe shape…\n")
    }

    #[test]
    fn a_term_used_without_a_link_is_caught() {
        let md = "A delta lists the change.\n\nA [delta](glossary.md#delta) again.\n";
        assert_eq!(vocabulary_problems(md, Lang::En, &anchors()), ["delta"]);
        let linked = "A [delta](../glossary.md#delta) lists it; the delta stays.\n";
        assert!(vocabulary_problems(linked, Lang::En, &anchors()).is_empty());
    }

    #[test]
    fn a_link_target_is_not_prose() {
        let md = "See [Step by step](workflow.md) and [the plan](concepts.md#delta).\n";
        assert!(vocabulary_problems(md, Lang::En, &anchors()).is_empty());
    }

    #[test]
    fn a_chapter_named_in_a_link_is_not_prose() {
        let md = "Then read [The workflow](workflow.md).\n";
        assert!(vocabulary_problems(md, Lang::En, &anchors()).is_empty());
    }

    #[test]
    fn a_link_to_the_top_of_the_glossary_is_caught() {
        let bare = "A [delta](glossary.md) lists the change.\n";
        assert_eq!(vocabulary_problems(bare, Lang::En, &anchors()), ["delta"]);
        let unknown = "A [delta](glossary.md#deltas) lists the change.\n";
        assert_eq!(
            vocabulary_problems(unknown, Lang::En, &anchors()),
            ["delta"]
        );
    }

    #[test]
    fn a_term_in_code_or_under_the_hood_is_not_concerned() {
        let md = "## The schema\n\nSet `schema: spec-driven`.\n\n```yaml\nschema: x\n```\n\n\
                  <details>\n<summary>Under the hood: the schema</summary>\n\nThe schema.\n\n</details>\n";
        assert!(vocabulary_problems(md, Lang::En, &anchors()).is_empty());
    }

    #[test]
    fn the_phrase_main_specs_is_caught() {
        let md = "It merges the deltas into the main specs.\n";
        let problems = vocabulary_problems(md, Lang::En, &anchors());
        assert!(problems.contains(&"main spec".to_string()), "{problems:?}");
    }

    #[test]
    fn an_anglicism_in_prose_is_caught() {
        assert_eq!(
            anglicisms("Relisez le change avant de l'archiver.\n"),
            ["change"]
        );
        assert_eq!(
            anglicisms("## Les skills\n\nUne spec.\n"),
            ["skills", "spec"]
        );
        assert_eq!(anglicisms("Ouvrez une pull request.\n"), ["pull request"]);
    }

    #[test]
    fn the_french_verb_changer_is_not_an_anglicism() {
        assert!(anglicisms("Voici ce qui change.\n").is_empty());
        assert!(anglicisms("Rien ne change.\n").is_empty());
        assert_eq!(anglicisms("Relisez ce change.\n"), ["change"]);
    }

    #[test]
    fn the_english_word_in_parentheses_code_or_path_is_allowed() {
        let md = "Une compétence (skill) se lance avec `/compagnon-apply`, \
                  dans `_compagnon/changes/` ; voir [le guide](guides/review-a-plan.md).\n";
        assert!(anglicisms(md).is_empty(), "{:?}", anglicisms(md));
        assert!(anglicisms("Spec Kit vous conviendra mieux.\n").is_empty());
    }

    #[test]
    fn an_anglicism_of_a_technical_page_is_caught() {
        assert_eq!(
            anglicisms("Lisez le design et le template du schéma.\n"),
            ["design", "template"]
        );
        assert_eq!(anglicisms("Ouvrez une merge request.\n"), ["merge request"]);
        assert_eq!(
            anglicisms("## Changes\n\nAucun change n'est actif.\n"),
            ["changes", "change"]
        );
    }

    #[test]
    fn a_fence_quoted_in_a_longer_fence_stays_code() {
        let md = "````markdown\n```yaml\nlocation: design.md\n```\n````\n\nLa relecture.\n";
        assert!(anglicisms(md).is_empty(), "{:?}", anglicisms(md));
        let quoted = "````markdown\n```bash\nls\n```\n````\n\n```sh\npwd\n```\n";
        assert_eq!(shell_blocks(quoted), ["sh"]);
    }

    #[test]
    fn identifier_headings_are_not_prose() {
        let md = "## review\n\n## design.md\n\n### compagnon review\n\n\
                  <svg><title>skill</title></svg>\n\nLa relecture.\n";
        assert!(anglicisms(md).is_empty(), "{:?}", anglicisms(md));
    }

    const GOOD_DIAGRAM: &str = "<figure class=\"diagram\">\n\
        <svg viewBox=\"0 0 10 10\" role=\"img\" aria-label=\"Two steps: you ask, Claude plans\">\n\
        <defs><marker id=\"a\"><path class=\"arrowhead\" d=\"M0,0\"/></marker></defs>\n\
        <g class=\"st you\"><rect class=\"box\"/><rect class=\"pill\"/>\
        <text class=\"pill-text\">1 · You</text><text class=\"title\" x=\"1\">Ask</text>\
        <text class=\"file\">proposal.md</text></g>\n\
        <line class=\"arrow\" fill=\"none\" marker-end=\"url(#a)\"/><use href=\"#a\"/>\n\
        <g class=\"sub\"><text>in your words</text></g>\n\
        </svg>\n<figcaption>The workflow.</figcaption>\n</figure>\n";

    #[test]
    fn a_complete_diagram_passes() {
        assert!(
            diagram_problems(GOOD_DIAGRAM).is_empty(),
            "{:?}",
            diagram_problems(GOOD_DIAGRAM)
        );
        let hidden = "<svg aria-hidden=\"true\"><use href=\"#cp-mark\"/></svg>\n\
                      <svg class=\"logo\" role=\"img\" aria-label=\"Mairistem\"></svg>";
        assert!(
            diagram_problems(hidden).is_empty(),
            "{:?}",
            diagram_problems(hidden)
        );
    }

    #[test]
    fn a_diagram_drawing_its_own_colors_is_caught() {
        let cases = [
            (
                GOOD_DIAGRAM.replace(
                    "<rect class=\"box\"/>",
                    "<rect style=\"fill:var(--dg-box)\"/>",
                ),
                "writes its own color",
            ),
            (
                GOOD_DIAGRAM.replace(
                    "class=\"arrow\" fill=\"none\"",
                    "class=\"arrow\" stroke=\"#567079\"",
                ),
                "writes its own color",
            ),
            (
                GOOD_DIAGRAM.replace("class=\"pill-text\"", "class=\"badge\""),
                "the class `badge`",
            ),
            (
                GOOD_DIAGRAM.replace("<rect class=\"pill\"/>", ""),
                "has no pill",
            ),
            (
                GOOD_DIAGRAM.replace(">proposal.md<", ">(proposal.md)<"),
                "puts a file name in parentheses",
            ),
            (
                GOOD_DIAGRAM.replace("<text class=\"title\" x", "<text x"),
                "draws an unstyled text",
            ),
        ];
        for (md, expected) in cases {
            let problems = diagram_problems(&md);
            assert!(
                problems.iter().any(|p| p.contains(expected)),
                "{expected}: {problems:?}"
            );
        }
        let chart = GOOD_DIAGRAM
            .replace("class=\"diagram\"", "class=\"rel-figure\"")
            .replace("<rect class=\"box\"/>", "<rect style=\"fill:#fff\"/>");
        assert!(
            diagram_problems(&chart).is_empty(),
            "{:?}",
            diagram_problems(&chart)
        );
    }

    #[test]
    fn a_folder_named_in_a_french_diagram_is_not_an_anglicism() {
        let md = "# Un plan\n\n<figure class=\"diagram\">\n<svg role=\"img\" aria-label=\"Un plan\">\n\
                  <text class=\"file\">specs/</text>\n</svg>\n<figcaption>Un plan.</figcaption>\n</figure>\n";
        assert!(anglicisms(md).is_empty(), "{:?}", anglicisms(md));
        let prose = md.replace(
            "<text class=\"file\">specs/</text>",
            "<text class=\"sub\">les specs</text>",
        );
        assert_eq!(anglicisms(&prose), ["specs"]);
    }

    #[test]
    fn a_diagram_without_label_is_caught() {
        let md = GOOD_DIAGRAM.replace(" aria-label=\"Two steps: you ask, Claude plans\"", "");
        let problems = diagram_problems(&md);
        assert!(
            problems.iter().any(|p| p.contains("no aria-label")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_diagram_split_by_a_blank_line_is_caught() {
        let md = GOOD_DIAGRAM.replace("<g class=\"sub\">", "\n<g class=\"sub\">");
        let problems = diagram_problems(&md);
        assert!(
            problems.iter().any(|p| p.contains("blank line")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_diagram_outside_a_figure_or_pointing_out_is_caught() {
        let bare = "<svg role=\"img\" aria-label=\"x\"><image href=\"chart.png\"/></svg>";
        let problems = diagram_problems(bare);
        assert!(
            problems.iter().any(|p| p.contains("<figure>")),
            "{problems:?}"
        );
        assert!(
            problems.iter().any(|p| p.contains("another file")),
            "{problems:?}"
        );
        let no_caption = GOOD_DIAGRAM.replace("<figcaption>The workflow.</figcaption>\n", "");
        assert!(
            diagram_problems(&no_caption)
                .iter()
                .any(|p| p.contains("figcaption"))
        );
    }

    #[test]
    fn contrast_follows_wcag() {
        let r = contrast("#ffffff", "#000000").unwrap();
        assert!((r - 21.0).abs() < 0.01, "{r}");
        let coral = contrast("#ffffff", "#ff5331").unwrap();
        assert!((3.0..3.4).contains(&coral), "{coral}");
    }

    #[test]
    fn a_diagram_pair_under_its_threshold_is_caught() {
        let theme = |you: &str, on_pill_claude: &str| {
            format!(
                ".navy {{\n  --dg-bg: #00394d;\n  --dg-plate: #004a63;\n  --dg-glow: #0c6280;\n\
                 --dg-edge: #00303f;\n  --dg-box: #0d5369;\n  --dg-ink: #ffffff;\n\
                 --dg-muted: #c9dbe1;\n  --dg-file-ink: #b3e2f2;\n  --dg-line: #a7c6d1;\n\
                 --dg-you: {you};\n  --dg-claude: #7cc8e2;\n  --dg-on-you: #1a0a05;\n\
                 --dg-pill-you: #ff5331;\n  --dg-on-pill-you: #1a0a05;\n\
                 --dg-pill-claude: #7cc8e2;\n  --dg-on-pill-claude: {on_pill_claude};\n\
                 --dg-pill-kept: #c9dbe1;\n  --dg-on-pill-kept: #00263a;\n\
                 --dg-pill-neutral: #a7c6d1;\n  --dg-on-pill-neutral: #00263a;\n}}\n"
            )
        };
        let problems_of = |css: &str| {
            let themes = diagram_themes(css);
            assert_eq!(themes.len(), 1);
            assert_eq!(themes[0].0, ".navy");
            contrast_problems(&themes[0].0, &themes[0].1)
        };
        let good = problems_of(&theme("#ff9478", "#00263a"));
        assert!(good.is_empty(), "{good:?}");
        let pill = problems_of(&theme("#ff9478", "#ffffff"));
        assert!(
            pill.iter()
                .any(|p| p.contains(".navy") && p.contains("--dg-on-pill-claude #ffffff")),
            "{pill:?}"
        );
        let coral = problems_of(&theme("#ff5331", "#00263a"));
        assert!(
            coral
                .iter()
                .any(|p| p.contains("--dg-you #ff5331 on --dg-glow #0c6280")),
            "{coral:?}"
        );
    }

    #[test]
    fn an_approval_guide_naming_gitlab_is_caught() {
        let md = "# Approving a plan\n\nYour team works on GitHub or GitLab.\n";
        assert_eq!(
            lines_naming(md, "gitlab"),
            ["Your team works on GitHub or GitLab."]
        );
        assert!(
            lines_naming(
                "# Approving a plan\n\nYour team works on GitHub.\n",
                "gitlab"
            )
            .is_empty()
        );
    }

    #[test]
    fn a_chapter_naming_codev_is_caught() {
        let md = "# Origins\n\nCompagnon, formerly codev, plans first.\n";
        assert_eq!(
            lines_naming(md, "codev"),
            ["Compagnon, formerly codev, plans first."]
        );
        assert!(lines_naming("# Origins\n\nCompagnon plans first.\n", "codev").is_empty());
    }

    #[test]
    fn an_entry_point_without_jira_is_caught() {
        assert!(
            jira_problems(
                "Say \"Prepare a plan for PROJ-123\": [Start from a Jira ticket](guides/mcp.md)."
            )
            .is_empty()
        );
        let problems = jira_problems("# Compagnon in two minutes\n\nPlan with Claude.\n");
        assert_eq!(
            problems,
            ["never names Jira", "does not link the Jira guide"]
        );
    }

    #[test]
    fn jira_between_two_cards_is_caught() {
        let names = ["A", "B", "C", "D"];
        assert!(jira_after_last("A B C D … Jira", &names));
        assert!(!jira_after_last("A B Jira C D", &names));
    }

    /// A Claude Ship section holding every name, in the right order.
    const SHIP_GOOD: &str = "## Check\n\nRead it.\n\n## Ship\n\nSay `/ship`. \
        PR Steward fixes. Say `@claude stop`. Run `compagnon validate --strict`; \
        `review.md` stays. Then: archive it.\n\n## Archive\n\nArchive it.\n";

    #[test]
    fn a_complete_claude_ship_section_passes() {
        assert!(claude_ship_problems(SHIP_GOOD).is_empty());
    }

    #[test]
    fn a_guide_that_archives_before_shipping_is_caught() {
        let bad = "## Ship\n\nArchive it. Say `/ship`. PR Steward, `@claude stop`, \
            `compagnon validate --strict`, `review.md`.\n";
        assert_eq!(
            claude_ship_problems(bad),
            [
                "the archiving request comes before /ship",
                "the archiving request comes before @claude stop"
            ]
        );
    }

    #[test]
    fn a_claude_ship_section_missing_names_is_caught() {
        let missing = "## Ship\n\nSay `/ship`, `@claude stop`, then archive it.\n";
        assert_eq!(
            claude_ship_problems(missing),
            [
                "the Claude Ship section does not name compagnon validate --strict",
                "the Claude Ship section does not name PR Steward",
                "the Claude Ship section does not name review.md"
            ]
        );
    }

    #[test]
    fn a_guide_without_a_claude_ship_section_is_caught() {
        assert_eq!(
            claude_ship_problems("## Archive\n\nArchive it.\n"),
            ["no section names `/ship`"]
        );
    }

    #[test]
    fn a_guide_that_archives_without_stopping_pr_steward_is_caught() {
        let without_stop = "## Ship\n\nSay `/ship`. PR Steward fixes. Run \
            `compagnon validate --strict`; `review.md` stays. Then: archive it.\n";
        assert_eq!(
            claude_ship_problems(without_stop),
            ["the Claude Ship section does not name @claude stop"]
        );
        let stop_after_archiving = "## Ship\n\nSay `/ship`. PR Steward fixes. Run \
            `compagnon validate --strict`; `review.md` stays. Then: archive it, \
            `@claude stop`.\n";
        assert_eq!(
            claude_ship_problems(stop_after_archiving),
            ["the archiving request comes before @claude stop"]
        );
    }

    #[test]
    fn the_french_archiving_request_is_recognised() {
        let french = "## Enchaîner\n\nDites `/ship`. PR Steward corrige. Écrivez \
            `@claude stop`. `compagnon validate --strict` passe ; `review.md` reste. \
            « Le changement est terminé, archive-le. »\n";
        assert!(claude_ship_problems(french).is_empty());
    }

    /// A video figure as the chapters of `lang` write it: `file` played under
    /// `title`, `duration` as the figcaption gives it ("1 min 54").
    fn video_figure(file: &str, title: &str, duration: &str, lang: Lang) -> String {
        let src = format!("{VIDEOS_BASE}{file}");
        let poster = src.replace(".mp4", ".jpg");
        let (note, hreflang) = match lang {
            Lang::En => (" · video in French, French subtitles", " hreflang=\"fr\""),
            Lang::Fr => ("", ""),
        };
        let summary = "word ".repeat(VIDEO_SUMMARY_MIN_WORDS);
        format!(
            "<figure class=\"video\" aria-labelledby=\"video-x\">\n\
             <figcaption><span class=\"video-title\" id=\"video-x\">{title}</span>{note}, {duration}</figcaption>\n\
             <p>What you get from it.</p>\n\
             <video controls preload=\"none\" aria-labelledby=\"video-x\" poster=\"{poster}\" src=\"{src}\">\
             <a href=\"{src}\"{hreflang}>Download the video “{title}”</a></video>\n\
             <p class=\"video-summary\">{summary}</p>\n\
             </figure>\n"
        )
    }

    #[test]
    fn a_complete_video_figure_passes() {
        let fr = video_figure("compagnon-c5.mp4", "Lire le plan", "1 min 54", Lang::Fr);
        assert_eq!(video_problems(&fr, Lang::Fr), Vec::<String>::new());
        let en = video_figure("compagnon-c5.mp4", "Reading the plan", "1 min 54", Lang::En);
        assert_eq!(video_problems(&en, Lang::En), Vec::<String>::new());
        assert_eq!(video_files(&en), ["compagnon-c5.mp4"]);
    }

    #[test]
    fn each_missing_part_of_a_video_figure_is_caught() {
        let good = video_figure("compagnon-c5.mp4", "Lire le plan", "1 min 54", Lang::Fr);
        let no_summary = good.replace(&"word ".repeat(VIDEO_SUMMARY_MIN_WORDS), "Trop court.");
        let autoloading = good.replace(" preload=\"none\"", "");
        let unnamed = good.replace(" aria-labelledby=\"video-x\" poster", " poster");
        let no_duration = good.replace("1 min 54", "");
        let english = video_figure("compagnon-c5.mp4", "Reading the plan", "1 min 54", Lang::En);
        let french_player = english.replace(" src=", " lang=\"fr\" src=");
        let no_poster = good.replace(" poster=\"", " data-poster=\"");
        assert_eq!(video_problems(&english, Lang::En), Vec::<String>::new());
        for (md, lang, what) in [
            (no_summary, Lang::Fr, "summary"),
            (autoloading, Lang::Fr, "preload"),
            (unnamed, Lang::Fr, "named by its title"),
            (no_duration, Lang::Fr, "duration, 1:54"),
            (french_player, Lang::En, "no lang on the player"),
            (no_poster, Lang::Fr, "no poster"),
        ] {
            let problems = video_problems(&md, lang);
            assert!(
                problems
                    .iter()
                    .any(|p| p.starts_with("compagnon-c5.mp4") && p.contains(what)),
                "{what}: {problems:?}"
            );
        }
    }

    #[test]
    fn an_english_video_not_said_in_french_is_caught() {
        let unmarked = video_figure(
            "compagnon-c6.mp4",
            "Correcting, then approving",
            "1 min 06",
            Lang::Fr,
        );
        let problems = video_problems(&unmarked, Lang::En);
        assert!(
            problems
                .iter()
                .any(|p| p.starts_with("compagnon-c6.mp4") && p.contains("in French")),
            "{problems:?}"
        );
    }

    /// A training page holding every video in order, each under its own
    /// `### ` heading, as `lang` writes it.
    fn training_page(lang: Lang) -> String {
        let mut page = String::from("# Training\n\n## Part\n\n");
        for (i, (file, duration)) in TRAINING_VIDEOS.iter().enumerate() {
            page.push_str(&format!("### {i}. Title {i}\n\n"));
            page.push_str(&video_figure(
                file,
                &format!("Title {i}"),
                &duration_label(duration),
                lang,
            ));
            page.push('\n');
        }
        page
    }

    /// A video card as the chapters of `lang` write it: `file` played under
    /// `title`, its link to `target` on the training page.
    fn video_card(file: &str, title: &str, duration: &str, target: &str, lang: Lang) -> String {
        let src = format!("{VIDEOS_BASE}{file}");
        let poster = src.replace(".mp4", ".jpg");
        let summary = card_summary(title, duration, lang);
        let (hreflang, text) = match lang {
            Lang::En => (
                " hreflang=\"fr\"",
                format!("{title}: summary and the whole training"),
            ),
            Lang::Fr => ("", format!("{title} : le résumé et toute la formation")),
        };
        let chapter = file
            .strip_prefix("compagnon-c")
            .and_then(|n| n.strip_suffix(".mp4"))
            .unwrap();
        let context = card_context(chapter, lang);
        format!(
            "<details class=\"video-card\">\n\
             <summary>{summary}</summary>\n\n\
             {context}\n\n\
             <video controls preload=\"none\" src=\"{src}\" poster=\"{poster}\" aria-label=\"{title}\">\
             <a href=\"{src}\"{hreflang}>{title} (video)</a></video>\n\n\
             [{text}]({target})\n\n\
             </details>\n"
        )
    }

    /// The cards of the table, each in its chapter, as `lang` writes them.
    fn card_chapters(lang: Lang) -> Vec<(&'static str, String)> {
        let mut chapters: Vec<(&'static str, String)> = Vec::new();
        for (i, (file, home)) in VIDEO_CARDS.iter().enumerate() {
            let (_, duration) = TRAINING_VIDEOS.iter().find(|(f, _)| f == file).unwrap();
            let up = "../".repeat(home.matches('/').count());
            // `{i}-title-{i}` is the slug mdBook gives the heading
            // `### {i}. Title {i}` that `training_page` writes.
            let card = video_card(
                file,
                &format!("Title {i}"),
                &duration_label(duration),
                &format!("{up}training.md#{i}-title-{i}"),
                lang,
            );
            match chapters.iter_mut().find(|(p, _)| p == home) {
                Some((_, md)) => md.push_str(&card),
                None => chapters.push((home, card)),
            }
        }
        chapters.push((TRAINING_PAGE, training_page(lang)));
        chapters
    }

    fn borrow<'a>(chapters: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a str)> {
        chapters.iter().map(|(p, m)| (*p, m.as_str())).collect()
    }

    #[test]
    fn a_video_missing_from_the_training_page_is_caught() {
        let chapters = card_chapters(Lang::En);
        assert_eq!(
            video_placement_problems(&borrow(&chapters)),
            Vec::<String>::new()
        );
        let page = training_page(Lang::En);
        let start = page.find("### 6.").unwrap();
        let end = page.find("### 7.").unwrap();
        let without = format!("{}{}", &page[..start], &page[end..]);
        let mut chapters = chapters;
        chapters.last_mut().unwrap().1 = without;
        let problems = video_placement_problems(&borrow(&chapters));
        assert_eq!(problems, ["compagnon-c6.mp4 is missing from training.md"]);
    }

    #[test]
    fn a_player_outside_the_training_page_or_out_of_order_is_caught() {
        // Every chapter of `card_chapters` holds cards, each with a player:
        // those pass.
        let cards = card_chapters(Lang::Fr);
        assert_eq!(
            video_placement_problems(&borrow(&cards)),
            Vec::<String>::new()
        );
        let mut chapters = cards;
        chapters[0]
            .1
            .push_str(&video_figure("compagnon-c0.mp4", "T", "1 min 04", Lang::Fr));
        let page = training_page(Lang::Fr);
        let swapped = page
            .replace("compagnon-c1.mp4", "compagnon-cX.mp4")
            .replace("compagnon-c2.mp4", "compagnon-c1.mp4")
            .replace("compagnon-cX.mp4", "compagnon-c2.mp4");
        chapters.last_mut().unwrap().1 = swapped;
        let problems = video_placement_problems(&borrow(&chapters));
        assert!(
            problems
                .iter()
                .any(|p| p.starts_with("introduction.md holds a video player")),
            "{problems:?}"
        );
        assert!(
            problems.iter().any(|p| p.contains("training's order")),
            "{problems:?}"
        );
    }

    #[test]
    fn complete_cards_pass() {
        for lang in [Lang::En, Lang::Fr] {
            let chapters = card_chapters(lang);
            assert_eq!(
                video_card_problems(&borrow(&chapters), lang),
                Vec::<String>::new()
            );
        }
    }

    #[test]
    fn a_card_leading_to_another_video_is_caught() {
        let mut chapters = card_chapters(Lang::Fr);
        let review = chapters
            .iter_mut()
            .find(|(p, _)| *p == "guides/review-a-plan.md")
            .unwrap();
        review.1 = review.1.replacen("#5-title-5", "#6-title-6", 1);
        let problems = video_card_problems(&borrow(&chapters), Lang::Fr);
        assert!(
            problems.iter().any(|p| p.starts_with("compagnon-c5.mp4")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_card_in_another_chapter_is_caught() {
        let mut chapters = card_chapters(Lang::Fr);
        let card = video_card(
            "compagnon-c0.mp4",
            "Title 0",
            "1 min 04",
            "training.md#0-title-0",
            Lang::Fr,
        );
        let intro = chapters
            .iter_mut()
            .find(|(p, _)| *p == "introduction.md")
            .unwrap();
        intro.1 = intro.1.replace(&card, "");
        chapters.push(("faq.md", card));
        assert_eq!(
            video_card_problems(&borrow(&chapters), Lang::Fr),
            ["compagnon-c0.mp4: its card is in faq.md, expected in introduction.md"]
        );
    }

    #[test]
    fn an_english_card_that_omits_in_french_is_caught() {
        let mut chapters = card_chapters(Lang::En);
        chapters[0].1 = chapters[0].1.replace(", in French", "");
        let problems = video_card_problems(&borrow(&chapters), Lang::En);
        assert!(
            problems
                .iter()
                .any(|p| p.starts_with("compagnon-c0.mp4") && p.contains("in French")),
            "{problems:?}"
        );
    }

    #[test]
    fn the_theme_pauses_a_video_when_its_card_closes() {
        // A guard on the script's text, as the Rust suite runs no browser
        // (check-cards.js in the change plays and pauses it): the section
        // that follows `details.video-card` must close-test the card on
        // `toggle` and pause its videos, however it is laid out.
        let script = include_str!("../../../docs/theme/mairistem.js");
        let section = script
            .split_once("details.video-card")
            .map(|(_, rest)| rest)
            .expect("the theme script handles the video cards");
        let section = section.split("\n  // ").next().unwrap_or(section);
        for token in ["'toggle'", ".open", ".pause()"] {
            assert!(section.contains(token), "{token}: {section}");
        }
    }

    #[test]
    fn a_video_card_is_not_taken_for_an_under_the_hood_block() {
        let card = video_card(
            "compagnon-c5.mp4",
            "Lire le plan",
            "1 min 54",
            "../training.md#5-lire-le-plan",
            Lang::Fr,
        );
        let chapter = format!("# Relire un plan\n\nUn mot.\n\n{card}\nDeux mots.\n");
        assert_eq!(
            details_problems(&chapter, "Sous le capot"),
            Vec::<String>::new()
        );
        // Its summary, fallback link and training link are not counted.
        assert_eq!(
            prose_words(&chapter),
            prose_words("# Relire un plan\n\nUn mot.\n\nDeux mots.\n")
        );
        assert_eq!(word_cap_problems(&chapter, 7), Vec::<String>::new());
    }

    /// The problems of `chapters` once `edit` has changed the card chapter
    /// `path`.
    fn card_problems_after(lang: Lang, path: &str, edit: impl Fn(&str) -> String) -> Vec<String> {
        let mut chapters = card_chapters(lang);
        let chapter = chapters.iter_mut().find(|(p, _)| *p == path).unwrap();
        chapter.1 = edit(&chapter.1);
        video_card_problems(&borrow(&chapters), lang)
    }

    #[test]
    fn a_card_playing_another_video_is_caught() {
        // Only the player of c7's card, the chapter's first: its src, its
        // poster and its fallback link.
        let problems = card_problems_after(Lang::En, "guides/build-and-file.md", |md| {
            let start = md.find("<video").unwrap();
            let end = md.find("</video>").unwrap();
            let player = md[start..end].replace("compagnon-c7.", "compagnon-c8.");
            format!("{}{player}{}", &md[..start], &md[end..])
        });
        assert!(
            problems
                .iter()
                .any(|p| p.starts_with("compagnon-c7.mp4: its card plays") && p.contains("c8")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_card_player_loading_its_video_early_is_caught() {
        let problems =
            card_problems_after(Lang::Fr, "faq.md", |md| md.replace(" preload=\"none\"", ""));
        assert!(
            problems
                .iter()
                .any(|p| p.starts_with("compagnon-c9.mp4") && p.contains("preload")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_card_without_its_chapter_sentence_is_caught() {
        let problems = card_problems_after(Lang::Fr, "faq.md", |md| {
            md.replace(&card_context("9", Lang::Fr), "")
        });
        assert!(
            problems
                .iter()
                .any(|p| p.starts_with("compagnon-c9.mp4") && p.contains("Chapitre 9 sur 11")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_card_player_named_by_the_training_page_id_is_caught() {
        // A player copied as is from the training page is named by an id its
        // card's page does not hold.
        let problems = card_problems_after(Lang::En, "introduction.md", |md| {
            md.replace(" aria-label=\"Title 0\"", " aria-labelledby=\"video-c0\"")
        });
        assert!(
            problems
                .iter()
                .any(|p| p.starts_with("compagnon-c0.mp4") && p.contains("not named by its title")),
            "{problems:?}"
        );
    }

    #[test]
    fn an_earlier_wording_is_caught() {
        assert_eq!(
            earlier_requests("> La modification est terminée, archive-la"),
            ["archive-la"]
        );
        assert_eq!(
            earlier_requests("6. « Archive-la », puis envoyez"),
            ["archive-la"]
        );
        assert!(earlier_requests("> Le changement est terminé, archive-le.").is_empty());
    }

    #[test]
    fn a_claude_ship_section_that_never_archives_is_caught() {
        let never_archives = "## Ship\n\nSay `/ship`. PR Steward fixes. Say \
            `@claude stop`. Run `compagnon validate --strict`; `review.md` stays.\n";
        assert_eq!(
            claude_ship_problems(never_archives),
            ["the Claude Ship section has no archiving request"]
        );
    }

    /// A "Who approves what" section holding both Claude Ship rules.
    const RULES_GOOD: &str = "## Who approves what\n\nClaude Approvals never approves \
        `_compagnon/changes/` or `_compagnon/decisions/`. PR Steward never \
        edits `review.md`. A `CODEOWNERS` file decides whose approval is \
        required.\n\n## Next\n\nStop here.\n";

    #[test]
    fn a_rollout_guide_with_both_rules_passes() {
        assert!(approval_rules_problems(RULES_GOOD).is_empty());
    }

    #[test]
    fn a_rollout_guide_without_the_rules_is_caught() {
        let without_approvals_rule =
            RULES_GOOD.replace("Claude Approvals never approves", "Nobody approves");
        assert_eq!(
            approval_rules_problems(&without_approvals_rule),
            ["\"Who approves what\" does not name Claude Approvals"]
        );
        let without_steward_rule =
            RULES_GOOD.replace("PR Steward never edits `review.md`", "Nobody edits it");
        assert_eq!(
            approval_rules_problems(&without_steward_rule),
            [
                "\"Who approves what\" does not name PR Steward",
                "\"Who approves what\" does not name review.md"
            ]
        );
        assert_eq!(
            approval_rules_problems("## Other\n\nText.\n"),
            ["no \"Who approves what\" section"]
        );
    }

    #[test]
    fn a_rollout_guide_saying_codeowners_stops_a_push_is_caught() {
        let claims_blocking = RULES_GOOD.replace(
            "A `CODEOWNERS` file decides whose approval is required.",
            "A `CODEOWNERS` file stops PR Steward's pushes.",
        );
        assert_eq!(
            approval_rules_problems(&claims_blocking),
            ["says `CODEOWNERS` blocks or stops: A `CODEOWNERS` file stops PR Steward's pushes"]
        );
    }

    #[test]
    fn a_guide_that_configures_before_it_shows_is_caught() {
        let good = "# Start\n\nSay it.\n\n<figure class=\"diagram\">…</figure>\n\n## Set it up\n";
        assert!(jira_guide_problems(good).is_empty());
        let bad = "# Start\n\n## Set it up\n\n<figure class=\"diagram\">…</figure>\n";
        assert_eq!(jira_guide_problems(bad).len(), 1);
    }

    #[test]
    fn a_code_left_in_the_faq_is_caught() {
        let faq = "# FAQ\n\n### `decision_seal_mismatch`\n\nFix it.\n";
        let errors = "# Error codes\n\n### `legacy_source`\n";
        let problems = faq_code_problems(faq, errors, &["decision_seal_mismatch", "legacy_source"]);
        assert_eq!(
            problems,
            [
                "the FAQ still explains `decision_seal_mismatch`",
                "the errors chapter has no ### `decision_seal_mismatch`"
            ]
        );
    }

    #[test]
    fn a_french_diagram_speaks_french() {
        let fr = GOOD_DIAGRAM.replace("The workflow.", "Le déroulé.");
        let md = fr
            .replace(
                "Two steps: you ask, Claude plans",
                "Le workflow en deux étapes",
            )
            .replace(">Ask<", ">Demander<");
        assert_eq!(anglicisms(&md), ["workflow"]);
        let text = fr
            .replace("Two steps: you ask, Claude plans", "Deux étapes")
            .replace(">Ask<", ">La review<");
        assert_eq!(anglicisms(&text), ["review"]);
    }
}

/// The checks applied to the embedded chapters of both editions.
#[cfg(test)]
mod chapter_tests {
    use super::*;

    fn summary(lang: Lang) -> &'static str {
        match lang {
            Lang::En => include_str!("../../../docs/en/src/SUMMARY.md"),
            Lang::Fr => include_str!("../../../docs/fr/src/SUMMARY.md"),
        }
    }

    fn chapter(lang: Lang, path: &str) -> &'static str {
        lang.chapters()
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, md)| *md)
            .unwrap_or_else(|| panic!("{} has no {path}", lang.tag()))
    }

    fn paths(lang: Lang) -> Vec<&'static str> {
        lang.chapters().iter().map(|(p, _)| *p).collect()
    }

    const LANGS: [Lang; 2] = [Lang::En, Lang::Fr];

    /// The READMEs and home pages: where readers enter the documentation.
    const ENTRY_POINTS: [(&str, &str); 4] = [
        ("README.md", include_str!("../../../README.md")),
        ("README.fr.md", include_str!("../../../README.fr.md")),
        (
            "docs/site/index.html",
            include_str!("../../../docs/site/index.html"),
        ),
        (
            "docs/site/fr.html",
            include_str!("../../../docs/site/fr.html"),
        ),
    ];

    /// `(English, French)` word caps.
    fn cap(lang: Lang, (en, fr): (usize, usize)) -> usize {
        if lang == Lang::En { en } else { fr }
    }

    #[test]
    fn both_editions_read_as_the_tunnel() {
        for lang in LANGS {
            let problems = toc_problems(summary(lang), lang);
            assert!(problems.is_empty(), "{}: {problems:#?}", lang.tag());
            let titles = title_problems(summary(lang), |path| {
                lang.chapters()
                    .iter()
                    .find(|(p, _)| *p == path)
                    .and_then(|(_, md)| md.lines().find_map(|l| l.strip_prefix("# ")))
                    .map(str::to_string)
            });
            assert!(titles.is_empty(), "{}: {titles:#?}", lang.tag());
        }
    }

    #[test]
    fn the_manual_follows_the_tunnel() {
        for lang in LANGS {
            let tunnel: Vec<&str> = tunnel_chapters().collect();
            assert_eq!(&paths(lang)[..tunnel.len()], tunnel, "{}", lang.tag());
        }
    }

    #[test]
    fn the_first_steps_stay_under_their_caps() {
        let mut found = Vec::new();
        for lang in LANGS {
            for path in beginner_chapters() {
                let cap = cap(lang, chapter_cap(path));
                for p in word_cap_problems(chapter(lang, path), cap) {
                    found.push(format!("{} {path}: {p}", lang.tag()));
                }
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn installation_asks_no_command_beyond_installing() {
        for lang in LANGS {
            let page = chapter(lang, "installation.md");
            let stray = stray_commands(page);
            assert!(stray.is_empty(), "{}: {stray:?}", lang.tag());
            assert!(
                page.contains("[Claude Code](glossary.md#claude-code)"),
                "{}: installation names Claude Code",
                lang.tag()
            );
        }
    }

    #[test]
    fn the_introduction_says_who_decides() {
        for (lang, heading) in [(Lang::En, "## Who decides"), (Lang::Fr, "## Qui décide")] {
            assert!(
                chapter(lang, "introduction.md")
                    .lines()
                    .any(|l| l.trim() == heading),
                "{} introduction lacks `{heading}`",
                lang.tag()
            );
        }
    }

    #[test]
    fn the_quickstart_walks_the_four_skills_in_order() {
        for lang in LANGS {
            let headings: Vec<&str> = chapter(lang, "quickstart.md")
                .lines()
                .filter(|l| l.starts_with("## "))
                .collect();
            let position = |skill: &str| {
                headings
                    .iter()
                    .position(|h| h.contains(&format!("/{skill}`")))
                    .unwrap_or_else(|| panic!("{}: no step heading for {skill}", lang.tag()))
            };
            let (p, a, r) = (
                position("compagnon-propose"),
                position("compagnon-apply"),
                position("compagnon-archive"),
            );
            // Four steps: propose, then reading the plan — a step of its
            // own, with no skill — then apply, then archive.
            let reading_the_plan_comes_between = p + 1 < a;
            assert!(
                reading_the_plan_comes_between && a < r,
                "{}: steps out of order: {headings:?}",
                lang.tag()
            );
        }
    }

    #[test]
    fn the_quickstart_runs_no_command_outside_under_the_hood() {
        for lang in LANGS {
            let stray = stray_commands(chapter(lang, "quickstart.md"));
            assert!(stray.is_empty(), "{}: {stray:?}", lang.tag());
        }
    }

    #[test]
    fn each_quickstart_step_leads_with_a_plain_request() {
        for lang in LANGS {
            let late = requests_after_commands(chapter(lang, "quickstart.md"));
            assert!(late.is_empty(), "{}: {late:?}", lang.tag());
        }
    }

    #[test]
    fn every_skill_has_examples_of_requests() {
        for (lang, heading) in [
            (Lang::En, "## How to ask"),
            (Lang::Fr, "## Comment demander"),
        ] {
            let skills = chapter(lang, "skills.md");
            let start = skills
                .find(&format!("{heading}\n"))
                .unwrap_or_else(|| panic!("{} skills chapter lacks `{heading}`", lang.tag()));
            let rest = &skills[start + heading.len()..];
            let section = &rest[..rest.find("\n## ").unwrap_or(rest.len())];
            let problems = how_to_ask_problems(section);
            assert!(problems.is_empty(), "{}: {problems:?}", lang.tag());
        }
    }

    #[test]
    fn the_glossary_defines_every_required_term() {
        for lang in LANGS {
            let problems = glossary_problems(
                chapter(lang, "glossary.md"),
                glossary_terms(lang),
                cap(lang, (60, 75)),
            );
            assert!(problems.is_empty(), "{}: {problems:?}", lang.tag());
        }
    }

    #[test]
    fn developer_pages_do_not_gloss_everyday_words() {
        for lang in LANGS {
            for path in ["workflow.md", "skills.md", "concepts.md", "faq.md"] {
                let glosses = developer_glosses(chapter(lang, path));
                assert!(glosses.is_empty(), "{} {path}: {glosses:?}", lang.tag());
            }
        }
    }

    #[test]
    fn review_a_plan_covers_the_plan_without_a_terminal() {
        for (lang, words) in [
            (
                Lang::En,
                [
                    "proposal", "specs", "design", "tasks", "added", "modified", "removed",
                    "renamed",
                ],
            ),
            (
                Lang::Fr,
                [
                    "proposition",
                    "spécification",
                    "conception",
                    "tâches",
                    "ajoutées",
                    "modifiées",
                    "supprimées",
                    "renommées",
                ],
            ),
        ] {
            let guide = chapter(lang, "guides/review-a-plan.md");
            assert!(
                shell_blocks(guide).is_empty(),
                "{}: {:?}",
                lang.tag(),
                shell_blocks(guide)
            );
            let lower = guide.to_lowercase();
            for w in words {
                assert!(
                    lower.contains(w),
                    "{}: the guide does not name {w}",
                    lang.tag()
                );
            }
        }
    }

    #[test]
    fn under_the_hood_blocks_are_well_formed() {
        for (lang, prefix) in [(Lang::En, "Under the hood"), (Lang::Fr, "Sous le capot")] {
            for (path, md) in lang.chapters() {
                let problems = details_problems(md, prefix);
                assert!(problems.is_empty(), "{} {path}: {problems:?}", lang.tag());
            }
        }
    }

    #[test]
    fn the_offline_manual_renders_a_folded_block() {
        let md = "# T\n\n<details>\n<summary>Under the hood: what init writes</summary>\n\n```bash\ncompagnon status\n```\n\n</details>\n";
        let html = crate::docs::render_html(md, Lang::En, "0.7.0");
        assert!(html.contains("<details>"), "{html}");
        assert!(!html.contains("<details open"), "{html}");
        assert!(
            html.contains("<summary>Under the hood: what init writes</summary>"),
            "{html}"
        );
        assert!(
            html.contains("<pre><code class=\"language-bash\">compagnon status"),
            "{html}"
        );
    }

    #[test]
    fn every_everyday_chapter_explains_its_terms() {
        let mut found = Vec::new();
        for lang in LANGS {
            let anchors = glossary_anchors(chapter(lang, "glossary.md"));
            for path in beginner_chapters() {
                let problems = vocabulary_problems(chapter(lang, path), lang, &anchors);
                if !problems.is_empty() {
                    found.push(format!("{} {path}: {problems:?}", lang.tag()));
                }
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn the_training_page_holds_every_video_in_order() {
        for lang in LANGS {
            let chapters = lang.chapters();
            let problems = video_placement_problems(chapters);
            assert!(problems.is_empty(), "{}: {problems:#?}", lang.tag());
            for (path, md) in chapters {
                let problems = video_problems(md, lang);
                assert!(problems.is_empty(), "{} {path}: {problems:#?}", lang.tag());
            }
        }
    }

    #[test]
    fn every_card_leads_to_its_video() {
        for lang in LANGS {
            let problems = video_card_problems(lang.chapters(), lang);
            assert!(problems.is_empty(), "{}: {problems:#?}", lang.tag());
        }
    }

    #[test]
    fn the_cheat_sheet_sits_beside_the_last_video() {
        let link = format!("{VIDEOS_BASE}{CHEAT_SHEET}");
        for lang in LANGS {
            assert!(
                chapter(lang, "quickstart.md").contains(&link),
                "{}: the quickstart does not link {link}",
                lang.tag()
            );
            let page = chapter(lang, TRAINING_PAGE);
            let last = page.find("compagnon-c11.mp4").unwrap_or(usize::MAX);
            assert!(
                page.rfind(&link).is_some_and(|at| at > last),
                "{}: the training page does not link {link} after the last video",
                lang.tag()
            );
        }
    }

    /// Where an entry point fails to lead to the training: it does not
    /// link the training page of its language, or, on a home page, the
    /// link comes after the first step of the tunnel.
    fn training_link_problems(name: &str, text: &str) -> Vec<String> {
        // The French entry points are README.fr.md and docs/site/fr.html.
        let lang = if name.contains("fr") { "fr" } else { "en" };
        // The home pages show the tunnel's steps; the READMEs have none.
        let is_home_page = name.ends_with(".html");
        let page = format!("{lang}/training.html");
        let Some(at) = text.find(&page) else {
            return vec![format!("{name} does not link {page}")];
        };
        let first_step = text.find("class=\"steps\"").unwrap_or(usize::MAX);
        if is_home_page && at > first_step {
            return vec![format!(
                "{name} links {page} after the first step of the tunnel"
            )];
        }
        Vec::new()
    }

    #[test]
    fn every_entry_point_links_the_training() {
        for (name, text) in ENTRY_POINTS {
            let problems = training_link_problems(name, text);
            assert!(problems.is_empty(), "{problems:?}");
        }
        let (name, home) = ENTRY_POINTS
            .into_iter()
            .find(|(n, _)| *n == "docs/site/fr.html")
            .unwrap();
        let without = home.replace("fr/training.html", "fr/introduction.html");
        assert_eq!(
            training_link_problems(name, &without),
            ["docs/site/fr.html does not link fr/training.html"]
        );
    }

    #[test]
    fn the_french_edition_holds_the_trainings_requests() {
        let mut pages: Vec<(&str, &str)> = Lang::Fr.chapters().to_vec();
        pages.extend(
            ENTRY_POINTS
                .iter()
                .copied()
                .filter(|(name, _)| name.contains("fr")),
        );
        for (page, text) in pages {
            let earlier = earlier_requests(text);
            assert!(earlier.is_empty(), "{page}: {earlier:?}");
        }
        let intro = chapter(Lang::Fr, "introduction.md");
        for step in [">Approuver<", ">Réaliser<"] {
            assert!(intro.contains(step), "introduction.md lacks {step}");
        }
        for step in [">Valider<", ">Construire<"] {
            assert!(!intro.contains(step), "introduction.md still holds {step}");
        }
        assert_eq!(
            summary_title(Lang::Fr, "guides/build-and-file.md").as_deref(),
            Some("Réaliser et classer")
        );
    }

    #[test]
    fn both_editions_keep_the_claude_ship_guidance() {
        let mut problems = Vec::new();
        for lang in [Lang::En, Lang::Fr] {
            for p in claude_ship_problems(chapter(lang, "guides/build-and-file.md")) {
                problems.push(format!("{} build-and-file: {p}", lang.tag()));
            }
            for p in approval_rules_problems(chapter(lang, "guides/team-rollout.md")) {
                problems.push(format!("{} team-rollout: {p}", lang.tag()));
            }
        }
        assert!(problems.is_empty(), "{problems:#?}");
    }

    #[test]
    fn the_jira_guide_leads_with_what_it_changes() {
        for (lang, title) in [
            (Lang::En, "Start from a Jira ticket"),
            (Lang::Fr, "Partir d'un ticket Jira"),
        ] {
            let md = chapter(lang, "guides/mcp.md");
            assert!(
                md.starts_with(&format!("# {title}\n")),
                "{}: title",
                lang.tag()
            );
            let (_, _, everyday) = TUNNEL[EVERY_DAY_STEP];
            assert!(everyday.contains(&"guides/mcp.md"), "{}: part", lang.tag());
            let problems = jira_guide_problems(md);
            assert!(problems.is_empty(), "{}: {problems:?}", lang.tag());
        }
    }

    /// The codes and messages the FAQ explained before the refactor, all
    /// moved to "Error codes and fixes".
    const FAQ_CODES: [&str; 22] = [
        "no compagnon project found",
        "skills_review_mode",
        "zero_delta_without_marker",
        "decision_seal_mismatch",
        "predecessor_not_accepted",
        "decision_missing_frontmatter",
        "validation_failed",
        "rename_source_missing",
        "delta_unexpected_heading",
        "inherit_pin_failed",
        "managed_section_malformed",
        "unlocked",
        "needs_update",
        "invalid",
        "unknown_config_key",
        "change_unknown_key",
        "schema_unknown_key",
        "decision_unknown_field",
        "compagnon_version_unsatisfied",
        "update_checksum_mismatch",
        "update_not_writable",
        "compagnon: command not found",
    ];

    #[test]
    fn error_codes_moved_out_of_the_faq() {
        for lang in LANGS {
            let faq = chapter(lang, "faq.md");
            let problems = faq_code_problems(faq, chapter(lang, "reference/errors.md"), &FAQ_CODES);
            assert!(problems.is_empty(), "{}: {problems:#?}", lang.tag());
            assert!(
                faq.contains("reference/errors.md"),
                "{}: the FAQ links the errors chapter",
                lang.tag()
            );
        }
    }

    /// The title `SUMMARY.md` gives a chapter.
    fn summary_title(lang: Lang, path: &str) -> Option<String> {
        summary_entries(summary(lang))
            .find_map(|(title, target)| (target == path).then(|| title.to_string()))
    }

    #[test]
    fn each_tunnel_page_leads_to_the_next() {
        let mut found = Vec::new();
        let tunnel: Vec<&str> = tunnel_chapters().collect();
        for lang in LANGS {
            for (i, path) in tunnel.iter().enumerate() {
                let next = tunnel.get(i + 1).copied().unwrap_or(APPENDICES.2[0]);
                let title = summary_title(lang, next).unwrap_or_default();
                let md = chapter(lang, path);
                for p in next_step_problems(md, path, lang, next, &title) {
                    found.push(format!("{}/{path}: {p}", lang.tag()));
                }
                let skips = skip_problems(
                    md,
                    path,
                    lang,
                    i,
                    |p| tunnel.iter().position(|c| *c == p),
                    |p| summary_title(lang, p),
                );
                for p in skips {
                    found.push(format!("{}/{path}: {p}", lang.tag()));
                }
            }
            for path in APPENDICES.2 {
                let md = chapter(lang, path);
                if md
                    .lines()
                    .any(|l| l.trim() == format!("## {}", next_step_heading(lang)))
                {
                    found.push(format!(
                        "{}/{path}: an appendix with a next step",
                        lang.tag()
                    ));
                }
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn the_first_steps_show_only_what_a_beginner_needs() {
        let mut found = Vec::new();
        for lang in LANGS {
            for path in beginner_chapters() {
                for p in beginner_block_problems(chapter(lang, path)) {
                    found.push(format!("{}/{path}: {p}", lang.tag()));
                }
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn every_tunnel_page_draws_and_shows() {
        let mut found = Vec::new();
        for lang in LANGS {
            for (step, (_, _, chapters)) in TUNNEL.iter().enumerate() {
                for path in *chapters {
                    let problems = show_and_tell_problems(
                        chapter(lang, path),
                        lang,
                        step < DIAGRAM_STEPS,
                        step < BEGINNER_STEPS,
                    );
                    for p in problems {
                        found.push(format!("{}/{path}: {p}", lang.tag()));
                    }
                }
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn removed_pages_leave_nothing_behind() {
        let mut found = Vec::new();
        for lang in LANGS {
            let listed = paths(lang);
            for page in REMOVED_PAGES {
                if listed.contains(&format!("{page}.md").as_str()) {
                    found.push(format!("{}/SUMMARY.md lists {page}", lang.tag()));
                }
            }
            for (path, md) in lang.chapters() {
                for p in removed_pages_problems(md) {
                    found.push(format!("{}/{path}: {p}", lang.tag()));
                }
            }
        }
        for (name, text) in ENTRY_POINTS.into_iter().chain([
            ("CHANGELOG.md", include_str!("../../../CHANGELOG.md")),
            (
                "docs/en/book.toml",
                include_str!("../../../docs/en/book.toml"),
            ),
            (
                "docs/fr/book.toml",
                include_str!("../../../docs/fr/book.toml"),
            ),
        ]) {
            for p in removed_pages_problems(text) {
                found.push(format!("{name}: {p}"));
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn the_documentation_names_github_only() {
        let mut found = Vec::new();
        for lang in LANGS {
            for (path, md) in lang.chapters() {
                if GITLAB_EXCEPTIONS.contains(path) {
                    continue;
                }
                for line in lines_naming(md, "gitlab") {
                    found.push(format!("{}/{path}: {line}", lang.tag()));
                }
            }
        }
        for (name, text) in ENTRY_POINTS {
            for line in lines_naming(text, "gitlab") {
                found.push(format!("{name}: {line}"));
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn the_documentation_holds_no_trace_of_codev() {
        let mut found = Vec::new();
        for lang in LANGS {
            for (path, md) in lang.chapters() {
                for line in lines_naming(md, "codev") {
                    found.push(format!("{}/{path}: {line}", lang.tag()));
                }
            }
        }
        for (name, text) in ENTRY_POINTS {
            for line in lines_naming(text, "codev") {
                found.push(format!("{name}: {line}"));
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn every_entry_point_puts_jira_forward() {
        let mut found = Vec::new();
        for lang in LANGS {
            for path in ["introduction.md", "quickstart.md"] {
                for p in jira_problems(chapter(lang, path)) {
                    found.push(format!("{}/{path}: {p}", lang.tag()));
                }
            }
        }
        for (name, readme) in [
            ("README.md", include_str!("../../../README.md")),
            ("README.fr.md", include_str!("../../../README.fr.md")),
        ] {
            for p in jira_problems(readme) {
                found.push(format!("{name}: {p}"));
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn both_home_pages_put_jira_after_the_steps() {
        for (lang, page) in [
            (Lang::En, include_str!("../../../docs/site/index.html")),
            (Lang::Fr, include_str!("../../../docs/site/fr.html")),
        ] {
            let problems = jira_problems(page);
            assert!(problems.is_empty(), "{}: {problems:?}", lang.tag());
            assert!(
                jira_after_last(
                    page,
                    &TUNNEL.map(|(en, fr, _)| if lang == Lang::En { en } else { fr })
                ),
                "{}: Jira comes before the last step",
                lang.tag()
            );
        }
    }

    #[test]
    fn the_look_follows_the_mairistem_design_system() {
        let mut found = Vec::new();
        for (file, css) in [
            (
                "docs/theme/mairistem.css",
                include_str!("../../../docs/theme/mairistem.css"),
            ),
            ("assets/docs.css", include_str!("../assets/docs.css")),
            (
                "docs/site/index.html",
                include_str!("../../../docs/site/index.html"),
            ),
            (
                "docs/site/fr.html",
                include_str!("../../../docs/site/fr.html"),
            ),
        ] {
            for p in design_system_problems(css) {
                found.push(format!("{file}: {p}"));
            }
        }
        for (file, css) in [
            (
                "docs/theme/mairistem.css",
                include_str!("../../../docs/theme/mairistem.css"),
            ),
            ("assets/docs.css", include_str!("../assets/docs.css")),
        ] {
            let themes = token_themes(css, "--tn-skip:", "--tn-");
            assert_eq!(themes.len(), 2, "{file}: a light and a dark tunnel theme");
            for (selector, tokens) in themes {
                found.extend(tunnel_contrast_problems(
                    &format!("{file} {selector}"),
                    &tokens,
                ));
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn every_diagram_theme_is_contrasted_enough() {
        let sheets = [
            (
                "docs/theme/mairistem.css",
                include_str!("../../../docs/theme/mairistem.css"),
            ),
            ("assets/docs.css", include_str!("../assets/docs.css")),
            (
                "docs/site/index.html",
                include_str!("../../../docs/site/index.html"),
            ),
            (
                "docs/site/fr.html",
                include_str!("../../../docs/site/fr.html"),
            ),
        ];
        let mut found = Vec::new();
        for (file, css) in sheets {
            let themes = diagram_themes(css);
            assert_eq!(
                themes.len(),
                2,
                "{file} should define a light and a dark diagram theme"
            );
            for (selector, tokens) in themes {
                found.extend(contrast_problems(&format!("{file} {selector}"), &tokens));
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn every_stylesheet_styles_the_diagram_vocabulary() {
        let mut found = Vec::new();
        for (file, css) in [
            (
                "docs/theme/mairistem.css",
                include_str!("../../../docs/theme/mairistem.css"),
            ),
            ("assets/docs.css", include_str!("../assets/docs.css")),
            (
                "docs/site/index.html",
                include_str!("../../../docs/site/index.html"),
            ),
            (
                "docs/site/fr.html",
                include_str!("../../../docs/site/fr.html"),
            ),
        ] {
            for p in diagram_vocabulary_problems(css) {
                found.push(format!("{file}: {p}"));
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn a_stylesheet_missing_a_diagram_class_is_caught() {
        let css = "figure.diagram svg { fill: var(--dg-ink); }\n\
                   figure.diagram .you .box { stroke: #e0421f; }\n";
        let problems = diagram_vocabulary_problems(css);
        for expected in [
            "no rule styles `.pill-text`",
            "`.claude .pill` sets no `fill:`",
            "sets `stroke: #e0421f`",
            "`.ring` sets no `stroke-width: 3`",
        ] {
            assert!(
                problems.iter().any(|p| p.contains(expected)),
                "{expected}: {problems:?}"
            );
        }
        assert!(
            !problems.iter().any(|p| p.contains("figure.diagram svg")),
            "{problems:?}"
        );
    }

    #[test]
    fn every_diagram_has_a_text_alternative() {
        let mut found = Vec::new();
        for lang in LANGS {
            for (path, md) in lang.chapters() {
                for p in diagram_problems(md) {
                    found.push(format!("{}/{path}: {p}", lang.tag()));
                }
            }
        }
        for (page, html) in [
            (
                "docs/site/index.html",
                include_str!("../../../docs/site/index.html"),
            ),
            (
                "docs/site/fr.html",
                include_str!("../../../docs/site/fr.html"),
            ),
        ] {
            for p in diagram_problems(html) {
                found.push(format!("{page}: {p}"));
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn the_french_book_holds_no_anglicism() {
        let mut found = Vec::new();
        let chapters: Vec<String> = parts(summary(Lang::Fr))
            .into_iter()
            .flat_map(|(_, chapters)| chapters)
            .collect();
        for path in &chapters {
            let words = anglicisms(chapter(Lang::Fr, path));
            if !words.is_empty() {
                found.push(format!("{path}: {words:?}"));
            }
        }
        let readme = anglicisms(include_str!("../../../README.fr.md"));
        if !readme.is_empty() {
            found.push(format!("README.fr.md: {readme:?}"));
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    /// The parts of the example plan and the heading of their notes.
    fn example_parts(lang: Lang) -> ([&'static str; 4], &'static str) {
        match lang {
            Lang::En => (
                ["The proposal", "The specs", "The design", "The tasks"],
                "What to check here",
            ),
            Lang::Fr => (
                [
                    "La proposition",
                    "Les spécifications",
                    "La conception",
                    "Les tâches",
                ],
                "Ce qu'on vérifie ici",
            ),
        }
    }

    #[test]
    fn every_part_of_the_example_is_annotated() {
        for lang in LANGS {
            let (parts, note) = example_parts(lang);
            let page = chapter(lang, "guides/example-plan.md");
            let problems = example_problems(page, &parts, note);
            assert!(problems.is_empty(), "{}: {problems:?}", lang.tag());
        }
        let french = chapter(Lang::Fr, "guides/example-plan.md");
        for keyword in ["### Exigence :", "#### Scénario :"] {
            assert!(
                french.contains(keyword),
                "the French example lacks `{keyword}`"
            );
        }
    }

    #[test]
    fn the_example_plan_parses_as_compagnon_writes_it() {
        for lang in LANGS {
            let (parts, _) = example_parts(lang);
            let spec = quoted_block(chapter(lang, "guides/example-plan.md"), parts[1])
                .unwrap_or_else(|| panic!("{}: no quoted spec", lang.tag()));
            let parsed = compagnon_core::parser::parse_delta(spec);
            assert!(
                parsed.findings.is_empty(),
                "{}: {:?}",
                lang.tag(),
                parsed.findings
            );
            assert!(
                !parsed.value.sections.is_empty(),
                "{}: no delta section",
                lang.tag()
            );
        }
    }

    #[test]
    fn the_two_pages_keep_to_what_a_non_developer_can_do() {
        for lang in LANGS {
            let approve = chapter(lang, "guides/approve-a-plan.md");
            assert!(
                shell_blocks(approve).is_empty(),
                "{}: {:?}",
                lang.tag(),
                shell_blocks(approve)
            );
            for name in ["GitHub", "_compagnon/changes/"] {
                assert!(
                    approve.contains(name),
                    "{}: the approving page lacks {name}",
                    lang.tag()
                );
            }
        }
        // French labels between parentheses, never as code.
        let approve = chapter(Lang::Fr, "guides/approve-a-plan.md");
        for label in ["Approve", "Request changes"] {
            assert!(
                !approve.contains(&format!("`{label}`")),
                "the French approving page writes « {label} » as code"
            );
        }
    }
}
