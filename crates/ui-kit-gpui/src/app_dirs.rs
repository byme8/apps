use std::ffi::OsString;
use std::path::PathBuf;

pub const ROOT_NAME: &str = ".apps";

#[cfg(target_os = "windows")]
const HOME_VAR: &str = "USERPROFILE";
#[cfg(not(target_os = "windows"))]
const HOME_VAR: &str = "HOME";

pub fn root() -> Option<PathBuf> {
    root_in(std::env::var_os(HOME_VAR))
}

pub fn app(name: &str) -> Option<PathBuf> {
    Some(root()?.join(name))
}

fn root_in(home: Option<OsString>) -> Option<PathBuf> {
    let home = home.filter(|h| !h.is_empty())?;
    Some(PathBuf::from(home).join(ROOT_NAME))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_is_dot_apps_under_home() {
        let home = std::env::temp_dir().join("home");
        assert_eq!(
            root_in(Some(home.clone().into_os_string())),
            Some(home.join(".apps"))
        );
    }

    #[test]
    fn root_is_none_without_home() {
        assert_eq!(root_in(None), None);
        assert_eq!(root_in(Some(OsString::new())), None);
    }
}
