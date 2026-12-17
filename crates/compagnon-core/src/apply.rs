//! How `/compagnon-apply` paces its work: it pauses after each group of
//! tasks (`group`, the default), or runs through every task (`none`). The
//! project sets it under `apply:`; the skill reads the result from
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

/// Where the pause that applies comes from.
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
}
