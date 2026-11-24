#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Var {
    pub name: String,
    pub value: String,
}

pub fn user() -> Result<Vec<Var>, String> {
    Ok(Vec::new())
}

pub fn system() -> Vec<Var> {
    let mut vars: Vec<Var> = std::env::vars()
        .map(|(name, value)| Var { name, value })
        .collect();
    vars.sort_by_key(|v| v.name.to_lowercase());
    vars
}

pub fn set_user(_name: &str, _value: &str) -> Result<(), String> {
    Err("Editing user environment variables is only supported on Windows.".into())
}

pub fn delete_user(_name: &str) -> Result<(), String> {
    Err("Editing user environment variables is only supported on Windows.".into())
}

pub fn announce() {}
