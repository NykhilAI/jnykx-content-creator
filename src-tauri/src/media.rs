use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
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

#[derive(Debug, Serialize)]
pub struct ImportFailure {
    pub path: String,
    pub error: String,
}

#[derive(Debug, Serialize)]
pub struct ImportBatchResult {
    pub imported: Vec<MediaAsset>,
    pub duplicates: Vec<String>,
    pub failures: Vec<ImportFailure>,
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
    let mut child = Command::new("ffprobe")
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

    let stdout = child
        .stdout
        .take()
        .ok_or("Could not capture ffprobe output.")?;
    let reader = thread::spawn(move || -> std::io::Result<(Vec<u8>, bool)> {
        let mut output = Vec::with_capacity(MAX_PROBE_OUTPUT.min(64 * 1024));
        let mut overflow = false;
        let mut buffer = [0_u8; 8192];
        let mut stream = stdout;
        loop {
            let count = stream.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            let remaining = MAX_PROBE_OUTPUT.saturating_sub(output.len());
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
            Ok(None) if started.elapsed() < PROBE_TIMEOUT => {
                thread::sleep(Duration::from_millis(25))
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
        return Err("Media probe output exceeded the 2 MiB safety limit.".into());
    }
    if !status.success() {
        return Err("ffprobe could not read this media file.".into());
    }
    Ok(output)
}

fn probe(
    path: &Path,
) -> Result<
    (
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
    ),
    String,
> {
    let output = run_ffprobe(path)?;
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

pub fn import_files(
    project_id: String,
    paths: Vec<String>,
    mode: StorageMode,
) -> Result<ImportBatchResult, String> {
    if paths.len() > 200 {
        return Err("A single import batch is limited to 200 files.".into());
    }
    let project = project_path(&project_id)?;
    let mut registry = read_registry(&project)?;
    let mut result = ImportBatchResult {
        imported: Vec::new(),
        duplicates: Vec::new(),
        failures: Vec::new(),
    };

    for raw in paths {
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
            ) = probe(&source)?;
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
                    fs::copy(&source, &destination)
                        .map_err(|e| format!("Could not copy media into project: {e}"))?;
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
            Err(error) => result.failures.push(ImportFailure { path: raw, error }),
        }
    }
    if let Err(error) = write_registry(&project, &registry) {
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
