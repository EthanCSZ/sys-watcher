use std::collections::HashSet;
use sysinfo::{Pid, Process, System};

pub fn visible_proc<'a>(system: &'a System, expanded: &HashSet<Pid>) -> Vec<&'a Process> {
    let mut processes: Vec<&Process> = system
        .processes()
        .values()
        .filter(|p| p.thread_kind().is_none())
        .collect();
    processes.sort_by_key(|p| p.pid());
    let mut lines = Vec::new();
    for p in processes {
        lines.push(p);
        if expanded.contains(&p.pid()) {
            let mut threads: Vec<&Process> = p
                .tasks()
                .into_iter()
                .flatten()
                .filter_map(|tid| system.process(*tid))
                .collect();
            threads.sort_by_key(|t| t.pid());
            lines.extend(threads);
        }
    }
    lines
}
