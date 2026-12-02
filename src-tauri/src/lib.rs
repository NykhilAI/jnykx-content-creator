use serde::Serialize;
use std::{fs, path::PathBuf};
use tauri::Manager;

#[derive(Serialize)]
struct SystemStatus {
    workspace_path: String,
    ffmpeg_available: bool,
    ai_mode: &'static str,
}
fn workspace_dir() -> PathBuf {
    dirs::document_dir().unwrap_or_else(|| dirs::home_dir().unwrap_or_default()).join("JNYKX Content Creator")
}
#[tauri::command]
fn get_system_status() -> SystemStatus {
    let ffmpeg = std::process::Command::new("ffmpeg").arg("-version").output().is_ok();
    SystemStatus { workspace_path: workspace_dir().display().to_string(), ffmpeg_available: ffmpeg, ai_mode: "hybrid" }
}
#[tauri::command]
fn create_project(name: String, aspect_ratio: String) -> Result<String,String> {
    let name=name.trim();
    if name.is_empty(){return Err("Project name cannot be empty.".into())}
    let path=workspace_dir().join(name);
    for folder in ["01-Source","02-Audio","03-Graphics","04-Exports","05-Project"] {
        fs::create_dir_all(path.join(folder)).map_err(|e|e.to_string())?;
    }
    let manifest=serde_json::json!({"name":name,"aspect_ratio":aspect_ratio,"created_by":"JNYKX Content Creator","version":1});
    fs::write(path.join("project.json"),serde_json::to_vec_pretty(&manifest).unwrap()).map_err(|e|e.to_string())?;
    Ok(path.display().to_string())
}
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_system_status,create_project])
        .setup(|_| { let _=fs::create_dir_all(workspace_dir()); Ok(()) })
        .run(tauri::generate_context!()).expect("error while running JNYKX Content Creator");
}