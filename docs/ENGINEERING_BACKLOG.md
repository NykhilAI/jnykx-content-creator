# Engineering Backlog — JNYKX Content Creator

**Specification status:** Locked  
**Product scope:** Complete creator workstation  
**First delivery priority:** Production workflow  
**Target platform:** macOS desktop (Apple Silicon first; Intel compatibility assessed separately)  
**Architecture:** Local-first media + hybrid AI provider adapters

This backlog is the implementation source of truth. A feature is not complete because a screen exists: it is complete only when its behaviour, persistence, error handling, tests and acceptance criteria pass.

## Product-wide definition of done

Every deliverable must:
- Work from the actual desktop application, not only a mock UI.
- Persist user work and recover after application restart.
- Handle invalid input, missing files, cancellation and failure without data loss.
- Include unit tests for core logic and integration tests for native/media boundaries.
- Avoid blocking the UI during long-running work; show progress and allow cancellation where appropriate.
- Respect local-first privacy defaults and obtain consent before cloud upload or processing.
- Never overwrite original media; edits are non-destructive.
- Be documented, typed, reviewed and buildable in CI.
- Be tested on a real Mac before being marked complete.

## P0 — Production workflow (first priority)

### EPIC 01 — Desktop foundation and project lifecycle
- [ ] Wire all React actions to Tauri commands; remove placeholder-only actions.
- [ ] Define a versioned project manifest and migration strategy.
- [ ] Create, open, rename, duplicate, archive and delete projects.
- [ ] Store project files in a user-selected workspace with a safe default under Documents.
- [ ] Implement recent projects, project search and project metadata.
- [ ] Add autosave, dirty-state tracking, crash recovery and backup/restore.
- [ ] Add application logging, diagnostics and actionable error messages.
- [ ] Add keyboard shortcuts and accessible focus/navigation.
- [ ] Configure a restrictive production CSP and Tauri capability/permission allowlist.
- [ ] Add app version/update information and macOS packaging.

**Acceptance criteria**
- Creating a project produces a valid manifest and predictable folder structure.
- A project can be closed, reopened and restored with the same settings and asset references.
- Autosave and recovery survive forced application termination in test scenarios.
- Invalid names, inaccessible folders and disk-full conditions produce useful errors.
- No command can read or write arbitrary paths outside user-authorised locations.

### EPIC 02 — Media ingest and asset library
- [ ] Add multi-file and folder import plus drag-and-drop.
- [ ] Support common video, audio and still-image formats through FFmpeg/OS decoding.
- [ ] Extract duration, dimensions, frame rate, codec, audio streams and rotation metadata.
- [ ] Generate thumbnails, contact sheets and audio waveforms.
- [ ] Build a searchable media bin with tags, favourites and collections.
- [ ] Detect duplicate assets by content hash, not filename alone.
- [ ] Track original paths and detect missing or moved media.
- [ ] Add relink workflow and Unicode/long-path coverage.
- [ ] Generate configurable proxies for large media.
- [ ] Add background task queue with progress, cancellation and retry.
- [ ] Keep original media read-only; store generated assets in project cache.

**Acceptance criteria**
- Importing supported sample media produces correct metadata and thumbnails.
- Import never modifies source bytes.
- Missing assets are clearly identified and can be relinked.
- Import remains responsive with large batches and handles cancellation safely.
- Proxy-to-original mapping preserves timeline timecode and dimensions.

### EPIC 03 — Production planner, scripts and hooks
- [ ] Build idea brief, audience, platform, tone and duration inputs.
- [ ] Generate hook alternatives, scripts, CTAs and content outlines.
- [ ] Provide editable script versions and revision history.
- [ ] Support English, Hindi, Marathi, Nepali, Assamese and Bengali workflows; expose provider/model limitations.
- [ ] Add prompt templates and reusable brand/creator profiles.
- [ ] Provide local-only mode and explicit cloud-processing consent.
- [ ] Attach approved script versions to project and storyboard.

**Acceptance criteria**
- A user can create a brief, generate alternatives, edit one and save a version.
- AI failure never deletes or replaces the user's existing script.
- The UI identifies which provider processed a request and whether data left the Mac.

### EPIC 04 — Scene analysis and storyboard
- [ ] Detect shot boundaries with configurable sensitivity.
- [ ] Generate scene thumbnails and time ranges.
- [ ] Run optional transcript, silence and visual summaries.
- [ ] Build editable storyboard cards with reorder, split, merge and trim.
- [ ] Support six framing/storyboard layouts.
- [ ] Attach narration, text, music, shot notes and visual references to cards.
- [ ] Convert storyboard structure into an initial timeline.
- [ ] Keep AI-generated scene descriptions editable and clearly marked as suggestions.

