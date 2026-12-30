#[path = "src/brand.rs"]
mod brand;
use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=src/brand.rs");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("FlashShot.ico");
    let mut icon = vec![0u8, 0, 1, 0, 1, 0, 32, 32, 0, 0, 1, 0, 32, 0];
    // ICONDIR, one entry, BITMAPINFOHEADER, color bitmap, monochrome mask.
    for v in [
        40u32 + 4096 + 128,
        22,
        40,
        32,
        64,
        0x200001,
        0,
        4096,
        0,
        0,
        0,
        0,
    ] {
        icon.extend(v.to_le_bytes());
    }
    for row in brand::pixels(false).as_chunks::<32>().0.iter().rev() {
        for px in row {
            icon.extend(px.to_le_bytes());
        }
    }
    icon.extend([0; 128]);
    fs::write(&path, icon).unwrap();
    winresource::WindowsResource::new()
        .set_icon(path.to_str().unwrap())
        .set("FileDescription", "FlashShot screen capture")
        .set("ProductName", "FlashShot")
        .set("OriginalFilename", "FlashShot.exe")
        .compile()
        .expect("Windows SDK resource compiler");
}
