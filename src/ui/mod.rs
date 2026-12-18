use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use strum::IntoEnumIterator;

use crate::app::{App, AppView, Tab};

mod global;
mod shares;
mod users;

pub fn ui(f: &mut Frame, app: &mut App) {
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(3),
    ])
    .split(f.area());

    render_header(f, app, chunks[0]);
    render_content(f, app, chunks[1]);
    render_status_bar(f, app, chunks[2]);

    if matches!(app.view, AppView::Confirm { .. }) {
        render_confirm_dialog(f, app, f.area());
    }
    if matches!(app.view, AppView::Error(_)) {
        render_error_dialog(f, app, f.area());
    }
    if matches!(app.view, AppView::UserSystemCheck { .. }) {
        render_user_system_check(f, app, f.area());
    }
}

fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let tabs: Vec<_> = Tab::iter().collect();
    let current_idx = tabs.iter().position(|t| *t == app.active_tab).unwrap_or(0);

    let tab_spans: Vec<Span> = tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            let style = if i == current_idx {
                Style::default()
                    .fg(Color::White)
                    .bg(Color::Blue)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            Span::styled(format!(" {} ", tab.title()), style)
        })
        .collect();

    let title = if app.is_root {
        " Samba TUI "
    } else {
        " Samba TUI ⚠ (not root) "
    };

    let header = Paragraph::new(Line::from(tab_spans)).block(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .style(Style::default().fg(if app.is_root {
                Color::Cyan
            } else {
                Color::Yellow
            })),
    );

    f.render_widget(header, area);
}

fn render_content(f: &mut Frame, app: &App, area: Rect) {
    match &app.view {
        AppView::Normal | AppView::ShareDetail | AppView::Loading | AppView::Error(_) => {
            match app.active_tab {
                Tab::Shares => shares::render(f, app, area),
                Tab::Users => users::render(f, app, area),
                Tab::Global => global::render(f, app, area),
            }
        }
        AppView::ShareForm { .. } => shares::render_form(f, app, area),
        AppView::ShareUsers { .. } => {
            shares::render(f, app, area);
            shares::render_users_picker(f, app, area);
        }
        AppView::UserForm { .. } => users::render_form(f, app, area),
        AppView::GlobalEdit { .. } => global::render_edit(f, app, area),
        AppView::Confirm { .. } | AppView::UserSystemCheck { .. } => match app.active_tab {
            Tab::Shares => shares::render(f, app, area),
            Tab::Users => users::render(f, app, area),
            Tab::Global => global::render(f, app, area),
        },
    }
}

fn render_status_bar(f: &mut Frame, app: &App, area: Rect) {
    let status = Paragraph::new(Span::styled(
        format!(" {} ", app.status_bar()),
        Style::default().fg(Color::White).bg(Color::DarkGray),
    ))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::DarkGray)),
    );

    f.render_widget(status, area);
}

fn render_confirm_dialog(f: &mut Frame, app: &App, area: Rect) {
    let message = match &app.view {
        AppView::Confirm { message, .. } => message.clone(),
        _ => return,
    };

    let lines = vec![
        Line::from(Span::raw("")),
        Line::from(Span::styled(message, Style::default().fg(Color::Yellow))),
        Line::from(Span::raw("")),
        Line::from(vec![
            Span::styled("y/Enter", Style::default().fg(Color::Green)),
            Span::raw(":confirm  "),
            Span::styled("n/Esc", Style::default().fg(Color::Red)),
            Span::raw(":cancel"),
        ]),
        Line::from(Span::raw("")),
    ];

    let dialog = Paragraph::new(lines).block(
        Block::default()
            .title(" Confirm ")
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Yellow)),
    );

    let width = 50;
    let height = 7;
    let dialog_area = centered_rect(width, height, area);
    f.render_widget(dialog, dialog_area);
}

fn render_error_dialog(f: &mut Frame, app: &App, area: Rect) {
    let message = match &app.view {
        AppView::Error(msg) => msg.clone(),
        _ => return,
    };

    let lines = vec![
        Line::from(Span::raw("")),
        Line::from(Span::styled(
            "Error",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::raw("")),
        Line::from(Span::raw(&message)),
        Line::from(Span::raw("")),
        Line::from(Span::styled("q/Esc", Style::default().fg(Color::Green))),
        Line::from(Span::raw("")),
    ];

    let width = 60;
    let height = lines.len() as u16 + 2;

    let dialog = Paragraph::new(lines).block(
        Block::default()
            .title(" Error ")
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Red)),
    );

    let dialog_area = centered_rect(width, height, area);
    f.render_widget(dialog, dialog_area);
}

fn render_user_system_check(f: &mut Frame, app: &App, area: Rect) {
    let username = match &app.view {
        AppView::UserSystemCheck { username, .. } => username.clone(),
        _ => return,
    };

    let lines = vec![
        Line::from(Span::raw("")),
        Line::from(vec![
            Span::styled("System user '", Style::default().fg(Color::White)),
            Span::styled(
                &username,
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("' does not exist", Style::default().fg(Color::White)),
        ]),
        Line::from(Span::raw("")),
        Line::from(vec![
            Span::styled(
                "Create system user",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" with shell=", Style::default().fg(Color::White)),
            Span::styled("/usr/sbin/nologin", Style::default().fg(Color::Gray)),
        ]),
        Line::from(Span::raw("")),
        Line::from(vec![
            Span::styled("y/Enter", Style::default().fg(Color::Green)),
            Span::raw(":create  "),
            Span::styled("n", Style::default().fg(Color::Red)),
            Span::raw(":skip (add to Samba only)  "),
            Span::styled("Esc", Style::default().fg(Color::Red)),
            Span::raw(":cancel"),
        ]),
        Line::from(Span::raw("")),
    ];

    let width = 55;
    let height = lines.len() as u16 + 2;

    let dialog = Paragraph::new(lines).block(
        Block::default()
            .title(" Create System User ")
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Cyan)),
    );

    let dialog_area = centered_rect(width, height, area);
    f.render_widget(dialog, dialog_area);
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let popup_layout = Layout::vertical([
        Constraint::Length((area.height.saturating_sub(height)) / 2),
        Constraint::Length(height),
        Constraint::Min(0),
    ])
    .split(area);

    Layout::horizontal([
        Constraint::Length((area.width.saturating_sub(width)) / 2),
        Constraint::Length(width),
        Constraint::Min(0),
    ])
    .split(popup_layout[1])[1]
}
