//! How `/compagnon-apply` paces its work: it pauses after each group of
//! tasks (`group`, the default), or runs through every task (`none`); and
//! how it ends: it archives the change once nothing is left to settle
//! (`auto`, the default), or ends on the request to archive (`explicit`).
//! The project sets both under `apply:`; the skill reads the result from
//! `compagnon status --json`.

/// The pause between groups of tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ApplyPause {
    /// The skill stops after a group's last task, so that the user can look
    /// at the result, commit it, and continue in a fresh session.
    #[default]
    Group,
    /// The skill runs through every task without pausing, as it did before
    /// the pause existed. Written `none` in the configuration.
    Never,
}

impl ApplyPause {
    pub const ALL: [Self; 2] = [Self::Group, Self::Never];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Group => "group",
            Self::Never => "none",
        }
    }

    /// The pause named `text`, or nothing when this compagnon does not know it.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|pause| pause.as_str() == text)
    }

    /// `group or none`, for messages.
    pub fn allowed() -> String {
        let names: Vec<&str> = Self::ALL.iter().map(|p| p.as_str()).collect();
        names.join(" or ")
    }
}

/// How `/compagnon-apply` ends once every task is checked and reviewed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ApplyArchive {
    /// The skill archives the change itself once nothing is left to
    /// settle.
    #[default]
    Auto,
    /// The skill ends on the request to archive, as it did before.
    Explicit,
}

impl ApplyArchive {
    pub const ALL: [Self; 2] = [Self::Auto, Self::Explicit];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Explicit => "explicit",
        }
    }

    /// The value named `text`, or nothing when this compagnon does not know it.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|archive| archive.as_str() == text)
    }

    /// `auto or explicit`, for messages.
    pub fn allowed() -> String {
        let names: Vec<&str> = Self::ALL.iter().map(|a| a.as_str()).collect();
        names.join(" or ")
    }
}

/// Where the pause, or the archive value, that applies comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseOrigin {
    Default,
    Project,
}

impl PauseOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Project => "project",
        }
    }
}

/// The project's valid pause when it sets one, otherwise `group`.
pub fn resolve(project: Option<ApplyPause>) -> (ApplyPause, PauseOrigin) {
    project
        .map(|pause| (pause, PauseOrigin::Project))
        .unwrap_or((ApplyPause::Group, PauseOrigin::Default))
}

/// The project's valid archive value when it sets one; otherwise
/// `explicit` when it set a value this compagnon cannot read — the value
/// that keeps a person's request before the archive — and `auto` when it
/// set none.
pub fn resolve_archive(
    project: Option<ApplyArchive>,
    unreadable: bool,
) -> (ApplyArchive, PauseOrigin) {
    match project {
        Some(archive) => (archive, PauseOrigin::Project),
        None if unreadable => (ApplyArchive::Explicit, PauseOrigin::Default),
        None => (ApplyArchive::Auto, PauseOrigin::Default),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_pause_is_group() {
        assert_eq!(resolve(None), (ApplyPause::Group, PauseOrigin::Default));
    }

    #[test]
    fn the_project_pause_wins() {
        assert_eq!(
            resolve(Some(ApplyPause::Never)),
            (ApplyPause::Never, PauseOrigin::Project)
        );
    }

    #[test]
    fn parse_knows_group_and_none_only() {
        assert_eq!(ApplyPause::parse("group"), Some(ApplyPause::Group));
        assert_eq!(ApplyPause::parse("none"), Some(ApplyPause::Never));
        assert_eq!(ApplyPause::parse("task"), None);
        assert_eq!(ApplyPause::allowed(), "group or none");
    }

    #[test]
    fn archive_parses_its_two_values() {
        assert_eq!(ApplyArchive::parse("auto"), Some(ApplyArchive::Auto));
        assert_eq!(
            ApplyArchive::parse("explicit"),
            Some(ApplyArchive::Explicit)
        );
        assert_eq!(ApplyArchive::parse("never"), None);
        assert_eq!(ApplyArchive::allowed(), "auto or explicit");
        assert_eq!(ApplyArchive::default(), ApplyArchive::Auto);
    }

    #[test]
    fn an_unreadable_archive_value_resolves_to_explicit() {
        assert_eq!(
            resolve_archive(None, false),
            (ApplyArchive::Auto, PauseOrigin::Default)
        );
        assert_eq!(
            resolve_archive(None, true),
            (ApplyArchive::Explicit, PauseOrigin::Default)
        );
        assert_eq!(
            resolve_archive(Some(ApplyArchive::Explicit), false),
            (ApplyArchive::Explicit, PauseOrigin::Project)
        );
    }
}
