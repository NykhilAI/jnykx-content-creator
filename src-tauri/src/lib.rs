mod media;
mod project;

use serde::Serialize;
use std::process::Command;

#[derive(Serialize)]
struct SystemStatus {
    workspace_path: String,
    ffmpeg_available: bool,
    ai_mode: &'static str,
    app_version: &'static str,
}

#[tauri::command]
fn get_system_status() -> SystemStatus {
    let ffmpeg_available = Command::new("ffmpeg")
        .arg("-version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);

    SystemStatus {
        workspace_path: project::workspace_dir().display().to_string(),
        ffmpeg_available,
        ai_mode: "hybrid",
        app_version: env!("CARGO_PKG_VERSION"),
    }
}

#[tauri::command]
fn create_project(name: String, aspect_ratio: String) -> Result<project::ProjectSummary, String> {
    project::create_project(name, aspect_ratio)
}

#[tauri::command]
fn list_projects() -> Result<Vec<project::ProjectSummary>, String> {
    project::list_projects()
}

#[tauri::command]
fn pick_media_files() -> Option<Vec<String>> {
    rfd::FileDialog::new()
        .add_filter(
            "Media files",
            &[
                "mp4", "mov", "m4v", "mkv", "webm", "avi", "mp3", "wav", "m4a", "aac", "flac",
                "ogg", "jpg", "jpeg", "png", "webp", "tif", "tiff", "bmp",
            ],
        )
        .pick_files()
        .map(|files| {
            files
                .into_iter()
                .map(|file| file.display().to_string())
                .collect()
        })
}

#[tauri::command]
fn list_media_assets(project_id: String) -> Result<Vec<media::MediaAsset>, String> {
    media::list_assets(project_id)
}

#[tauri::command]
fn pick_media_file() -> Option<String> {
    rfd::FileDialog::new()
        .add_filter(
            "Media files",
            &[
                "mp4", "mov", "m4v", "mkv", "webm", "avi", "mp3", "wav", "m4a", "aac", "flac",
                "ogg", "jpg", "jpeg", "png", "webp", "tif", "tiff", "bmp",
            ],
        )
        .pick_file()
        .map(|file| file.display().to_string())
}

#[tauri::command]
fn relink_media_asset(
    project_id: String,
    asset_id: String,
    path: String,
) -> Result<media::MediaAsset, String> {
    media::relink_asset(project_id, asset_id, path)
}

#[tauri::command]
fn import_media_files(
    project_id: String,
    paths: Vec<String>,
    storage_mode: media::StorageMode,
) -> Result<media::ImportBatchResult, String> {
    media::import_files(project_id, paths, storage_mode)
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_system_status,
            create_project,
            list_projects,
            pick_media_files,
            list_media_assets,
            import_media_files,
            pick_media_file,
            relink_media_asset
        ])
        .setup(|_| {
            std::fs::create_dir_all(project::workspace_dir())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running JNYKX Content Creator");
}
