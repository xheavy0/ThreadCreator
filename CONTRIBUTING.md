# Contributing to ThreadCreator

Thank you for your interest in contributing to **ThreadCreator**! Whether you are fixing a bug, adding a new level-design tool, improving GPU 3D rendering, extending the MCP bridge, or polishing documentation, your contributions are welcome.

---

## Development Environment Setup

ThreadCreator is a **pure Rust** desktop application powered by **[Rune](https://github.com/anomalyco/rune)** and hardware-accelerated **`rune-gpu`** (DX12 / Metal / Vulkan) with zero WebView, Electron, or frontend bundler dependencies.

### Prerequisites

1. **Rust Toolchain (stable, edition 2024)**
   Install via [rustup](https://rustup.rs/):
   ```bash
   rustup update stable
   ```
2. **Platform Build Tools**
   - **Windows**: Visual Studio C++ Build Tools (MSVC) + DirectX 12 GPU.
   - **macOS**: Xcode Command Line Tools (`xcode-select --install`) + Metal GPU.
   - **Linux**: Vulkan driver + standard C/C++ build tools.
3. **Node.js 18+ (Optional)**
   Used only for the zero-dependency stdio MCP server (`mcp/threadtrack_mcp.mjs`).

### Building & Running Locally

```bash
# Run in debug mode
cargo run

# Build optimized release binary (target/release/threadcreator.exe on Windows)
cargo build --release

# Run Rust unit tests
cargo test
```

---

## Project Layout

```text
ThreadCreator/
├── Cargo.toml                 # Rust package & Rune GPU dependencies
├── src/
│   ├── main.rs                # App entry point, Rune AppSpec, fonts, headless scenes, CLI flags
│   ├── editor.rs              # EditorState, camera/pointer/key handlers, Render3DState, background tasks
│   ├── gpu_renderer.rs        # Custom Rune Compositor & WGSL 3D shaders (terrain, lines, multi-slot blit, readback)
│   ├── mesh3d.rs              # 3D terrain heightfield, road/arena/object mesh builder, camera math & picking
│   ├── viewport2d.rs          # 2D top-down vector renderer, 3D/2D gizmos, point handles, VFX, axes triad
│   ├── strip.rs               # Elevation profile strip, multi-point amber selection & 2D arrows
│   ├── road_geo.rs            # Road/river/rail spline geometry builders & plaza/arena polygons
│   ├── road_ops.rs            # Spline deformation, warp, merge, cut, joints, liquids, rocks & parent-child mover
│   ├── track.rs               # Track/level JSON schema validation, normalization & RaceEdit import
│   ├── presets.rs             # Built-in arena & track preset generators + arena readiness analyzer
│   ├── blueprint.rs           # BLUEPRINT.md & Wavefront .obj exporter
│   ├── catalog.rs             # Tool slots, moods, biomes, materials, items & feature definitions
│   ├── i18n.rs                # Full bilingual UI strings (Georgian `ka` & English `en`)
│   ├── icons.rs               # Complete 24x24 duotone studio vector SVG icon catalog
│   ├── theme.rs               # Matte Obsidian & Crisp White studio palette tokens (IEC sRGB->linear)
│   ├── keys.rs                # Layout-independent physical-key shortcut registry & Key Script parser
│   ├── tabs.rs                # Multi-document project tab manager with per-tab undo/redo
│   ├── storage.rs             # Atomic file writes, prefs, tabs, and crash-safe autosave
│   ├── commands.rs            # Native OS file dialogs (rfd), PNG & AI Blueprint Pack export
│   ├── mcp.rs                 # Local TCP MCP bridge (127.0.0.1:37210) & client connectors
│   ├── mcp_ops.rs             # Live execution of all 15 MCP tools
│   └── ui/                    # Rune studio UI (mod.rs, toolbar.rs, viewport.rs, dock.rs, modals.rs)
├── assets/                    # Bundled Noto Sans / Noto Sans Georgian fonts, logo & SVG badges
├── mcp/
│   ├── threadtrack_mcp.mjs    # Zero-dependency Node.js stdio MCP server
│   └── SKILL.md               # Embedded AI agent level-design skill prompt
├── data/
│   └── default_track.json     # Embedded starter track/level document
├── icons/                     # Desktop application icons
└── docs/                      # README demo media and preview screenshots
```

---

## Verification & Quality Checks

Before opening a pull request, please verify your changes with the following checks:

1. **Rust tests & release build**:
   ```bash
   cargo test
   cargo build --release
   ```
2. **Headless GPU visual snapshots** (built into Rune):
   ```bash
   cargo run -- --snap out.png --size 1480x920 --settle --scene coliseum
   ```
   Available scenes: `default`, `coliseum`, `2d`, `quad`, `ka`, `points`, `settings-mcp`, `presets`.
3. **MCP server syntax check**:
   ```bash
   node --check mcp/threadtrack_mcp.mjs
   ```
4. **Bilingual `i18n.rs` parity**:
   ThreadCreator supports both **English (`en`)** and **Georgian (`ka`)** across the entire UI. Keep both language strings in sync in `src/i18n.rs` and `pick(lang, ka, en)` calls.
4. **UI theme & layout consistency**:
   Keep UI chrome aligned with the Matte Obsidian (`#0d0e10` / `#141619`) and Crisp White (`#f4f5f7`) studio palette, using semantic accent colors only where intentionally designated (such as XYZ gizmo axes and Amber-Gold selected road control points).
5. **Backward compatibility**:
   - Preserve the `threadtrack` MCP server ID and `~/.threadtrack` bridge paths so existing Claude Code, Codex, and Antigravity setups keep working seamlessly.
   - Preserve JSON level compatibility validated by `src/track.rs`.

---

## Pull Request Guidelines

- Fork the repository and create a focused feature or bugfix branch from `main` (for example, `fix/profile-arrow-clamp` or `feat/spline-snap`).
- Keep pull requests scoped to a single feature, fix, or refactor so reviews stay fast and clear.
- Write concise, descriptive commit messages (imperative mood, e.g., `Add marquee multi-point elevation arrow clamping`).
- Include before/after screenshots or a short clip for any visual, viewport, or UI change.
- Ensure no local artifacts, build outputs (`target/`), or personal credentials are included in your diff.

---

## Reporting Issues

When opening a GitHub issue, please include:
- **ThreadCreator version / commit hash** and **OS** (Windows / macOS / Linux).
- **Clear steps to reproduce** the behavior (and a sample `.json` level file if relevant).
- **Expected vs. actual result**, along with any console errors or screenshots.

---

## License

By contributing to ThreadCreator, you agree that your contributions will be licensed under the [MIT License](LICENSE).
