//! Whether git keeps the planning root: a hidden folder is ignored by a
//! `.*` pattern, and plans git ignores leave the repository at the next
//! commit. `compagnon migrate` asks before moving the folder, and the
//! doctor `planning_root` check asks afterwards.
//!
//! Git is reached through the [`ProcessRunner`] port, for local, read-only
//! queries only: `rev-parse` and `check-ignore`.

use std::path::Path;

use compagnon_core::layout::{CONFIG_FILE, PLANNING_DIR};

use crate::ports::ProcessRunner;

/// What git says about the planning root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitKeeps {
    /// Not a git repository: nothing to ask.
    NotARepository,
    /// Git keeps the folder.
    Kept,
    /// Git ignores it, by this pattern, written as "`<pattern>` in
    /// `<file>:<line>`".
    Ignored(String),
    /// Git could not answer (missing, or a repository it cannot read): the
    /// reason, never taken for a "kept".
    Unchecked(String),
}

/// Asks git, from `root`, whether it ignores `.compagnon/config.yaml`.
pub fn git_keeps(runner: &dyn ProcessRunner, root: &Path) -> GitKeeps {
    let inside = match runner.run("git", &["rev-parse", "--is-inside-work-tree"], Some(root)) {
        Ok(out) => out.exit_code == 0 && out.stdout_str().trim() == "true",
        Err(err) => return GitKeeps::Unchecked(format!("git could not run: {err}")),
    };
    if !inside {
        return GitKeeps::NotARepository;
    }
    let target = format!("{PLANNING_DIR}/{CONFIG_FILE}");
    match runner.run(
        "git",
        &["check-ignore", "-v", "--no-index", &target],
        Some(root),
    ) {
        Ok(out) if out.exit_code == 0 => GitKeeps::Ignored(pattern_of(&out.stdout_str())),
        Ok(out) if out.exit_code == 1 => GitKeeps::Kept,
        Ok(out) => GitKeeps::Unchecked(format!(
            "git check-ignore failed ({}): {}",
            out.exit_code,
            out.stderr_str().trim()
        )),
        Err(err) => GitKeeps::Unchecked(format!("git could not run: {err}")),
    }
}

/// `"<file>:<line>:<pattern>\t<path>"`, git's verbose answer, as
/// "`<pattern>` in <file>:<line>".
fn pattern_of(verbose: &str) -> String {
    let source = verbose.lines().next().unwrap_or_default();
    let source = source.split('\t').next().unwrap_or(source);
    let mut parts = source.rsplitn(2, ':');
    match (parts.next(), parts.next()) {
        (Some(pattern), Some(location)) if !pattern.is_empty() => {
            format!("`{pattern}` in {location}")
        }
        _ => source.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::{MockProcessRunner, ProcessOutput};

    fn out(code: i32, stdout: &str) -> ProcessOutput {
        ProcessOutput {
            stdout: stdout.as_bytes().to_vec(),
            stderr: b"fatal: bad index".to_vec(),
            exit_code: code,
        }
    }

    fn repo() -> MockProcessRunner {
        MockProcessRunner::new().with_response("git", &["rev-parse"], out(0, "true\n"))
    }

    #[test]
    fn a_dot_pattern_ignores_the_planning_root() {
        let runner = repo().with_response(
            "git",
            &["check-ignore"],
            out(0, ".gitignore:1:.*\t.compagnon/config.yaml\n"),
        );
        assert_eq!(
            git_keeps(&runner, Path::new("/p")),
            GitKeeps::Ignored("`.*` in .gitignore:1".into())
        );
    }

    #[test]
    fn a_kept_root_outside_git_or_unanswered_is_told_apart() {
        let kept = repo().with_response("git", &["check-ignore"], out(1, ""));
        assert_eq!(git_keeps(&kept, Path::new("/p")), GitKeeps::Kept);

        let outside = MockProcessRunner::new().with_response("git", &["rev-parse"], out(128, ""));
        assert_eq!(
            git_keeps(&outside, Path::new("/p")),
            GitKeeps::NotARepository
        );

        let broken = repo().with_response("git", &["check-ignore"], out(128, ""));
        assert!(matches!(
            git_keeps(&broken, Path::new("/p")),
            GitKeeps::Unchecked(_)
        ));

        let missing = MockProcessRunner::new();
        assert!(matches!(
            git_keeps(&missing, Path::new("/p")),
            GitKeeps::Unchecked(_)
        ));
    }
}
