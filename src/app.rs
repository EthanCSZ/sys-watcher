use std::collections::HashSet;

use ratatui::widgets::TableState;
use sysinfo::{Pid, Process, Users};

use crate::types::{DiskInfo, Focus};

pub struct App {
    pub focus: Focus,
    pub proc_selection: TableState,
    pub cpu_selection: TableState,
    pub open_proc: HashSet<Pid>,
    pub users: Users,
    pub disk_selection: TableState,
    pub disks: Vec<DiskInfo>,
}

impl App {
    pub fn new(users: Users) -> Self {
        Self {
            focus: Focus::Processes,
            proc_selection: TableState::default().with_selected(Some(0)),
            cpu_selection: TableState::default().with_selected(Some(0)),
            open_proc: HashSet::new(),
            users,
            disk_selection: TableState::default().with_selected(Some(0)),
            disks: Vec::new(),
        }
    }

    pub fn next_focus(&mut self) {
        self.focus = self.focus.next();
    }

    pub fn previous_focus(&mut self) {
        self.focus = self.focus.previous();
    }

    pub fn select_next(&mut self) {
        match self.focus {
            Focus::Processes => self.proc_selection.select_next(),
            Focus::Cpu => self.cpu_selection.select_next(),
            Focus::Disks => self.disk_selection.select_next(),
            Focus::Memory => {}
        }
    }

    pub fn select_previous(&mut self) {
        match self.focus {
            Focus::Processes => self.proc_selection.select_previous(),
            Focus::Cpu => self.cpu_selection.select_previous(),
            Focus::Disks => self.disk_selection.select_previous(),
            Focus::Memory => {}
        }
    }

    pub fn toggle_expand(&mut self, proc_list: &[&Process]) {
        if self.focus != Focus::Processes {
            return;
        }
        let Some(pid) = self
            .proc_selection
            .selected()
            .and_then(|i| proc_list.get(i))
            .map(|p| p.pid())
        else {
            return;
        };
        if !self.open_proc.remove(&pid) {
            self.open_proc.insert(pid);
        }
    }
}
