# JNYKX Content Creator

A local-first, hybrid-AI Mac desktop workstation for end-to-end content production.

## Locked product scope

- Complete production workflow across planning, media, storyboard, timeline, sound, motion, rendering and publishing.
- AI providers: OpenAI, Google Gemini and Ollama, with an extensible adapter system for future providers.
- Additional modules: Thumbnail Lab, Podcast & Sermon Editor, Content Repurposing Engine.
- 55 original, editable visual recipes.
- Local-first media ownership; cloud AI processing is explicit and data-minimised.

## Current status

**v0.1.0 foundation — not production-ready.** The repository contains an initial Tauri/React desktop shell, starter Hook Studio data and Rust command scaffolding. The complete editing pipeline, AI integrations and export engine are engineering work items, not completed features.

## Engineering documentation

- [Engineering backlog](docs/ENGINEERING_BACKLOG.md) — epics, implementation tasks and acceptance criteria.
- [Architecture](docs/ARCHITECTURE.md) — system boundaries, project model, IPC, media, AI, privacy and testing.
- [GitHub milestones](docs/GITHUB_MILESTONES.md) — release gates and milestone plan.
- [Roadmap](docs/ROADMAP.md) — delivery sequence.

## GitHub epic tracker

The 15 top-level engineering epics are tracked as [GitHub Issues #1–#15](https://github.com/NykhilAI/jnykx-content-creator/issues).

## Stack

- Tauri 2 + Rust desktop backend
- React + TypeScript + Vite frontend
- FFmpeg/ffprobe media processing
- Whisper transcription and optional Demucs audio separation
- Provider-neutral AI adapters for OpenAI, Gemini, Ollama and future providers

## Development

Requirements: macOS, Node.js 20+, Rust stable, Xcode Command Line Tools.

```bash
xcode-select --install
brew install ffmpeg
npm install
npm run tauri dev
```

Browser preview: `npm run dev`

Build: `npm run tauri build`

## Privacy and security

Original media remains local unless the user explicitly chooses an external/cloud workflow. API credentials belong in macOS Keychain, never source control, project manifests or logs. The production app must use restrictive Tauri capabilities and Content Security Policy.

## Definition of done

A feature is complete only when it works in the desktop app, persists correctly, handles failure and cancellation, has appropriate tests, respects local-first privacy, and passes its acceptance criteria. A visible screen or placeholder is not a completed feature.
