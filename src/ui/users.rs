use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Row, Table};

use crate::app::{App, AppView, FormFieldType, UserFormMode};

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    render_user_table(f, app, area);
}

fn render_user_table(f: &mut Frame, app: &App, area: Rect) {
    let header = Row::new(vec!["Username", "UID", "Home Directory", "Shell", "Full Name"])
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD));

    let rows: Vec<Row> = app
        .users
        .iter()
        .enumerate()
        .map(|(i, user)| {
            let style = if i == app.selected_user_idx {
                Style::default()
                    .fg(Color::White)
                    .bg(Color::Blue)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let prefix = if i == app.selected_user_idx { "▸ " } else { "  " };

            Row::new(vec![
                format!("{}{}", prefix, user.username),
                user.uid.clone(),
                user.homedir.clone(),
                user.shell.clone(),
                user.full_name.clone(),
            ])
            .style(style)
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(18),
            Constraint::Length(8),
            Constraint::Min(25),
            Constraint::Min(20),
            Constraint::Min(15),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .title(" Samba Users ")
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

pub fn render_form(f: &mut Frame, app: &App, area: Rect) {
    let form_width: u16 = 48;
    let form_title = match &app.view {
        AppView::UserForm { mode: UserFormMode::Add } => " Add User ",
        AppView::UserForm { mode: UserFormMode::SetPassword { username } } => {
            &format!(" Set Password: {} ", username)[..]
        }
        _ => return,
    };

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(Span::raw("")));

    for (i, (key, value, ftype)) in app.form_fields.iter().enumerate() {
        let is_selected = i == app.form_selected_row;

        match ftype {
            FormFieldType::Submit => {
                let btn_style = if is_selected {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Green)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Green)
                };
                let btn_width = 12;
                let padding = ((form_width as usize - 4) / 2).saturating_sub(btn_width / 2);
                let space = " ".repeat(padding);
                lines.push(Line::from(Span::styled(
                    format!("   {}[ Submit ]", space),
                    btn_style,
                )));
            }
            FormFieldType::ReadOnly => {
                let key_style = Style::default().fg(Color::Gray);
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("   {}", value),
                        key_style,
                    ),
                ]));
            }
            FormFieldType::Text => {
                let key_style = if is_selected {
                    Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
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
                        Span::styled(
                            format!("   {:<15} ", key),
                            key_style,
                        ),
                        Span::styled(display_value, value_style),
                    ]));
                } else {
                    lines.push(Line::from(vec![
                        Span::styled(
                            format!("   {:<15} {}", key, value),
                            key_style,
                        ),
                    ]));
                }
            }
            FormFieldType::Password => {
                let key_style = if is_selected {
                    Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Cyan)
                };
                let value_style = if is_selected {
                    Style::default().fg(Color::White)
                } else {
                    Style::default().fg(Color::Gray)
                };
                let masked: String = value.chars().map(|_| '•').collect();
                if is_selected {
                    let display_value = format!("{}█", masked);
                    lines.push(Line::from(vec![
                        Span::styled(
                            format!("   {:<15} ", key),
                            key_style,
                        ),
                        Span::styled(display_value, value_style),
                    ]));
                } else {
                    lines.push(Line::from(vec![
                        Span::styled(
                            format!("   {:<15} {}", key, masked),
                            key_style,
                        ),
                    ]));
                }
            }
            _ => {}
        }
    }

    lines.push(Line::from(Span::raw("")));

    let form = Paragraph::new(lines)
        .block(
            Block::default()
                .title(form_title)
                .borders(Borders::ALL)
                .style(Style::default().fg(Color::Yellow)),
        );

    let width = form_width;
    let height = app.form_fields.len() as u16 + 4;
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
