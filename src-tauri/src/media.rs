use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const REGISTRY_VERSION: u32 = 1;
const MAX_PROBE_OUTPUT: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StorageMode {
    CopyIntoProject,
    ReferenceOriginal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Video,
    Audio,
    Image,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetAvailability {
    Online,
    Missing,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaAsset {
    pub id: String,
    pub display_name: String,
    pub storage_mode: StorageMode,
    pub project_relative_path: Option<String>,
    pub source_path: Option<String>,
    pub file_size_bytes: u64,
    pub sha256: String,
    pub media_kind: MediaKind,
    pub format_name: Option<String>,
    pub duration_seconds: Option<f64>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub frame_rate: Option<String>,
    pub sample_rate: Option<String>,
    pub channels: Option<u32>,
    pub imported_at_unix: u64,
    pub availability: AssetAvailability,
}

#[derive(Debug, Serialize, Deserialize)]
struct AssetRegistry {
    schema_version: u32,
    assets: Vec<MediaAsset>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportFailure {
    pub path: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportBatchResult {
    pub imported: Vec<MediaAsset>,
    pub duplicates: Vec<String>,
    pub failures: Vec<ImportFailure>,
    pub cancelled: bool,
}

#[derive(Deserialize)]
struct ProbeOutput {
    format: Option<ProbeFormat>,
    streams: Option<Vec<ProbeStream>>,
}
#[derive(Deserialize)]
struct ProbeFormat {
    format_name: Option<String>,
    duration: Option<String>,
}
#[derive(Deserialize)]
struct ProbeStream {
    codec_type: Option<String>,
    codec_name: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    r_frame_rate: Option<String>,
    sample_rate: Option<String>,
    channels: Option<u32>,
}

fn now_unix() -> Result<u64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .map_err(|e| e.to_string())
}

fn project_path(project_id: &str) -> Result<PathBuf, String> {
    if project_id.trim().is_empty() || project_id.contains('/') || project_id.contains('\\') {
        return Err("Invalid project identifier.".into());
    }
    let workspace = crate::project::workspace_dir();
    for entry in fs::read_dir(&workspace).map_err(|e| format!("Cannot read workspace: {e}"))? {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.file_type().map_err(|e| e.to_string())?.is_dir() {
            continue;
        }
        let path = entry.path();
        let bytes = match fs::read(path.join("project.json")) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let manifest: crate::project::ProjectManifest = match serde_json::from_slice(&bytes) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if manifest.id == project_id {
            return Ok(path);
        }
    }
    Err("Project not found in the local workspace.".into())
}

fn registry_path(project: &Path) -> PathBuf {
    project.join("05-Project").join("assets.json")
}

fn read_registry(project: &Path) -> Result<AssetRegistry, String> {
    let path = registry_path(project);
    if !path.exists() {
        return Ok(AssetRegistry {
            schema_version: REGISTRY_VERSION,
            assets: Vec::new(),
        });
    }
    let bytes = fs::read(path).map_err(|e| format!("Cannot read asset registry: {e}"))?;
    let registry: AssetRegistry =
        serde_json::from_slice(&bytes).map_err(|e| format!("Asset registry is invalid: {e}"))?;
    if registry.schema_version != REGISTRY_VERSION {
        return Err("Unsupported asset registry version.".into());
    }
    Ok(registry)
}

fn write_registry(project: &Path, registry: &AssetRegistry) -> Result<(), String> {
    let path = registry_path(project);
    let temp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(registry).map_err(|e| e.to_string())?;
    fs::write(&temp, bytes).map_err(|e| format!("Cannot write asset registry: {e}"))?;
    let file = fs::OpenOptions::new()
        .read(true)
        .open(&temp)
        .map_err(|e| e.to_string())?;
    file.sync_all()
        .map_err(|e| format!("Cannot flush asset registry: {e}"))?;
    fs::rename(&temp, &path).map_err(|e| format!("Cannot finalize asset registry: {e}"))?;
    Ok(())
}

fn sha256(path: &Path) -> Result<String, String> {
    for (program, args) in [("shasum", vec!["-a", "256"]), ("sha256sum", vec![])] {
        let output = Command::new(program)
            .args(args)
            .arg(path)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output();
        if let Ok(output) = output {
            if output.status.success() {
                let line = String::from_utf8_lossy(&output.stdout);
                if let Some(hash) = line.split_whitespace().next() {
                    return Ok(hash.to_ascii_lowercase());
                }
            }
        }
    }
    Err("SHA-256 utility unavailable (expected shasum or sha256sum).".into())
}

const PROBE_TIMEOUT: Duration = Duration::from_secs(20);

fn run_ffprobe(path: &Path) -> Result<Vec<u8>, String> {
    run_ffprobe_with(
        path,
        std::ffi::OsStr::new("ffprobe"),
        PROBE_TIMEOUT,
        MAX_PROBE_OUTPUT,
    )
}

fn run_ffprobe_with(
    path: &Path,
    program: &std::ffi::OsStr,
    timeout: Duration,
    max_output: usize,
) -> Result<Vec<u8>, String> {
    let mut child = Command::new(program)
        .args([
            "-v",
            "error",
            "-show_format",
            "-show_streams",
            "-of",
            "json",
        ])
        .arg(path)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not start ffprobe: {e}"))?;

    let stdout = match child.stdout.take() {
        Some(stdout) => stdout,
        None => {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Could not capture ffprobe output.".into());
        }
    };
    let reader = thread::spawn(move || -> std::io::Result<(Vec<u8>, bool)> {
        let mut output = Vec::with_capacity(max_output.min(64 * 1024));
        let mut overflow = false;
        let mut buffer = [0_u8; 8192];
        let mut stream = stdout;
        loop {
            let count = stream.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            let remaining = max_output.saturating_sub(output.len());
            let keep = remaining.min(count);
            output.extend_from_slice(&buffer[..keep]);
            if keep < count {
                overflow = true;
            }
        }
        Ok((output, overflow))
    });

    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < timeout => {
                thread::sleep(Duration::from_millis(10).min(timeout))
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return Err("ffprobe timed out while reading this media file.".into());
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return Err(format!("Could not monitor ffprobe: {error}"));
            }
        }
    };

    let (output, overflow) = reader
        .join()
        .map_err(|_| "Could not collect ffprobe output.".to_string())?
        .map_err(|e| format!("Could not read ffprobe output: {e}"))?;
    if overflow {
        return Err(format!(
            "Media probe output exceeded the {max_output} byte safety limit."
        ));
    }
    if !status.success() {
        return Err("ffprobe could not read this media file.".into());
    }
    Ok(output)
}

type ProbeMetadata = (
    MediaKind,
    Option<String>,
    Option<f64>,
    Option<String>,
    Option<String>,
    Option<u32>,
    Option<u32>,
    Option<String>,
    Option<String>,
    Option<u32>,
);

fn probe(path: &Path) -> Result<ProbeMetadata, String> {
    let output = run_ffprobe(path)?;
    parse_probe_output(&output)
}

fn parse_probe_output(output: &[u8]) -> Result<ProbeMetadata, String> {
    let parsed: ProbeOutput =
        serde_json::from_slice(&output).map_err(|e| format!("Invalid ffprobe response: {e}"))?;
    let streams = parsed.streams.unwrap_or_default();
    let video = streams
        .iter()
        .find(|s| s.codec_type.as_deref() == Some("video"));
    let audio = streams
        .iter()
        .find(|s| s.codec_type.as_deref() == Some("audio"));
    let format_name = parsed.format.as_ref().and_then(|f| f.format_name.clone());
    let video_codec_name = video.and_then(|s| s.codec_name.as_deref());
    let is_image = video_codec_name
        .is_some_and(|codec| ["mjpeg", "png", "webp", "bmp", "tiff", "gif"].contains(&codec))
        || format_name.as_deref().is_some_and(|format| {
            [
                "image2",
                "png_pipe",
                "jpeg_pipe",
                "webp_pipe",
                "bmp_pipe",
                "tiff_pipe",
                "gif",
            ]
            .iter()
            .any(|name| format.split(',').any(|part| part == *name))
        });
    let kind = if is_image {
        MediaKind::Image
    } else if video.is_some() {
        MediaKind::Video
    } else if audio.is_some() {
        MediaKind::Audio
    } else {
        MediaKind::Unknown
    };
    let duration = parsed
        .format
        .as_ref()
        .and_then(|f| f.duration.as_ref())
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v >= 0.0);
    Ok((
        kind,
        format_name,
        duration,
        video.and_then(|s| s.codec_name.clone()),
        audio.and_then(|s| s.codec_name.clone()),
        video.and_then(|s| s.width),
        video.and_then(|s| s.height),
        video.and_then(|s| s.r_frame_rate.clone()),
        audio.and_then(|s| s.sample_rate.clone()),
        audio.and_then(|s| s.channels),
    ))
}

