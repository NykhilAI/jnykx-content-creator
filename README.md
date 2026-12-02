# JNYKX Content Creator

A local-first, hybrid-AI Mac desktop studio for short-form video production.

## Status: v0.1.0 foundation
This repository contains the desktop shell and initial Hook Studio library. It is not yet a complete video editor. Timeline editing, AI provider integration, transcription, motion rendering and publishing are planned milestones.

## Stack
- Tauri 2 + Rust desktop backend
- React + TypeScript + Vite frontend
- FFmpeg for media processing (integration milestone)
- Whisper for transcription (integration milestone)
- Hybrid AI adapters: cloud provider APIs plus optional local Ollama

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

## Local-first principles
Original media and project files remain on the Mac. AI requests should send only the minimum task-specific information. API secrets must be stored in macOS Keychain; never commit secrets.

## Roadmap
1. Desktop shell and local project management
2. Media import, metadata and proxy generation
3. Editable storyboard and scene detection
4. Non-destructive timeline and FFmpeg render graph
5. 55 parameterised motion recipes
6. OpenAI/Gemini/Ollama provider adapters
7. Whisper captions and audio processing
8. Preview/final rendering, QA and publishing kit

See `docs/ROADMAP.md` for acceptance criteria.
