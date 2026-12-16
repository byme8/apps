use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/file-icons");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut icons: Vec<(String, PathBuf)> = Vec::new();
    if env::var_os("CARGO_FEATURE_FILE_ICONS").is_some() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "svg") {
                let id = path.file_stem().unwrap().to_string_lossy().into_owned();
                icons.push((id, path));
            }
        }
    }
    icons.sort();
    let mut out = String::from("pub static ICONS: &[(&str, &[u8])] = &[\n");
    for (id, path) in &icons {
        writeln!(
            out,
            "    ({id:?}, include_bytes!({:?})),",
            path.display().to_string()
        )
        .unwrap();
    }
    out.push_str("];\n");
    let target = PathBuf::from(env::var("OUT_DIR").unwrap()).join("file_icons_bytes.rs");
    fs::write(target, out).unwrap();
}
