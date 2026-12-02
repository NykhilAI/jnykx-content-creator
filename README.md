# JNYKX Content Creator

A local-first, hybrid-AI Mac desktop workstation for end-to-end content production.

## Current development status

**M0 — Desktop Foundation is in progress.** The project shell is being connected to native project persistence, system diagnostics and continuous quality checks. This repository is not yet a complete video editor; timeline, media ingest and rendering are subsequent milestones.

## Product scope (locked)
- Complete creator workflow: planning, media, storyboard, timeline, sound, motion, rendering and publishing.
- AI providers: OpenAI, Google Gemini and Ollama, with additional providers supported through adapters.
- Additional modules: Thumbnail Lab, Podcast & Sermon Editor and Content Repurposing Engine.
- 55 original, editable visual recipes.
- Local-first media ownership; cloud AI processing is explicit and data-minimised.

## Engineering documentation
- [Engineering backlog](docs/ENGINEERING_BACKLOG.md)
- [Architecture](docs/ARCHITECTURE.md)
- [GitHub milestones](docs/GITHUB_MILESTONES.md)
- [Roadmap](docs/ROADMAP.md)

## Development requirements
macOS, Node.js 20+, Rust stable, Xcode Command Line Tools.

```bash
xcode-select --install
brew install ffmpeg
npm install
npm run tauri dev
```

Browser preview: `npm run dev` (native filesystem operations require the desktop app).

Build: `npm run tauri build`

## Local project storage
By default, projects are stored in `~/Documents/JNYKX Content Creator` (or the macOS Documents directory returned by the system). Each project contains `01-Source`, `02-Audio`, `03-Graphics`, `04-Exports`, `05-Project` and a versioned `project.json` manifest.

## Privacy and security
Original media is not modified. Cloud AI processing must be explicit. API credentials belong in macOS Keychain, never source control, project manifests or logs. Tauri filesystem permissions and Content Security Policy must remain restrictive.

## Definition of done
A feature is complete only when it works in the desktop app, persists correctly, handles failure and cancellation, has appropriate tests, respects local-first privacy and passes its acceptance criteria.
