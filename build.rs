use std::{env, fs::File, path::PathBuf};

// Generates a multi-size .ico from assets/icon.png at build time and embeds it
// as the executable icon. Keeping the .ico generated (instead of committed)
// means assets/icon.png stays the single source of truth for the app icon.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.png");
    println!("cargo:rerun-if-changed=build.rs");

    // The Windows resource only applies to Windows targets.
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let png_path = manifest_dir.join("assets").join("icon.png");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let ico_path = out_dir.join("icon.ico");

    let source = image::open(&png_path)
        .expect("failed to open assets/icon.png")
        .to_rgba8();

    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16u32, 32, 48, 64, 128, 256] {
        let resized =
            image::imageops::resize(&source, size, size, image::imageops::FilterType::Lanczos3);
        let entry = ico::IconImage::from_rgba_data(size, size, resized.into_raw());
        icon_dir.add_entry(ico::IconDirEntry::encode(&entry).expect("failed to encode icon entry"));
    }

    let file = File::create(&ico_path).expect("failed to create icon.ico");
    icon_dir.write(file).expect("failed to write icon.ico");

    let mut res = winresource::WindowsResource::new();
    res.set_icon(ico_path.to_str().expect("icon path is not valid UTF-8"));
    res.compile()
        .expect("failed to compile the Windows icon resource");
}