pub fn list_assets(project_id: String) -> Result<Vec<MediaAsset>, String> {
    let project = project_path(&project_id)?;
    let mut registry = read_registry(&project)?;
    for asset in &mut registry.assets {
        let exists = match &asset.storage_mode {
            StorageMode::ReferenceOriginal => asset
                .source_path
                .as_ref()
                .is_some_and(|p| Path::new(p).is_file()),
            StorageMode::CopyIntoProject => asset
                .project_relative_path
                .as_ref()
                .is_some_and(|p| project.join(p).is_file()),
        };
        asset.availability = if exists {
            AssetAvailability::Online
        } else {
            AssetAvailability::Missing
        };
    }
    Ok(registry.assets)
}

pub fn relink_asset(
    project_id: String,
    asset_id: String,
    candidate_path: String,
) -> Result<MediaAsset, String> {
    let project = project_path(&project_id)?;
    let mut registry = read_registry(&project)?;
    let asset = registry
        .assets
        .iter_mut()
        .find(|asset| asset.id == asset_id)
        .ok_or("Media asset was not found in this project.")?;
    if asset.storage_mode != StorageMode::ReferenceOriginal {
        return Err("Only externally referenced assets can be relinked.".into());
    }
    let candidate = PathBuf::from(candidate_path);
    let metadata = fs::symlink_metadata(&candidate)
        .map_err(|error| format!("Cannot access selected file: {error}"))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("Choose a regular file, not a folder or symbolic link.".into());
    }
    let canonical = fs::canonicalize(&candidate)
        .map_err(|error| format!("Cannot resolve selected file: {error}"))?;
    let candidate_hash = sha256(&canonical)?;
    if candidate_hash != asset.sha256 {
        return Err("The selected file does not match the missing asset (SHA-256 differs).".into());
    }
    asset.source_path = Some(canonical.display().to_string());
    asset.availability = AssetAvailability::Online;
    let updated = asset.clone();
    write_registry(&project, &registry)?;
    Ok(updated)
}

