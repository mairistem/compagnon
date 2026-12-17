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

/// Asks git, from `root`, whether it ignores the planning root.
///
/// Git is asked about a file inside the folder, `.compagnon/config.yaml`,
/// not the folder: with `--no-index`, a file is matched both by patterns
/// naming the folder (`.compagnon/`) and by broad ones (`.*`), and `-v`
/// names the pattern that decided.
pub fn git_keeps(runner: &dyn ProcessRunner, root: &Path) -> GitKeeps {
    match runner.run("git", &["rev-parse", "--is-inside-work-tree"], Some(root)) {
        Ok(out) if out.exit_code == 0 && out.stdout_str().trim() == "true" => {}
        Ok(out)
            if out.stdout_str().trim() == "false"
                || out.stderr_str().contains("not a git repository") =>
        {
            return GitKeeps::NotARepository;
        }
        Ok(out) => {
            return GitKeeps::Unchecked(format!(
                "git rev-parse failed ({}): {}",
                out.exit_code,
                out.stderr_str().trim()
            ));
        }
        Err(err) => return GitKeeps::Unchecked(format!("git could not run: {err}")),
    }
    let target = format!("{PLANNING_DIR}/{CONFIG_FILE}");
    match runner.run(
        "git",
        &["check-ignore", "-v", "--no-index", &target],
        Some(root),
    ) {
        // With `-v`, git also reports a path whose deciding pattern is a
        // negation (`!…`), and exits 0: that path is kept.
        Ok(out) if out.exit_code == 0 => match deciding_pattern(&out.stdout_str()) {
            Some((pattern, _)) if pattern.starts_with('!') => GitKeeps::Kept,
            Some((pattern, location)) => GitKeeps::Ignored(format!("`{pattern}` in {location}")),
            None => GitKeeps::Ignored(out.stdout_str().trim().to_string()),
        },
        Ok(out) if out.exit_code == 1 => GitKeeps::Kept,
        Ok(out) => GitKeeps::Unchecked(format!(
            "git check-ignore failed ({}): {}",
            out.exit_code,
            out.stderr_str().trim()
        )),
        Err(err) => GitKeeps::Unchecked(format!("git could not run: {err}")),
    }
}

/// The pattern and its `<file>:<line>` from git's verbose answer,
/// `"<file>:<line>:<pattern>\t<path>"`.
fn deciding_pattern(verbose: &str) -> Option<(String, String)> {
    let source = verbose.lines().next()?.split('\t').next()?;
    let (location, pattern) = source.rsplit_once(':')?;
    (!pattern.is_empty()).then(|| (pattern.to_string(), location.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::{MockProcessRunner, ProcessOutput};

    fn answer(code: i32, stdout: &str) -> ProcessOutput {
        ProcessOutput {
            stdout: stdout.as_bytes().to_vec(),
            stderr: Vec::new(),
            exit_code: code,
        }
    }

    fn failure(code: i32, stderr: &str) -> ProcessOutput {
        ProcessOutput {
            stdout: Vec::new(),
            stderr: stderr.as_bytes().to_vec(),
            exit_code: code,
        }
    }

    fn repo() -> MockProcessRunner {
        MockProcessRunner::new().with_response("git", &["rev-parse"], answer(0, "true\n"))
    }

    fn keeps(runner: &MockProcessRunner) -> GitKeeps {
        git_keeps(runner, Path::new("/p"))
    }

    #[test]
    fn a_dot_pattern_ignores_the_planning_root() {
        let runner = repo().with_response(
            "git",
            &["check-ignore"],
            answer(0, ".gitignore:1:.*\t.compagnon/config.yaml\n"),
        );
        assert_eq!(
            keeps(&runner),
            GitKeeps::Ignored("`.*` in .gitignore:1".into())
        );
    }

    #[test]
    fn a_negation_deciding_for_the_file_keeps_it() {
        // `git check-ignore -v` exits 0 on `!.compagnon/**`, as git 2.43 does.
        let runner = repo().with_response(
            "git",
            &["check-ignore"],
            answer(0, ".gitignore:3:!.compagnon/**\t.compagnon/config.yaml\n"),
        );
        assert_eq!(keeps(&runner), GitKeeps::Kept);
    }

    #[test]
    fn a_root_git_does_not_ignore_is_kept() {
        let runner = repo().with_response("git", &["check-ignore"], answer(1, ""));
        assert_eq!(keeps(&runner), GitKeeps::Kept);
    }

    #[test]
    fn outside_a_repository_nothing_is_asked() {
        let runner = MockProcessRunner::new().with_response(
            "git",
            &["rev-parse"],
            failure(
                128,
                "fatal: not a git repository (or any of the parent directories): .git",
            ),
        );
        assert_eq!(keeps(&runner), GitKeeps::NotARepository);
    }

    #[test]
    fn a_repository_git_refuses_is_unchecked() {
        let runner = MockProcessRunner::new().with_response(
            "git",
            &["rev-parse"],
            failure(
                128,
                "fatal: detected dubious ownership in repository at '/p'",
            ),
        );
        assert!(matches!(keeps(&runner), GitKeeps::Unchecked(_)));
    }

    #[test]
    fn a_failing_check_ignore_is_unchecked() {
        let runner =
            repo().with_response("git", &["check-ignore"], failure(128, "fatal: bad index"));
        assert!(matches!(keeps(&runner), GitKeeps::Unchecked(_)));
    }

    #[test]
    fn a_missing_git_is_unchecked() {
        assert!(matches!(
            keeps(&MockProcessRunner::new()),
            GitKeeps::Unchecked(_)
        ));
    }
}
