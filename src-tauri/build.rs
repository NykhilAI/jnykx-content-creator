use std::{fs, path::Path};

fn main() {
    // Tauri's context macro expects an RGBA icon file even during cargo test.
    // Keep a valid 1x1 placeholder until the final branded icon is added.
    let icon_dir = Path::new("icons");
    let icon_path = icon_dir.join("icon.png");
    if !icon_path.exists() {
        fs::create_dir_all(icon_dir).expect("failed to create Tauri icon directory");
        const PLACEHOLDER_PNG: &[u8] = &[
            137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1,
            8, 6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 80, 112,
            104, 248, 15, 0, 3, 68, 1, 224, 50, 170, 191, 132, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66,
            96, 130,
        ];
        fs::write(&icon_path, PLACEHOLDER_PNG).expect("failed to write placeholder Tauri icon");
    }

    println!("cargo:rerun-if-changed=build.rs");
    tauri_build::build()
}
