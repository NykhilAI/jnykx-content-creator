export type Look = { id: number; name: string; category: string; };
const groups: Record<string, string[]> = {
  Cinematic: ["Cinematic Title Reveal","Anamorphic Light Sweep","Film Grain Documentary","Letterbox Hero","Slow-Burn Suspense","Golden Hour Montage","Noir Contrast"],
  Typography: ["Kinetic Type Punch","Oversized Editorial Type","3D Extruded Headline","Typewriter Confession","Karaoke Word Highlight","Vertical Stack Type","Glitch Typography"],
  "Modern Motion": ["Glassmorphism Panels","Liquid Gradient Flow","Neon Edge Pulse","Chromatic Aberration","Particle Field","Morphing Shapes","Soft UI Float"],
  Storytelling: ["POV Confessional","Split-Screen Debate","Text Message Story","Comment Bubble Pop","Before / After Reveal","Duet Reaction Frame","Creator Cam Overlay"],
  Documentary: ["Archive Contact Sheet","Newsroom Lower Third","Handheld Field Notes","Map Journey","Timeline Evidence Wall","Photo Essay Pan","Minimal Interview"],
  Explainers: ["Animated Big Number","Progress Ring Story","Bar Chart Race","Exploded Diagram","Labelled Callouts","Step-by-Step Cards","Whiteboard Sketch"],
  Product: ["Luxury Product Spotlight","Clean Studio Showcase","Unboxing Sequence","Feature Orbit","Macro Detail Push-In","Brand Colour Wipe","Packaging Blueprint"],
  Faith: ["Scripture Cinematic","Verse-by-Verse Build","Quiet Devotional","Parable Story Panels","Ancient Manuscript","Light Through Dust","Hopeful Sunrise Close"]
};
export const looks: Look[] = Object.entries(groups).flatMap(([category,names],g) =>
  names.map((name,i)=>({id:Object.values(groups).slice(0,g).reduce((n,a)=>n+a.length,0)+i+1,name,category}))
);