pub fn remove_assets(project_id: String, asset_ids: Vec<String>) -> Result<usize, String> {
    let project = project_path(&project_id)?;
    remove_assets_from_project(&project, asset_ids)
}

fn remove_assets_from_project(project: &Path, asset_ids: Vec<String>) -> Result<usize, String> {
    if asset_ids.is_empty() {
        return Ok(0);
    }
    if asset_ids.len() > 200 {
        return Err("Remove at most 200 assets at a time.".into());
    }
    let mut registry = read_registry(project)?;
    let requested: std::collections::HashSet<&str> = asset_ids.iter().map(String::as_str).collect();
    let mut retained = Vec::with_capacity(registry.assets.len());
    let mut removed = Vec::new();

    for asset in registry.assets.drain(..) {
        if requested.contains(asset.id.as_str()) {
            removed.push(asset);
        } else {
            retained.push(asset);
        }
    }
    if removed.is_empty() {
        return Ok(0);
    }

    registry.assets = retained;
    write_registry(project, &registry)?;

    let mut cleanup_errors = Vec::new();
    for asset in &removed {
        if asset.storage_mode != StorageMode::CopyIntoProject {
            continue;
        }
        let Some(relative) = asset.project_relative_path.as_deref() else {
            continue;
        };
        let relative_path = Path::new(relative);
        let mut components = relative_path.components();
        let safe_location = matches!(components.next(), Some(std::path::Component::Normal(folder)) if folder == "01-Source")
            && matches!(components.next(), Some(std::path::Component::Normal(_)))
            && components.next().is_none();
        if !safe_location {
            cleanup_errors.push(format!("{}: unsafe project path; file was not deleted", asset.display_name));
            continue;
        }
        let target = project.join(relative_path);
        match fs::symlink_metadata(&target) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
                cleanup_errors.push(format!("{}: not a regular file; file was not deleted", asset.display_name));
            }
            Ok(_) => {
                if let Err(error) = fs::remove_file(&target) {
                    cleanup_errors.push(format!("{}: {error}", asset.display_name));
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => cleanup_errors.push(format!("{}: {error}", asset.display_name)),
        }
    }

    if cleanup_errors.is_empty() {
        Ok(removed.len())
    } else {
        Err(format!(
            "Removed {} asset record(s), but some project copies could not be deleted: {}",
            removed.len(),
            cleanup_errors.join("; ")
        ))
    }
}

