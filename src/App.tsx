import { useCallback, useEffect, useMemo, useState, type FormEvent } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { looks } from "./data/looks";

type Tab = "Overview" | "Projects" | "Hook Studio" | "Storyboard" | "Sound & Design" | "Render Studio" | "Publishing Kit" | "Settings";
type Project = { id: string; name: string; aspect_ratio: string; path: string; created_at_unix: number };
type SystemStatus = { workspace_path: string; ffmpeg_available: boolean; ai_mode: string; app_version: string };

const tabs: Tab[] = ["Overview", "Projects", "Hook Studio", "Storyboard", "Sound & Design", "Render Studio", "Publishing Kit", "Settings"];

export default function App() {
  const [tab, setTab] = useState<Tab>("Overview");
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState("All");
  const [selected, setSelected] = useState(1);
  const [projects, setProjects] = useState<Project[]>([]);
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

  const refreshProjects = useCallback(async () => {
    if (!desktop) return;
    setLoading(true);
    try {
      const [projectList, systemStatus] = await Promise.all([
        invoke<Project[]>("list_projects"),
        invoke<SystemStatus>("get_system_status"),
      ]);
      setProjects(projectList);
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
                  <span className="project-date">{new Date(project.created_at_unix * 1000).toLocaleDateString()}</span>
                </article>
              ))}</div>}
          </section>
        )}

        {tab === "Hook Studio" && (
          <section>
            <label>VISUAL RECIPE LIBRARY / 001—{String(looks.length).padStart(3, "0")}</label>
            <h1>Hook <em>Studio.</em></h1>
            <p>{looks.length} starter visual recipes. Applying recipes will be connected to the motion engine milestone.</p>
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

        {!["Overview", "Projects", "Hook Studio"].includes(tab) && (
          <section><label>MODULE / IN DEVELOPMENT</label><h1>{tab.split(" ")[0]} <em>{tab.split(" ").slice(1).join(" ")}</em></h1><p>This module is on the locked product roadmap. It will connect to the shared project, media and rendering services as those foundations are completed.</p><div className="coming">LOCAL-FIRST · HYBRID AI · NON-DESTRUCTIVE PROJECTS</div></section>
        )}
      </main>
    </div>
  );
}
