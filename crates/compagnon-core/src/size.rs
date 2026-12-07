//! The size of a change, so that `/compagnon-propose` can offer to split a
//! change that has grown too large: the scenarios of its delta specs and
//! the groups and tasks of its `tasks.md`, measured against the limits the
//! project sets under `propose.split_above`. Pure: the caller reads the
//! files.

use crate::parser::{DeltaSection, fence, parse_delta};

/// The default limits, chosen against Compagnon's own archived changes.
pub const DEFAULT_SCENARIOS: u32 = 60;
pub const DEFAULT_GROUPS: u32 = 10;
pub const DEFAULT_FILES: u32 = 40;

/// What a change holds once its specs and tasks are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Measure {
    pub scenarios: u32,
    pub groups: u32,
    pub tasks: u32,
}

/// The limits above which a split is offered. `files` has no measure: the
/// files are only known once the change is implemented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub scenarios: u32,
    pub groups: u32,
    pub files: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            scenarios: DEFAULT_SCENARIOS,
            groups: DEFAULT_GROUPS,
            files: DEFAULT_FILES,
        }
    }
}

/// The scenarios of a change's delta specs, given their sources. A
/// `REMOVED` or `RENAMED` section holds no scenario.
pub fn count_scenarios<'a>(delta_specs: impl IntoIterator<Item = &'a str>) -> u32 {
    let mut count = 0;
    for source in delta_specs {
        for section in parse_delta(source).value.sections {
            if let DeltaSection::Added { requirements, .. }
            | DeltaSection::Modified { requirements, .. } = section
            {
                count += requirements
                    .iter()
                    .map(|r| r.scenarios.len())
                    .sum::<usize>();
            }
        }
    }
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// What a `tasks.md` holds: its groups of tasks and its task lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TaskCount {
    pub groups: u32,
    pub tasks: u32,
}

/// The group headings (`## N. …`) and the task lines (`- [ ]`, `- [x]`) of
/// a `tasks.md`, outside fenced code; `None` counts zero, as a change whose
/// tasks are not written yet.
pub fn count_tasks(tasks_md: Option<&str>) -> TaskCount {
    let mut count = TaskCount::default();
    let Some(source) = tasks_md else {
        return count;
    };
    let in_code_lines = fence::build_fence_mask(source);
    for (line, in_code) in source.split('\n').zip(in_code_lines) {
        if in_code {
            continue;
        }
        let line = line.trim_end_matches('\r');
        if is_group_heading(line) {
            count.groups += 1;
        } else if line.starts_with("- [ ] ") || line.starts_with("- [x] ") {
            count.tasks += 1;
        }
    }
    count
}

/// `## 3. Documentation`: a level-2 heading starting with a number and a dot.
fn is_group_heading(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("## ") else {
        return false;
    };
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && rest[digits..].starts_with('.')
}

/// The measured sizes above their limit, in the order `scenarios`,
/// `groups`.
pub fn over(measure: &Measure, limits: &Limits) -> Vec<&'static str> {
    let mut over = Vec::new();
    if measure.scenarios > limits.scenarios {
        over.push("scenarios");
    }
    if measure.groups > limits.groups {
        over.push("groups");
    }
    over
}

#[cfg(test)]
mod tests {
    use super::*;

    const DELTA: &str = "## ADDED Requirements\n\n\
        ### Requirement: One\n\nIt SHALL work.\n\n\
        #### Scenario: First\n\n- **WHEN** a\n- **THEN** b\n\n\
        #### Scenario: Second\n\n- **WHEN** a\n- **THEN** b\n";

    #[test]
    fn scenarios_are_counted_across_delta_specs() {
        let modified = DELTA.replace("ADDED", "MODIFIED");
        assert_eq!(count_scenarios([DELTA, modified.as_str()]), 4);
        assert_eq!(count_scenarios([]), 0);
    }

    #[test]
    fn groups_and_tasks_are_counted_outside_code_fences() {
        let tasks = "# Tasks\n\n## 1. Parser\n\n- [ ] 1.1 Parse, verified by a test\n\
            - [x] 1.2 Check, verified by a test\n  - not a task\n\n\
            ```markdown\n## 9. Not a group\n- [ ] 9.1 Not a task\n```\n\n\
            ## 2. Command\r\n- [ ] 2.1 Run, verified by a test\r\n\n## Notes\n";
        assert_eq!(
            count_tasks(Some(tasks)),
            TaskCount {
                groups: 2,
                tasks: 3
            }
        );
    }

    #[test]
    fn a_missing_file_counts_zero() {
        assert_eq!(count_tasks(None), TaskCount::default());
        assert_eq!(count_tasks(Some("")), TaskCount::default());
    }

    #[test]
    fn over_lists_the_sizes_above_their_limit_in_order() {
        let limits = Limits::default();
        let measure = |scenarios, groups| Measure {
            scenarios,
            groups,
            tasks: 0,
        };
        assert!(over(&measure(60, 10), &limits).is_empty());
        assert_eq!(over(&measure(61, 11), &limits), ["scenarios", "groups"]);
        assert_eq!(over(&measure(12, 16), &limits), ["groups"]);
    }
}
