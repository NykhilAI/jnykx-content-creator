# Architecture — JNYKX Content Creator

## 1. Architectural goals
- Local-first ownership of media and project documents.
- Hybrid AI with provider-independent capability interfaces.
- Non-destructive, deterministic editing and rendering.
- Responsive desktop UI; heavy work runs in managed background jobs.
- Modular code so new providers, effects and export targets do not require rewriting feature modules.

## 2. System overview

```text
React + TypeScript UI
  ├── Project / Media / Storyboard / Timeline / Thumbnail / Publishing views
  ├── UI state and command dispatch
  └── Tauri IPC boundary
          |
Tauri + Rust application services
  ├── ProjectService + versioned manifest
  ├── MediaService + metadata + proxy + thumbnails
  ├── TimelineService + command history
  ├── JobManager + progress + cancellation
  ├── RenderService + FFmpeg process wrapper
  ├── AudioService + Whisper / Demucs adapters
  ├── AI orchestration + capability registry
  ├── Secure credential service (macOS Keychain)
  └── File access policy + diagnostics
          |
Local project storage / cache / media files
          |
Optional provider adapters
  ├── OpenAI
  ├── Google Gemini
  ├── Ollama (local)
  └── Future providers
```

## 3. Suggested repository structure

```text
apps/
  desktop/                 # Tauri + React application (current app can migrate here)
  shared-ui/               # reusable interface components
crates/
  project-model/           # versioned project and timeline schemas
  project-service/         # persistence, migration, recovery
  media-engine/            # ingest, metadata, thumbnails, proxies
  timeline-engine/         # editing operations and command history
  render-engine/           # render graph and FFmpeg orchestration
  audio-engine/            # audio tasks and adapters
  job-system/              # queues, cancellation, progress
  security/                # file policy and keychain integration
ai/
  capabilities/            # provider-neutral interfaces
  providers/openai/
  providers/gemini/
  providers/ollama/
  prompts/
  routing/
library/
  looks/                   # 55 original versioned recipes
  templates/
  fonts/
  audio/
docs/
  ARCHITECTURE.md
  ENGINEERING_BACKLOG.md
  GITHUB_MILESTONES.md
tests/
  fixtures/
  integration/
  render-regression/
scripts/
```

Keep the current root structure working until a deliberate migration PR is ready; do not perform a large directory move while core workflows are still untested.

## 4. Project document model
Use a versioned JSON manifest plus separate timeline/storyboard documents. Store stable asset IDs and relative project paths rather than relying only on absolute paths. Keep original source files outside the project when users choose external media; record hashes and relink metadata. Generated thumbnails, proxies, waveforms and previews belong in a regenerable cache.

Required concepts:
- Project: id, name, schema_version, frame_rate, canvas, created_at, updated_at.
- Asset: id, kind, source_uri/path, hash, metadata, proxy references, availability.
- Sequence: id, dimensions, frame_rate, duration.
- Track: id, type, order, mute/visibility/lock state.
- Clip: id, asset_id, source_in/out, timeline_position, transforms, effects, audio settings.
- Recipe: id, version, category, parameters, compatible canvases and render implementation.
- Job: id, type, status, progress, cancellation state, logs and output references.

All time calculations should use integer frame indices or rational time values internally; avoid floating-point seconds as the authoritative edit representation.

## 5. UI and IPC boundary
React owns presentation and transient UI state. Rust owns filesystem operations, long-running jobs, media probing, rendering, secrets and project persistence. Expose typed Tauri commands and events. Validate every command input in Rust; never trust UI-provided paths or identifiers. Long tasks return job IDs and emit progress events. Add explicit cancel commands and structured error codes.

## 6. Media and rendering
Use FFmpeg/ffprobe as subprocess tools initially, behind a MediaBackend interface. Validate executable availability and version. Build render graphs from a validated timeline document. Use temporary output paths and atomically move completed outputs into place. Keep software encoding as a reliable fallback; detect hardware encoders instead of assuming availability. Add fixture-based output validation for duration, stream layout, dimensions, frame rate, audio sync and decodability.

## 7. AI capability design
Feature code calls capabilities such as TextGeneration, VisionAnalysis, Transcription, ImageGeneration and SpeechSynthesis. Provider adapters implement these interfaces. Provider capability metadata must declare supported modalities, limits and local/cloud classification. Routing is explicit and configurable. Local-only mode must reject cloud adapters before sending data. User consent is required for media or excerpts leaving the device. Do not silently upload raw footage.

OpenAI and Gemini credentials are stored in macOS Keychain. Ollama uses a configurable local endpoint and model inventory. Redact secrets and sensitive prompt/media content from logs.

## 8. Security and privacy
- Restrict Tauri filesystem permissions to approved project/workspace scopes.
- Use a production Content Security Policy; avoid permissive defaults.
- Validate file paths, symlinks, archive extraction and external process arguments.
- Never interpolate user text into shell commands; pass arguments separately.
- Store secrets in Keychain, not JSON config, source files or project manifests.
- Make cloud data transfer visible and task-specific.
- Include local-only mode and clear cache deletion controls.

## 9. Testing strategy
- Unit tests: project schema, migrations, timeline operations, recipe validation, timecode math and provider routing.
- Integration tests: Tauri commands, file access, media probe, proxy generation, transcription adapter and render jobs.
- UI tests: project lifecycle, import, storyboard editing, timeline edits and export flow.
- Render regression: deterministic short fixtures with known duration, dimensions, frame rate and audio.
- Manual Mac tests: sleep/wake, low disk space, permission denial, external drive removal, app force quit, large files and Unicode paths.

## 10. Performance strategy
Use proxies and thumbnails for interactive editing. Keep media processing in background jobs. Bound concurrent jobs based on memory and CPU. Avoid decoding full-resolution 4K sources for every UI preview. Cache derived media with clear eviction controls. Measure performance on the actual target Mac rather than promising real-time 4K editing without benchmarks.

## 11. CI and release
Pull requests should run formatting, lint/typecheck, Rust tests, frontend tests and a build. Add macOS runner build and smoke test. Release pipeline should produce signed/notarized builds only when Apple Developer signing credentials are configured. Attach checksums and release notes.
