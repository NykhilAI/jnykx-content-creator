import { useCallback, useEffect, useMemo, useRef, useState, type FormEvent } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { looks } from "./data/looks";

type Tab = "Overview" | "Projects" | "Media Bin" | "Hook Studio" | "Storyboard" | "Sound & Design" | "Render Studio" | "Publishing Kit" | "Settings";
type Project = { id: string; name: string; aspect_ratio: string; path: string; created_at_unix: number };
type SystemStatus = { workspace_path: string; ffmpeg_available: boolean; ai_mode: string; app_version: string };
type MediaAsset = { id: string; display_name: string; storage_mode: "copy_into_project" | "reference_original"; project_relative_path: string | null; source_path: string | null; file_size_bytes: number; sha256: string; media_kind: "video" | "audio" | "image" | "unknown"; format_name: string | null; duration_seconds: number | null; video_codec: string | null; audio_codec: string | null; width: number | null; height: number | null; frame_rate: string | null; sample_rate: string | null; channels: number | null; imported_at_unix: number; availability: "online" | "missing" | "failed" };
type ImportResult = { imported: MediaAsset[]; duplicates: string[]; failures: { path: string; error: string }[]; cancelled: boolean };
type ImportProgress = { job_id: string; total: number; completed: number; current_file: string; phase: "processing" | "completed" };
type ImportFinished = { job_id: string; result: ImportResult | null; error: string | null };

const tabs: Tab[] = ["Overview", "Projects", "Media Bin", "Hook Studio", "Storyboard", "Sound & Design", "Render Studio", "Publishing Kit", "Settings"];

