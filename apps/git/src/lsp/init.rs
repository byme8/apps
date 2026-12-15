use std::path::Path;

use lsp_types::Url;
use serde_json::{Value, json};

use super::ServerKind;
use super::scope::Scope;

pub fn uri(path: &Path) -> Value {
    Url::from_file_path(path)
        .map(|u| Value::String(u.to_string()))
        .unwrap_or(Value::Null)
}

pub fn settings(kind: ServerKind, root: &Path, scope: &Scope) -> Value {
    let mut value = base_settings(kind);
    if let (ServerKind::Rust, Some(manifest)) = (kind, &scope.0) {
        value["linkedProjects"] = json!([root.join(manifest).to_string_lossy()]);
    }
    value
}

fn base_settings(kind: ServerKind) -> Value {
    match kind {
        ServerKind::Rust => json!({
            "checkOnSave": false,
            "check": { "workspace": false },
            "cargo": { "buildScripts": { "enable": false }, "targetDir": true },
            "procMacro": { "enable": false },
            "diagnostics": { "enable": false },
        }),
        ServerKind::TypeScript | ServerKind::CSharp => Value::Null,
    }
}

pub fn section(kind: ServerKind) -> &'static str {
    match kind {
        ServerKind::Rust => "rust-analyzer",
        ServerKind::TypeScript | ServerKind::CSharp => "",
    }
}

pub fn initialize_params(root: &Path, options: Value) -> Value {
    let root_uri = uri(root);
    let name = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let nav = json!({ "dynamicRegistration": false, "linkSupport": true });
    json!({
        "processId": std::process::id(),
        "clientInfo": { "name": "NoBS Git" },
        "initializationOptions": options,
        "rootUri": root_uri,
        "workspaceFolders": [{ "uri": root_uri, "name": name }],
        "capabilities": {
            "general": { "positionEncodings": ["utf-8", "utf-16"] },
            "window": { "workDoneProgress": true },
            "workspace": {
                "configuration": true,
                "workspaceFolders": true,
                "symbol": {
                    "dynamicRegistration": false,
                    "resolveSupport": { "properties": ["location.range"] },
                },
            },
            "textDocument": {
                "synchronization": { "dynamicRegistration": false, "didSave": false },
                "definition": nav,
                "implementation": nav,
                "references": { "dynamicRegistration": false },
            },
        },
    })
}

pub fn workspace_folders(root: &Path) -> Value {
    let name = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    json!([{ "uri": uri(root), "name": name }])
}
