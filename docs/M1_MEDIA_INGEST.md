# M1 — Media Ingest Foundation

**Status:** In progress — first implementation slice  
**Parent milestone:** M1 — Media Ingest  
**Branch:** `feature/m1-media-ingest-v1`  
**Depends on:** M0 project lifecycle and native command boundary

## Outcome

A user can add video, audio and still-image files to a JNYKX project, inspect trustworthy technical metadata, see the assets in a media bin, and reopen the project without losing the asset references. Import must never modify the source file.

This milestone is not a video editor, proxy system or AI scene analyser. Those depend on a stable asset registry.

## Scope for the first vertical slice

1. Open a native multi-file picker from the desktop app.
2. Accept common video, audio and still-image formats; do not trust file extensions as proof of validity.
3. Offer two explicit storage modes per import:
   - **Copy into project** — copy bytes into `01-Source/`, preserving the original filename where safe and generating a stable asset ID.
   - **Reference original location** — leave bytes in place and store a canonical source reference; show missing/offline status if it later disappears.
4. Probe each selected file using `ffprobe` (part of FFmpeg) and record available streams and metadata.
5. Register successful assets in a versioned project asset manifest.
6. Display imported assets in a searchable/filterable media bin with a basic thumbnail or type placeholder.
7. Report per-file success/failure; one bad file must not cancel the rest of the batch.
8. Support cancellation and safe cleanup of incomplete copies/temp files.

## Metadata model

Store metadata only when the probe reports it. Do not invent defaults for missing technical values.

- Stable asset ID (UUID)
- Original display name
- Storage mode: project copy or external reference
- Project-relative path for copied assets; canonical source path for external references
- File size in bytes and content hash (SHA-256)
- Media kind: video, audio, image, or unknown
- Container/format and codec names
- Duration as rational time or integer time-base units where available
- Width, height, frame rate and rotation for video/image streams when available
- Audio sample rate, channel count and channel layout when available
- Import timestamp and probe status
- Availability state: online, missing, probing, or failed

Use integer/rational time representations for authoritative timing. Floating-point seconds may be included only as display convenience.

## Persistence and compatibility

- Add an asset registry document under `05-Project/` (for example, `assets.json`) with an explicit schema version.
- Keep project manifest changes backward-compatible with M0 projects.
- Write registry updates atomically: write a temporary file, validate/flush it, then replace the prior registry.
- Never use filenames as asset IDs.
- Detect duplicate content by SHA-256; offer reuse/linking rather than silently importing duplicate bytes.
- On project open, validate registry structure and mark missing external references; do not delete records automatically.

## Native architecture

React owns picker invocation, selection state, progress display and media-bin presentation. Rust owns file validation, path policy, copying, hashing, probing, registry writes and cleanup.

Suggested native service boundaries:

- `MediaImportService`: validates requests and coordinates batch imports.
- `MediaProbe`: invokes `ffprobe` with argument arrays (never shell-interpolated user input) and parses JSON output.
- `AssetRegistry`: versioned read/write, duplicate detection and migrations.
- `ImportJob`: per-file state, progress, cancellation and structured errors.

Use a maintained Tauri v2 dialog plugin or an equivalent native picker integration; add only the minimum required capability/permissions. Do not expose unrestricted filesystem access to the webview.

## User experience

- Import button and drag/drop entry point (drag/drop can follow after picker works).
- Explicit storage choice with a clear explanation of disk usage vs external-drive dependency.
- Per-file rows: filename, detected type, duration/dimensions when applicable, status and actionable error.
- Batch summary: imported, skipped duplicates and failed.
- Missing external media is visible and can be relinked in a later M1 increment.
- Unsupported/corrupt files produce a clear per-file message.
- Large files must not block the UI; work runs asynchronously and supports cancellation.

## Security and privacy

- Canonicalise and validate paths in Rust.
- Reject directories, symlinks escaping approved roots and special files in the initial slice.
- Never build shell command strings from paths; pass each argument separately.
- Apply timeouts and output-size limits to `ffprobe`.
- Do not upload media to cloud services. M1 is local-only.
- Do not log full file contents, secrets or unnecessary absolute paths.
- Preserve source bytes; verify copied file size/hash after copy.

## Test fixtures and acceptance criteria

