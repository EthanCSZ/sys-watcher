mod app;
mod types;
mod ui;
mod utils;

use anyhow::Result;
use app::App;
use ratatui::crossterm::event::{self, KeyCode};
use std::time::{Duration, Instant};
use sysinfo::{Disks, System};
use utils::{is_wsl, real_disks, visible_proc};

fn main() -> Result<(), anyhow::Error> {
    let mut system = System::new()?;
    let mut app = App::new(sysinfo::Users::new_with_refreshed_list()?);

    let wsl = is_wsl();
    let mut disks = Disks::new_with_refreshed_list()?;
    app.disks = real_disks(&disks, wsl);

    let tick = Duration::from_millis(500);
    system.refresh_all();
    let mut last_refresh = Instant::now();

    ratatui::run(|terminal| -> std::io::Result<()> {
        loop {
            // les données se rafraîchissent toutes les 500 ms, quoi qu'il arrive
            if last_refresh.elapsed() >= tick {
                system.refresh_all();
                disks.refresh(true);
                app.disks = real_disks(&disks, wsl);
                last_refresh = Instant::now();
            }
            let proc_list = visible_proc(&system, &app.open_proc);

            terminal.draw(|frame| ui::draw(frame, &mut app, &system, &proc_list))?;

            // on attend une touche, mais seulement jusqu'au prochain rafraîchissement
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