pub fn import_files_with_control<F>(
    project_id: String,
    paths: Vec<String>,
    mode: StorageMode,
    cancel: Arc<AtomicBool>,
    on_progress: F,
) -> Result<ImportBatchResult, String>
where
    F: FnMut(usize, usize, &str, &str),
{
    let project = project_path(&project_id)?;
    import_files_into_controlled(&project, paths, mode, probe, write_registry, || {
        cancel.load(Ordering::Relaxed)
    }, on_progress)
}

#[cfg(test)]
fn import_files_into<F>(
    project: &Path,
    paths: Vec<String>,
    mode: StorageMode,
    probe_media: F,
) -> Result<ImportBatchResult, String>
where
    F: Fn(&Path) -> Result<ProbeMetadata, String>,
{
    import_files_into_controlled(project, paths, mode, probe_media, write_registry, || false, |_, _, _, _| {})
}

#[cfg(test)]
fn import_files_into_with_writer<F, W>(
    project: &Path,
    paths: Vec<String>,
    mode: StorageMode,
    probe_media: F,
    persist_registry: W,
) -> Result<ImportBatchResult, String>
where
    F: Fn(&Path) -> Result<ProbeMetadata, String>,
    W: Fn(&Path, &AssetRegistry) -> Result<(), String>,
{
    import_files_into_controlled(project, paths, mode, probe_media, persist_registry, || false, |_, _, _, _| {})
}

