use std::error::Error;
use std::fs::{self, File};
use std::path::Path;

use resvg::{tiny_skia, usvg};

const ICON_SOURCE: &str = "assets/icon.svg";
const ICO_SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];
const WINDOW_ICON_SIZE: u32 = 256;

fn rasterize(tree: &usvg::Tree, size: u32) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut pixmap = tiny_skia::Pixmap::new(size, size).ok_or("icon size is zero")?;
    let scale = size as f32 / tree.size().width();
    resvg::render(
        tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Ok(pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect())
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={ICON_SOURCE}");
    println!("cargo:rerun-if-changed=build.rs");

    let out_dir = std::env::var("OUT_DIR")?;
    let out_dir = Path::new(&out_dir);
    let tree = usvg::Tree::from_data(&fs::read(ICON_SOURCE)?, &usvg::Options::default())?;

    fs::write(
        out_dir.join("icon.rgba"),
        rasterize(&tree, WINDOW_ICON_SIZE)?,
    )?;

    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in ICO_SIZES {
        let image = ico::IconImage::from_rgba_data(size, size, rasterize(&tree, size)?);
        icon_dir.add_entry(ico::IconDirEntry::encode(&image)?);
    }
    let ico_path = out_dir.join("icon.ico");
    icon_dir.write(File::create(&ico_path)?)?;

    if std::env::var("CARGO_CFG_TARGET_OS")? == "windows" {
        winresource::WindowsResource::new()
            .set_icon(ico_path.to_str().ok_or("icon path is not UTF-8")?)
            .compile()?;
    }
    Ok(())
}
