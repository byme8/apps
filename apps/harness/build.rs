use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

const SERVER: &str = "server";
const SERVER_INPUTS: [&str; 5] = [
    "src",
    "package.json",
    "bun.lock",
    "bunfig.toml",
    "tsconfig.json",
];

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    bundle_server()?;
    build_icon::embed("../../brand/icons/harness.svg")
}

fn bundle_server() -> Result<(), Box<dyn Error>> {
    let server = Path::new(&std::env::var("CARGO_MANIFEST_DIR")?).join(SERVER);
    for input in SERVER_INPUTS {
        println!("cargo:rerun-if-changed={SERVER}/{input}");
    }
    if !server.join("node_modules").is_dir() {
        return Err(format!(
            "the server's packages are missing; run: cd {} && bun install --frozen-lockfile",
            server.display()
        )
        .into());
    }
    let out = PathBuf::from(std::env::var("OUT_DIR")?).join("server.mjs");
    let built = bun()
        .current_dir(&server)
        .args(["build", "src/main.ts", "--target=node", "--format=esm"])
        .arg(format!("--outfile={}", out.display()))
        .output()
        .map_err(|e| format!("cannot run bun, which packs the server: {e}"))?;
    if built.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&built.stderr);
    Err(format!("bun could not pack the server:\n{said}").into())
}

#[allow(clippy::disallowed_methods)]
fn bun() -> Command {
    Command::new("bun")
}
