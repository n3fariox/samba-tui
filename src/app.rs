use crate::config::{NetConf, Share, parse_user_list};
use crate::users::{PdbEdit, SambaUser};
use color_eyre::eyre::Result;
use crossterm::event::KeyEvent;
use strum::{EnumIter, IntoEnumIterator};

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter)]
pub enum Tab {
    Shares,
    Users,
    Global,
}

impl Tab {
    pub fn title(&self) -> &'static str {
        match self {
            Tab::Shares => "Shares",
            Tab::Users => "Users",
            Tab::Global => "Global",
        }
    }

    pub fn key_hints(&self) -> &'static str {
        match self {
            Tab::Shares => "c:create e:edit d:delete u:users ↵:detail",
            Tab::Users => "a:add d:delete p:password",
            Tab::Global => "e:edit",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppView {
    Normal,
    ShareDetail,
    ShareForm {
        mode: ShareFormMode,
    },
    ShareUsers {
        share_name: String,
    },
    UserForm {
        mode: UserFormMode,
    },
    UserSystemCheck {
        username: String,
        password: String,
    },
    GlobalEdit {
        key: String,
        value: String,
    },
    Confirm {
        message: String,
        action: ConfirmAction,
    },
    #[allow(dead_code)]
    Loading,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShareFormMode {
    Create,
    Edit { share_name: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserFormMode {
    Add,
    SetPassword { username: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfirmAction {
    DeleteShare(String),
    DeleteUser(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormFieldType {
    Text,
    Toggle,
    ReadOnly,
    Submit,
    Password,
}

#[derive(Debug)]
pub struct App {
    pub active_tab: Tab,
    pub view: AppView,
    pub shares: Vec<Share>,
    pub users: Vec<SambaUser>,
    pub global_params: Vec<(String, String)>,
    pub selected_share_idx: usize,
    pub selected_user_idx: usize,
    pub selected_global_idx: usize,
    pub share_detail_params: Vec<(String, String)>,
    pub form_fields: Vec<(String, String, FormFieldType)>,
    pub form_selected_row: usize,
    pub form_cursor_positions: Vec<usize>,
    pub share_user_choices: Vec<(String, bool)>,
    pub share_user_selected_row: usize,
    pub status_message: Option<String>,
    pub should_quit: bool,
    pub is_root: bool,
}

impl App {
    pub fn new() -> Self {
        App {
            active_tab: Tab::Shares,
            view: AppView::Normal,
            shares: Vec::new(),
            users: Vec::new(),
            global_params: Vec::new(),
            selected_share_idx: 0,
            selected_user_idx: 0,
            selected_global_idx: 0,
            share_detail_params: Vec::new(),
            form_fields: Vec::new(),
            form_selected_row: 0,
            form_cursor_positions: Vec::new(),
            share_user_choices: Vec::new(),
            share_user_selected_row: 0,
            status_message: None,
            should_quit: false,
            is_root: is_root(),
        }
    }

    pub fn load_shares(&mut self) -> Result<()> {
        self.shares = NetConf::list_shares()?;
        if self.selected_share_idx >= self.shares.len() {
            self.selected_share_idx = self.shares.len().saturating_sub(1);
        }
        Ok(())
    }

    pub fn load_users(&mut self) -> Result<()> {
        self.users = PdbEdit::list_users()?;
        if self.selected_user_idx >= self.users.len() {
            self.selected_user_idx = self.users.len().saturating_sub(1);
        }
        Ok(())
    }

    pub fn load_global(&mut self) -> Result<()> {
        let all_shares = NetConf::list_shares()?;
        self.global_params = all_shares
            .iter()
            .find(|s| s.name == "global")
            .map(|s| {
                let mut params: Vec<_> = s
                    .params
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                params.sort_by(|a, b| a.0.cmp(&b.0));
                params
            })
            .unwrap_or_default();
        if self.selected_global_idx >= self.global_params.len() {
            self.selected_global_idx = self.global_params.len().saturating_sub(1);
        }
        Ok(())
    }

    pub fn reload_active_tab(&mut self) {
        let result = match self.active_tab {
            Tab::Shares => self.load_shares(),
            Tab::Users => self.load_users(),
            Tab::Global => self.load_global(),
        };
        if let Err(e) = result {
            self.view = AppView::Error(e.to_string());
        }
    }

    pub fn open_share_detail(&mut self) {
        if let Some(share) = self.shares.get(self.selected_share_idx) {
            let mut params: Vec<_> = share
                .params
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            params.sort_by(|a, b| a.0.cmp(&b.0));
            self.share_detail_params = params;
            self.view = AppView::ShareDetail;
        }
    }

    pub fn open_share_form(&mut self, mode: ShareFormMode) {
        let mut fields: Vec<(String, String, FormFieldType)> = Vec::new();
        let mut cursors: Vec<usize> = Vec::new();

        match &mode {
            ShareFormMode::Create => {
                fields.push(("name".to_string(), "".to_string(), FormFieldType::Text));
                cursors.push(0);
                fields.push(("path".to_string(), "".to_string(), FormFieldType::Text));
                cursors.push(0);
                fields.push((
                    "read only".to_string(),
                    "no".to_string(),
                    FormFieldType::Toggle,
                ));
                cursors.push(0);
                fields.push((
                    "browseable".to_string(),
                    "yes".to_string(),
                    FormFieldType::Toggle,
                ));
                cursors.push(0);
                fields.push((
                    "guest ok".to_string(),
                    "no".to_string(),
                    FormFieldType::Toggle,
                ));
                cursors.push(0);
                fields.push((
                    "writable".to_string(),
                    "yes".to_string(),
                    FormFieldType::Toggle,
                ));
                cursors.push(0);
                fields.push((
                    "create mask".to_string(),
                    "0644".to_string(),
                    FormFieldType::Text,
                ));
                cursors.push(4);
                fields.push((
                    "directory mask".to_string(),
                    "0755".to_string(),
                    FormFieldType::Text,
                ));
                cursors.push(4);
                fields.push(("comment".to_string(), "".to_string(), FormFieldType::Text));
                cursors.push(0);
            }
            ShareFormMode::Edit { share_name } => {
                if let Some(share) = self.shares.iter().find(|s| &s.name == share_name) {
                    fields.push((
                        "name".to_string(),
                        share_name.clone(),
                        FormFieldType::ReadOnly,
                    ));
                    cursors.push(0);
                    let path = share.params.get("path").cloned().unwrap_or_default();
                    fields.push(("path".to_string(), path.clone(), FormFieldType::Text));
                    cursors.push(path.len());
                    let defaults = [
                        "read only",
                        "browseable",
                        "guest ok",
                        "writable",
                        "create mask",
                        "directory mask",
                        "comment",
                    ];
                    for k in defaults {
                        let val = share.params.get(k).cloned().unwrap_or_default();
                        let field_type = match k {
                            "read only" | "browseable" | "guest ok" | "writable" => {
                                FormFieldType::Toggle
                            }
                            _ => FormFieldType::Text,
                        };
                        fields.push((k.to_string(), val, field_type));
                        cursors.push(fields.last().as_ref().unwrap().1.len());
                    }
                }
            }
        }

        fields.push(("".to_string(), "".to_string(), FormFieldType::Submit));
        cursors.push(0);

        self.form_fields = fields;
        self.form_selected_row = 0;
        self.form_cursor_positions = cursors;
        self.view = AppView::ShareForm { mode };
    }

    pub fn save_share_form(&mut self) -> Result<()> {
        let (name, path) = {
            let name = self
                .form_fields
                .first()
                .map(|(_, v, _)| v.clone())
                .unwrap_or_default();
            let path = self
                .form_fields
                .get(1)
                .map(|(_, v, _)| v.clone())
                .unwrap_or_default();
            (name, path)
        };

        match &self.view {
            AppView::ShareForm {
                mode: ShareFormMode::Create,
            } => {
                if name.is_empty() || path.is_empty() {
                    self.view = AppView::Error("Share name and path are required".to_string());
                    return Ok(());
                }
                NetConf::add_share(&name, &path)?;
                for (key, value, ftype) in self.form_fields.iter().skip(2) {
                    if matches!(ftype, FormFieldType::Submit | FormFieldType::ReadOnly) {
                        continue;
                    }
                    if key != "name" && key != "path" && !value.is_empty() {
                        NetConf::set_param(&name, key, value)?;
                    }
                }
                self.status_message = Some(format!("Share '{}' created", name));
            }
            AppView::ShareForm {
                mode: ShareFormMode::Edit { share_name },
            } => {
                let current_name = share_name.clone();
                for (key, value, ftype) in self.form_fields.iter().skip(1) {
                    if matches!(ftype, FormFieldType::Submit | FormFieldType::ReadOnly) {
                        continue;
                    }
                    if key != "name" && !value.is_empty() {
                        NetConf::set_param(&current_name, key, value)?;
                    }
                }
                self.status_message = Some(format!("Share '{}' updated", current_name));
            }
            _ => {}
        }

        self.load_shares()?;
        self.view = AppView::Normal;
        Ok(())
    }

    pub fn open_share_users(&mut self) {
        let Some(share) = self.shares.get(self.selected_share_idx) else {
            return;
        };
        let share_name = share.name.clone();
        let current = share
            .params
            .get("valid users")
            .map(|v| parse_user_list(v))
            .unwrap_or_default();

        if let Err(e) = self.load_users() {
            self.view = AppView::Error(e.to_string());
            return;
        }

        let mut choices: Vec<(String, bool)> = self
            .users
            .iter()
            .map(|u| (u.username.clone(), current.contains(&u.username)))
            .collect();
        // Keep entries that aren't Samba users (e.g. @group) so saving doesn't drop them
        for entry in current {
            if !choices.iter().any(|(name, _)| *name == entry) {
                choices.push((entry, true));
            }
        }

        self.share_user_choices = choices;
        self.share_user_selected_row = 0;
        self.view = AppView::ShareUsers { share_name };
    }

    pub fn save_share_users(&mut self) -> Result<()> {
        let share_name = match &self.view {
            AppView::ShareUsers { share_name } => share_name.clone(),
            _ => return Ok(()),
        };
        let selected: Vec<&str> = self
            .share_user_choices
            .iter()
            .filter(|(_, checked)| *checked)
            .map(|(name, _)| name.as_str())
            .collect();

        if selected.is_empty() {
            let has_param = self
                .shares
                .iter()
                .any(|s| s.name == share_name && s.params.contains_key("valid users"));
            if has_param {
                NetConf::del_param(&share_name, "valid users")?;
            }
            self.status_message = Some(format!("Share '{}' is now open to all users", share_name));
        } else {
            NetConf::set_param(&share_name, "valid users", &selected.join(" "))?;
            self.status_message = Some(format!(
                "Share '{}' users: {}",
                share_name,
                selected.join(", ")
            ));
        }

        self.load_shares()?;
        self.view = AppView::Normal;
        Ok(())
    }

    pub fn open_user_form(&mut self, mode: UserFormMode) {
        match &mode {
            UserFormMode::Add => {
                self.form_fields = vec![
                    ("username".to_string(), "".to_string(), FormFieldType::Text),
                    (
                        "password".to_string(),
                        "".to_string(),
                        FormFieldType::Password,
                    ),
                    (
                        "confirm".to_string(),
                        "".to_string(),
                        FormFieldType::Password,
                    ),
                    ("".to_string(), "".to_string(), FormFieldType::Submit),
                ];
            }
            UserFormMode::SetPassword { username } => {
                self.form_fields = vec![
                    (
                        "username".to_string(),
                        username.clone(),
                        FormFieldType::ReadOnly,
                    ),
                    (
                        "password".to_string(),
                        "".to_string(),
                        FormFieldType::Password,
                    ),
                    (
                        "confirm".to_string(),
                        "".to_string(),
                        FormFieldType::Password,
                    ),
                    ("".to_string(), "".to_string(), FormFieldType::Submit),
                ];
            }
        }
        self.form_selected_row = 0;
        self.form_cursor_positions = vec![0; self.form_fields.len()];
        self.view = AppView::UserForm { mode };
    }

    pub fn save_user_form(&mut self) -> Result<()> {
        let username = self
            .form_fields
            .first()
            .map(|(_, v, _)| v.clone())
            .unwrap_or_default();
        let password = self
            .form_fields
            .iter()
            .find(|(k, _, _)| k == "password")
            .map(|(_, v, _)| v.clone())
            .unwrap_or_default();
        let confirm = self
            .form_fields
            .iter()
            .find(|(k, _, _)| k == "confirm")
            .map(|(_, v, _)| v.clone())
            .unwrap_or_default();

        if password != confirm {
            self.view = AppView::Error("Passwords do not match".to_string());
            return Ok(());
        }
        if password.is_empty() {
            self.view = AppView::Error("Password is required".to_string());
            return Ok(());
        }

        match &self.view {
            AppView::UserForm {
                mode: UserFormMode::Add,
            } => {
                if username.is_empty() {
                    self.view = AppView::Error("Username is required".to_string());
                    return Ok(());
                }
                if !PdbEdit::system_user_exists(&username) {
                    self.view = AppView::UserSystemCheck { username, password };
                    return Ok(());
                }
                PdbEdit::add_user_with_password(&username, &password)?;
                self.status_message = Some(format!("User '{}' added to Samba", username));
            }
            AppView::UserForm {
                mode: UserFormMode::SetPassword { .. },
            } => {
                if username.is_empty() {
                    self.view = AppView::Error("Username is required".to_string());
                    return Ok(());
                }
                PdbEdit::set_password(&username, &password)?;
                self.status_message = Some(format!("Password set for '{}'", username));
            }
            _ => {}
        }

        self.load_users()?;
        self.view = AppView::Normal;
        Ok(())
    }

    pub fn handle_user_system_check(&mut self, create: bool) {
        let (username, password) = match &self.view {
            AppView::UserSystemCheck { username, password } => (username.clone(), password.clone()),
            _ => return,
        };

        if create {
            if let Err(e) = PdbEdit::create_system_user(&username) {
                self.view = AppView::Error(e.to_string());
                return;
            }
            if let Err(e) = PdbEdit::add_user_with_password(&username, &password) {
                self.view = AppView::Error(e.to_string());
                return;
            }
            self.status_message = Some(format!(
                "System user '{}' created and added to Samba",
                username
            ));
        } else {
            if let Err(e) = PdbEdit::add_user_with_password(&username, &password) {
                self.view = AppView::Error(e.to_string());
                return;
            }
            self.status_message = Some(format!("User '{}' added to Samba", username));
        }

        if let Err(e) = self.load_users() {
            self.view = AppView::Error(e.to_string());
            return;
        }
        self.view = AppView::Normal;
    }

    pub fn open_global_edit(&mut self) {
        if let Some((key, value)) = self.global_params.get(self.selected_global_idx) {
            self.view = AppView::GlobalEdit {
                key: key.clone(),
                value: value.clone(),
            };
        }
    }

    pub fn save_global_param(&mut self, new_value: String) -> Result<()> {
        if let AppView::GlobalEdit { ref key, .. } = self.view {
            if new_value.is_empty() {
                NetConf::del_global_param(key)?;
                self.status_message = Some(format!("Global param '{}' deleted", key));
            } else {
                NetConf::set_global_param(key, &new_value)?;
                self.status_message = Some(format!("Global param '{}' updated", key));
            }
            self.load_global()?;
        }
        self.view = AppView::Normal;
        Ok(())
    }

    pub fn confirm_delete(&mut self, action: ConfirmAction) {
        let message = match &action {
            ConfirmAction::DeleteShare(name) => format!("Delete share '{}'?", name),
            ConfirmAction::DeleteUser(name) => format!("Delete user '{}'?", name),
        };
        self.view = AppView::Confirm { message, action };
    }

    pub fn execute_confirm(&mut self) -> Result<()> {
        let action = match &self.view {
            AppView::Confirm { action, .. } => action.clone(),
            _ => return Ok(()),
        };

        match action {
            ConfirmAction::DeleteShare(name) => {
                NetConf::del_share(&name)?;
                self.status_message = Some(format!("Share '{}' deleted", name));
                self.load_shares()?;
            }
            ConfirmAction::DeleteUser(name) => {
                PdbEdit::delete_user(&name)?;
                self.status_message = Some(format!("User '{}' deleted", name));
                self.load_users()?;
            }
        }

        self.view = AppView::Normal;
        Ok(())
    }

    pub fn handle_input(&mut self, key: KeyEvent) {
        if key
            .modifiers
            .contains(crossterm::event::KeyModifiers::CONTROL)
            && key.code == crossterm::event::KeyCode::Char('c')
        {
            return;
        }

        if matches!(self.view, AppView::Error(_) | AppView::Loading) {
            if key.code == crossterm::event::KeyCode::Esc
                || key.code == crossterm::event::KeyCode::Char('q')
            {
                self.view = AppView::Normal;
            }
            return;
        }

        if let AppView::UserSystemCheck { .. } = self.view {
            self.handle_user_system_check_input(key);
            return;
        }

        match &self.view {
            AppView::Normal => self.handle_normal_input(key),
            AppView::ShareDetail => self.handle_detail_input(key),
            AppView::ShareForm { .. } => self.handle_form_input(key),
            AppView::UserForm { .. } => self.handle_form_input(key),
            AppView::ShareUsers { .. } => self.handle_share_users_input(key),
            AppView::GlobalEdit { .. } => self.handle_global_edit_input(key),
            AppView::Confirm { .. } => self.handle_confirm_input(key),
            _ => {}
        }
    }

    fn handle_normal_input(&mut self, key: KeyEvent) {
        use crossterm::event::KeyCode;

        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Tab => {
                let tabs: Vec<_> = Tab::iter().collect();
                let current_idx = tabs.iter().position(|t| *t == self.active_tab).unwrap_or(0);
                self.active_tab = tabs[(current_idx + 1) % tabs.len()];
                self.reload_active_tab();
            }
            KeyCode::BackTab => {
                let tabs: Vec<_> = Tab::iter().collect();
                let current_idx = tabs.iter().position(|t| *t == self.active_tab).unwrap_or(0);
                self.active_tab = tabs[(current_idx + tabs.len() - 1) % tabs.len()];
                self.reload_active_tab();
            }
            KeyCode::Up => match self.active_tab {
                Tab::Shares => self.selected_share_idx = self.selected_share_idx.saturating_sub(1),
                Tab::Users => self.selected_user_idx = self.selected_user_idx.saturating_sub(1),
                Tab::Global => {
                    self.selected_global_idx = self.selected_global_idx.saturating_sub(1)
                }
            },
            KeyCode::Down => match self.active_tab {
                Tab::Shares => {
                    if !self.shares.is_empty() {
                        self.selected_share_idx =
                            (self.selected_share_idx + 1).min(self.shares.len() - 1);
                    }
                }
                Tab::Users => {
                    if !self.users.is_empty() {
                        self.selected_user_idx =
                            (self.selected_user_idx + 1).min(self.users.len() - 1);
                    }
                }
                Tab::Global => {
                    if !self.global_params.is_empty() {
                        self.selected_global_idx =
                            (self.selected_global_idx + 1).min(self.global_params.len() - 1);
                    }
                }
            },
            KeyCode::Enter => {
                if self.active_tab == Tab::Shares {
                    self.open_share_detail()
                }
            }
            KeyCode::Char('u') if self.active_tab == Tab::Shares => {
                self.open_share_users();
            }
            KeyCode::Char('c') if self.active_tab == Tab::Shares => {
                self.open_share_form(ShareFormMode::Create);
            }
            KeyCode::Char('e') => match self.active_tab {
                Tab::Shares if !self.shares.is_empty() => {
                    let name = self.shares[self.selected_share_idx].name.clone();
                    self.open_share_form(ShareFormMode::Edit { share_name: name });
                }
                Tab::Global if !self.global_params.is_empty() => {
                    self.open_global_edit();
                }
                _ => {}
            },
            KeyCode::Char('d') => match self.active_tab {
                Tab::Shares if !self.shares.is_empty() => {
                    let name = self.shares[self.selected_share_idx].name.clone();
                    self.confirm_delete(ConfirmAction::DeleteShare(name));
                }
                Tab::Users if !self.users.is_empty() => {
                    let name = self.users[self.selected_user_idx].username.clone();
                    self.confirm_delete(ConfirmAction::DeleteUser(name));
                }
                _ => {}
            },
            KeyCode::Char('a') if self.active_tab == Tab::Users => {
                self.open_user_form(UserFormMode::Add);
            }
            KeyCode::Char('p') if self.active_tab == Tab::Users && !self.users.is_empty() => {
                let name = self.users[self.selected_user_idx].username.clone();
                self.open_user_form(UserFormMode::SetPassword { username: name });
            }
            _ => {}
        }
    }

    fn handle_detail_input(&mut self, key: KeyEvent) {
        use crossterm::event::KeyCode;

        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => self.view = AppView::Normal,
            KeyCode::Char('e') if !self.shares.is_empty() => {
                let name = self.shares[self.selected_share_idx].name.clone();
                self.open_share_form(ShareFormMode::Edit { share_name: name });
            }
            KeyCode::Char('d') if !self.shares.is_empty() => {
                let name = self.shares[self.selected_share_idx].name.clone();
                self.confirm_delete(ConfirmAction::DeleteShare(name));
            }
            KeyCode::Char('u') => self.open_share_users(),
            _ => {}
        }
    }

    fn handle_share_users_input(&mut self, key: KeyEvent) {
        use crossterm::event::KeyCode;

        // One row per user plus the Submit row
        let submit_row = self.share_user_choices.len();

        match key.code {
            KeyCode::Esc => self.view = AppView::Normal,
            KeyCode::Down | KeyCode::Tab => {
                self.share_user_selected_row = (self.share_user_selected_row + 1).min(submit_row);
            }
            KeyCode::Up | KeyCode::BackTab => {
                self.share_user_selected_row = self.share_user_selected_row.saturating_sub(1);
            }
            KeyCode::Char('s') => {
                if let Err(e) = self.save_share_users() {
                    self.view = AppView::Error(e.to_string());
                }
            }
            KeyCode::Enter if self.share_user_selected_row == submit_row => {
                if let Err(e) = self.save_share_users() {
                    self.view = AppView::Error(e.to_string());
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some((_, checked)) = self
                    .share_user_choices
                    .get_mut(self.share_user_selected_row)
                {
                    *checked = !*checked;
                }
            }
            _ => {}
        }
    }

    fn handle_form_input(&mut self, key: KeyEvent) {
        use crossterm::event::KeyCode;

        let total_rows = self.form_fields.len();
        if total_rows == 0 {
            return;
        }

        match key.code {
            KeyCode::Esc => self.view = AppView::Normal,
            KeyCode::Enter if self.form_selected_row < total_rows => {
                let (_, _, ftype) = &self.form_fields[self.form_selected_row];
                match ftype {
                    FormFieldType::Submit => {
                        if matches!(&self.view, AppView::ShareForm { .. }) {
                            if let Err(e) = self.save_share_form() {
                                self.view = AppView::Error(e.to_string());
                            }
                        } else if matches!(&self.view, AppView::UserForm { .. })
                            && let Err(e) = self.save_user_form()
                        {
                            self.view = AppView::Error(e.to_string());
                        }
                    }
                    FormFieldType::Toggle => {
                        let (_, value, _) = &mut self.form_fields[self.form_selected_row];
                        *value = if value == "yes" { "no" } else { "yes" }.to_string();
                        self.form_selected_row = (self.form_selected_row + 1).min(total_rows - 1);
                    }
                    FormFieldType::Text | FormFieldType::ReadOnly | FormFieldType::Password => {
                        self.form_selected_row = (self.form_selected_row + 1).min(total_rows - 1);
                    }
                }
            }
            KeyCode::Down => {
                self.form_selected_row = (self.form_selected_row + 1).min(total_rows - 1);
            }
            KeyCode::Up => {
                self.form_selected_row = self.form_selected_row.saturating_sub(1);
            }
            KeyCode::Tab => {
                self.form_selected_row = (self.form_selected_row + 1).min(total_rows - 1);
            }
            KeyCode::BackTab => {
                self.form_selected_row = self.form_selected_row.saturating_sub(1);
            }
            KeyCode::Char(c) => {
                if let Some((_, value, ftype)) = self.form_fields.get_mut(self.form_selected_row)
                    && matches!(ftype, FormFieldType::Text | FormFieldType::Password)
                {
                    let cursor = self
                        .form_cursor_positions
                        .get(self.form_selected_row)
                        .copied()
                        .unwrap_or(0);
                    let chars: Vec<char> = value.chars().collect();
                    let mut new_chars = chars[..cursor.min(chars.len())].to_vec();
                    new_chars.push(c);
                    if cursor < chars.len() {
                        new_chars.extend_from_slice(&chars[cursor..]);
                    }
                    *value = new_chars.iter().collect();
                    if let Some(cp) = self.form_cursor_positions.get_mut(self.form_selected_row) {
                        *cp = cursor + 1;
                    }
                }
            }
            KeyCode::Backspace => {
                if let Some((_, value, ftype)) = self.form_fields.get_mut(self.form_selected_row)
                    && matches!(ftype, FormFieldType::Text | FormFieldType::Password)
                {
                    let cursor = self
                        .form_cursor_positions
                        .get(self.form_selected_row)
                        .copied()
                        .unwrap_or(0);
                    if cursor > 0 {
                        let chars: Vec<char> = value.chars().collect();
                        let mut new_chars: Vec<char> = chars[..cursor - 1].to_vec();
                        new_chars.extend_from_slice(&chars[cursor..]);
                        *value = new_chars.iter().collect();
                        if let Some(cp) = self.form_cursor_positions.get_mut(self.form_selected_row)
                        {
                            *cp = cursor - 1;
                        }
                    }
                }
            }
            KeyCode::Left => {
                if let Some(cp) = self.form_cursor_positions.get_mut(self.form_selected_row) {
                    *cp = cp.saturating_sub(1);
                }
            }
            KeyCode::Right => {
                if let Some((_, value, ftype)) = self.form_fields.get(self.form_selected_row)
                    && let Some(cp) = self.form_cursor_positions.get_mut(self.form_selected_row)
                    && matches!(ftype, FormFieldType::Text | FormFieldType::Password)
                {
                    *cp = (*cp + 1).min(value.chars().count());
                }
            }
            KeyCode::Home => {
                if let Some(cp) = self.form_cursor_positions.get_mut(self.form_selected_row) {
                    *cp = 0;
                }
            }
            KeyCode::End => {
                if let Some((_, value, ftype)) = self.form_fields.get(self.form_selected_row)
                    && let Some(cp) = self.form_cursor_positions.get_mut(self.form_selected_row)
                    && matches!(ftype, FormFieldType::Text | FormFieldType::Password)
                {
                    *cp = value.chars().count();
                }
            }
            _ => {}
        }
    }

    fn handle_global_edit_input(&mut self, key: KeyEvent) {
        use crossterm::event::KeyCode;

        match key.code {
            KeyCode::Esc => self.view = AppView::Normal,
            KeyCode::Enter => {
                if let AppView::GlobalEdit { ref mut value, .. } = self.view {
                    let new_value = value.clone();
                    if let Err(e) = self.save_global_param(new_value) {
                        self.view = AppView::Error(e.to_string());
                    }
                }
            }
            KeyCode::Char(c) => {
                if let AppView::GlobalEdit { ref mut value, .. } = self.view {
                    value.push(c);
                }
            }
            KeyCode::Backspace => {
                if let AppView::GlobalEdit { ref mut value, .. } = self.view {
                    value.pop();
                }
            }
            _ => {}
        }
    }

    fn handle_confirm_input(&mut self, key: KeyEvent) {
        use crossterm::event::KeyCode;

        match key.code {
            KeyCode::Char('y') | KeyCode::Enter => {
                if let Err(e) = self.execute_confirm() {
                    self.view = AppView::Error(e.to_string());
                }
            }
            KeyCode::Esc | KeyCode::Char('n') => self.view = AppView::Normal,
            _ => {}
        }
    }

    fn handle_user_system_check_input(&mut self, key: KeyEvent) {
        use crossterm::event::KeyCode;

        match key.code {
            KeyCode::Char('y') | KeyCode::Char('n') => {
                self.handle_user_system_check(key.code == KeyCode::Char('y'));
            }
            KeyCode::Enter => {
                self.handle_user_system_check(true);
            }
            KeyCode::Esc => {
                self.view = AppView::Normal;
            }
            _ => {}
        }
    }

    #[allow(dead_code)]
    pub fn selected_item_count(&self) -> usize {
        match self.active_tab {
            Tab::Shares => self.shares.len(),
            Tab::Users => self.users.len(),
            Tab::Global => self.global_params.len(),
        }
    }

    pub fn status_bar(&self) -> String {
        match &self.view {
            AppView::Normal => format!("q:quit Tab:switch ↕:nav {}", self.active_tab.key_hints()),
            AppView::ShareDetail => "q/Esc:back e:edit d:delete u:users".to_string(),
            AppView::ShareUsers { .. } => "↕:nav Space/Enter:toggle s:save Esc:cancel".to_string(),
            AppView::ShareForm { mode } => match mode {
                ShareFormMode::Create => {
                    "↕/Tab:nav Enter:move/toggle/submit Esc:cancel".to_string()
                }
                ShareFormMode::Edit { .. } => {
                    "↕/Tab:nav Enter:move/toggle/submit Esc:cancel".to_string()
                }
            },
            AppView::UserForm { mode } => match mode {
                UserFormMode::Add => "Enter:submit Esc:cancel".to_string(),
                UserFormMode::SetPassword { .. } => {
                    "Enter:submit (opens smbpasswd) Esc:cancel".to_string()
                }
            },
            AppView::GlobalEdit { .. } => "Enter:save Esc:cancel".to_string(),
            AppView::Confirm { .. } => "y/Enter:confirm n/Esc:cancel".to_string(),
            AppView::UserSystemCheck { .. } => "y/Enter:create n/skip Esc:cancel".to_string(),
            AppView::Loading => "Loading...".to_string(),
            AppView::Error(_) => "q/Esc:dismiss".to_string(),
        }
    }
}

fn is_root() -> bool {
    unsafe { libc::getuid() == 0 }
}
