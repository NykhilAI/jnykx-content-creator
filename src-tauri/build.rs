use std::{fs, path::Path};

fn main() {
    // Tauri's context macro expects an icon file even during cargo test.
    // Keep a tiny valid placeholder in the build tree until the final brand icon is added.
    let icon_dir = Path::new("icons");
    let icon_path = icon_dir.join("icon.png");
    if !icon_path.exists() {
        fs::create_dir_all(icon_dir).expect("failed to create Tauri icon directory");
        const PLACEHOLDER_PNG: &[u8] = &[
            137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1,
            8, 4, 0, 0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 252, 255, 31,
            0, 3, 3, 2, 0, 239, 163, 90, 42, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
        ];
        fs::write(&icon_path, PLACEHOLDER_PNG)
            .expect("failed to write placeholder Tauri icon");
    }

    println!("cargo:rerun-if-changed=build.rs");
    tauri_build::build()
}
