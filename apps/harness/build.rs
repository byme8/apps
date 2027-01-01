#[path = "build/packages.rs"]
mod packages;

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use tauri_build::{AppManifest, Attributes, WindowsAttributes};

const SERVER: &str = "server";
const PAGE_SCRIPTS: &str = "src/pages/script";
const PAGE_SCRIPT_SHARES: [&str; 2] = [
    "../../packages/ui-kit-web/src/inputMethod.ts",
    "../../packages/ui-kit-web/src/zoom/gestures.ts",
];
const PAGE_SCRIPT: &str = "src/pages/script/page.ts";
const COMMANDS: [&str; 6] = [
    "subscribe",
    "intend",
    "drag",
    "zoom",
    "upload",
    "watch_terminal",
];
const SERVER_INPUTS: [&str; 5] = [
    "src",
    "package.json",
    "bun.lock",
    "bunfig.toml",
    "tsconfig.json",
];

const WEB: &str = "web";
const WEB_INPUTS: [&str; 8] = [
    "src",
    "index.html",
    "settings.html",
    "console.html",
    "package.json",
    "bun.lock",
    "tsconfig.json",
    "vite.config.ts",
];

const KIT: &str = "../../packages/ui-kit-web";
const KIT_INPUTS: [&str; 3] = ["src", "package.json", "vite.js"];

const OLD: Duration = Duration::from_secs(24 * 60 * 60);

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build");
    bundle_server()?;
    bundle_page_script()?;
    build_web()?;
    build_icon::embed("../../brand/icons/harness.svg")?;
    let own = AppManifest::new().commands(&COMMANDS);
    let attributes = Attributes::new()
        .app_manifest(own)
        .windows_attributes(WindowsAttributes::new_without_app_manifest());
    tauri_build::try_build(attributes).map_err(|e| format!("{e:#}").into())
}

fn needs_packages(folder: &Path) -> Result<(), Box<dyn Error>> {
    let problem = if !folder.join("node_modules").is_dir() {
        "packages are missing".to_string()
    } else if let Some(name) = packages::outdated(folder) {
        format!("the installed packages are out of date ({name})")
    } else {
        return Ok(());
    };
    let folder = folder.display();
    Err(format!("{problem}; run: cd {folder} && bun install").into())
}

fn build_web() -> Result<(), Box<dyn Error>> {
    let web = Path::new(&std::env::var("CARGO_MANIFEST_DIR")?).join(WEB);
    for input in WEB_INPUTS {
        println!("cargo:rerun-if-changed={WEB}/{input}");
    }
    for input in KIT_INPUTS {
        println!("cargo:rerun-if-changed={KIT}/{input}");
    }
    needs_packages(&web)?;
    let made = PathBuf::from(std::env::var("OUT_DIR")?).join("web");
    let mut vite = bun();
    vite.current_dir(&web)
        .args(["x", "vite", "build", "--logLevel", "warn", "--emptyOutDir"])
        .arg("--outDir")
        .arg(&made);
    run(vite, "build the web app")?;
    mirror(&made, &web.join("dist"))
}

fn watch_made(file: &Path) -> Result<(), Box<dyn Error>> {
    let file_there = fs::File::options().write(true).open(file)?;
    file_there.set_modified(SystemTime::UNIX_EPOCH + OLD)?;
    println!("cargo:rerun-if-changed={}", file.display());
    Ok(())
}

fn mirror(made: &Path, kept: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(kept)?;
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(made)? {
        let entry = entry?;
        let to = kept.join(entry.file_name());
        names.insert(entry.file_name());
        if entry.file_type()?.is_dir() {
            mirror(&entry.path(), &to)?;
        } else {
            let bytes = fs::read(entry.path())?;
            if fs::read(&to).ok().as_ref() != Some(&bytes) {
                fs::write(&to, bytes)?;
            }
            watch_made(&to)?;
        }
    }
    for entry in fs::read_dir(kept)? {
        let entry = entry?;
        if names.contains(&entry.file_name()) {
            continue;
        }
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

fn bundle_server() -> Result<(), Box<dyn Error>> {
    let server = Path::new(&std::env::var("CARGO_MANIFEST_DIR")?).join(SERVER);
    for input in SERVER_INPUTS {
        println!("cargo:rerun-if-changed={SERVER}/{input}");
    }
    needs_packages(&server)?;
    let out = PathBuf::from(std::env::var("OUT_DIR")?).join("server.mjs");
    let mut bundle = bun();
    bundle
        .current_dir(&server)
        .args(["build", "src/main.ts", "--target=node", "--format=esm"])
        .arg(format!("--outfile={}", out.display()));
    run(bundle, "pack the server")
}

fn bundle_page_script() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={PAGE_SCRIPTS}");
    for share in PAGE_SCRIPT_SHARES {
        println!("cargo:rerun-if-changed={share}");
    }
    let out = PathBuf::from(std::env::var("OUT_DIR")?).join("page.js");
    let mut bundle = bun();
    bundle
        .args([
            "build",
            PAGE_SCRIPT,
            "--target=browser",
            "--format=iife",
            "--minify",
        ])
        .arg(format!("--outfile={}", out.display()));
    run(bundle, "pack the script of a page")
}

fn run(mut command: Command, what: &str) -> Result<(), Box<dyn Error>> {
    let done = command
        .output()
        .map_err(|e| format!("cannot run bun to {what}: {e}"))?;
    if done.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&done.stderr);
    let told = String::from_utf8_lossy(&done.stdout);
    Err(format!("bun could not {what}:\n{said}{told}").into())
}

#[allow(clippy::disallowed_methods)]
fn bun() -> Command {
    Command::new("bun")
}
