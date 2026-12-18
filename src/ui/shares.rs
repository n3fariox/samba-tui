use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Row, Table};

use crate::app::{App, AppView, FormFieldType, ShareFormMode};

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let has_detail = matches!(app.view, AppView::ShareDetail);

    let chunks = if has_detail {
        Layout::vertical([Constraint::Percentage(40), Constraint::Percentage(60)]).split(area)
    } else {
        Layout::vertical([Constraint::Percentage(100)]).split(area)
    };

    render_share_table(f, app, chunks[0]);

    if has_detail {
        render_share_detail(f, app, chunks[1]);
    }
}

fn render_share_table(f: &mut Frame, app: &App, area: Rect) {
    let header = Row::new(vec!["Name", "Path", "R/O", "Browse", "Guests", "Users"]).style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    );

    let rows: Vec<Row> = app
        .shares
        .iter()
        .enumerate()
        .map(|(i, share)| {
            let style = if i == app.selected_share_idx {
                Style::default()
                    .fg(Color::White)
                    .bg(Color::Blue)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let ro = share
                .params
                .get("read only")
                .map(|v| if v == "yes" { "yes" } else { "no" })
                .unwrap_or("no");
            let browse = share
                .params
                .get("browseable")
                .map(|v| if v == "yes" { "yes" } else { "no" })
                .unwrap_or("yes");
            let guest = share
                .params
                .get("guest ok")
                .map(|v| if v == "yes" { "yes" } else { "no" })
                .unwrap_or("no");
            let users = share
                .params
                .get("valid users")
                .map(|v| v.as_str())
                .unwrap_or("all");

            let prefix = if i == app.selected_share_idx {
                "▸ "
            } else {
                "  "
            };

            Row::new(vec![
                format!("{}{}", prefix, share.name),
                share.path.clone(),
                ro.to_string(),
                browse.to_string(),
                guest.to_string(),
                users.to_string(),
            ])
            .style(style)
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(20),
            Constraint::Min(20),
            Constraint::Length(6),
            Constraint::Length(8),
            Constraint::Length(8),
            Constraint::Min(15),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .title(" Shares ")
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

fn render_share_detail(f: &mut Frame, app: &App, area: Rect) {
    let share_name = if let Some(share) = app.shares.get(app.selected_share_idx) {
        share.name.clone()
    } else {
        return;
    };

    let lines: Vec<Line> = app
        .share_detail_params
        .iter()
        .map(|(key, value)| {
            Line::from(vec![
                Span::styled(format!("  {:<20}", key), Style::default().fg(Color::Cyan)),
                Span::styled(value, Style::default().fg(Color::White)),
            ])
        })
        .collect();

    let detail = Paragraph::new(lines).block(
        Block::default()
            .title(format!(" {} (detail) ", share_name))
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Yellow)),
    );

    f.render_widget(detail, area);
}

pub fn render_form(f: &mut Frame, app: &App, area: Rect) {
    let is_create = matches!(
        &app.view,
        AppView::ShareForm {
            mode: ShareFormMode::Create
        }
    );
    let form_title = if is_create {
        " New Share "
    } else {
        " Edit Share "
    };

    let field_count = app.form_fields.len();
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(Span::raw("")));

    for (i, (key, value, ftype)) in app.form_fields.iter().enumerate() {
        let is_selected = i == app.form_selected_row;
        let cursor = if is_selected { "▸" } else { " " };

        match ftype {
            FormFieldType::Submit => {
                let btn_style = if is_selected {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Green)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Green).bg(Color::Reset)
                };
                lines.push(Line::from(Span::styled(
                    "   [ Submit ]".to_string(),
                    btn_style,
                )));
            }
            FormFieldType::Toggle => {
                let toggle = if value == "yes" { "✔" } else { "✘" };
                let key_style = if is_selected {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Cyan)
                };
                lines.push(Line::from(vec![Span::styled(
                    format!("   {}  {:<15} [{}]  (Enter to toggle)", cursor, key, toggle),
                    key_style,
                )]));
            }
            FormFieldType::ReadOnly => {
                let key_style = Style::default().fg(Color::DarkGray);
                lines.push(Line::from(vec![Span::styled(
                    format!("      {:<15} {}", key, value),
                    key_style,
                )]));
            }
            FormFieldType::Text => {
                let key_style = if is_selected {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Cyan)
                };
                let value_style = if is_selected {
                    Style::default().fg(Color::White)
                } else {
                    Style::default().fg(Color::Gray)
                };
                if is_selected {
                    let cursor_pos = app.form_cursor_positions.get(i).copied().unwrap_or(0);
                    let chars: Vec<char> = value.chars().collect();
                    let before: String = chars[..cursor_pos.min(chars.len())].iter().collect();
                    let after: String = chars[cursor_pos.min(chars.len())..].iter().collect();
                    let display_value = format!("{}█{}", before, after);
                    lines.push(Line::from(vec![
                        Span::styled(format!("   {}  {:<15} ", cursor, key), key_style),
                        Span::styled(display_value, value_style),
                    ]));
                } else {
                    lines.push(Line::from(vec![Span::styled(
                        format!("      {:<15} {}", key, value),
                        key_style,
                    )]));
                }
            }
            FormFieldType::Password => {}
        }
    }

    lines.push(Line::from(Span::raw("")));

    let form = Paragraph::new(lines).block(
        Block::default()
            .title(form_title)
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Yellow)),
    );

    let width = 58;
    let height = (field_count + 4) as u16;
    let form_area = centered_rect(width, height, area);
    f.render_widget(form, form_area);
}

pub fn render_users_picker(f: &mut Frame, app: &App, area: Rect) {
    let share_name = match &app.view {
        AppView::ShareUsers { share_name } => share_name,
        _ => return,
    };

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(Span::raw("")));

    if app.share_user_choices.is_empty() {
        lines.push(Line::from(Span::styled(
            "   No Samba users yet (add them on the Users tab)",
            Style::default().fg(Color::DarkGray),
        )));
    }

    for (i, (name, checked)) in app.share_user_choices.iter().enumerate() {
        let is_selected = i == app.share_user_selected_row;
        let cursor = if is_selected { "▸" } else { " " };
        let mark = if *checked { "✔" } else { " " };
        let style = if is_selected {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Cyan)
        };
        lines.push(Line::from(Span::styled(
            format!("   {}  [{}] {}", cursor, mark, name),
            style,
        )));
    }

    let none_checked = !app.share_user_choices.iter().any(|(_, c)| *c);
    lines.push(Line::from(Span::raw("")));
    lines.push(Line::from(Span::styled(
        if none_checked {
            "   No users selected: everyone can connect"
        } else {
            "   Only checked users can connect"
        },
        Style::default().fg(Color::DarkGray),
    )));

    let submit_selected = app.share_user_selected_row == app.share_user_choices.len();
    let btn_style = if submit_selected {
        Style::default()
            .fg(Color::Black)
            .bg(Color::Green)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Green)
    };
    lines.push(Line::from(Span::styled("   [ Submit ]", btn_style)));
    lines.push(Line::from(Span::raw("")));

    let width = 50;
    let height = lines.len() as u16 + 2;
    let picker = Paragraph::new(lines).block(
        Block::default()
            .title(format!(" Users: {} ", share_name))
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Yellow)),
    );

    let picker_area = centered_rect(width, height, area);
    f.render_widget(Clear, picker_area);
    f.render_widget(picker, picker_area);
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