fn import_files_into_controlled<F, W, C, P>(
    project: &Path,
    paths: Vec<String>,
    mode: StorageMode,
    probe_media: F,
    persist_registry: W,
    should_cancel: C,
    mut on_progress: P,
) -> Result<ImportBatchResult, String>
where
    F: Fn(&Path) -> Result<ProbeMetadata, String>,
    W: Fn(&Path, &AssetRegistry) -> Result<(), String>,
    C: Fn() -> bool,
    P: FnMut(usize, usize, &str, &str),
{
    if paths.len() > 200 {
        return Err("A single import batch is limited to 200 files.".into());
    }
    let mut registry = read_registry(project)?;
    let mut result = ImportBatchResult {
        imported: Vec::new(),
        duplicates: Vec::new(),
        failures: Vec::new(),
        cancelled: false,
    };
    let total = paths.len();

    for (index, raw) in paths.into_iter().enumerate() {
        if should_cancel() {
            result.cancelled = true;
            break;
        }
        let display_name = Path::new(&raw)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Unknown file".into());
        on_progress(index + 1, total, &display_name, "processing");
        let attempt = (|| -> Result<Option<MediaAsset>, String> {
            let source = PathBuf::from(&raw);
            let meta =
                fs::symlink_metadata(&source).map_err(|e| format!("Cannot access file: {e}"))?;
            if meta.file_type().is_symlink() || !meta.is_file() {
                return Err(
                    "Only regular files are supported; folders and symbolic links are rejected."
                        .into(),
                );
            }
            let source = fs::canonicalize(&source)
                .map_err(|e| format!("Cannot resolve source path: {e}"))?;
            let size = meta.len();
            let hash = sha256(&source)?;
            if registry.assets.iter().any(|a| a.sha256 == hash) {
                return Ok(None);
            }
            let (
                kind,
                format,
                duration,
                vcodec,
                acodec,
                width,
                height,
                frame_rate,
                sample_rate,
                channels,
            ) = probe_media(&source)?;
            let id = format!(
                "{}-{}",
                now_unix()?,
                registry.assets.len() + result.imported.len() + 1
            );
            let (relative, source_ref) = match &mode {
                StorageMode::CopyIntoProject => {
                    let filename = source
                        .file_name()
                        .ok_or("Source filename is invalid.")?
                        .to_string_lossy();
                    let safe_name: String = filename
                        .chars()
                        .map(|c| {
                            if c.is_control() || c == '/' || c == ':' {
                                '_'
                            } else {
                                c
                            }
                        })
                        .collect();
                    let stored = format!("{id}-{safe_name}");
                    let destination = project.join("01-Source").join(&stored);
                    if let Err(error) = fs::copy(&source, &destination) {
                        let _ = fs::remove_file(&destination);
                        return Err(format!("Could not copy media into project: {error}"));
                    }
                    let copied_hash = match sha256(&destination) {
                        Ok(value) => value,
                        Err(error) => {
                            let _ = fs::remove_file(&destination);
                            return Err(error);
                        }
                    };
                    if copied_hash != hash {
                        let _ = fs::remove_file(&destination);
                        return Err("Copied file hash did not match the source.".into());
                    }
                    (Some(format!("01-Source/{stored}")), None)
                }
                StorageMode::ReferenceOriginal => (None, Some(source.display().to_string())),
            };
            Ok(Some(MediaAsset {
                id,
                display_name: source
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
                storage_mode: mode.clone(),
                project_relative_path: relative,
                source_path: source_ref,
                file_size_bytes: size,
                sha256: hash,
                media_kind: kind,
                format_name: format,
                duration_seconds: duration,
                video_codec: vcodec,
                audio_codec: acodec,
                width,
                height,
                frame_rate,
                sample_rate,
                channels,
                imported_at_unix: now_unix()?,
                availability: AssetAvailability::Online,
            }))
        })();
        match attempt {
            Ok(Some(asset)) => {
                registry.assets.push(asset.clone());
                result.imported.push(asset);
            }
            Ok(None) => result.duplicates.push(raw),
            Err(error) => result.failures.push(ImportFailure { path: raw.clone(), error }),
        }
        on_progress(index + 1, total, &display_name, "completed");
    }
    if let Err(error) = persist_registry(project, &registry) {
        for asset in &result.imported {
            if let Some(relative_path) = &asset.project_relative_path {
                let _ = fs::remove_file(project.join(relative_path));
            }
        }
        return Err(error);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_project() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("jnykx-media-test-{}-{nonce}", std::process::id()));
        fs::create_dir_all(path.join("05-Project")).unwrap();
        fs::create_dir_all(path.join("01-Source")).unwrap();
        path
    }

    #[test]
    fn new_project_reads_an_empty_versioned_registry() {
        let project = temporary_project();
        let registry = read_registry(&project).unwrap();
        assert_eq!(registry.schema_version, REGISTRY_VERSION);
        assert!(registry.assets.is_empty());
        fs::remove_dir_all(project).unwrap();
    }

    #[test]
    fn registry_write_round_trips_schema_version_and_assets() {
        let project = temporary_project();
        let registry = AssetRegistry {
            schema_version: REGISTRY_VERSION,
            assets: Vec::new(),
        };
        write_registry(&project, &registry).unwrap();
        let loaded = read_registry(&project).unwrap();
        assert_eq!(loaded.schema_version, REGISTRY_VERSION);
        assert!(loaded.assets.is_empty());
        assert!(registry_path(&project).is_file());
        fs::remove_dir_all(project).unwrap();
    }

    #[test]
    fn registry_rejects_unknown_schema_versions() {
        let project = temporary_project();
        fs::write(
            registry_path(&project),
            br#"{"schema_version":99,"assets":[]}"#,
        )
        .unwrap();
        let error = read_registry(&project).unwrap_err();
        assert!(error.contains("Unsupported asset registry version"));
        fs::remove_dir_all(project).unwrap();
    }

    #[test]
    fn ffprobe_fixture_extracts_video_and_audio_metadata() {
        let fixture = br#"{
            "format": {"format_name": "mov,mp4,m4a", "duration": "2.500"},
            "streams": [
                {"codec_type": "video", "codec_name": "h264", "width": 1920, "height": 1080, "r_frame_rate": "30000/1001"},
                {"codec_type": "audio", "codec_name": "aac", "sample_rate": "48000", "channels": 2}
            ]
        }"#;
        let metadata = parse_probe_output(fixture).unwrap();
        assert!(matches!(metadata.0, MediaKind::Video));
        assert_eq!(metadata.1.as_deref(), Some("mov,mp4,m4a"));
        assert_eq!(metadata.2, Some(2.5));
        assert_eq!(metadata.3.as_deref(), Some("h264"));
        assert_eq!(metadata.4.as_deref(), Some("aac"));
        assert_eq!(metadata.5, Some(1920));
        assert_eq!(metadata.6, Some(1080));
        assert_eq!(metadata.7.as_deref(), Some("30000/1001"));
        assert_eq!(metadata.8.as_deref(), Some("48000"));
        assert_eq!(metadata.9, Some(2));
    }

    #[test]
    fn ffprobe_fixture_classifies_audio_only_media() {
        let fixture = br#"{
            "format": {"format_name": "wav", "duration": "1.25"},
            "streams": [{"codec_type": "audio", "codec_name": "pcm_s16le", "sample_rate": "44100", "channels": 1}]
        }"#;
        let metadata = parse_probe_output(fixture).unwrap();
        assert!(matches!(metadata.0, MediaKind::Audio));
        assert_eq!(metadata.4.as_deref(), Some("pcm_s16le"));
        assert_eq!(metadata.8.as_deref(), Some("44100"));
        assert_eq!(metadata.9, Some(1));
    }

    #[test]
    fn ffprobe_fixture_classifies_still_images() {
        let fixture = br#"{
            "format": {"format_name": "png_pipe"},
            "streams": [{"codec_type": "video", "codec_name": "png", "width": 640, "height": 480}]
        }"#;
        let metadata = parse_probe_output(fixture).unwrap();
        assert!(matches!(metadata.0, MediaKind::Image));
        assert_eq!(metadata.5, Some(640));
        assert_eq!(metadata.6, Some(480));
    }

    #[test]
    fn ffprobe_fixture_rejects_invalid_json_and_ignores_invalid_duration() {
        assert!(parse_probe_output(b"not-json").is_err());
        let fixture = br#"{"format":{"duration":"NaN"},"streams":[]}"#;
        let metadata = parse_probe_output(fixture).unwrap();
        assert!(matches!(metadata.0, MediaKind::Unknown));
        assert_eq!(metadata.2, None);
    }

    fn fixture_probe(path: &Path) -> Result<ProbeMetadata, String> {
        if path.file_name().is_some_and(|name| name == "bad-probe.mp4") {
            return Err("Fixture probe rejected this media file.".into());
        }
        Ok((
            MediaKind::Video,
            Some("fixture".into()),
            Some(1.0),
            Some("h264".into()),
            Some("aac".into()),
            Some(1280),
            Some(720),
            Some("30/1".into()),
            Some("48000".into()),
            Some(2),
        ))
    }

    #[test]
    fn copy_import_preserves_source_and_persists_verified_project_copy() {
        let project = temporary_project();
        let source = project.join("source clip.mp4");
        fs::write(&source, b"deterministic media bytes").unwrap();
        let source_hash = sha256(&source).unwrap();

        let result = import_files_into(
            &project,
            vec![source.display().to_string()],
            StorageMode::CopyIntoProject,
            fixture_probe,
        )
        .unwrap();

        assert_eq!(result.imported.len(), 1);
        assert!(result.duplicates.is_empty());
        assert!(result.failures.is_empty());
        assert_eq!(sha256(&source).unwrap(), source_hash);

        let asset = &result.imported[0];
        assert_eq!(asset.sha256, source_hash);
        assert_eq!(asset.storage_mode, StorageMode::CopyIntoProject);
        assert_eq!(asset.display_name, "source clip.mp4");
        let relative = asset.project_relative_path.as_ref().unwrap();
        let copied = project.join(relative);
        assert!(copied.is_file());
        assert_eq!(sha256(&copied).unwrap(), source_hash);
        assert!(asset.source_path.is_none());

        let registry = read_registry(&project).unwrap();
        assert_eq!(registry.assets.len(), 1);
        assert_eq!(registry.assets[0].sha256, source_hash);
        fs::remove_dir_all(project).unwrap();
    }

    #[test]
    fn reference_import_registers_canonical_source_without_copying() {
        let project = temporary_project();
        let source = project.join("external audio.wav");
        fs::write(&source, b"reference media bytes").unwrap();
        let canonical = fs::canonicalize(&source).unwrap();

        let result = import_files_into(
            &project,
            vec![source.display().to_string()],
            StorageMode::ReferenceOriginal,
            fixture_probe,
        )
        .unwrap();

        assert_eq!(result.imported.len(), 1);
        let asset = &result.imported[0];
        assert_eq!(asset.storage_mode, StorageMode::ReferenceOriginal);
        assert_eq!(
            asset.source_path.as_deref(),
            Some(canonical.to_str().unwrap())
        );
        assert!(asset.project_relative_path.is_none());
        assert!(source.is_file());
        assert_eq!(fs::read(&source).unwrap(), b"reference media bytes");
        assert_eq!(fs::read_dir(project.join("01-Source")).unwrap().count(), 0);
        fs::remove_dir_all(project).unwrap();
    }

    #[test]
    fn import_batch_skips_duplicate_content_and_continues_after_file_failures() {
        let project = temporary_project();
        let first = project.join("first.mp4");
        let duplicate = project.join("renamed-copy.mov");
        let folder = project.join("not-a-file");
        let bad_probe = project.join("bad-probe.mp4");
        fs::write(&first, b"same content").unwrap();
        fs::write(&duplicate, b"same content").unwrap();
        fs::write(&bad_probe, b"valid file bytes but invalid media").unwrap();
        fs::create_dir_all(&folder).unwrap();
        let missing = project.join("missing.mp4");

        let result = import_files_into(
            &project,
            vec![
                first.display().to_string(),
                duplicate.display().to_string(),
                bad_probe.display().to_string(),
                missing.display().to_string(),
                folder.display().to_string(),
            ],
            StorageMode::CopyIntoProject,
            fixture_probe,
        )
        .unwrap();

        assert_eq!(result.imported.len(), 1);
        assert_eq!(result.duplicates, vec![duplicate.display().to_string()]);
        assert_eq!(result.failures.len(), 3);
        assert!(result
            .failures
            .iter()
            .any(|failure| failure.path == bad_probe.display().to_string()));
        assert!(result
            .failures
            .iter()
            .any(|failure| failure.path == missing.display().to_string()));
        assert!(result
            .failures
            .iter()
            .any(|failure| failure.path == folder.display().to_string()));
        assert_eq!(read_registry(&project).unwrap().assets.len(), 1);
        assert_eq!(fs::read_dir(project.join("01-Source")).unwrap().count(), 1);
        fs::remove_dir_all(project).unwrap();
    }

    #[test]
    fn import_progress_reports_each_file_start_and_completion() {
        let project = temporary_project();
        let first = project.join("progress-first.mp4");
        let second = project.join("progress-second.mp4");
        fs::write(&first, b"first progress bytes").unwrap();
        fs::write(&second, b"second progress bytes").unwrap();
        let mut events = Vec::new();

        let result = import_files_into_controlled(
            &project,
            vec![first.display().to_string(), second.display().to_string()],
            StorageMode::ReferenceOriginal,
            fixture_probe,
            write_registry,
            || false,
            |completed, total, current_file, phase| {
                events.push((completed, total, current_file.to_string(), phase.to_string()));
            },
        )
        .unwrap();

        assert_eq!(result.imported.len(), 2);
        assert_eq!(events.len(), 4);
        assert_eq!(events[0].0, 1);
        assert_eq!(events[0].1, 2);
        assert_eq!(events[0].3, "processing");
        assert_eq!(events[1].3, "completed");
        assert_eq!(events[2].0, 2);
        assert_eq!(events[2].3, "processing");
        assert_eq!(events[3].3, "completed");

        fs::remove_dir_all(project).unwrap();
    }

    #[test]
    fn copy_import_cancellation_keeps_completed_files_and_skips_remaining_files() {
        let project = temporary_project();
        let first = project.join("first-cancel.mp4");
        let second = project.join("second-cancel.mp4");
        fs::write(&first, b"first media bytes").unwrap();
        fs::write(&second, b"second media bytes").unwrap();
        let cancel = Arc::new(AtomicBool::new(false));
        let probe_cancel = cancel.clone();

        let result = import_files_into_controlled(
            &project,
            vec![first.display().to_string(), second.display().to_string()],
            StorageMode::CopyIntoProject,
            move |path| {
                let metadata = fixture_probe(path)?;
                probe_cancel.store(true, Ordering::Relaxed);
                Ok(metadata)
            },
            write_registry,
            || cancel.load(Ordering::Relaxed),
            |_, _, _, _| {},
        )
        .unwrap();

        assert!(result.cancelled);
        assert_eq!(result.imported.len(), 1);
        assert!(result.failures.is_empty());
        assert_eq!(read_registry(&project).unwrap().assets.len(), 1);
        assert_eq!(fs::read_dir(project.join("01-Source")).unwrap().count(), 1);
        assert!(first.is_file());
        assert!(second.is_file());

        fs::remove_dir_all(project).unwrap();
    }

    #[test]
    fn copy_import_cleans_up_project_copies_when_registry_write_fails() {
        let project = temporary_project();
        let source = project.join("registry-failure-source.mp4");
        fs::write(&source, b"media bytes for registry failure").unwrap();

        let error = import_files_into_with_writer(
            &project,
            vec![source.display().to_string()],
            StorageMode::CopyIntoProject,
            fixture_probe,
            |_project, _registry| Err("Fixture registry write failure.".into()),
        )
        .unwrap_err();

        assert!(error.contains("Fixture registry write failure"));
        assert!(source.is_file());
        assert_eq!(fs::read_dir(project.join("01-Source")).unwrap().count(), 0);
        assert!(!registry_path(&project).exists());

        fs::remove_dir_all(project).unwrap();
    }

    #[cfg(unix)]
    fn executable_script(project: &Path, name: &str, script: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = project.join(name);
        fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&path, permissions).unwrap();
        path
    }

    #[cfg(unix)]
    #[test]
    fn ffprobe_process_is_killed_after_timeout() {
        let project = temporary_project();
        let script = executable_script(&project, "slow-probe", "exec sleep 2");
        let started = Instant::now();
        let error = run_ffprobe_with(
            Path::new("unused-media-fixture"),
            script.as_os_str(),
            Duration::from_millis(80),
            1024,
        )
        .unwrap_err();
        assert!(error.contains("timed out"));
        assert!(started.elapsed() < Duration::from_secs(1));
        fs::remove_dir_all(project).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn ffprobe_process_rejects_output_over_the_configured_limit() {
        let project = temporary_project();
        let script = executable_script(&project, "large-probe", "exec head -c 1024 /dev/zero");
        let error = run_ffprobe_with(
            Path::new("unused-media-fixture"),
            script.as_os_str(),
            Duration::from_secs(2),
            64,
        )
        .unwrap_err();
        assert!(error.contains("exceeded the 64 byte safety limit"));
        fs::remove_dir_all(project).unwrap();
    }

    #[test]
    fn removing_assets_deletes_project_copies_but_preserves_originals() {
        let project = temporary_project();
        let copied_source = project.join("copied-source.mp4");
        let referenced_source = project.join("external-source.wav");
        fs::write(&copied_source, b"copied source bytes").unwrap();
        fs::write(&referenced_source, b"external original bytes").unwrap();

        let copied = import_files_into(
            &project,
            vec![copied_source.display().to_string()],
            StorageMode::CopyIntoProject,
            fixture_probe,
        )
        .unwrap()
        .imported
        .remove(0);
        let referenced = import_files_into(
            &project,
            vec![referenced_source.display().to_string()],
            StorageMode::ReferenceOriginal,
            fixture_probe,
        )
        .unwrap()
        .imported
        .remove(0);
        let copied_path = project.join(copied.project_relative_path.as_ref().unwrap());

        let removed = remove_assets_from_project(
            &project,
            vec![copied.id.clone(), referenced.id.clone()],
        )
        .unwrap();

        assert_eq!(removed, 2);
        assert!(!copied_path.exists());
        assert!(copied_source.is_file());
        assert!(referenced_source.is_file());
        assert!(read_registry(&project).unwrap().assets.is_empty());
        fs::remove_dir_all(project).unwrap();
    }

    #[test]
    fn storage_modes_use_stable_snake_case_values() {
        assert_eq!(
            serde_json::to_string(&StorageMode::CopyIntoProject).unwrap(),
            "\"copy_into_project\""
        );
        assert_eq!(
            serde_json::to_string(&StorageMode::ReferenceOriginal).unwrap(),
            "\"reference_original\""
        );
    }
}
