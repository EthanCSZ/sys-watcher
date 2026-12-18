use std::{collections::HashSet, fs};
use sysinfo::{Disk, Disks, Pid, Process, System};

use crate::types::DiskInfo;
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

pub fn is_wsl() -> bool {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .is_ok_and(|v| v.to_lowercase().contains("microsoft"))
}

pub fn is_real_disk(disk: &Disk, wsl: bool) -> bool {
    let fs = disk.file_system();
    let mount = disk.mount_point();

    if wsl {
        let windows_drive = mount.starts_with("/mnt/") && (fs == "9p" || fs == "drvfs");
        //windows_drive || mount == Path::new("/")
        windows_drive
    } else {
        let name = disk.name().to_string_lossy();
        name.starts_with("/dev/") && !name.starts_with("/dev/loop") && fs != "squashfs"
    }
}

pub fn real_disks(disks: &Disks, wsl: bool) -> Vec<DiskInfo> {
    let mut seen = HashSet::new();
    disks
        .iter()
        .filter(|d| is_real_disk(d, wsl))
        .filter(|d| seen.insert(d.name().to_os_string()))
        .map(DiskInfo::from_disk)
        .collect()
}
