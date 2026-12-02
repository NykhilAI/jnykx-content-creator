# Engineering roadmap and acceptance criteria

## Milestone 1 — Desktop foundation
- Tauri app opens on supported macOS versions.
- Project workspace is created under Documents/JNYKX Content Creator.
- Project manifest persists name, aspect ratio and workflow state.
- Errors are visible and recoverable; no silent failures.

## Milestone 2 — Media engine
- Import common MP4/MOV/WAV/MP3 formats.
- Read duration, frame rate, dimensions, codecs and audio streams.
- Generate thumbnails and low-resolution proxies without modifying originals.
- Handle Unicode paths and files with spaces.

## Milestone 3 — Storyboard
- Scene boundaries are editable.
- Transcript segments retain timestamps.
- Every shot card can be reordered and adjusted.

## Milestone 4 — Timeline and render
- Non-destructive timeline with video/audio tracks.
- Export graph validates inputs before rendering.
- Preview and final renders are repeatable.
- Verify audio/video sync, dimensions, frame rate and output integrity.

## Milestone 5 — Motion library
- 55 original recipes with parameters, preview and format variants.
- Recipes are data-driven and independently testable.
- No copied proprietary assets or code.

## Milestone 6 — Hybrid AI
- Provider adapters are swappable.
- Secrets use macOS Keychain.
- Local-only mode works without network access.
- Cloud requests are explicit and data-minimised.

## Milestone 7 — Audio and captions
- Whisper transcription with editable word/segment timing.
- Caption styles and SRT/VTT export.
- Audio ducking and mix-level controls.

## Milestone 8 — Delivery
- 9:16, 16:9 and 1:1 outputs.
- 1080p and 4K profiles where source/hardware support them.
- Export validation, cover suggestions and publishing copy.
