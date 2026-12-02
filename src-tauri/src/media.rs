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
