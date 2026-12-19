use ratatui::widgets::Row;
use sysinfo::{Cpu, Disk, Process, System};

pub struct ProcessInfo {
    pub pid: u32,
    pub user: String,
    pub uid: String,
    pub name: String,
    pub cpu_usage: f32,
    pub memory_usage: u64,
    pub status: String,
}

impl ProcessInfo {
    pub fn from_process(p: &Process, users: &sysinfo::Users) -> Self {
        Self {
            pid: p.pid().as_u32(),
            user: p
                .user_id()
                .and_then(|id| users.get_user_by_id(id))
                .map(|user| user.name().to_string())
                .unwrap_or_else(|| "Unknow".to_string()),
            uid: match p.user_id() {
                Some(id) => id.to_string(),
                None => String::from("Unknow"),
            },
            name: match p.exe() {
                Some(s) => s.to_string_lossy().to_string(),
                None => String::from("Unknow"),
            },
            cpu_usage: p.cpu_usage(),
            memory_usage: p.memory(),
            status: format!("{:?}", p.status()),
        }
    }

    pub fn into_row(self, marker: &str) -> Row<'static> {
        Row::new([
            self.pid.to_string(),
            self.user,
            self.uid.to_string(),
            format!("{marker}{}", self.name),
            format!("{:.2}", self.cpu_usage),
            format!("{:.1} MB", self.memory_usage as f32 / 1_000_000.0),
            self.status,
        ])
    }
}

pub struct CoreInfo {
    pub nb_cpu: usize,
    pub frequency: u64,
    pub usage: f32,
}

impl CoreInfo {
    pub fn from_cpu(cpu: &Cpu, nb: usize) -> Self {
        Self {
            nb_cpu: nb,
            frequency: cpu.frequency(),
            usage: cpu.usage(),
        }
    }

    pub fn into_cell(self) -> [String; 3] {
        [
            self.nb_cpu.to_string(),
            format!("{} MHz", self.frequency),
            format!("{:.2} %", self.usage),
        ]
    }
}

pub struct MemoryInfo {
    pub total_memory: u64,
    pub used_memory: u64,
    pub free_memory: u64,
    pub total_swap: u64,
    pub used_swap: u64,
    pub free_swap: u64,
}

fn percent(used: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        used as f64 / total as f64 * 100.0
    }
}

impl MemoryInfo {
    pub fn ram_percent(&self) -> f64 {
        percent(self.used_memory, self.total_memory)
    }

    pub fn swap_percent(&self) -> f64 {
        percent(self.used_swap, self.total_swap)
    }

    pub fn from_system(system: &System) -> Self {
        Self {
            total_memory: system.total_memory(),
            used_memory: system.used_memory(),
            free_memory: system.free_memory(),
            total_swap: system.total_swap(),
            used_swap: system.used_swap(),
            free_swap: system.free_swap(),
        }
    }
}

pub struct DiskInfo {
    pub mount: String,
    pub name: String,
    pub total: u64,
    pub used: u64,
}

impl DiskInfo {
    pub fn from_disk(disk: &Disk) -> Self {
        Self {
            mount: disk.mount_point().to_string_lossy().into_owned(),
            name: disk.name().to_string_lossy().to_string(),
            total: disk.total_space(),
            used: disk.total_space().saturating_sub(disk.available_space()),
        }
    }

    pub fn percent(&self) -> f64 {
        percent(self.used, self.total)
    }
}

pub struct DiskSummary {
    pub total: u64,
    pub used: u64,
}

impl DiskSummary {
    pub fn from_disks(disks: &[DiskInfo]) -> Self {
        Self {
            total: disks.iter().map(|d| d.total).sum(),
            used: disks.iter().map(|d| d.used).sum(),
        }
    }

    pub fn percent(&self) -> f64 {
        percent(self.used, self.total)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Cpu,
    Memory,
    Disks,
    Processes,
}

impl Focus {
    pub fn next(self) -> Self {
        match self {
            Focus::Cpu => Focus::Memory,
            Focus::Memory => Focus::Disks,
            Focus::Disks => Focus::Processes,
            Focus::Processes => Focus::Cpu,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            Focus::Cpu => Focus::Processes,
            Focus::Memory => Focus::Cpu,
            Focus::Disks => Focus::Memory,
            Focus::Processes => Focus::Disks,
        }
    }
}
