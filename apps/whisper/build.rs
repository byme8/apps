fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    build_icon::embed("../../brand/icons/whisper.svg")
}
