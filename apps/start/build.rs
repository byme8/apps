fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    build_icon::embed("../Core/brand/icons/start.svg")
}