export default function App() {
  const [tab, setTab] = useState<Tab>("Overview");
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState("All");
  const [selected, setSelected] = useState(1);
  const [projects, setProjects] = useState<Project[]>([]);
  const [selectedProjectId, setSelectedProjectId] = useState("");
  const [assets, setAssets] = useState<MediaAsset[]>([]);
  const [selectedAssetIds, setSelectedAssetIds] = useState<string[]>([]);
  const [removingAssets, setRemovingAssets] = useState(false);
  const [confirmRemoveAssets, setConfirmRemoveAssets] = useState(false);
  const [assetQuery, setAssetQuery] = useState("");
  const [mediaKindFilter, setMediaKindFilter] = useState<"all" | MediaAsset["media_kind"]>("all");
  const [storageMode, setStorageMode] = useState<"copy_into_project" | "reference_original">("copy_into_project");
  const [importing, setImporting] = useState(false);
  const [importProgress, setImportProgress] = useState<ImportProgress | null>(null);
  const [cancelRequested, setCancelRequested] = useState(false);
  const activeImportJob = useRef<string | null>(null);
  const unlistenProgress = useRef<UnlistenFn | null>(null);
  const unlistenFinished = useRef<UnlistenFn | null>(null);
  const [status, setStatus] = useState<SystemStatus | null>(null);
  const [projectName, setProjectName] = useState("");
  const [aspectRatio, setAspectRatio] = useState("9:16");
  const [creating, setCreating] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const desktop = isTauri();

  const categories = useMemo(() => ["All", ...Array.from(new Set(looks.map((look) => look.category)))], []);
  const filteredLooks = useMemo(
    () => looks.filter((look) => (category === "All" || look.category === category) && look.name.toLowerCase().includes(query.toLowerCase())),
    [category, query],
  );
  const currentLook = looks.find((look) => look.id === selected) ?? looks[0];
  const filteredAssets = assets.filter((asset) =>
    asset.display_name.toLowerCase().includes(assetQuery.toLowerCase()) &&
    (mediaKindFilter === "all" || asset.media_kind === mediaKindFilter),
  );

  const refreshProjects = useCallback(async () => {
    if (!desktop) return;
    setLoading(true);
    try {
      const [projectList, systemStatus] = await Promise.all([
        invoke<Project[]>("list_projects"),
        invoke<SystemStatus>("get_system_status"),
      ]);
      setProjects(projectList);
      setSelectedProjectId((current) => current || projectList[0]?.id || "");
      setStatus(systemStatus);
      setError("");
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : "Could not load the local workspace.");
    } finally {
      setLoading(false);
    }
  }, [desktop]);

  useEffect(() => {
    void refreshProjects();
  }, [refreshProjects]);

  const refreshAssets = useCallback(async (projectId: string) => {
    if (!desktop || !projectId) { setAssets([]); return; }
    try {
      const rows = await invoke<MediaAsset[]>("list_media_assets", { projectId });
      setAssets(rows);
      setSelectedAssetIds((current) => current.filter((id) => rows.some((asset) => asset.id === id)));
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : "Could not load project media.");
    }
  }, [desktop]);

  useEffect(() => {
    if (tab === "Media Bin" && selectedProjectId) void refreshAssets(selectedProjectId);
  }, [tab, selectedProjectId, refreshAssets]);

  useEffect(() => () => {
    unlistenProgress.current?.();
    unlistenFinished.current?.();
  }, []);

  async function handleImportMedia() {
    if (!desktop || !selectedProjectId || importing) {
      if (!selectedProjectId) setError("Create or select a project before importing media.");
      return;
    }
    setError("");
    setNotice("");
    try {
      const paths = await invoke<string[] | null>("pick_media_files");
      if (!paths?.length) return;

      const jobId = crypto.randomUUID();
      activeImportJob.current = jobId;
      setImporting(true);
      setImportProgress({ job_id: jobId, total: paths.length, completed: 0, current_file: "", phase: "processing" });
      setCancelRequested(false);

      unlistenProgress.current = await listen<ImportProgress>("media-import-progress", (event) => {
        if (event.payload.job_id === activeImportJob.current) setImportProgress(event.payload);
      });
      unlistenFinished.current = await listen<ImportFinished>("media-import-finished", async (event) => {
        if (event.payload.job_id !== activeImportJob.current) return;
        unlistenProgress.current?.();
        unlistenFinished.current?.();
        unlistenProgress.current = null;
        unlistenFinished.current = null;
        activeImportJob.current = null;
        setImporting(false);
        setCancelRequested(false);
        const finished = event.payload;
        if (finished.error || !finished.result) {
          setError(finished.error ?? "Media import failed.");
          setImportProgress(null);
          return;
        }
        const result = finished.result;
        await refreshAssets(selectedProjectId);
        const prefix = result.cancelled ? "Cancelled" : "Import complete";
        setNotice(`${prefix} · ${result.imported.length} imported · ${result.duplicates.length} duplicate(s) skipped · ${result.failures.length} failed`);
        if (result.failures.length) setError(result.failures.map((failure) => `${failure.path}: ${failure.error}`).join("\n"));
        setImportProgress(null);
      });

      await invoke("start_import_media_files", {
        jobId,
        projectId: selectedProjectId,
        paths,
        storageMode,
      });
    } catch (cause) {
      unlistenProgress.current?.();
      unlistenFinished.current?.();
      unlistenProgress.current = null;
      unlistenFinished.current = null;
      activeImportJob.current = null;
      setImporting(false);
      setCancelRequested(false);
      setImportProgress(null);
      setError(cause instanceof Error ? cause.message : "Media import failed.");
    }
  }

  async function handleCancelImport() {
    const jobId = activeImportJob.current;
    if (!jobId || cancelRequested) return;
    try {
      const accepted = await invoke<boolean>("cancel_media_import", { jobId });
      if (accepted) setCancelRequested(true);
      else setError("The import has already finished.");
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : "Could not cancel this import.");
    }
  }

  async function handleRemoveSelectedAssets() {
    if (!desktop || !selectedProjectId || selectedAssetIds.length === 0 || removingAssets) return;
    setRemovingAssets(true);
    setConfirmRemoveAssets(false);
    setError("");
    setNotice("");
    try {
      const removed = await invoke<number>("remove_media_assets", {
        projectId: selectedProjectId,
        assetIds: selectedAssetIds,
      });
      setSelectedAssetIds([]);
      await refreshAssets(selectedProjectId);
      setNotice(`Removed ${removed} asset record(s). Project copies were deleted; external originals were left untouched.`);
    } catch (cause) {
      await refreshAssets(selectedProjectId);
      setError(cause instanceof Error ? cause.message : "Could not remove the selected media assets.");
    } finally {
      setRemovingAssets(false);
    }
  }

  async function handleRelinkMedia(asset: MediaAsset) {
    if (!desktop || !selectedProjectId) return;
    setError("");
    setNotice("");
    try {
      const path = await invoke<string | null>("pick_media_file");
      if (!path) return;
      await invoke<MediaAsset>("relink_media_asset", {
        projectId: selectedProjectId,
        assetId: asset.id,
        path,
      });
      await refreshAssets(selectedProjectId);
      setNotice(`Relinked “${asset.display_name}” and verified its file hash.`);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : "Could not relink this media file.");
    }
  }

  async function handleCreateProject(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!desktop) {
      setError("Project creation requires the installed JNYKX desktop app. The browser preview cannot write to your Mac workspace.");
      return;
    }
    setCreating(true);
    setError("");
    setNotice("");
    try {
      const project = await invoke<Project>("create_project", { name: projectName, aspectRatio });
      setProjects((existing) => [project, ...existing]);
      setProjectName("");
      setSelectedProjectId(project.id);
      setAssets([]);
      setNotice(`Created “${project.name}” in your local workspace.`);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setCreating(false);
    }
  }

  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="logo">J<span>.</span><small>JNYKX / CREATOR STUDIO</small></div>
        <nav aria-label="Main navigation">
          {tabs.map((item) => (
            <button key={item} className={tab === item ? "active" : ""} onClick={() => setTab(item)}>
              {item}{item === "Hook Studio" && <i>{looks.length}</i>}
            </button>
          ))}
        </nav>
        <div className="local">● LOCAL WORKSPACE<small>{desktop ? status?.workspace_path ?? "Checking workspace…" : "Desktop app required for local files"}</small></div>
      </aside>

      <main>
        <header><span>JNYKX STUDIO / {tab.toUpperCase()}</span><b>BUILD {status?.app_version ?? "0.1.0"}</b></header>
        {(error || notice) && <div className={error ? "feedback error" : "feedback success"} role="status">{error || notice}</div>}

        {tab === "Overview" && (
          <section>
            <label>YOUR CREATIVE WORKSPACE</label>
            <h1>Make something<br/><em>worth stopping for.</em></h1>
            <p>One focused studio for hooks, storyboards, sound, motion and publishing. Your media stays on your Mac unless you explicitly choose a cloud AI workflow.</p>
            <div className="actions">
              <button onClick={() => setTab("Projects")}>Open projects ↗</button>
              <button className="ghost" onClick={() => setTab("Hook Studio")}>Explore {looks.length} looks</button>
            </div>
            <div className="cards">
              <article><small>LOCAL PROJECTS</small><strong>{projects.length}</strong></article>
              <article><small>HOOK LIBRARY</small><strong>{looks.length}</strong></article>
              <article><small>FFMPEG</small><strong className="status-value">{status ? status.ffmpeg_available ? "READY" : "NOT FOUND" : "CHECKING"}</strong></article>
            </div>
            <h2>Production pipeline</h2>
            <div className="pipeline">{["Plan","Import","Storyboard","Edit","Sound","Render","Publish"].map((item, index) => <span key={item}>{index + 1}. {item}</span>)}</div>
            {!desktop && <div className="callout">You are viewing the web preview. Open the macOS desktop app to create and manage local projects.</div>}
          </section>
        )}

        {tab === "Projects" && (
          <section>
            <label>LOCAL PROJECT WORKSPACE</label>
            <h1>Your <em>projects.</em></h1>
            <p>Projects are stored locally in your JNYKX workspace. Original source media is never modified.</p>
            <form className="project-form" onSubmit={handleCreateProject}>
              <h2>New project</h2>
              <label htmlFor="project-name">PROJECT NAME</label>
              <input id="project-name" value={projectName} onChange={(event) => setProjectName(event.target.value)} maxLength={60} placeholder="e.g. Sunday Worship Reel" required />
              <label htmlFor="aspect-ratio">CANVAS FORMAT</label>
              <select id="aspect-ratio" value={aspectRatio} onChange={(event) => setAspectRatio(event.target.value)}>
                <option value="9:16">9:16 · Reels / Shorts</option>
                <option value="16:9">16:9 · YouTube / Landscape</option>
                <option value="1:1">1:1 · Square</option>
              </select>
              <button type="submit" disabled={creating || !desktop}>{creating ? "Creating…" : "Create local project"}</button>
              {!desktop && <small>Run the desktop application to enable local project creation.</small>}
            </form>
            <div className="project-heading"><h2>Recent projects</h2><button className="text-button" onClick={() => void refreshProjects()} disabled={!desktop || loading}>{loading ? "Refreshing…" : "Refresh"}</button></div>
            {projects.length === 0 ? <div className="empty-state">{loading ? "Loading projects…" : desktop ? "No projects yet. Create your first project above." : "Projects are available in the macOS desktop application."}</div> :
              <div className="project-list">{projects.map((project) => (
                <article className="project-row" key={project.id}>
                  <div className="project-icon">J.</div>
                  <div className="project-info"><strong>{project.name}</strong><small>{project.aspect_ratio} · {project.path}</small></div>
                  <span className="project-date">{new Date(project.created_at_unix * 1000).toLocaleDateString()}</span><button className="text-button" onClick={() => { setSelectedProjectId(project.id); setTab("Media Bin"); }}>Open media →</button>
                </article>
              ))}</div>}
          </section>
        )}

        {tab === "Media Bin" && (
          <section>
            <label>PROJECT MEDIA / LOCAL ASSETS</label>
            <h1>Media <em>Bin.</em></h1>
            <p>Import video, audio and still images. Copy mode keeps media inside this project; reference mode leaves originals where they are.</p>
            <div className="media-toolbar">
              <select value={selectedProjectId} onChange={(event) => setSelectedProjectId(event.target.value)} aria-label="Select project" disabled={importing}>
                <option value="">Select a project</option>
                {projects.map((project) => <option key={project.id} value={project.id}>{project.name}</option>)}
              </select>
              <button onClick={() => void handleImportMedia()} disabled={!desktop || !selectedProjectId || importing}>{importing ? "Importing…" : "＋ Import media"}</button>
              <button className="text-button" onClick={() => void refreshAssets(selectedProjectId)} disabled={!selectedProjectId || importing}>Refresh</button>
              <button className="text-button" onClick={() => setConfirmRemoveAssets(true)} disabled={!selectedAssetIds.length || importing || removingAssets}>{removingAssets ? "Removing…" : `Remove selected (${selectedAssetIds.length})`}</button>
            </div>
            {confirmRemoveAssets && (
              <div className="import-progress" role="group" aria-label="Confirm asset removal">
                <strong>Remove {selectedAssetIds.length} selected asset(s)?</strong>
                <small>Project copies in 01-Source will be deleted. External original files will be kept.</small>
                <div className="import-progress-heading">
                  <button className="text-button" onClick={() => setConfirmRemoveAssets(false)}>Cancel</button>
                  <button onClick={() => void handleRemoveSelectedAssets()} disabled={removingAssets}>Confirm removal</button>
                </div>
              </div>
            )}
            {importing && importProgress && (
              <div className="import-progress" role="status">
                <div className="import-progress-heading">
                  <strong>{cancelRequested ? "Cancellation requested · finishing current file…" : `${importProgress.phase === "completed" ? "Completed" : "Processing"} ${importProgress.completed} of ${importProgress.total}`}</strong>
                  <button className="text-button" onClick={() => void handleCancelImport()} disabled={cancelRequested}>Cancel import</button>
                </div>
                <progress max={importProgress.total || 1} value={importProgress.phase === "completed" ? importProgress.completed : Math.max(0, importProgress.completed - 1)} />
                <small>{importProgress.current_file || "Preparing import…"}</small>
              </div>
            )}
            <div className="storage-choice">
              <label htmlFor="media-storage-mode">STORAGE MODE</label>
              <select id="media-storage-mode" value={storageMode} onChange={(event) => setStorageMode(event.target.value as typeof storageMode)} disabled={importing}>
                <option value="copy_into_project">Copy into project</option>
                <option value="reference_original">Reference original location</option>
              </select>
              <small>{storageMode === "copy_into_project" ? "A separate copy is stored in this project's 01-Source folder. Uses additional disk space, but the project remains portable when the original file is moved." : "The original file stays where it is. Saves disk space, but the project depends on that drive and path remaining available."}</small>
            </div>
            <div className="media-filters">
              <input className="media-search" value={assetQuery} onChange={(event) => setAssetQuery(event.target.value)} placeholder="Search imported media…" aria-label="Search imported media" />
              <select value={mediaKindFilter} onChange={(event) => setMediaKindFilter(event.target.value as typeof mediaKindFilter)} aria-label="Filter media type">
                <option value="all">All media types</option>
                <option value="video">Video</option>
                <option value="audio">Audio</option>
                <option value="image">Images</option>
                <option value="unknown">Other files</option>
              </select>
            </div>
            {!selectedProjectId ? <div className="empty-state">Create a project or select one to view its media.</div> :
              filteredAssets.length === 0 ?
                <div className="empty-state">{assets.length === 0 ? "No media imported yet. Select Import media to add files to this project." : "No assets match these search and filter settings."}</div> :
                <div className="asset-list">{filteredAssets.map((asset) => (
                  <article className="asset-row" key={asset.id}>
                    <label className="asset-select" aria-label={`Select ${asset.display_name} for removal`}>
                      <input
                        type="checkbox"
                        checked={selectedAssetIds.includes(asset.id)}
                        onChange={(event) => setSelectedAssetIds((current) => event.target.checked ? [...current, asset.id] : current.filter((id) => id !== asset.id))}
                        disabled={importing || removingAssets}
                      />
                    </label>
                    <div className="asset-kind">{asset.media_kind === "video" ? "VID" : asset.media_kind === "audio" ? "AUD" : asset.media_kind === "image" ? "IMG" : "FILE"}</div>
                    <div className="asset-info"><strong>{asset.display_name}</strong><small>{asset.format_name ?? asset.media_kind} · {(asset.file_size_bytes / (1024 * 1024)).toFixed(1)} MB · {asset.storage_mode === "copy_into_project" ? "Project copy" : "External reference"}</small><small>{asset.width && asset.height ? `${asset.width} × ${asset.height}` : ""}{asset.duration_seconds != null ? ` · ${Math.round(asset.duration_seconds)} sec` : ""}{asset.video_codec ? ` · ${asset.video_codec}` : ""}{asset.audio_codec ? ` · ${asset.audio_codec}` : ""}</small></div>
                    <div className="asset-actions">
                      <span className={asset.availability === "online" ? "asset-status" : "asset-status missing"}>{asset.availability}</span>
                      {asset.availability === "missing" && asset.storage_mode === "reference_original" && <button className="text-button relink-button" onClick={() => void handleRelinkMedia(asset)}>Relink…</button>}
                    </div>
                  </article>
                ))}</div>}
          </section>
        )}

        {tab === "Hook Studio" && (
          <section>
            <label>VISUAL RECIPE LIBRARY / 001—{String(looks.length).padStart(3, "0")}</label>
            <h1>Hook <em>Studio.</em></h1>
            <p>{looks.length} starter visual recipes. Recipe application will be connected to the motion engine milestone.</p>
            <div className="tools">
              <input value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Search looks..." aria-label="Search looks"/>
              <select value={category} onChange={(event) => setCategory(event.target.value)} aria-label="Filter look category">{categories.map((item) => <option key={item}>{item}</option>)}</select>
            </div>
            <div className="looklayout">
              <div className="grid">{filteredLooks.map((look) => (
                <button key={look.id} className={selected === look.id ? "look selected" : "look"} onClick={() => setSelected(look.id)}>
                  <small>LOOK {String(look.id).padStart(2, "0")}</small><strong>{look.name}</strong><span>{look.category}</span>
                </button>
              ))}</div>
              <aside className="project-detail"><label>SELECTED LOOK</label><h2>{currentLook.name}</h2><p>{currentLook.category} · Original starter recipe</p><span className="coming">Motion controls arrive with the recipe engine.</span></aside>
            </div>
          </section>
        )}

        {!["Overview", "Projects", "Media Bin", "Hook Studio"].includes(tab) && (
          <section><label>MODULE / IN DEVELOPMENT</label><h1>{tab.split(" ")[0]} <em>{tab.split(" ").slice(1).join(" ")}</em></h1><p>This module is on the locked product roadmap. It will connect to the shared project, media and rendering services as those foundations are completed.</p><div className="coming">LOCAL-FIRST · HYBRID AI · NON-DESTRUCTIVE PROJECTS</div></section>
        )}
      </main>
    </div>
  );
}
