use crate::app::App;
use crate::types::{CoreInfo, DiskInfo, DiskSummary, Focus, MemoryInfo, ProcessInfo};

use std::collections::HashSet;

use ratatui::{
    Frame,
    layout::{
        Constraint::{self, Percentage},
        Layout, Rect,
    },
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Cell, HighlightSpacing, LineGauge, Row, Table, TableState},
};
use sysinfo::{Cpu, Pid, Process, System, Users};

fn border_style(focused: bool) -> Style {
    if focused {
        Style::new().fg(Color::Red)
    } else {
        Style::new().dim()
    }
}

fn highlight_style(focused: bool) -> Style {
    if focused {
        Style::new().reversed()
    } else {
        Style::new()
    }
}

pub fn draw(frame: &mut Frame, app: &mut App, system: &System, proc_list: &[&Process]) {
    let [top_area, bottom_area, help_area] = Layout::vertical([
        Constraint::Percentage(25),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    let [cpu_box, memory, storage] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
    ])
    .areas(top_area);

    let focus = app.focus;

    draw_memory(
        MemoryInfo::from_system(system),
        frame,
        memory,
        focus == Focus::Memory,
    );
    draw_disks(
        frame,
        storage,
        &app.disks,
        &mut app.disk_selection,
        focus == Focus::Disks,
    );
    draw_cpu(
        system.cpus(),
        frame,
        cpu_box,
        &mut app.cpu_selection,
        focus == Focus::Cpu,
    );
    draw_processes(
        frame,
        bottom_area,
        proc_list,
        &mut app.proc_selection,
        &app.open_proc,
        &app.users,
        focus == Focus::Processes,
    );

    frame.render_widget(
        "TAB change area · ↑/↓ navigate · ENTER expand/collapse · q quit".dim(),
        help_area,
    );
}

fn draw_processes(
    frame: &mut Frame,
    area: Rect,
    proc_list: &[&Process],
    selection: &mut TableState,
    open_proc: &HashSet<Pid>,
    users_list: &Users,
    focused: bool,
) {
    let widths = [
        Constraint::Length(8),
        Constraint::Length(8),
        Constraint::Length(8),
        Constraint::Fill(1),
        Constraint::Length(8),
        Constraint::Length(12),
        Constraint::Length(10),
    ];

    let header = Row::new([
        "PID", "Username", "Uid", "Name", "CPU %", "Memory", "Status",
    ])
    .bold()
    .bottom_margin(1);

    let rows = proc_list.iter().map(|p| {
        let has_threads = p.tasks().is_some_and(|tasks| !tasks.is_empty());
        let marker = if p.thread_kind().is_some() {
            "  └ "
        } else if !has_threads {
            "  "
        } else if open_proc.contains(&p.pid()) {
            "▼ "
        } else {
            "▶ "
        };
        ProcessInfo::from_process(p, users_list).into_row(marker)
    });
    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::bordered()
                .title(format!(" Processes ({}) ", proc_list.len()))
                .border_style(border_style(focused)),
        )
        .row_highlight_style(highlight_style(focused))
        .highlight_symbol(if focused { "> " } else { "  " })
        .highlight_spacing(HighlightSpacing::Always);

    frame.render_stateful_widget(table, area, selection);
}

pub fn draw_cpu(
    cpus: &[Cpu],
    frame: &mut Frame,
    area: Rect,
    selection: &mut TableState,
    focused: bool,
) {
    let nb_core = cpus.len();
    let mut rows = Vec::new();

    for i in (0..nb_core).step_by(2) {
        let mut cells = CoreInfo::from_cpu(&cpus[i], i + 1).into_cell().to_vec();

        if let Some(cpu) = cpus.get(i + 1) {
            cells.extend(CoreInfo::from_cpu(cpu, i + 2).into_cell());
        }

        rows.push(Row::new(cells));
    }

    let widths = [Constraint::Fill(1); 6];
    let cpu_table = Table::new(rows, widths)
        .block(
            Block::bordered()
                .title(format!(" Cpu ({}) ", nb_core))
                .border_style(border_style(focused)),
        )
        .row_highlight_style(highlight_style(focused));
    frame.render_stateful_widget(cpu_table, area, selection);
}

