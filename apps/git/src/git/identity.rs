use std::path::Path;

use super::cmd::{self, GitResult};

pub const NAME_KEY: &str = "user.name";
pub const EMAIL_KEY: &str = "user.email";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub value: String,
    pub scope: String,
}

impl Setting {
    pub fn is_local(&self) -> bool {
        matches!(self.scope.as_str(), "local" | "worktree")
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Identity {
    pub repo: bool,
    pub name: Option<Setting>,
    pub email: Option<Setting>,
}

fn setting(dir: &Path, key: &str) -> Option<Setting> {
    let (_, out) =
        cmd::output_codes(dir, &["config", "--show-scope", "--get", key], &[0, 1]).ok()?;
    let line = cmd::lossy(&out);
    let (scope, value) = line.trim_end_matches(['\r', '\n']).split_once('\t')?;
    Some(Setting {
        value: value.to_string(),
        scope: scope.to_string(),
    })
}

pub fn read(dir: &Path) -> Identity {
    let repo = cmd::output(dir, &["rev-parse", "--git-dir"]).is_ok();
    Identity {
        repo,
        name: setting(dir, NAME_KEY),
        email: setting(dir, EMAIL_KEY),
    }
}

fn scope_flag(s: Option<&Setting>) -> &'static str {
    match s {
        Some(s) if s.scope == "worktree" => "--worktree",
        _ => "--local",
    }
}

fn write_key(repo: &Path, key: &str, value: &str, flag: &str) -> GitResult<()> {
    let value = value.trim();
    if value.is_empty() {
        cmd::output_codes(repo, &["config", flag, "--unset-all", key], &[0, 5])?;
    } else {
        cmd::output(repo, &["config", flag, "--replace-all", key, value])?;
    }
    Ok(())
}

pub fn write_local(repo: &Path, name: &str, email: &str) -> GitResult<Identity> {
    let old = read(repo);
    let (name_flag, email_flag) = (
        scope_flag(old.name.as_ref()),
        scope_flag(old.email.as_ref()),
    );
    write_key(repo, NAME_KEY, name, name_flag)?;
    if let Err(e) = write_key(repo, EMAIL_KEY, email, email_flag) {
        let before = old
            .name
            .as_ref()
            .filter(|s| s.is_local())
            .map_or("", |s| s.value.as_str());
        let _ = write_key(repo, NAME_KEY, before, name_flag);
        return Err(e);
    }
    Ok(read(repo))
}
