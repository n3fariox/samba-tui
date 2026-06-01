use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Row, Table};

use crate::app::{App, AppView};

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    render_global_table(f, app, area);
}

fn render_global_table(f: &mut Frame, app: &App, area: Rect) {
    let header = Row::new(vec!["Parameter", "Value"]).style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    );

    let rows: Vec<Row> = app
        .global_params
        .iter()
        .enumerate()
        .map(|(i, (key, value))| {
            let style = if i == app.selected_global_idx {
                Style::default()
                    .fg(Color::White)
                    .bg(Color::Blue)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let prefix = if i == app.selected_global_idx {
                "▸ "
            } else {
                "  "
            };

            Row::new(vec![format!("{}{}", prefix, key), value.clone()]).style(style)
        })
        .collect();

    let table = Table::new(rows, [Constraint::Length(30), Constraint::Min(30)])
        .header(header)
        .block(
            Block::default()
                .title(" Global Settings ")
                .borders(Borders::ALL)
                .style(Style::default().fg(Color::Cyan)),
        )
        .row_highlight_style(
            Style::default()
                .fg(Color::White)
                .bg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        );

    f.render_widget(table, area);
}

pub fn render_edit(f: &mut Frame, app: &App, area: Rect) {
    let (key, value) = match &app.view {
        AppView::GlobalEdit { key, value } => (key.clone(), value.clone()),
        _ => return,
    };

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(Span::raw("")));
    lines.push(Line::from(vec![
        Span::styled("Parameter: ", Style::default().fg(Color::Cyan)),
        Span::styled(&key, Style::default().fg(Color::White)),
    ]));
    lines.push(Line::from(Span::raw("")));
    lines.push(Line::from(vec![
        Span::styled("Value:       ", Style::default().fg(Color::Cyan)),
        Span::styled(
            format!("{}▌", value),
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
    ]));
    lines.push(Line::from(Span::raw("")));
    lines.push(Line::from(vec![
        Span::styled("Enter", Style::default().fg(Color::Green)),
        Span::raw(":save  "),
        Span::styled("Esc", Style::default().fg(Color::Red)),
        Span::raw(":cancel  "),
        Span::styled("(empty to delete)", Style::default().fg(Color::DarkGray)),
    ]));
    lines.push(Line::from(Span::raw("")));

    let form = Paragraph::new(lines).block(
        Block::default()
            .title(" Edit Global Param ")
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Yellow)),
    );

    let width = 55;
    let height = 9;
    let form_area = centered_rect(width, height, area);
    f.render_widget(form, form_area);
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let popup_layout = ratatui::layout::Layout::vertical([
        ratatui::layout::Constraint::Length((area.height.saturating_sub(height)) / 2),
        ratatui::layout::Constraint::Length(height),
        ratatui::layout::Constraint::Min(0),
    ])
    .split(area);

    ratatui::layout::Layout::horizontal([
        ratatui::layout::Constraint::Length((area.width.saturating_sub(width)) / 2),
        ratatui::layout::Constraint::Length(width),
        ratatui::layout::Constraint::Min(0),
    ])
    .split(popup_layout[1])[1]
}
