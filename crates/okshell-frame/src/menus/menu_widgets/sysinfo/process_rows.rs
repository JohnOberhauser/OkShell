//! Turns processes into the rows of the process list: sorted, filtered, and optionally
//! arranged as a tree.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use wayle_sysinfo::types::ProcessData;

#[derive(Debug)]
pub(super) struct Row {
    pub process: ProcessData,
    /// Includes the processes hidden below it, if it's collapsed.
    pub cpu_percent: f32,
    /// Includes the processes hidden below it, if it's collapsed.
    pub memory_bytes: u64,
    /// How many ancestors are above it in the tree. Zero outside of tree mode.
    pub depth: usize,
    /// False for processes only shown because something below them was searched for.
    pub matches: bool,
    /// Whether the processes below it are hidden. `None` if that can't be changed.
    pub collapsed: Option<bool>,
    pub lines: Lines,
}

/// The lines that connect a row to its parent and children in the tree.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Lines {
    /// For each ancestor, starting at the root, whether it has more children further down.
    /// The last one is the parent, so this is as long as the row is deep.
    pub continues: Vec<bool>,
    /// Whether the next row is a child of this one.
    pub has_children: bool,
    /// Whether the row has an arrow, which the lines leave room for.
    pub has_arrow: bool,
}

/// A sorted list of the processes that match `search`.
pub(super) fn flat_rows(
    mut processes: Vec<ProcessData>,
    search: &str,
    compare: impl Fn(&ProcessData, &ProcessData) -> Ordering,
) -> Vec<Row> {
    let search = search.trim().to_lowercase();
    processes.retain(|process| matches(process, &search));
    processes.sort_by(compare);
    processes
        .into_iter()
        .map(|process| Row {
            cpu_percent: process.cpu_percent,
            memory_bytes: process.memory_bytes,
            process,
            depth: 0,
            matches: true,
            collapsed: None,
            lines: Lines::default(),
        })
        .collect()
}

/// Every process below its parent, with siblings sorted. Ancestors of the processes that
/// match `search` are kept, so it's visible where those belong.
///
/// With `sort_branches`, a process is placed by the first process in its whole branch
/// instead of by itself. That keeps a busy process near the top when its parents are idle.
///
/// Processes below the IDs in `collapsed` are left out, except while searching, since that
/// would hide what was searched for.
pub(super) fn tree_rows(
    mut processes: Vec<ProcessData>,
    search: &str,
    sort_branches: bool,
    collapsed: &HashSet<u32>,
    compare: impl Fn(&ProcessData, &ProcessData) -> Ordering,
) -> Vec<Row> {
    let search = search.trim().to_lowercase();
    processes.sort_by(compare);

    let by_pid: HashMap<u32, usize> = processes
        .iter()
        .enumerate()
        .map(|(index, process)| (process.pid, index))
        .collect();
    let parents: Vec<Option<usize>> = processes
        .iter()
        .map(|process| by_pid.get(&process.parent_pid?).copied())
        .collect();
    let matching: Vec<bool> = processes.iter().map(|p| matches(p, &search)).collect();

    // Processes aren't all read at the same moment, so if an ID is reused in between,
    // parents could form a loop. Both walks up the tree stop at what they already changed,
    // so they end even then.
    let mut shown = vec![false; processes.len()];
    let mut place: Vec<usize> = (0..processes.len()).collect();
    for index in 0..processes.len() {
        let mut next = matching[index].then_some(index);
        while let Some(current) = next.filter(|current| !shown[*current]) {
            shown[current] = true;
            next = parents[current];
        }
        if sort_branches {
            let mut next = parents[index];
            while let Some(current) = next.filter(|current| place[*current] > index) {
                place[current] = index;
                next = parents[current];
            }
        }
    }

    let mut by_place: Vec<usize> = (0..processes.len()).filter(|index| shown[*index]).collect();
    by_place.sort_by_key(|index| (place[*index], *index));
    let mut roots = Vec::new();
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); processes.len()];
    for index in &by_place {
        match parents[*index] {
            Some(parent) => children[parent].push(*index),
            None => roots.push(*index),
        }
    }

    let mut order: Vec<Placed> = Vec::with_capacity(by_place.len());
    let mut added = vec![false; processes.len()];
    // After the roots, this only adds processes that are in a loop.
    for root in roots.into_iter().chain(by_place) {
        let mut stack = vec![(root, 0)];
        while let Some((index, depth)) = stack.pop() {
            if added[index] {
                continue;
            }
            added[index] = true;
            let process = &processes[index];
            let mut placed = Placed {
                index,
                depth,
                cpu_percent: process.cpu_percent,
                memory_bytes: process.memory_bytes,
                collapsed: (search.is_empty() && !children[index].is_empty())
                    .then(|| collapsed.contains(&process.pid)),
            };
            if placed.collapsed == Some(true) {
                let mut hidden = children[index].clone();
                while let Some(index) = hidden.pop() {
                    if added[index] {
                        continue;
                    }
                    added[index] = true;
                    placed.cpu_percent += processes[index].cpu_percent;
                    placed.memory_bytes += processes[index].memory_bytes;
                    hidden.extend(&children[index]);
                }
            } else {
                stack.extend(
                    children[index]
                        .iter()
                        .rev()
                        .map(|child| (*child, depth + 1)),
                );
            }
            order.push(placed);
        }
    }

    let mut processes: Vec<Option<ProcessData>> = processes.into_iter().map(Some).collect();
    let mut rows: Vec<Row> = order
        .into_iter()
        .filter_map(|placed| {
            Some(Row {
                process: processes[placed.index].take()?,
                cpu_percent: placed.cpu_percent,
                memory_bytes: placed.memory_bytes,
                depth: placed.depth,
                matches: matching[placed.index],
                collapsed: placed.collapsed,
                lines: Lines::default(),
            })
        })
        .collect();
    connect(&mut rows);
    rows
}

