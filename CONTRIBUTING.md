# Contributing to ThreadCreator

Thank you for your interest in contributing to **ThreadCreator**! Whether you are fixing a bug, adding a new level-design tool, improving WebGL2 rendering, extending the MCP bridge, or polishing documentation, your contributions are welcome.

---

## Development Environment Setup

ThreadCreator is a **Rust + Tauri v2** desktop application with a **zero-bundler ES module** frontend (`ui/`), so there is no webpack/Vite build step or heavy `node_modules` tree required to run the app.

### Prerequisites

1. **Rust Toolchain (stable, edition 2024)**
   Install via [rustup](https://rustup.rs/):
   ```bash
   rustup update stable
   ```
2. **Tauri v2 System Dependencies**
   - **Windows**: Visual Studio C++ Build Tools (MSVC) and Microsoft Edge WebView2 (pre-installed on Windows 10/11).
   - **macOS**: Xcode Command Line Tools (`xcode-select --install`).
   - **Linux**: `libwebkit2gtk-4.1-dev`, `build-essential`, `curl`, `wget`, `file`, `libxdo-dev`, `libssl-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`.
   See the official [Tauri v2 Prerequisites Guide](https://v2.tauri.app/start/prerequisites/) for distribution-specific package names.
3. **Node.js 18+ (Recommended)**
   Used for fast JavaScript syntax checks (`node --check`) and running the zero-dependency stdio MCP server (`mcp/threadtrack_mcp.mjs`).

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
├── Cargo.toml                 # Rust package & Tauri v2 dependencies
├── build.rs                   # Tauri build script (generates schemas/resources)
├── tauri.conf.json            # Tauri v2 window, bundle, and capability config
├── src/
│   ├── main.rs                # App entry point, Tauri command registration, CLI flags
│   ├── commands.rs            # File dialogs, autosave, PNG & AI Blueprint Pack export
│   ├── mcp.rs                 # Local TCP MCP bridge (127.0.0.1:37210) & client connectors
│   ├── storage.rs             # Atomic file writes, prefs, tabs, and crash-safe autosave
│   └── track.rs               # Track/level JSON schema validation & normalization
├── ui/
│   ├── index.html             # Studio workspace shell & modal markup
│   ├── style.css              # Matte obsidian & crisp white studio design system
│   ├── app.js                 # Core viewport (WebGL2 + Canvas2D), tools, Attribute Manager
│   ├── strip.js               # Elevation profile strip, multi-point selection & 2D arrows
│   ├── mover.js               # Parent-child transform solver & rigid/independent movement
│   ├── roadgeo.js             # Road/river/rail spline geometry builders
│   ├── roadops.js             # Spline deformation, warp, merge, and cut operations
│   ├── roadtools.js           # Road & spline interactive tool helpers
│   ├── joints.js              # Road intersection & junction solver
│   ├── liquids.js             # River, pool, and waterfall rendering helpers
│   ├── rocks.js               # Procedural terrain rock geometry
│   ├── blueprint.js           # BLUEPRINT.md & Wavefront .obj exporter
│   ├── presets.js             # Built-in arena & track preset generators
│   ├── docguard.js            # Document integrity & validation guard
│   ├── keys.js                # Layout-independent keyboard shortcut registry
│   ├── settings.js            # Preferences, overlays, hotkeys, and MCP modal controller
│   ├── tabs.js                # Multi-document project tab manager
│   ├── tooltips.js            # Contextual tooltip overlay system
│   ├── icons.js               # Procedural tool & viewport icon renderers
│   └── i18n.js                # Full bilingual UI strings (Georgian `ka` & English `en`)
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
2. **JavaScript syntax checks** (zero-bundler ESM files in `ui/` and `mcp/`):
   ```bash
   # POSIX / bash / zsh
   for f in ui/*.js mcp/*.mjs; do node --check "$f"; done

   # Windows PowerShell
   Get-ChildItem ui\*.js, mcp\*.mjs | ForEach-Object { node --check $_.FullName }
   ```
3. **Bilingual `i18n.js` parity**:
   ThreadCreator supports both **English (`en`)** and **Georgian (`ka`)** across the entire UI. If you add or rename a UI string key in `ui/i18n.js`, make sure both language tables include the key (with matching function signatures for interpolated labels).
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
