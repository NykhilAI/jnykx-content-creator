# GitHub Milestones — JNYKX Content Creator

These are the project milestone definitions. Create matching GitHub Milestones in repository settings when the milestone API/UI is available. Track the linked epic issues under each milestone. Dates should be assigned only after the previous milestone has a working, tested baseline.

| ID | GitHub milestone title | Scope | Exit gate |
|---|---|---|---|
| M0 | Foundation & CI | Tauri shell, typed IPC, CI, project schema, security baseline | Clean checkout builds; project create/open/reopen passes |
| M1 | Media Ingest | Import, metadata, thumbnails, proxies, relink | Fixture media imports reliably without source modification |
| M2 | Production Planning & Storyboard | Briefs, hooks, scripts, scene analysis, storyboard | Editable storyboard converts to a sequence |
| M3 | Timeline Editor | Multi-track timeline, edits, undo/redo, preview | Save/reopen and edit operations are deterministic |
| M4 | First Render Pipeline | FFmpeg render graph, queue, validation, export profiles | Known fixture renders and passes output validation |
| M5 | Motion & Design Library | 55 recipes, titles, transitions, overlays, colour basics | All recipes validate and have preview/render tests |
| M6 | Sound, Speech & Captions | Whisper, subtitles, audio editing, Demucs optional | Synchronized editable captions and audio render |
| M7 | Production AI & Publishing | OpenAI/Gemini/Ollama, script tools, publishing kit | Provider routing works; export package generated |
| M8 | Thumbnail Lab | Layered thumbnails, covers, brand kits | Editable thumbnail reopens and exports |
| M9 | Podcast & Sermon Editor | Transcript navigation, long-form editing, speaker/camera workflows | Source recording yields synchronized clips |
| M10 | Content Repurposing | Candidate clips, reframing, batch derivatives | Derivatives trace back to source time ranges |
| M11 | Finishing & Colour | Grading, LUTs, masks/chroma key staged | Settings persist and render/preview agree |
| M12 | Release Candidate & Hardening | QA, accessibility, performance, signing/notarization | Mac release checklist passes; no known data-loss defects |

## Issue conventions
- One epic issue per milestone-sized capability group.
- Child issues should be small enough to implement and review independently.
- Every issue must include user outcome, implementation notes, acceptance criteria, tests and dependencies.
- Use labels: `epic`, `feature`, `bug`, `infra`, `security`, `testing`, `good first issue`.
- Link pull requests with `Closes #number`.
- Do not mark an issue complete until its acceptance criteria and tests pass.

## Suggested branch and release strategy
- `main`: stable, buildable branch.
- `develop`: integration branch once CI is in place.
- `feature/<short-name>`: focused feature branches.
- `fix/<short-name>`: bug fixes.
- Tag releases as `v0.x.y` until the 1.0 release.
- Keep PRs focused; avoid combining architecture migration and feature implementation in one change.

---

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

See `ENGINEERING_BACKLOG.md` for the complete task breakdown and `ARCHITECTURE.md` for the technical design.