/// Fills in the lines between rows.
fn connect(rows: &mut [Row]) {
    // Going up from the last row, whether there's a row at each depth further down that has
    // the same parent as one at that depth here would.
    let mut below: Vec<bool> = Vec::new();
    for row in rows.iter_mut().rev() {
        below.resize(below.len().max(row.depth + 1), false);
        row.lines = Lines {
            continues: below[1..=row.depth].to_vec(),
            has_children: below.get(row.depth + 1).copied().unwrap_or(false),
            has_arrow: row.collapsed.is_some(),
        };
        below.truncate(row.depth + 1);
        below[row.depth] = true;
    }
}

/// A [`Row`] that only refers to its process.
struct Placed {
    index: usize,
    depth: usize,
    cpu_percent: f32,
    memory_bytes: u64,
    collapsed: Option<bool>,
}

/// Whether the name, command, or user contains `search`, or the PID starts with it.
/// `search` has to be lowercase.
fn matches(process: &ProcessData, search: &str) -> bool {
    search.is_empty()
        || process.pid.to_string().starts_with(search)
        || [&process.name, &process.command, &process.user]
            .iter()
            .any(|text| text.to_lowercase().contains(search))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wayle_sysinfo::types::ProcessState;

    fn process(pid: u32, parent_pid: u32, name: &str, memory_bytes: u64) -> ProcessData {
        ProcessData {
            pid,
            parent_pid: Some(parent_pid),
            name: name.to_string(),
            command: format!("/usr/bin/{name} --flag"),
            user: "me".to_string(),
            state: ProcessState::Sleeping,
            start_time: 0,
            memory_bytes,
            cpu_percent: 0.0,
        }
    }

    /// 1 init ─ 2 shell ─ 4 Editor
    ///        │         └ 5 build
    ///        └ 3 daemon
    fn processes() -> Vec<ProcessData> {
        vec![
            process(5, 2, "build", 90),
            process(3, 1, "daemon", 50),
            process(1, 0, "init", 10),
            process(4, 2, "Editor", 40),
            process(2, 1, "shell", 20),
        ]
    }

    fn biggest_first(a: &ProcessData, b: &ProcessData) -> Ordering {
        b.memory_bytes.cmp(&a.memory_bytes)
    }

    fn tree(processes: Vec<ProcessData>, search: &str, branches: bool) -> Vec<(u32, usize, bool)> {
        tree_rows(processes, search, branches, &HashSet::new(), biggest_first)
            .iter()
            .map(|row| (row.process.pid, row.depth, row.matches))
            .collect()
    }

    #[test]
    fn flat_list_is_sorted_and_searched() {
        let pids = |search| -> Vec<u32> {
            flat_rows(processes(), search, biggest_first)
                .iter()
                .map(|row| row.process.pid)
                .collect()
        };
        assert_eq!(pids(""), [5, 3, 4, 2, 1]);
        assert_eq!(pids(" EDIT "), [4]);
        assert_eq!(pids("bin/shell"), [2]);
        assert_eq!(pids("3"), [3]);
        assert_eq!(pids("me"), [5, 3, 4, 2, 1]);
        assert!(pids("nothing").is_empty());
    }

    #[test]
    fn children_are_below_their_parent() {
        let rows = tree(processes(), "", false);
        let expected = [(1, 0), (3, 1), (2, 1), (5, 2), (4, 2)];
        assert_eq!(rows, expected.map(|(pid, depth)| (pid, depth, true)));
    }

    #[test]
    fn branches_can_be_placed_by_their_first_process() {
        let pids: Vec<u32> = tree(processes(), "", true).iter().map(|r| r.0).collect();
        assert_eq!(pids, [1, 2, 5, 4, 3]);
    }

    #[test]
    fn searching_the_tree_keeps_ancestors() {
        assert_eq!(
            tree(processes(), "editor", false),
            [(1, 0, false), (2, 1, false), (4, 2, true)]
        );
    }

    #[test]
    fn collapsed_branches_are_summed_up_in_one_row() {
        let rows = |search, collapsed: &[u32]| -> Vec<(u32, u64, Option<bool>)> {
            let collapsed = collapsed.iter().copied().collect();
            tree_rows(processes(), search, false, &collapsed, biggest_first)
                .iter()
                .map(|row| (row.process.pid, row.memory_bytes, row.collapsed))
                .collect()
        };
        assert_eq!(
            rows("", &[2]),
            [(1, 10, Some(false)), (3, 50, None), (2, 150, Some(true))]
        );
        assert_eq!(rows("", &[1, 2]), [(1, 210, Some(true))]);
        // A process without children can't be collapsed.
        assert_eq!(rows("", &[3]).len(), 5);
        // Searching shows everything that was found.
        assert_eq!(
            rows("editor", &[1, 2]),
            [(1, 10, None), (2, 20, None), (4, 40, None)]
        );
    }

    #[test]
    fn lines_connect_children_to_their_parent() {
        let lines = |search, collapsed: &[u32]| -> Vec<(u32, Vec<bool>, bool)> {
            let collapsed = collapsed.iter().copied().collect();
            // Places 2, which has children, before 3.
            tree_rows(processes(), search, true, &collapsed, biggest_first)
                .into_iter()
                .map(|row| (row.process.pid, row.lines.continues, row.lines.has_children))
                .collect()
        };
        assert_eq!(
            lines("", &[]),
            [
                (1, vec![], true),
                (2, vec![true], true),
                (5, vec![true, true], false),
                (4, vec![true, false], false),
                (3, vec![false], false),
            ]
        );
        assert_eq!(
            lines("", &[2]),
            [
                (1, vec![], true),
                (2, vec![true], false),
                (3, vec![false], false),
            ]
        );
        assert_eq!(
            lines("editor", &[]),
            [
                (1, vec![], true),
                (2, vec![false], true),
                (4, vec![false, false], false),
            ]
        );
    }

    #[test]
    fn collapsing_a_loop_ends() {
        let processes = vec![process(1, 2, "a", 30), process(2, 1, "b", 20)];
        let collapsed = HashSet::from([1, 2]);
        let rows = tree_rows(processes, "", false, &collapsed, biggest_first);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].memory_bytes, 50);
    }

    #[test]
    fn loops_and_missing_parents_lose_no_process() {
        let processes = vec![
            process(1, 2, "a", 30),
            process(2, 1, "b", 20),
            process(3, 3, "c", 10),
            process(4, 99, "d", 5),
        ];
        for branches in [false, true] {
            let mut pids: Vec<u32> = tree(processes.clone(), "", branches)
                .iter()
                .map(|row| row.0)
                .collect();
            pids.sort();
            assert_eq!(pids, [1, 2, 3, 4]);
        }
    }
}
