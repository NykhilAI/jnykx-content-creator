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

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_system_status,
            create_project,
            list_projects
        ])
        .setup(|_| {
            std::fs::create_dir_all(project::workspace_dir())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running JNYKX Content Creator");
}