**Acceptance criteria**
- Scene boundaries and descriptions can be corrected manually.
- Card order and duration changes persist after restart.
- Storyboard-to-timeline conversion preserves source in/out points and ordering.
- Analysis tasks can be cancelled and resumed/retried without corrupting project data.

### EPIC 05 — Non-destructive timeline editor
- [ ] Define timeline document model: sequences, tracks, clips, source ranges, transforms and effects.
- [ ] Build multi-track video, audio, image, title and overlay tracks.
- [ ] Implement selection, move, trim, split, ripple delete, duplicate and snapping.
- [ ] Add zoom, scroll, playhead, markers and timecode display.
- [ ] Implement undo/redo command history.
- [ ] Add clip transform, crop, speed, opacity and volume controls.
- [ ] Add transitions and keyframe interpolation.
- [ ] Implement preview playback and proxy switching.
- [ ] Persist timeline edits incrementally and recover safely.
- [ ] Add keyboard shortcuts and precision controls.

**Acceptance criteria**
- Editing operations are deterministic and undoable.
- Timeline references original media and never rewrites it.
- Frame-accurate source in/out points survive save/reopen.
- Preview playback stays responsive on agreed sample projects.
- Timeline and rendered output agree on clip order, trims and transforms.

### EPIC 06 — Motion recipes and visual design engine
- [ ] Formalise a versioned recipe schema: parameters, assets, supported formats, duration and render graph.
- [ ] Implement all 55 original looks as editable recipes, not static mockups.
- [ ] Provide recipe search, categories, favourites and preview.
- [ ] Add typography, font management, text animation and safe-area controls.
- [ ] Add titles, lower thirds, captions, overlays, shapes and logo animations.
- [ ] Add transitions, zooms, shake, blur, grain, particles and glitch effects.
- [ ] Add recipe parameter UI and save custom presets.
- [ ] Add 9:16, 16:9 and 1:1 layout variants.
- [ ] Test each recipe with deterministic fixture media.

**Acceptance criteria**
- All 55 entries validate against the recipe schema.
- Each recipe has a usable preview and at least one render test.
- Parameters persist and can be reused across projects.
- No copied proprietary source assets or protected template files are included.

### EPIC 07 — Sound, speech and captions
- [ ] Build multi-track audio controls, waveform display and clip gain.
- [ ] Add fades, volume automation, ducking and basic mixing.
- [ ] Integrate Whisper transcription behind a replaceable transcription interface.
- [ ] Support editable segment and word-level timestamps when model output allows.
- [ ] Provide subtitle editor, style presets and SRT/VTT import/export.
- [ ] Add optional Demucs vocal separation workflow.
- [ ] Add noise reduction/EQ/compression via supported local processing.
- [ ] Add TTS/voiceover provider adapters as separate optional capabilities.
- [ ] Add audio sync and loudness/peak checks.

**Acceptance criteria**
- Transcript corrections persist and exported subtitles have valid timestamps.
- Audio operations are non-destructive and preview/render consistently.
- Long-running transcription/separation reports progress and supports cancellation.
- Missing models/dependencies produce installation guidance, not a crash.

### EPIC 08 — Render and export engine
- [ ] Build a validated render graph from project/timeline data.
- [ ] Integrate FFmpeg through a controlled process wrapper.
- [ ] Support render queue, progress, pause/cancel where feasible and retry.
- [ ] Add H.264/H.265 and MP4/MOV profiles.
- [ ] Add 720p, 1080p and 4K presets plus custom dimensions.
- [ ] Add 24/25/30/50/60 FPS profiles and bitrate controls.
- [ ] Add hardware-acceleration capability detection with software fallback.
- [ ] Render previews and final outputs.
- [ ] Validate output streams, duration, frame size, frame rate, audio sync and file integrity.
- [ ] Save export presets and history.

**Acceptance criteria**
- Test sequences render reproducibly within documented tolerances.
- Cancelled jobs clean up temporary files safely.
- Hardware acceleration failure falls back or gives an explicit reason.
- Output validation catches missing audio, wrong dimensions and corrupt files.

### EPIC 09 — Publishing kit
- [ ] Generate platform-specific title, description, caption and hashtag drafts.
- [ ] Generate cover/thumbnail layouts from approved frames and text.
- [ ] Package video, cover, caption and metadata together.
- [ ] Add platform export presets and safe-area guides.
- [ ] Add content calendar and publishing checklist.
- [ ] Add platform API integrations only where official APIs and permissions allow.
- [ ] Clearly distinguish export-ready assets from content actually published.

**Acceptance criteria**
- One project can generate a complete publishing package for selected platforms.
- Export dimensions and metadata match the chosen platform preset.
- No publishing action is claimed unless a connected platform confirms success.

