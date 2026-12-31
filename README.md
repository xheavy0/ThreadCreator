<div align="center">

![ThreadCreator Logo](docs/logo.png)

# ThreadCreator

**Open-Source 2D/3D Level, Track & Arena Blueprint Creator**<br />
Built with Rust, Tauri v2, WebGL2 & a Live MCP Bridge for AI Agents

[![MIT License](https://img.shields.io/badge/License-MIT-ffffff?style=flat-square&labelColor=16181d)](LICENSE) [![Rust 2024](https://img.shields.io/badge/Rust-2024-f4f5f7?style=flat-square&labelColor=16181d)](Cargo.toml) [![Tauri v2](https://img.shields.io/badge/Tauri-v2-f4f5f7?style=flat-square&labelColor=16181d)](tauri.conf.json) ![WebGL2 + 2D](https://img.shields.io/badge/Viewport-WebGL2%20%2B%202D-f4f5f7?style=flat-square&labelColor=16181d) ![Live MCP](https://img.shields.io/badge/MCP-Claude%20%7C%20Codex%20%7C%20Antigravity-f4f5f7?style=flat-square&labelColor=16181d)

![ThreadCreator Live Demo](docs/demo.gif)

[Watch full HD MP4 demo](docs/demo.mp4)

</div>

---

## What is ThreadCreator?

**ThreadCreator** is a fast, lightweight, open-source desktop studio for designing **2D/3D race tracks, vehicular combat arenas, and game level blueprints**.

Built on a native **Rust + Tauri v2** shell with a zero-bundler **WebGL2 / Canvas2D** viewport, ThreadCreator bridges traditional 3D greyboxing tools (like Cinema 4D, Blender, and Unreal Engine) with modern **AI-agent level design**. You can sculpt splines, elevations, arenas, terrain, combat encounters, and camera shots by hand—or pair ThreadCreator over its built-in **Model Context Protocol (MCP)** server so **Claude Code**, **Codex**, or **Antigravity** can inspect, generate, modify, and photograph your 3D world in real time.

When your layout is ready, export a complete **AI Reference Blueprint Pack** containing a structured `BLUEPRINT.md` specification in meters, normalized `level_spec.json`, a Wavefront `greybox_3d.obj` mesh, and rendered camera shot PNGs.

---

## What It Does

### Interactive 2D/3D Viewport & Camera System
- **Real-Time WebGL2 3D & 2D Top-Down Views**: Switch instantly between 3D perspective (`V`), orthographic (`Numpad 5`), isometric, and 4-pane **Quad View** (`F5`).
- **Camera Bookmarks & Viewfinder**: Drop `cam_pin` camera markers anywhere on the map, frame shots from the active camera (`Numpad 0`), cycle through shots (`[` / `]`), and batch-render camera views into exports.
- **Atmosphere & World Moods**: Preview levels under `day`, `sunset`, `night`, `neon`, and `fog` lighting with configurable biome palettes and weather systems.

### Precision Road, Spline & Elevation Profile Editing
- **Rich Spline Types**: Sketch closed circuits or open roads (dry, wet, ice), rivers, railways, bridges, tunnels, banked curves, jumps, humps, drops, and road junctions.
- **Direct Single-Point & Multi-Point Selection**: Click any road control point directly in the 3D/2D viewport or elevation profile strip—or drag a marquee box, toggle with `Shift`/`Ctrl+Click`, or paint across points with the **Sweep Select** brush—with vivid **Amber-Gold** highlights.
- **Interactive 2D & 3D Transform Arrows**: Selected points (single or multi-point centroid) expose live **Blue vertical Z arrows** and **Red/Coral spline-tangent arrows** in the elevation strip, plus simultaneous **3D/2D centroid Move gizmo arrows** (Red X, White Y, Blue Z & plane handles) and a batch Attribute Manager card (`Set Z`, `ΔZ`, `Width`, `Flatten Z`, `Soft Falloff`)—zero unwanted neighbor spikes.

### True Parent–Child Hierarchy & Attribute Manager
- **Selectable Parent Containers & Subtree Transforms**: Group objects into selectable `group` parent containers (`Ctrl+G`) or parent any object to another (`Ctrl+P`). Moving, rotating, or scaling a parent transforms the entire hierarchy cleanly around the parent's pivot.
- **Independent Child Editing**: Selecting a child moves, rotates, or scales that child independently—without detaching it from its parent and without dragging siblings along.
- **Cinema 4D / Unreal-Style Attribute Manager**: Inspect and edit transform coordinates, dimensions, materials, tags, AI prompts, and attached reference images inside collapsible, high-density property sections alongside a hierarchical scene Outliner.

### Vertical Transform Gizmo Rail & Precision Controls
- **Docked Vertical Gizmo Rail**: Switch seamlessly between Combined (`Q`), Move (`W`), Rotate (`E`), and Scale (`S`) gizmos, toggle World/Local space (`L`), enable snapping, and use symmetry.
- **Modal Grab & Axis Locks**: Press `G` for pointer-follow grab or `XG` / `YG` / `ZG` to lock transforms to a single axis, plus `R` for quick 45° rotation steps.

### Combat Arenas, Terrain, Liquids, Traps & VFX
- **World & Greybox Library**: Arenas, walls, buildings (including destructible landmarks), bunkers, grandstands, gates, light towers, cranes, containers, helipads, garages, fuel tanks, blockout volumes, mountains, procedural rocks, pine trees, caves, mine shafts, and trains.
- **Liquids & Weather VFX**: Winding rivers with shore stones and depth/damage attributes, pools, waterfalls, and localized VFX volumes (`rain`, `snow`, `lightning`, `storm`, `tornado`).
- **Gameplay & Combat Systems**: Player spawns, boss spawns, weapon/heal/shield pickups, paired portals, jump pads, kickers, traps (mines, flamethrowers, crushers, saws, lasers, thorns, catapults, a rolling spiked ball with its Spawner and Ender), turn signs that catch the edge of a road, safe/death zones, secret walls, switches, and Easter egg relics.
- **Instant Arena Presets**: Bootstrap scenes with built-in templates (`coliseum`, `rooftop`, `wasteland`, `derby`, `cyberlands`, or custom-sized `blank` sheets).

### AI Blueprint Export & Live MCP Integration
- **One-Click AI Reference Pack**: Exports a ready-to-use folder containing `BLUEPRINT.md`, `level_spec.json`, `greybox_3d.obj`, and rendered camera shot PNGs.
- **Live MCP Bridge (`threadtrack`)**: Embedded local authenticated TCP bridge (`127.0.0.1:37210`) + zero-dependency Node.js stdio MCP server with one-click connection for **Claude Code**, **Codex**, and **Antigravity**.
- **Bilingual Studio UI**: Full **English and Georgian** interface with instant switching and physical-key shortcuts that work identically across keyboard layouts, presented in a **Matte Obsidian & Crisp White** studio theme.

---

## Visual Highlights

| 3D Viewport, Vertical Gizmo Rail & Outliner | Multi-Point Amber Selection & Interactive Arrows |
| :---: | :---: |
| ![ThreadCreator 3D Viewport](docs/preview-main.png) | ![Multi-Point Elevation Profile & Centroid Arrows](docs/preview-points.png) |

### True Parent–Child Hierarchy, Cyan Connectors & Collapsible Attribute Manager

![ThreadCreator Parent-Child Hierarchy and Attribute Manager](docs/preview-hierarchy.png)

---

## How It Works

ThreadCreator separates native OS capabilities, rendering/editing logic, and AI-agent automation into three clean layers:

```mermaid
flowchart LR
    subgraph AI["AI Agents (MCP Clients)"]
        C1["Claude Code"]
        C2["Codex"]
        C3["Antigravity"]
    end

    subgraph Bridge["MCP Bridge Layer"]
        MJS["mcp/threadtrack_mcp.mjs\n(Zero-dep Node.js stdio)"]
        TCP["Rust TCP Bridge\n127.0.0.1:37210 + Auth Token"]
    end

    subgraph App["ThreadCreator Desktop App (Rust + Tauri v2)"]
        RS["Rust Native Backend\n(storage.rs, track.rs, commands.rs)"]
        UI["Zero-Bundler ES Module Studio\n(WebGL2 + Canvas2D + strip.js + mover.js)"]
    end

    subgraph Out["Exports & Persistence"]
        FS["Autosave & Tabs\n(Atomic JSON Writes)"]
        PACK["AI Blueprint Pack\n(BLUEPRINT.md + .obj + PNGs)"]
    end

    C1 & C2 & C3 <-->|MCP stdio| MJS
    MJS <-->|Authenticated JSON-RPC| TCP
    TCP <-->|Tauri Events & Replies| UI
    UI <-->|Tauri Commands| RS
    RS --> FS
    RS --> PACK
```

1. **Native Rust / Tauri v2 Backend (`src/`)**:
   - Handles windowing, native OS file dialogs (`rfd`), atomic crash-safe autosave and multi-tab session persistence (`src/storage.rs`), strict JSON level schema validation (`src/track.rs`), PNG/AI Blueprint Pack writing (`src/commands.rs`), and the authenticated local TCP MCP bridge (`src/mcp.rs`).
   - Embeds `mcp/threadtrack_mcp.mjs` and `mcp/SKILL.md` directly into the binary via `include_str!` and writes runtime bridge config to `~/.threadtrack/bridge.json`.
2. **Modular Zero-Bundler Frontend (`ui/`)**:
   - Runs directly in the Tauri WebView using native ES modules—no bundler or transpiler needed.
   - Combines a **WebGL2 3D renderer** and **Canvas2D overlay/2D renderer** (`ui/app.js`) with focused modules for the interactive elevation profile (`ui/strip.js`), parent–child transform solving (`ui/mover.js`), spline geometry/warping (`ui/roadgeo.js`, `ui/roadops.js`, `ui/joints.js`), liquids/terrain (`ui/liquids.js`, `ui/rocks.js`), blueprint & OBJ export (`ui/blueprint.js`), and full bilingual localization (`ui/i18n.js`).
3. **Real-Time AI Collaboration Pipeline (`mcp/`)**:
   - When an AI client invokes an MCP tool (such as `track_add_objects` or `track_screenshot`), `threadtrack_mcp.mjs` forwards the authenticated call to the running app over `127.0.0.1:37210`.
   - ThreadCreator executes the operation live on the active document (pushing proper undo history), re-renders the WebGL2 scene, and returns structured JSON or a live viewport screenshot back to the agent.

### Repository Structure

```text
├── src/                # Rust backend (main, commands, mcp, storage, track)
├── ui/                 # Zero-bundler ES module studio frontend (WebGL2, Canvas2D, CSS, i18n)
├── mcp/                # Zero-dependency stdio MCP server & embedded AI level-design skill
├── data/               # Embedded default starter track JSON
├── icons/              # Application icons & installer assets
├── docs/               # Animated demo GIF and preview screenshots
├── Cargo.toml          # Rust crate manifest & Tauri v2 dependencies
├── tauri.conf.json     # Tauri v2 desktop window & bundle configuration
├── CONTRIBUTING.md     # Contributor & development guide
└── LICENSE             # MIT License
```

---

## Getting Started

### Prerequisites

- **Rust (stable, edition 2024)** & **Cargo** — install via [rustup.rs](https://rustup.rs/)
- **Tauri v2 Platform Dependencies**:
  - **Windows**: Visual Studio C++ Build Tools (MSVC) + WebView2 (built into Windows 10/11)
  - **macOS**: Xcode Command Line Tools (`xcode-select --install`)
  - **Linux**: WebKitGTK 4.1 + GTK3 dev libraries (see [Tauri v2 Prerequisites](https://v2.tauri.app/start/prerequisites/))
- **Node.js 18+** *(optional, required only for the live MCP server)*

### Build & Run from Source

```bash
# 1. Clone the repository
git clone https://github.com/xheavy0/ThreadCreator.git
cd ThreadCreator

# 2. Run unit tests
cargo test

# 3. Launch in development mode
cargo run

# 4. Build the optimized release binary
cargo build --release
```

On Windows, the release executable is built at:

```text
target/release/threadcreator.exe
```

### Connecting AI Agents (MCP)

You can connect **Claude Code**, **Codex**, and **Antigravity** directly from the **MCP** panel inside ThreadCreator's Settings (`Ctrl+,`), or from the command line:

```bash
# Inspect MCP bridge & connected client status
./target/release/threadcreator.exe --mcp-status

# Connect all detected AI clients (or pass: claude | codex | antigravity)
./target/release/threadcreator.exe --mcp-connect all
```

> **Note:** The MCP server identifier remains `threadtrack` (and runtime bridge config lives in `~/.threadtrack/`) for seamless backward compatibility with existing client setups.

---

## Live MCP Tools Reference

| Tool | Purpose |
| :--- | :--- |
| `track_get_state` | Read compact live scene stats, bounds, view state, and out-of-bounds object IDs |
| `track_get_ai_brief` | Read the full structured AI blueprint brief (mood, zones, prompt pins, cameras, roads, objects) |
| `track_get_doc` | Read the complete level JSON document including all object IDs |
| `track_set_doc` | Replace the active level document with a validated JSON payload |
| `track_generate_preset` | Generate a playable starter layout (`coliseum`, `rooftop`, `wasteland`, `derby`, `cyberlands`, `blank`) |
| `track_add_road` | Create roads, ramps, bridges, tunnels, winding rivers, or railway splines |
| `track_add_objects` | Place arenas, landmarks, terrain, VFX volumes, spawns, weapons, pickups, traps, zones, or cameras |
| `track_update_objects` | Move, rotate, resize, or update metadata on existing objects by ID |
| `track_edit_road` | Merge, cut, cut lengthwise, straighten, round, or move the points of existing roads |
| `track_arrange_objects` | Duplicate, move, group, parent, lock, or hide roads and objects by ID |
| `track_remove_objects` | Delete roads or objects by ID |
| `track_scatter_traps` | Procedurally scatter combat hazards along roads or across arena floors |
| `track_set_view` | Control 2D/3D mode, lighting mood, biome, weather, map size, gizmo mode, selection, and camera angle |
| `track_screenshot` | Capture a live viewport or `cam_pin` PNG render for visual inspection |
| `track_history` | Step undo / redo history on the active document |

---

## Keyboard Shortcuts

All shortcuts are bound to **physical key codes** (working identically on English and Georgian keyboard layouts) and can be customized in **Settings → Keys** (`Ctrl+,`).

### Key Scripts

**Settings → Keys → Import Script…** reads a text file with your own keys for any action; **Export…** writes every action with its present keys, ready to be edited or shared. A script only names keys, nothing in it is executed.

```ini
# action = key, another key
edit.dup    = Ctrl+D, Shift+D
view.focus  = Shift+F
tool.mine   = Ctrl+M
edit.sort   = none       # no key
mouse.orbit = MMB, Alt+LMB
```

- Actions that the file does not name keep their keys, except a key that the file gives to another action.
- Lines that cannot be used are listed with their number and the reason; the rest is imported. **Undo import** takes it all back.
- JSON works too: `{ "edit.dup": ["Ctrl+D", "Shift+D"] }`. **Reset all** brings back the defaults below.

### Viewport & Camera

| Shortcut | Action |
| :--- | :--- |
| `V` | Toggle 3D / 2D viewport |
| `F5` | Toggle 4-pane Quad View |
| `F` / `Num .` | Focus current selection |
| `0` / `Home` | Fit entire map to view |
| `Num 7` / `Num 1` / `Num 3` | Snap to Top / Front / Right view (`Ctrl+` for Back / Left) |
| `Num 5` | Toggle Perspective / Orthographic projection |
| `Num 0` | Toggle active Camera Viewfinder (`[` / `]` to cycle cameras) |
| `Shift+C` | Save current viewport angle as a new Camera Bookmark |
| `Shift+LMB` / `MMB` / `RMB` | Orbit 3D camera (`Space+LMB` to Pan, `Ctrl+MMB` to Zoom) |

### Transform Gizmos & Hierarchy

| Shortcut | Action |
| :--- | :--- |
| `Q` / `W` / `E` / `S` | Combined / Move / Rotate / Scale gizmo mode |
| `G` / `XG` / `YG` / `ZG` | Modal Grab (free or locked to X / Y / Z axis) |
| `R` | Rotate selection by 45° |
| `L` | Toggle World / Local gizmo orientation |
| `Ctrl+G` / `Ctrl+Shift+G` | Group into Parent container / Ungroup |
| `Ctrl+P` / `Ctrl+Shift+P` | Parent selected objects / Unparent |
| `Ctrl+H` / `Ctrl+Shift+H` | Hide selected / Show all hidden objects |
| `Ctrl+L` / `Ctrl+Shift+L` | Lock selected / Unlock all |
| `Ctrl+Alt+Left drag` | Drag a copy of an object |
| `F2` | Rename the selected object |
| `Ctrl+Shift+V` / `Alt+Shift+N` | Paste as child / Empty child |
| `Shift+C` / `Shift+Click` | While editing points: cut lengthwise / straighten up to a second point |

### Editing, Tools & Files

| Shortcut | Action |
| :--- | :--- |
| `Tab` | Enter/exit Road Point Edit mode (or toggle studio panels) |
| `Shift+A` / `Ctrl+F` | Quick Tool Search / Find in Scene |
| `1`–`7`, `C` | Quick-select core tools (Select, Road Pen, Arena, Mountain, Building, Trap, Secret, Camera) |
| `P`, `A`, `H`, `B`, `N`, `O`, `K`, `T`, `U`, `I`, `J`, `M`, `D` | Cycle tool families (Road, Arena, Elevation, Bridge, World, Blockout, Combat, Traps, Secrets, Prizes, Blueprint, Measure, Erase) |
| `Ctrl+Z` / `Ctrl+Y` | Undo / Redo (`Ctrl+Shift+Z` also Redo) |
| `Ctrl+D` / `Del` | Duplicate / Delete selection |
| `Ctrl+N` / `Ctrl+O` / `Ctrl+S` | New Map / Open / Save (`Ctrl+Shift+S` Save As) |
| `Ctrl+T` / `Ctrl+W` / `Ctrl+Tab` | New Tab / Close Tab / Next Tab |
| `Ctrl+,` / `F1` | Open Settings (Theme, Keys, MCP) / Quick Help |

---

## Contributing

Contributions, bug reports, and feature ideas are warmly welcomed! Please read [`CONTRIBUTING.md`](CONTRIBUTING.md) for environment setup, project architecture details, verification commands, and pull request guidelines.

---

## License & Third-Party Assets

- **ThreadCreator** is open-source software licensed under the [MIT License](LICENSE).
- Bundled UI fonts (**Noto Sans** and **Noto Sans Georgian** in `ui/fonts/`) are licensed under the [SIL Open Font License 1.1](ui/fonts/OFL.txt).
