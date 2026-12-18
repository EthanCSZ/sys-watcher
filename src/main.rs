mod app;
mod types;
mod ui;
mod utils;

use anyhow::Result;
use app::App;
use ratatui::crossterm::event::{self, KeyCode};
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};
use sysinfo::{Disk, Disks, System};
use utils::{is_real_disk, is_wsl, visible_proc};

fn main() -> Result<(), anyhow::Error> {
    let mut system = System::new()?;
    system.refresh_all();
    let tick = Duration::from_millis(500);
    let mut last_refresh = Instant::now();
    let mut app = App::new(sysinfo::Users::new_with_refreshed_list()?);

    let wsl = is_wsl();
    let disks = Disks::new_with_refreshed_list()?;
    let mut seen = HashSet::new();
    let real_disks: Vec<&Disk> = disks
        .iter()
        .filter(|d| is_real_disk(d, wsl))
        .filter(|d| seen.insert(d.name().to_os_string()))
        .collect();

    println!("{:?}", real_disks);

    ratatui::run(|terminal| -> std::io::Result<()> {
        loop {
            if last_refresh.elapsed() >= tick {
                system.refresh_all();
                last_refresh = Instant::now();
            }

            let proc_list = visible_proc(&system, &app.open_proc);

            terminal.draw(|frame| ui::draw(frame, &mut app, &system, &proc_list))?;

            let timeout = tick.saturating_sub(last_refresh.elapsed());
            if event::poll(timeout)?
                && let Some(key) = event::read()?.as_key_press_event()
            {
                match key.code {
                    KeyCode::Char('q') => break Ok(()),
                    KeyCode::Tab => app.next_focus(),
                    KeyCode::BackTab => app.previous_focus(),
                    KeyCode::Up => app.select_previous(),
                    KeyCode::Down => app.select_next(),
                    KeyCode::Enter => app.toggle_expand(&proc_list),
                    _ => {}
                }
            }
        }
    })?;

    Ok(())
}