## P1 — Additional creator modules

### EPIC 10 — Thumbnail Lab
- [ ] Generate thumbnail concepts and text options.
- [ ] Build canvas with image, text, shapes, layers and alignment guides.
- [ ] Support 16:9 YouTube thumbnails and vertical cover formats.
- [ ] Add background removal/image generation provider adapters as optional services.
- [ ] Add brand kits, reusable layouts and export variants.
- [ ] Save editable thumbnail documents inside the project.

**Acceptance criteria:** A user can create, reopen and export a layered thumbnail without altering source images.

### EPIC 11 — Podcast & Sermon Editor
- [ ] Add audio-first project type and long-form video workflow.
- [ ] Detect silence, pauses and speaker changes where supported.
- [ ] Generate transcript-based navigation and highlight candidates.
- [ ] Add multicamera angle switching and speaker-focused layouts.
- [ ] Generate short clips from selected transcript ranges.
- [ ] Add sermon/chapter markers, scripture reference notes and quote cards.
- [ ] Preserve original recording and transcript provenance.

**Acceptance criteria:** User can import a long recording, navigate by transcript, create edited segments and export a clip with synchronized audio.

### EPIC 12 — Content Repurposing Engine
- [ ] Analyse a long-form source and suggest candidate moments.
- [ ] Rank candidates using configurable criteria (hook, clarity, context, duration).
- [ ] Create independent vertical/horizontal edit versions.
- [ ] Reframe subject with user review; never assume automatic crop is correct.
- [ ] Generate platform-specific captions and titles.
- [ ] Batch render selected clips with a queue.
- [ ] Track source time ranges and derivative relationships.

**Acceptance criteria:** Every derivative links back to exact source time ranges and can be edited independently.

## P2 — Intelligence, quality and extensibility

### EPIC 13 — Hybrid AI provider hub
- [ ] Define common interfaces for text, vision, transcription, image and audio capabilities.
- [ ] Implement OpenAI and Gemini adapters.
- [ ] Implement Ollama local-model adapter and model discovery.
- [ ] Add provider/model capability registry.
- [ ] Add provider selection, routing and user-configurable fallback.
- [ ] Store credentials in macOS Keychain; never in project files or logs.
- [ ] Add request budgets, token/cost estimates and usage history.
- [ ] Add retries, timeouts, cancellation and structured errors.
- [ ] Add data-sharing confirmation and local-only mode.
- [ ] Document how future providers can be added without changing feature modules.

**Acceptance criteria**
- Feature modules depend on capability interfaces, not provider-specific SDKs.
- Provider outages can be handled without corrupting project state.
- Secrets are absent from logs, repository and exported project archives.
- Local-only workflows do not make network requests.

### EPIC 14 — Colour, effects and advanced finishing
- [ ] Add exposure, contrast, temperature, tint and saturation controls.
- [ ] Add curves and colour wheels.
- [ ] Support LUT import and reusable grading presets.
- [ ] Add scopes where feasible.
- [ ] Add masking, chroma key and motion tracking as staged capabilities.
- [ ] Add before/after comparison and clip-to-clip grade matching assistance.

**Acceptance criteria:** Colour settings persist, preview and render consistently, and missing optional acceleration does not break export.

### EPIC 15 — Reliability, security, accessibility and release
- [ ] Add unit, integration, UI and render regression test suites.
- [ ] Add GitHub Actions for formatting, lint, typecheck, tests and build.
- [ ] Add dependency and secret scanning.
- [ ] Add crash diagnostics with privacy-safe logs.
- [ ] Add storage/cache controls and backup/restore.
- [ ] Add accessibility and keyboard navigation audit.
- [ ] Add performance budgets and representative fixture projects.
- [ ] Build signed/notarized macOS release workflow when signing credentials are available.
- [ ] Publish release notes and migration notes.

**Acceptance criteria:** A clean checkout builds in CI; release candidate passes the documented Mac test matrix and does not lose a project during tested crash/recovery scenarios.

## Recommended implementation sequence

1. P0 / EPIC 01: make the existing desktop shell genuinely functional.
2. P0 / EPIC 02: ingest and inspect media.
3. P0 / EPIC 04: scene analysis and storyboard.
4. P0 / EPIC 05: timeline data model and editing.
5. P0 / EPIC 08: first reliable render path.
6. P0 / EPIC 06 and 07: looks, sound and captions.
7. P0 / EPIC 03 and 09: production planning and publishing.
8. P1: Thumbnail Lab, Podcast & Sermon Editor, Repurposing.
9. P2: expand AI, finishing, quality and release hardening.

The sequence intentionally proves the critical path—import → edit → render—before investing heavily in optional AI features.
