mod media;
mod project;

use serde::Serialize;
use std::{
    collections::HashMap,
    process::Command,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
};
use tauri::{AppHandle, Emitter, State};

#[derive(Clone, Default)]
struct ImportJobs(Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>);

#[derive(Serialize, Clone)]
struct MediaImportProgressEvent {
    job_id: String,
    total: usize,
    completed: usize,
    current_file: String,
    phase: String,
}

#[derive(Serialize, Clone)]
struct MediaImportFinishedEvent {
    job_id: String,
    result: Option<media::ImportBatchResult>,
    error: Option<String>,
}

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
fn remove_media_assets(project_id: String, asset_ids: Vec<String>) -> Result<usize, String> {
    media::remove_assets(project_id, asset_ids)
}

#[tauri::command]
fn start_import_media_files(
    app: AppHandle,
    jobs: State<'_, ImportJobs>,
    job_id: String,
    project_id: String,
    paths: Vec<String>,
    storage_mode: media::StorageMode,
) -> Result<(), String> {
    if job_id.trim().is_empty() || job_id.len() > 128 {
        return Err("Invalid import job identifier.".into());
    }
    if paths.is_empty() || paths.len() > 200 {
        return Err("Choose between 1 and 200 media files.".into());
    }

    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut active = jobs.0.lock().map_err(|_| "Import job registry is unavailable.")?;
        if active.contains_key(&job_id) {
            return Err("An import job with this identifier already exists.".into());
        }
        active.insert(job_id.clone(), cancel.clone());
    }

    let active_jobs = jobs.0.clone();
    thread::spawn(move || {
        let progress_app = app.clone();
        let progress_job_id = job_id.clone();
        let result = media::import_files_with_control(
            project_id,
            paths,
            storage_mode,
            cancel,
            move |completed, total, current_file, phase| {
                let _ = progress_app.emit(
                    "media-import-progress",
                    MediaImportProgressEvent {
                        job_id: progress_job_id.clone(),
                        total,
                        completed,
                        current_file: current_file.to_string(),
                        phase: phase.to_string(),
                    },
                );
            },
        );

        let finished = match result {
            Ok(result) => MediaImportFinishedEvent {
                job_id: job_id.clone(),
                result: Some(result),
                error: None,
            },
            Err(error) => MediaImportFinishedEvent {
                job_id: job_id.clone(),
                result: None,
                error: Some(error),
            },
        };
        let _ = app.emit("media-import-finished", finished);
        if let Ok(mut active) = active_jobs.lock() {
            active.remove(&job_id);
        }
    });
    Ok(())
}

#[tauri::command]
fn cancel_media_import(jobs: State<'_, ImportJobs>, job_id: String) -> Result<bool, String> {
    let active = jobs.0.lock().map_err(|_| "Import job registry is unavailable.")?;
    if let Some(cancel) = active.get(&job_id) {
        cancel.store(true, Ordering::Relaxed);
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn run() {
    tauri::Builder::default()
        .manage(ImportJobs::default())
        .invoke_handler(tauri::generate_handler![
            get_system_status,
            create_project,
            list_projects,
            pick_media_files,
            list_media_assets,
            remove_media_assets,
            start_import_media_files,
            cancel_media_import,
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