Create small deterministic fixtures covering:
- Valid H.264/AAC MP4
- Valid audio-only file
- Valid still image
- Unicode and long filenames
- Extension/format mismatch
- Corrupt or truncated media
- Duplicate content under different filenames
- Missing external reference
- Read-only source and destination permission failure
- Cancellation during a large copy (with a controllable test seam)

M1 first-slice exit gate:

- [ ] Import multiple supported media files from the native desktop picker.
- [ ] Both copy and external-reference modes behave as described.
- [ ] Original source hashes remain unchanged.
- [ ] Copied files match their source hashes.
- [ ] Metadata shown in the UI matches `ffprobe` output for fixtures.
- [ ] A failed file does not abort other files in the batch.
- [ ] Duplicate content is detected by hash.
- [ ] Assets persist after app restart and project reopen.
- [ ] Missing external assets are surfaced without data loss.
- [ ] Cancellation leaves no partial asset registered or orphaned temp file.
- [ ] Rust unit/integration tests and frontend checks pass.
- [ ] Real Mac smoke test passes on Apple Silicon.

## Deliberately deferred

- Proxy generation and adaptive playback
- Waveform and contact-sheet generation
- Shot-boundary detection and AI visual summaries
- Timeline editing and render graph
- Cloud upload or AI processing
- Automatic relinking and folder watching

These should build on stable asset IDs, registry semantics and background-job infrastructure rather than being mixed into the first import implementation.

## Current implementation status

The first implementation slice is now present on this branch:

- Rust asset registry with schema version 1 and atomic writes
- Native multi-file picker command
- Copy-into-project and external-reference import modes
- SHA-256 duplicate detection and copied-file verification
- FFprobe metadata extraction
- Per-file failure reporting and media-bin list command
- Basic searchable Media Bin UI

Still outstanding before the M1 exit gate:

- Compile and run on macOS Apple Silicon
- Media registry tests, deterministic FFprobe JSON-fixture tests, and new import-workflow tests cover copy-mode hash preservation, reference-mode registration, duplicate content, and mixed batches containing probe failures, missing paths, and directories; the new import tests require fresh local execution
- Import progress reporting and cancellation are implemented as background jobs with per-file progress events; cancellation takes effect between files and preserves completed imports.
- Drag-and-drop and richer image previews
- FFprobe has a 20-second process timeout and a configurable stdout cap; Unix process tests now exercise timeout termination and oversized-output rejection
- Native macOS smoke test for hash-verified relinking
- Run the expanded FFprobe fixture, process-safety, and import-workflow tests on Apple Silicon after syncing this branch

This is an incremental implementation, not a claim that every M1 acceptance criterion has passed.

## Implementation sequence

1. Define and test the asset/registry Rust data model.
2. Add native picker and a typed import request/response contract.
3. Implement probe + hash + copy/reference flows.
4. Persist registry atomically and integrate project open/list.
5. Build the media-bin UI and per-file error states.
6. Add cancellation/progress events and fixture coverage.
7. Run Mac smoke tests before closing the milestone.


## Import progress and cancellation increment

Implemented on the M1 branch; local macOS verification is pending:

- Import runs in a background Rust thread so the UI remains responsive.
- The backend emits per-file processing and completed events with job ID, current filename, and batch counts.
- The Media Bin shows progress and a Cancel import action.
- Cancellation is cooperative between files: the current file finishes, then the batch stops.
- Successfully completed files are persisted to the registry; unprocessed files are left untouched.
- A cancellation test verifies that a completed copy remains registered and the next file is not imported.
- A progress test verifies start/completion events for each file.
- Failed copy operations now remove any partial destination file.

Cancellation is not a mid-byte-copy interrupt. For a large file, the current copy/probe operation must finish before cancellation takes effect.

## Asset removal

- Media Bin supports selecting multiple assets and removing them from the active project.
- Removing a project-copy asset deletes its managed file only when its stored relative path is a direct child of `01-Source`; symlinks and unsafe paths are rejected.
- Removing an external-reference asset removes only its registry entry. The original file is never deleted.
- The UI requires confirmation before removal. Registry updates are persisted before managed-copy cleanup.
- If a managed copy cannot be deleted after the registry update, the command reports the cleanup failure; the orphaned file may require manual cleanup.
