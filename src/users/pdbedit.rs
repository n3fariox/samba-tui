use color_eyre::eyre::{Context, Result};
use std::io::Write;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct SambaUser {
    pub username: String,
    pub uid: String,
    pub homedir: String,
    pub shell: String,
    pub full_name: String,
}

pub struct PdbEdit;

impl PdbEdit {
    pub fn list_users() -> Result<Vec<SambaUser>> {
        let output = Command::new("pdbedit")
            .args(["-Lv"])
            .output()
            .wrap_err("Failed to run 'pdbedit -Lv'. Are you root and is Samba installed?")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(color_eyre::eyre::eyre!(
                "pdbedit failed: {}",
                stderr
            ));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        parse_users(&stdout)
    }

    pub fn add_user_with_password(username: &str, password: &str) -> Result<()> {
        let input = format!("{}\n{}\n", password, password);
        let mut child = Command::new("smbpasswd")
            .args(["-s", "-a", username])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .wrap_err("Failed to run 'smbpasswd -s -a'")?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(input.as_bytes())
                .wrap_err("Failed to write password to smbpasswd")?;
        }

        let output = child.wait_with_output()
            .wrap_err("Failed to wait for smbpasswd")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(color_eyre::eyre::eyre!(
                "smbpasswd add failed: {}",
                stderr.lines().next().unwrap_or("unknown error")
            ));
        }
        Ok(())
    }

    pub fn delete_user(username: &str) -> Result<()> {
        let output = Command::new("pdbedit")
            .args(["-x", "-u", username])
            .output()
            .wrap_err("Failed to run 'pdbedit -x'")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(color_eyre::eyre::eyre!(
                "pdbedit delete failed: {}",
                stderr
            ));
        }
        Ok(())
    }

    pub fn system_user_exists(username: &str) -> bool {
        Command::new("id")
            .arg(username)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    pub fn create_system_user(username: &str) -> Result<()> {
        let output = Command::new("useradd")
            .args(["-m", "-s", "/usr/sbin/nologin", username])
            .output()
            .wrap_err("Failed to run 'useradd -m -s /usr/sbin/nologin'")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(color_eyre::eyre::eyre!(
                "useradd failed: {}",
                stderr
            ));
        }
        Ok(())
    }

    pub fn set_password(username: &str, password: &str) -> Result<()> {
        let input = format!("{}\n{}\n", password, password);
        let mut child = Command::new("smbpasswd")
            .args(["-s", username])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .wrap_err("Failed to run 'smbpasswd -s'")?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(input.as_bytes())
                .wrap_err("Failed to write password to smbpasswd")?;
        }

        let output = child.wait_with_output()
            .wrap_err("Failed to wait for smbpasswd")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(color_eyre::eyre::eyre!(
                "smbpasswd failed: {}",
                stderr.lines().next().unwrap_or("unknown error")
            ));
        }
        Ok(())
    }
}

#[derive(Default)]
struct SystemUser {
    uid: String,
    homedir: String,
    shell: String,
}

fn lookup_system_user(username: &str) -> Option<SystemUser> {
    let output = Command::new("getent")
        .args(["passwd", username])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let line = String::from_utf8_lossy(&output.stdout);
    let parts: Vec<&str> = line.trim().split(':').collect();
    if parts.len() < 7 {
        return None;
    }

    Some(SystemUser {
        uid: parts[2].to_string(),
        homedir: parts[5].to_string(),
        shell: parts[6].to_string(),
    })
}

fn parse_users(output: &str) -> Result<Vec<SambaUser>> {
    let mut users = Vec::new();
    let mut current_username: Option<String> = None;
    let mut current_full_name: Option<String> = None;

    for line in output.lines() {
        let line = line.trim();
        if line.is_empty() {
            if let Some(username) = current_username.take() {
                let full_name = current_full_name.take().unwrap_or_default();
                let sys = lookup_system_user(&username).unwrap_or_default();
                users.push(SambaUser {
                    username,
                    uid: sys.uid,
                    homedir: sys.homedir,
                    shell: sys.shell,
                    full_name,
                });
            }
            continue;
        }

        if let Some(pos) = line.find(':') {
            let key = line[..pos].trim();
            let value = line[pos + 1..].trim();

            match key {
                "Unix username" => {
                    if let Some(name) = current_username.take() {
                        let full_name = current_full_name.take().unwrap_or_default();
                        let sys = lookup_system_user(&name).unwrap_or_default();
                        users.push(SambaUser {
                            username: name,
                            uid: sys.uid,
                            homedir: sys.homedir,
                            shell: sys.shell,
                            full_name,
                        });
                    }
                    current_username = Some(value.to_string());
                }
                "Full Name" => {
                    current_full_name = Some(value.to_string());
                }
                _ => {}
            }
        }
    }

    if let Some(username) = current_username.take() {
        let full_name = current_full_name.take().unwrap_or_default();
        let sys = lookup_system_user(&username).unwrap_or_default();
        users.push(SambaUser {
            username,
            uid: sys.uid,
            homedir: sys.homedir,
            shell: sys.shell,
            full_name,
        });
    }

    users.sort_by(|a, b| a.username.cmp(&b.username));
    Ok(users)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_users() {
        let output = r#"Unix username:        alice
        NT username:          
        Account Flags:        [U          ]
        Full Name:            Alice Smith

Unix username:        bob
        NT username:          
        Account Flags:        [U          ]
        Full Name:            Bob Jones
"#;
        let users = parse_users(output).unwrap();
        assert_eq!(users.len(), 2);
        assert_eq!(users[0].username, "alice");
        assert_eq!(users[0].full_name, "Alice Smith");
        assert_eq!(users[1].username, "bob");
        assert_eq!(users[1].full_name, "Bob Jones");
    }
}
