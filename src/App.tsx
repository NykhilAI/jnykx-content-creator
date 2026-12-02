import { useMemo, useState } from "react";
import { looks } from "./data/looks";
export default function App() {
  const [tab,setTab] = useState("Overview");
  const [query,setQuery] = useState("");
  const [category,setCategory] = useState("All");
  const [selected,setSelected] = useState(1);
  const cats = ["All",...Array.from(new Set(looks.map(x=>x.category)))];
  const filtered = useMemo(()=>looks.filter(x=>(category==="All"||x.category===category)&&x.name.toLowerCase().includes(query.toLowerCase())),[category,query]);
  const current = looks.find(x=>x.id===selected) || looks[0];
  return <div className="shell">
    <aside><div className="logo">J<span>.</span> <small>JNYKX / CREATOR STUDIO</small></div>
      {["Overview","Projects","Hook Studio","Storyboard","Sound & Design","Render Studio","Publishing Kit","Settings"].map(x=><button className={tab===x?"active":""} onClick={()=>setTab(x)}>{x}{x==="Hook Studio"&&<i>55</i>}</button>)}
      <div className="local">● LOCAL WORKSPACE<br/><small>Hybrid AI architecture</small></div>
    </aside>
    <main><header><span>JNYKX STUDIO / {tab.toUpperCase()}</span><b>BUILD 0.1.0</b></header>
      {tab==="Overview" ? <section><label>YOUR CREATIVE WORKSPACE</label><h1>Make something<br/><em>worth stopping for.</em></h1><p>One focused studio for hooks, storyboards, sound, motion and publishing. Your media stays on your Mac.</p><div className="actions"><button onClick={()=>setTab("Projects")}>Open projects ↗</button><button className="ghost" onClick={()=>setTab("Hook Studio")}>Explore 55 looks</button></div><div className="cards"><article><small>ACTIVE PROJECTS</small><strong>03</strong></article><article><small>HOOK LIBRARY</small><strong>55</strong></article><article><small>AI ARCHITECTURE</small><strong>HYBRID</strong></article></div><h2>Production pipeline</h2><div className="pipeline">{["Hook","Storyboard","Design","Review","Render"].map((x,i)=><span>{i+1}. {x}</span>)}</div></section> :
      tab==="Hook Studio" ? <section><label>VISUAL RECIPE LIBRARY / 001—055</label><h1>Hook <em>Studio.</em></h1><p>55 original visual directions. Choose a recipe to inspect it.</p><div className="tools"><input value={query} onChange={e=>setQuery(e.target.value)} placeholder="Search looks..."/><select value={category} onChange={e=>setCategory(e.target.value)}>{cats.map(x=><option>{x}</option>)}</select></div><div className="looklayout"><div className="grid">{filtered.map(x=><button className={selected===x.id?"look selected":"look"} onClick={()=>setSelected(x.id)}><small>LOOK {String(x.id).padStart(2,"0")}</small><strong>{x.name}</strong><span>{x.category}</span></button>)}</div><aside className="detail"><label>SELECTED LOOK</label><h2>{current.name}</h2><p>{current.category} · Original starter recipe</p><button onClick={()=>alert("Motion recipe controls are scheduled for the motion-engine milestone.")}>Use this look</button></aside></div></section> :
      <section><label>MODULE / IN DEVELOPMENT</label><h1>{tab.split(" ")[0]} <em>{tab.split(" ").slice(1).join(" ")}</em></h1><p>This module is in the development roadmap. The next milestone will connect real media workflows and native project storage.</p><div className="coming">LOCAL-FIRST · HYBRID AI · NON-DESTRUCTIVE PROJECTS</div></section>}
    </main>
  </div>;
}