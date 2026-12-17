use std::path::{Path, PathBuf};

use compagnon_core::Plan;
use compagnon_engine::FileSystem;

use crate::workflows::Workflow;

/// An agent tool able to host compagnon's workflows.
///
/// A single implementation exists — Claude Code — deliberately: this trait
/// is not there for hypothetical generality, but so that adding Cursor or an
/// `.agents/` target remains one more file, without touching the rest. It is
/// the only place in the project that knows anything about a tool.
///
/// `dyn`-compatible: the ports arrive as dynamic references so that the CLI
/// can hold a list of heterogeneous targets.
pub trait AgentTarget {
    fn id(&self) -> &'static str;

    fn label(&self) -> &'static str;

    /// True if this tool is visibly used in this project.
    ///
    /// Used to prefill the `compagnon init` selection, never to decide alone: a
    /// project may want skills for a tool it has not configured yet.
    fn detect(&self, fs: &dyn FileSystem, project_root: &Path) -> bool;

    /// Plans the writing of the skills — the command files — and the
    /// retirement of the former skill folders, without writing anything.
    fn plan_skills(
        &self,
        fs: &dyn FileSystem,
        project_root: &Path,
        workflows: &[&Workflow],
        version: &str,
        force: bool,
    ) -> SkillsPlan;
}

/// The result of planning skills. Since 0.8 a "skill" written here is the
/// command file `.claude/commands/compagnon/<workflow>.md`; "former skill"
/// names the `.claude/skills/compagnon-<workflow>/` folders it replaces.
#[derive(Debug, Default)]
pub struct SkillsPlan {
    pub plan: Plan,
    /// The files left in place because they were edited by hand.
    ///
    /// Distinguishing this case from a plain "nothing to do" is what makes it
    /// possible to tell the user why their skill did not change, and how to
    /// force it.
    pub preserved: Vec<PathBuf>,
    /// The former skill folders this plan removes (`.claude/skills/compagnon-<workflow>/`):
    /// Compagnon's own rendering, replaced by a command file. What the
    /// execution actually removed is what the user is told.
    pub retired: Vec<PathBuf>,
    /// The former skill folders this plan leaves in place, for the user to
    /// deal with: edited by hand, holding another file, or of a workflow
    /// that is not configured.
    pub former_kept: Vec<FormerKept>,
}

/// A former skill folder left in place by [`SkillsPlan`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormerKept {
    pub dir: PathBuf,
    /// Whether its workflow is configured: `--force` can retire the folder
    /// of a configured workflow (but never a file it did not write), and
    /// never touches the folder of a workflow that is not.
    pub configured: bool,
}
