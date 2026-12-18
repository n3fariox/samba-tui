use color_eyre::eyre::{Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::process::Command;

#[derive(Debug, Clone, Deserialize)]
pub struct Share {
    pub name: String,
    pub path: String,
    pub params: HashMap<String, String>,
}

pub struct NetConf;

impl NetConf {
    pub fn list_shares() -> Result<Vec<Share>> {
        let output = Command::new("net")
            .args(["conf", "list"])
            .output()
            .wrap_err("Failed to run 'net conf list'. Is Samba installed and are you root?")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(color_eyre::eyre::eyre!("net conf list failed: {}", stderr));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        if stdout.trim().is_empty() {
            return Ok(Vec::new());
        }
        parse_shares_ini(&stdout)
    }

    #[allow(dead_code)]
    pub fn get_param(share: &str, key: &str) -> Result<String> {
        let output = Command::new("net")
            .args(["conf", "getparm", share, key])
            .output()
            .wrap_err("Failed to run 'net conf getparm'")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(color_eyre::eyre::eyre!(
                "net conf getparm failed: {}",
                stderr
            ));
        }

        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    pub fn add_share(name: &str, path: &str) -> Result<()> {
        let output = Command::new("net")
            .args(["conf", "addshare", name, path])
            .output()
            .wrap_err("Failed to run 'net conf addshare'")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(color_eyre::eyre::eyre!(
                "net conf addshare failed: {}",
                stderr
            ));
        }
        Ok(())
    }

    pub fn del_share(name: &str) -> Result<()> {
        let output = Command::new("net")
            .args(["conf", "delshare", name])
            .output()
            .wrap_err("Failed to run 'net conf delshare'")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(color_eyre::eyre::eyre!(
                "net conf delshare failed: {}",
                stderr
            ));
        }
        Ok(())
    }

    pub fn set_param(share: &str, key: &str, value: &str) -> Result<()> {
        let output = Command::new("net")
            .args(["conf", "setparm", share, key, value])
            .output()
            .wrap_err("Failed to run 'net conf setparm'")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(color_eyre::eyre::eyre!(
                "net conf setparm failed: {}",
                stderr
            ));
        }
        Ok(())
    }

    pub fn del_param(share: &str, key: &str) -> Result<()> {
        let output = Command::new("net")
            .args(["conf", "delparm", share, key])
            .output()
            .wrap_err("Failed to run 'net conf delparm'")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(color_eyre::eyre::eyre!(
                "net conf delparm failed: {}",
                stderr
            ));
        }
        Ok(())
    }

    pub fn set_global_param(key: &str, value: &str) -> Result<()> {
        Self::set_param("global", key, value)
    }

    pub fn del_global_param(key: &str) -> Result<()> {
        Self::del_param("global", key)
    }
}

/// Splits a Samba user list parameter (e.g. `valid users`) into its entries.
pub fn parse_user_list(value: &str) -> Vec<String> {
    value
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

fn parse_shares_ini(input: &str) -> Result<Vec<Share>> {
    let mut shares: Vec<(String, HashMap<String, String>)> = Vec::new();

    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }

        if let Some(section) = trimmed.strip_prefix('[') {
            if let Some(name) = section.split(']').next() {
                let name = name.trim().to_string();
                shares.push((name, HashMap::new()));
            }
        } else if let Some((key, value)) = trimmed.split_once('=')
            && let Some((_, params)) = shares.last_mut()
        {
            params.insert(key.trim().to_lowercase(), value.trim().to_string());
        }
    }

    let result = shares
        .into_iter()
        .map(|(name, params)| {
            let path = params.get("path").cloned().unwrap_or_default();
            Share { name, path, params }
        })
        .collect();

    Ok(result)
}

#[allow(dead_code)]
pub fn validate_config() -> Result<String> {
    let output = Command::new("testparm")
        .args(["-s"])
        .output()
        .wrap_err("Failed to run 'testparm -s'")?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    if output.status.success() {
        Ok(stdout.to_string())
    } else {
        Err(color_eyre::eyre::eyre!(
            "testparm validation failed:\n{}",
            stderr
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_shares_ini() {
        let input = r#"
[global]
   workgroup = WORKGROUP
   server string = Samba Server
   log file = /var/log/samba/log.%m
   max log size = 50

[homes]
   comment = Home Directories
   path = /home/%S
   read only = no
   browseable = no

[public]
   path = /srv/samba/public
   read only = no
   guest ok = yes
   browseable = yes
"#;
        let shares = parse_shares_ini(input).unwrap();
        assert_eq!(shares.len(), 3);
        assert_eq!(shares[0].name, "global");
        assert_eq!(shares[0].params.get("workgroup").unwrap(), "WORKGROUP");
        assert_eq!(shares[1].name, "homes");
        assert_eq!(shares[1].path, "/home/%S");
        assert_eq!(shares[2].name, "public");
        assert_eq!(shares[2].params.get("guest ok").unwrap(), "yes");
    }

    #[test]
    fn test_parse_user_list() {
        assert_eq!(
            parse_user_list("alice, bob  @staff,carol"),
            vec!["alice", "bob", "@staff", "carol"]
        );
        assert!(parse_user_list("  ").is_empty());
    }

    #[test]
    fn test_parse_empty() {
        let shares = parse_shares_ini("").unwrap();
        assert_eq!(shares.len(), 0);
    }

    #[test]
    fn test_parse_with_comments() {
        let input = r#"
# This is a comment
; Another comment

[share1]
   path = /srv/share1
"#;
        let shares = parse_shares_ini(input).unwrap();
        assert_eq!(shares.len(), 1);
        assert_eq!(shares[0].name, "share1");
    }
}
