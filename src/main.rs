mod types;
mod ui;
mod utils;
use std::{collections::HashSet, time::Duration};

use anyhow::Result;
use ratatui::{
    crossterm::event::{self, KeyCode},
    widgets::TableState,
};
use sysinfo::System;
use types::MemoryInfo;
use utils::visible_proc;

fn main() -> Result<(), anyhow::Error> {
    let mut selection = TableState::default().with_selected(Some(0));
    let mut system = System::new()?;
    let users_list = sysinfo::Users::new_with_refreshed_list()?;

    let mut open_proc = HashSet::new();
    ratatui::run(|terminal| -> std::io::Result<()> {
        loop {
            system.refresh_all();
            let proc_list = visible_proc(&system, &open_proc);
            let cpus = system.cpus();
            let mem_info = MemoryInfo {
                total_memory: system.total_memory(),
                used_memory: system.used_memory(),
                free_memory: system.free_memory(),
                total_swap: system.total_swap(),
                used_swap: system.used_swap(),
                free_swap: system.free_swap(),
            };

            terminal.draw(|frame| {
                ui::draw(
                    frame,
                    &proc_list,
                    &mut selection,
                    &open_proc,
                    &users_list,
                    cpus,
                    mem_info,
                )
            })?;
            if event::poll(Duration::from_millis(500))?
                && let Some(key) = event::read()?.as_key_press_event()
            {
                match key.code {
                    KeyCode::Char('q') => break Ok(()),
                    KeyCode::Up => selection.select_previous(),
                    KeyCode::Down => selection.select_next(),
                    KeyCode::Enter => {
                        if let Some(p) = selection.selected().and_then(|i| proc_list.get(i))
                            && !open_proc.remove(&p.pid())
                        {
                            open_proc.insert(p.pid());
                        }
                    }
                    _ => {}
                }
            }
        }
    })?;

    Ok(())
}
