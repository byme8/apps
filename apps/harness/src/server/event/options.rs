use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OptionValue {
    Choice(String),
    Switch(bool),
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ConfigOption {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub value: Option<OptionValue>,
    pub running: Option<OptionValue>,
    pub groups: Vec<ValueGroup>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ValueGroup {
    pub name: Option<String>,
    pub values: Vec<NamedValue>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct NamedValue {
    pub value: String,
    pub name: String,
    pub description: Option<String>,
    #[serde(default)]
    pub efforts: Option<Vec<String>>,
    #[serde(default)]
    pub lacks: Vec<String>,
}
