//! The measured size of a change: its files read through the
//! [`FileSystem`] port, counted by `compagnon_core::size`.

use std::path::Path;

use compagnon_core::size::{Measure, count_scenarios, count_tasks};

use crate::error::{EngineError, Result};
use crate::ports::FileSystem;

/// The scenarios of the delta specs under `<change_dir>/specs/` and the
/// groups and tasks of `<change_dir>/tasks.md`; zero for a file not written
/// yet.
pub fn measure(fs: &dyn FileSystem, change_dir: &Path) -> Result<Measure> {
    let read = |path: &Path| {
        fs.read_to_string(path)
            .map_err(|e| EngineError::Unreadable {
                path: path.to_path_buf(),
                reason: e.to_string(),
            })
    };
    let specs_dir = change_dir.join("specs");
    let walked = fs
        .walk_files(&specs_dir)
        .map_err(|e| EngineError::Unreadable {
            path: specs_dir.clone(),
            reason: e.to_string(),
        })?;
    let mut deltas = Vec::new();
    for relative in walked {
        if relative == "spec.md" || relative.ends_with("/spec.md") {
            deltas.push(read(&specs_dir.join(&relative))?);
        }
    }
    let tasks_path = change_dir.join("tasks.md");
    let tasks_md = if fs.exists(&tasks_path) {
        Some(read(&tasks_path)?)
    } else {
        None
    };
    let counted = count_tasks(tasks_md.as_deref());
    Ok(Measure {
        scenarios: count_scenarios(deltas.iter().map(String::as_str)),
        groups: counted.groups,
        tasks: counted.tasks,
    })
}