pub fn draw_memory(mem_info: MemoryInfo, frame: &mut Frame, area: Rect, focused: bool) {
    let block = Block::bordered()
        .title(" Memory ")
        .border_style(border_style(focused));
    let inner = block.inner(area);

    frame.render_widget(block, area);
    let [table_area, gauge_area] =
        Layout::vertical([Constraint::Percentage(30), Constraint::Percentage(70)]).areas(inner);
    let [ram_table_area, swap_table_area] = Layout::horizontal([Percentage(50), Percentage(50)])
        .spacing(2)
        .areas(table_area);
    let [ram_gauge_area, swap_gauge_area] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .spacing(2)
            .areas(gauge_area);
    let swap_rows = vec![
        Row::new([
            "Total Swap".to_string(),
            format!("{:.2} GB", mem_info.total_swap as f64 / 1e9),
        ]),
        Row::new([
            "Used Swap".to_string(),
            format!("{:.2} GB", mem_info.used_swap as f64 / 1e9),
        ]),
        Row::new([
            "Free Swap".to_string(),
            format!("{:.2} GB", mem_info.free_swap as f64 / 1e9),
        ]),
    ];
    let ram_rows = vec![
        Row::new([
            "Total RAM".to_string(),
            format!("{:.2} GB", mem_info.total_memory as f64 / 1e9),
        ]),
        Row::new([
            "Used RAM".to_string(),
            format!("{:.2} GB", mem_info.used_memory as f64 / 1e9),
        ]),
        Row::new([
            "Free RAM".to_string(),
            format!("{:.2} GB", mem_info.free_memory as f64 / 1e9),
        ]),
    ];
    let widths = [Constraint::Percentage(73), Constraint::Percentage(27)];
    let ram_percent = mem_info.ram_percent();
    let swap_percent = mem_info.swap_percent();

    let ram_gauge = LineGauge::default()
        .ratio(ram_percent / 100.0)
        .label(format!("{:.2}%", ram_percent))
        .filled_style(Style::default().fg(Color::White))
        .unfilled_style(Style::default().fg(Color::DarkGray));
    let swap_gauge = LineGauge::default()
        .ratio(swap_percent / 100.0)
        .label(format!("{:.2}%", swap_percent))
        .filled_style(Style::default().fg(Color::White))
        .unfilled_style(Style::default().fg(Color::DarkGray));

    frame.render_widget(Table::new(ram_rows, widths), ram_table_area);
    frame.render_widget(Table::new(swap_rows, widths), swap_table_area);
    frame.render_widget(ram_gauge, ram_gauge_area);
    frame.render_widget(swap_gauge, swap_gauge_area);
}

fn draw_disks(
    frame: &mut Frame,
    area: Rect,
    disks: &[DiskInfo],
    selection: &mut TableState,
    focused: bool,
) {
    let block = Block::bordered()
        .title(format!(" Disks ({}) ", disks.len()))
        .border_style(border_style(focused));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [summary_area, gauge_area, table_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(2),
        Constraint::Min(0),
    ])
    .areas(inner);

    let summary = DiskSummary::from_disks(disks);
    frame.render_widget(
        format!(
            "Total {:.1} / {:.1} GB",
            summary.used as f64 / 1e9,
            summary.total as f64 / 1e9
        ),
        summary_area,
    );
    let gauge = LineGauge::default()
        .ratio((summary.percent() / 100.0).clamp(0.0, 1.0))
        .label(format!("{:.1}%", summary.percent()))
        .filled_style(Style::default().fg(Color::White))
        .unfilled_style(Style::default().fg(Color::DarkGray));
    frame.render_widget(gauge, gauge_area);

    let right = |text: String| Cell::from(Line::from(text).right_aligned());

    let rows = disks.iter().map(|d| {
        Row::new([
            Cell::from(d.mount.to_owned()),
            right(format!("{:.1}", d.used as f64 / 1e9)),
            Cell::from("/"),
            right(format!("{:.1} GB", d.total as f64 / 1e9)),
            right(format!("{:.1} %", d.percent())),
        ])
    });
    let widths = [
        Constraint::Fill(1),   // Mount : prend la place restante
        Constraint::Length(6), // Used          "1234.5"
        Constraint::Length(1), // /
        Constraint::Length(9), // Total         "1234.5 GB"
        Constraint::Length(7), // Usage         "100.0 %"
    ];
    let header = Row::new([
        Cell::from("Mount"),
        right("Used".into()),
        Cell::from(""),
        right("Total".into()),
        right("Usage".into()),
    ])
    .bold();

    let table = Table::new(rows, widths)
        .header(header)
        .column_spacing(1)
        .row_highlight_style(highlight_style(focused))
        .highlight_symbol(if focused { "> " } else { "  " })
        .highlight_spacing(HighlightSpacing::Always);
    frame.render_stateful_widget(table, table_area, selection);
}
