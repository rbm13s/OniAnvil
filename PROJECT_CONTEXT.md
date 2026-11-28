# OniAnvil — Comprehensive Project Context & Architectural Specification

> **Purpose of this Document:**
> This document serves as the single source of truth for the **OniAnvil** project. It provides an exhaustive synthesis of the architectural foundations, technical decisions, engine design, completed milestones, release protocols, and deferred roadmap items. Any AI agent or software engineer joining this project can read this document to instantly recover complete contextual awareness and continue development seamlessly.

---

## 1. Executive Summary & Core Philosophy

- **Project Name:** OniAnvil (`onianvil`)
- **Repository:** `https://github.com/rbm13s/OniAnvil`
- **Current Version:** `v1.2.1` (Production Release)
- **License:** MIT License
- **Author/Maintainer:** rbm13s & OniAnvil Contributors

### The Core Vision
Most existing pixel art tools (such as Aseprite) store projects in opaque, proprietary binary formats (`.ase`/`.aseprite`) that require export steps to become usable in game engines, and treating sprite sheets as secondary export targets rather than first-class editing citizens.

**OniAnvil flips this paradigm:**
1. **Atlas-First Architecture:** The workspace canvas is fundamentally a 2D game-ready texture atlas / sprite sheet (`RgbaImage`). Frames are sub-rectangles sliced by a grid. There is zero translation overhead between what the artist paints and what the game engine renders.
2. **Zero Vendor Lock-in (Dual Companion Storage):** Projects are stored as two co-located files:
   - `character.png` — Standard lossless PNG sprite sheet openable by any image viewer, engine (Godot, Unity, Unreal, Defold), or web tool.
   - `character.onianvil.json` — Human-readable companion metadata sidecar storing layer hierarchies, animation tags, frame durations, playback directions, custom palettes, named skin swaps, pivot points, gameplay action points, and reference sketch transformations.
3. **Cross-Platform & Dependency-Light:** Built in Rust using `egui`/`eframe` and hardware acceleration via `wgpu` on desktop and `glow` on WebAssembly. Native self-contained binaries on Windows, Linux, and macOS Universal (Apple Silicon & Intel).

---

## 2. Technology Stack & Dependencies

| Layer | Component | Version / Target | Details |
| :--- | :--- | :--- | :--- |
| **Language** | Rust | 2021 Edition (1.80+) | Safe memory management, zero-cost abstractions, multi-threading. |
| **GUI Framework** | `egui` / `eframe` | `0.31` | Immediate mode GUI library with custom vector widgets and low latency. |
| **Desktop Graphics** | `wgpu` | Via `eframe` desktop feature | DirectX 12, Vulkan, and Metal hardware-accelerated pipeline. |
| **Web Graphics** | `glow` (WebGL2) | Via `eframe` wasm32 feature | Hardware-accelerated OpenGL ES 3.0 / WebGL2 canvas in modern browsers. |
| **Image Processing** | `image` | `0.25` | Lossless PNG encoding/decoding, GIF animation, WebP, JPEG, ICO. |
| **Serialization** | `serde`, `serde_json` | `1.0` | Companion JSON metadata, persistent app settings, and locales. |
| **Native Dialogs** | `rfd` | `0.15` | Native desktop OS file dialogs (Win32, GTK3/X11, AppKit). |
| **HTTP Client** | `ehttp` | `0.5` | Asynchronous, non-blocking GitHub release update checker. |
| **Base64** | `base64` | `0.22` | Embedded sketch images and WebAssembly local storage serialization. |
| **System Paths** | `directories` | `6.0` | Standard OS paths for local cache, autosaves, and configuration. |
| **Web Builder** | `trunk` | `0.21`+ | WebAssembly bundler compiling `index.html` into `docs/app/`. |
| **Icons & Packaging** | `winresource` | `0.1` | Embedded Windows `.ico` resource (conditionally compiled on desktop only). |

---

## 3. Repository & Directory Structure

```
OniAnvil/
├── .agents/
│   └── skills/
│       ├── release-checklist/SKILL.md  # Mandatory 3-phase release protocol
│       └── ub-mode/SKILL.md            # "First Make It Work, Then Make It Right" principles
├── .github/
│   └── workflows/
│       └── build.yml                   # CI/CD: Linux (deb+tar.gz), macOS Universal (app+zip),
│                                       # Windows (exe+zip), wasm check & automated GitHub Release
├── assets/
│   ├── fonts/                          # Font Awesome Free solid icons (.ttf)
│   ├── locales/                        # 37 localized JSON dictionaries (en.json, ru.json, etc.)
│   ├── samples/                        # Starter demo project (Cat 2D Pixel Art by xzany)
│   ├── icon_256x256.jpg, icon_512x512.jpg, icon_1024x1024.jpg, icon_2048x2048.jpg
│   └── icon.ico                        # Application icons and logos
├── docs/                               # GitHub Pages static site (HTML, CSS, screenshots)
│   ├── app/                            # Deployed WebAssembly build (index.html, wasm, js, fonts)
│   ├── screenshots/                    # UI showcase screenshots
│   ├── index.html, ru.html, etc.       # 37 localized landing pages
│   └── README-*.md                     # 36 localized README translations
├── tools/
│   └── generate_changelog/             # Standalone lightweight CI tool for structured release notes (0 external deps)
├── src/
│   ├── main.rs                         # Application entry point, window init & font loading
│   ├── app.rs                          # OniAnvilApp state, docking layout, hotkey bindings
│   ├── i18n.rs                         # 37-language i18n manager with 100% dictionary key parity
│   ├── theme.rs                        # 35 ergonomic, console & CRT themes
│   ├── web.rs                          # WASM dynamic font loading queue and browser bindings
│   ├── canvas/
│   │   ├── mod.rs
│   │   ├── viewport.rs                 # Pan, zoom, coordinate space conversions
│   │   ├── renderer.rs                 # Pixel rendering, checkerboard, onion skin, grid lines
│   │   └── overlays.rs                 # Selection marching ants, gizmos, pivot points
│   ├── history/
│   │   ├── mod.rs
│   │   └── command.rs                  # Undo/Redo stack with resolution-adaptive depth scaling
│   ├── io/
│   │   ├── mod.rs
│   │   ├── storage.rs                  # Atomic companion file saving (.png + .onianvil.json)
│   │   ├── autosave.rs                 # 45-second background autosave and crash recovery
│   │   ├── export.rs                   # Extruded border PNG, animated GIF, engine JSON export
│   │   ├── packer.rs                   # Tight texture atlas packing with trimming and POT sizing
│   │   ├── updater.rs                  # Asynchronous GitHub Releases update check
│   │   └── settings.rs                 # App settings, recent files, recent colors
│   ├── model/
│   │   ├── mod.rs
│   │   ├── project.rs                  # Core Project: atlas buffer, layer compositing, slicing
│   │   ├── document.rs                 # Document container with undo history
│   │   ├── frame.rs                    # Frame metadata, tag directions, layer blend modes
│   │   ├── inbetween.rs                # Frame interpolation: Pixel Flow, Dither Morph, Cross Dissolve
│   │   ├── metadata.rs                 # Companion JSON serialization schema
│   │   ├── palette.rs                  # 25+ retro palettes, live swaps/skins, Bayer dithering
│   │   └── sketch.rs                   # Background reference sketch state and sampling
│   ├── tools/
│   │   ├── mod.rs                      # Active tool definition, brush sizes, stamp brushes
│   │   ├── stroke.rs                   # Bresenham lines, 1px Pixel-Perfect corner cleaner
│   │   ├── fill.rs                     # BFS queue flood fill, gradients, HSV adjustments
│   │   ├── shapes.rs                   # Rectangles, ellipses, 3-click quadratic Bézier curves
│   │   ├── selection.rs                # Rect marquee, 8-connected polygon lasso, magic wand
│   │   ├── filters.rs                  # 3x3 convolution kernels (blur, sharpen, edge, emboss)
│   │   └── transforms.rs               # RotSprite, arbitrary rotation, Scale2x upscaling
│   └── ui/
│       ├── mod.rs
│       ├── top_bar.rs                  # Global menu bar (File, Edit, Project, View, Select, Help)
│       ├── left_dock.rs                # 15-tool palette sidebar, tool properties
│       ├── center_workspace.rs         # Hardware canvas viewport host
│       ├── right_dock.rs               # Layers, frame tags, palette skins, preview player
│       ├── bottom_dock.rs              # Multi-track animation timeline with hold multipliers
│       ├── color_picker.rs             # RGB/HSV sliders, two-point color ramp generator
│       ├── start_screen.rs             # Recents, New Project Wizard, Cat demo starter
│       └── modals.rs                   # Advanced dialogs (Slicer, 9-Grid, RotSprite, Palette Remap)
├── build.rs                            # Windows resource compiler integration (gated from wasm)
├── build_wasm.ps1, build_wasm.sh       # Convenience WebAssembly compilation scripts
├── Cargo.toml                          # Dependency manifest and target configurations
├── index.html                          # Root WebAssembly template for Trunk
├── Trunk.toml                          # Trunk compilation and build server config
└── README.md                           # Master English project documentation
```

---

## 4. Architectural & Technical Decisions

### 4.1. Atlas-First Data Model
Instead of storing isolated individual frame images in memory and stitching them only upon export, `OniAnvil` maintains the entire project atlas as a unified 2D pixel buffer (`RgbaImage` in `src/model/project.rs`).
- Slices are derived on the fly:
  $$\text{Cell Origin X} = (\text{frame\_index} \pmod{\text{columns}}) \times \text{frame\_width}$$
  $$\text{Cell Origin Y} = (\text{frame\_index} \mathbin{/} \text{columns}) \times \text{frame\_height}$$
- **Benefits:**
  - Zero discrepancies between timeline preview and exported game atlas.
  - Seamless switching between **Frame View** (focusing on one frame) and **Atlas View** (viewing the entire grid).
  - Direct hardware upload to GPU textures (`egui::TextureHandle`) with nearest-neighbor texture sampling.

### 4.2. Multi-Layer Compositing Engine
- Each frame in the atlas supports multiple discrete layers (`src/model/frame.rs`):
  - Layer properties: `name`, `visible`, `opacity` ($0.0..=1.0$), `locked`, `blend_mode` (Normal, Multiply, Screen, Overlay, Darken, Lighten, Color Dodge, Color Burn).
  - When editing a specific layer, strokes only mutate pixels belonging to that layer.
  - The composite view is generated on CPU via multi-layer pixel blend equations and uploaded to the GPU texture cache.

### 4.3. Dual Companion Storage Architecture
- Projects are saved as `filename.png` and `filename.onianvil.json`.
- **Atomic File Writing (`src/io/storage.rs`):**
  - To prevent file corruption during OS crashes, unexpected power loss, or write interruptions, OniAnvil writes both the `.png` and `.json` to `.tmp` files first (`filename.png.tmp`, `filename.json.tmp`).
  - Once both writes succeed, the files are atomically renamed to their final targets via `std::fs::rename`. If any write fails, all temporary files are cleaned up and the original project remains untouched.
- **Background Autosave & Crash Recovery (`src/io/autosave.rs`):**
  - Runs in the background on a 45-second timer.
  - Skips disk writes if no changes occurred (`unsaved_changes == false`).
  - Uses raw byte comparisons (`chunks_exact(4)`) to minimize overhead.
  - Native recovery files are stored in OS app-data directories (`directories::ProjectDirs`). WebAssembly builds serialize to browser `LocalStorage`.

### 4.4. Adaptive History Stack (OOM Prevention)
- History snapshots (`HistorySnapshot` in `src/history/command.rs`) store atlas state and metadata diffs for undo/redo.
- Storing 100 full copies of huge atlases ($2048 \times 2048$ RGBA) would consume several gigabytes and trigger Out-Of-Memory (OOM) crashes.
- OniAnvil employs **resolution-adaptive depth scaling**:
  - $\le 256 \times 256$ pixels $\rightarrow$ **100 undo steps**
  - $\le 512 \times 512$ pixels $\rightarrow$ **60 undo steps**
  - $\le 1024 \times 1024$ pixels $\rightarrow$ **30 undo steps**
  - $> 1024 \times 1024$ pixels $\rightarrow$ **15 undo steps**

### 4.5. Hardware Canvas & Viewport Rendering
- Infinite sub-pixel panning with mouse wheel drag or middle mouse button.
- Cursor-centered zooming from $10\%$ to $6400\%$.
- Custom shaders and overlay passes in `src/canvas/renderer.rs`:
  - Checkerboard transparency background with customizable light/dark/CRT patterns.
  - Sub-pixel grid rendering that gracefully fades when zoomed out to prevent visual moiré noise.
  - **Multi-Frame Onion Skinning:** Configurable ghosting with colored tints (green for past frames, red for future frames) and adjustable opacity falloff.
  - **Selection Marching Ants:** Animated dual-tone boundary outline for active selections.
  - **Action & Pivot Gizmos (Per-Frame Action Points):** Global sprite `Origin` combined with per-frame `ActionPointCoord` coordinates stored in `FrameMeta`. Supports onion-skin trajectory lines and ghosted crosshairs for past/future frames, active frame badge in the right dock, `Copy from Prev` and `Apply to All` helpers, and per-frame `"pivot"` + `"actionPoints"` serialization in game engine JSON exports.

### 4.6. Precision Pixel Tools & Algorithms
1. **Pixel-Perfect Pencil (`src/tools/stroke.rs`):**
   - Automatically eliminates undesirable $2 \times 2$ "staircase L-corners" on 1-pixel line strokes while preserving intended pixel clusters.
2. **Robust Polygon Lasso (`src/tools/selection.rs`):**
   - Implements 8-connected boundary rasterization with 4-connected exterior flood-fill.
   - Eliminates interior hole dropouts even on complex self-intersecting lasso loops.
3. **Queue-Based BFS Flood Fill (`src/tools/fill.rs`):**
   - High-performance queue-based breadth-first search with configurable color tolerance ($0..=255$). Supports contiguous vs. global color replacement.
4. **RotSprite Arbitrary Rotation (`src/tools/transforms.rs`):**
   - Implements the classic RotSprite algorithm (Scale8x + directional sampling + intermediate error reduction), allowing arbitrary angle rotation of pixel art without blurring.
5. **3x3 Matrix Convolutions (`src/tools/filters.rs`):**
   - Blur, Sharpen, Edge Detect, and Emboss filters with transparency/alpha preservation.
6. **Extruded Atlas & Direct Game Engine Exports (`src/io/export.rs`):**
   - Duplicates outer frame pixel borders into transparent margins to prevent texture bleed during bilinear filtering and mipmapping in 3D and 2D game engines.
   - **Aseprite JSON Array Standard (`encode_sprite_sheet_json` / `encode_packed_atlas_json`):** Includes normalized `frames[i].pivot` (`0.0..=1.0` for Unity/TexturePacker), pixel `frames[i].origin`, per-frame `frames[i].actionPoints`, `meta.frameTags`, `meta.layers`, and `meta.slices` with per-frame `keys`.
   - **Direct Binary Aseprite Export (`encode_aseprite_bytes`):** Generates standalone `.aseprite` / `.ase` binary files (128-byte header `0xA5E0`, frame headers `0xF1FA`, sRGB profile `0x2007`, palette `0x2019`, layers `0x2004`, frame tags `0x2018`, slices with per-frame keys `0x2022`, and RFC 1950 ZLIB-compressed cel chunks `0x2005`) for zero-plugin import into Unity's official *2D Aseprite Importer* and Godot's *Aseprite Wizard*.
   - **Native Godot 4 `SpriteFrames` Export (`encode_godot_sprite_frames_tres`):** Generates `.tres` resources (`format=3`) with `AtlasTexture` sub-resources, per-frame `metadata/action_points` + `metadata/origin`, hold durations, and automatic Forward / Reverse / Ping-Pong tag expansion for instant use on `AnimatedSprite2D`.

### 4.7. Advanced Color Engine & Palette System
- Over 25 authentic retro palettes:
  - **DawnBringer:** DB8 (8 colors), DB16 (16 colors), DB32 (32 colors) by Richard Fhager.
  - **Windows 95 (256):** Complete classic 256-color system palette.
  - **Retro Consoles & Systems:** PICO-8, NES (55), SNES (32), Game Boy (4), GBC (31), Sega Genesis (34), Atari 2600 (104), Commodore 64 (16), ZX Spectrum (15), CGA (16), EGA (64), Amstrad CPC (27), MSX (15), Apple II (15).
- **Instant Palette Swapping (Skins):** Allows defining multiple skin variants (e.g. Default, Golden Armor, Shadow, Frozen). Swapping skins performs an instant single-pass remap across the entire atlas buffer.
- **Quantization & Dithering:** Converts arbitrary art into active palettes using Bayer 2x2, 4x4, 8x8, or Blue Noise dithering with strength control.
- **Two-Point Color Ramp Generator:** Generates smooth perceptual gradients between two selected colors.
- **Import/Export:** Full support for `.gpl` (GIMP Palette), `.pal` (JASC PAL), `.hex`, and PNG palette image swatches.

### 4.8. Localization & Theme Engine
- **37 Locales (`src/i18n.rs`):** English, Russian, Ukrainian, Belarusian, Kazakh, Georgian, Armenian, Azerbaijani, Uzbek, German, French, Spanish, Italian, Portuguese, Polish, Czech, Slovak, Slovenian, Bulgarian, Serbian, Croatian, Dutch, Danish, Norwegian, Swedish, Finnish, Estonian, Latvian, Lithuanian, Hungarian, Romanian, Greek, Turkish, Japanese, Korean, Simplified Chinese, Traditional Chinese.
  - 100% dictionary key parity validated by automated tests (`test_locale_dictionaries_key_parity`).
  - Dynamic font loading queue for non-Latin alphabets on WebAssembly (`web/fonts/NotoSans*.ttf`).
- **35 Themes (`src/theme.rs`):**
  - Modern Studio Dark, Studio Light, Pitch Black, Nord Frost, Dracula, Cyberpunk, Synthwave, Monokai Pro, Tokyo Night, Gruvbox, Catppuccin.
  - Authentic CRT Phosphors: Amber CRT, Green CRT, Cyan CRT.
  - Retro Consoles: PlayStation 1, PlayStation 2, Dreamcast, SNES, Genesis, Game Boy.
  - Vintage Computers: C64, ZX Spectrum, Amiga Workbench, Atari ST, Apple II, DOS CGA, Mac Classic, Windows 98.

### 4.9. Reference Sketch Baking & AI Pseudo-Pixel Art Engine
- **Modal Dialog with Live Preview (`src/ui/modals.rs`):** Dedicated modal for rasterizing reference sketch images directly into sprite pixels with real-time canvas preview and target palette swatch preview.
- **Flexible Palette Targeting:**
  - Active project palette.
  - Predefined retro palettes (PICO-8, DB16/32, Game Boy, NES, Commodore 64, etc.) with an option to adopt as the active project palette.
  - Original colors (direct color sampling without palette quantization).
- **Configurable Dithering:** None, Bayer 4x4, Bayer 8x8 with spread/strength slider (`1.0..=64.0 px`).
- **Crisp Pixel & Clean Line Preservation Mode:**
  - Solves the problem of AI-generated pseudo-pixel art (which contains anti-aliased gradients between pixel blocks, diffusion noise, and fuzzy halos).
  - Majority/Dominant color voting in the cell footprint (`PixelPrecisionMode::Dominant`), snapping blurry transitions to solid dominant colors.
  - Center-point (`PixelPrecisionMode::Center`) and area-average (`PixelPrecisionMode::Average`) alternatives.
  - Outline/Edge Protection (`edge_protection`): prevents dithering from breaking solid outlines and high-contrast edges into noisy dots.
  - Configurable alpha threshold cutoff (1..255) to eliminate semi-transparent fringe.

### 4.10. Pixel Art Frame Inbetweening & Animation Tweening Engine (`src/model/inbetween.rs`)
- **Objective:** Generate smooth intermediate inbetween frames between consecutive keyframes without introducing subpixel blurring, fuzzy interpolation artifacts, or non-palette colors.
- **Core Algorithms (`InbetweenAlgorithm`):**
  1. **Pixel Flow (`PixelFlow`):** Discrete particle matching engine. Accelerates pixel vector lookups using a spatial 2D cell grid (8×8 px buckets) within a configurable search radius (default 16 px). Matches source pixels to target pixels using combined spatial distance and color difference weighting, then steps them discretely along their displacement vectors. Single-pixel pinhole gaps are cleaned up with an intelligent 1-pixel dilation pass.
     - **Flow Directions (`FlowDirection`):**
       - `Bidirectional`: Forward pass from Frame A to B, combined with a reverse fill pass from B to A to eliminate blank unmapped holes (best for motion, jumps, walk cycles).
       - `Forward`: Classic Frame A $\rightarrow$ Frame B vector projection (best for morphing/disappearing shapes).
       - `Reverse`: Matches target pixels back to source pixels (Frame B $\leftarrow$ Frame A). **Essential for explosions, particle bursts, and blooming magic effects**, allowing a tiny single-pixel spark to smoothly expand outward into a large smoke/fire cloud without premature popping.
  2. **Dither Morph (`DitherMorph`):** Uses an ordered 8×8 Bayer dithering threshold matrix to cross-fade pixels organically between Frame A and Frame B. Preserves exact pixel boundaries and sharp silhouette integrity without generating unindexed transitional colors.
  3. **Cross Dissolve (`CrossDissolve`):** Linear color blend $(1 - t) A + t B$ combined with perceptual redmean distance snapping against the active palette, ensuring zero out-of-gamut colors.
- **Timeline Modes & Multi-Frame Generation (`InbetweenMode`):**
  - `SinglePair`: Interpolates $N$ inbetweens between the current frame and the next frame (wraps seamlessly to frame 0 if on the final frame).
  - `AllFrames`: Mass batch interpolation across the complete animation. Automatically expands animation tag boundaries (`tag.from`, `tag.to`), shifts frame indices, adjusts clip metadata, and rebuilds the composite texture atlas.
- **Visual Timeline Tracking (`FrameMeta.is_generated`):**
  - Inbetween frames are marked with `is_generated: true`.
  - Visualized as `#2(g)` on the timeline ruler ticks, `V1:#2(g)` on track clip headers, and an amber border highlight in modal filmstrips to prevent artists from confusing generated frames with authored keyframes.
- **Zero-Latency Modal Architecture (`InbetweenModalState` in `src/ui/modals.rs`):**
  - Natural height constraint via `ui.columns(2)` preventing window height explosion.
  - Embedded live preview player with Play/Pause, step controls, FPS slider, frame counter, and scrollable horizontal filmstrip.
  - Preview frames are pre-baked into GPU `TextureHandle`s and repainted on timer ticks rather than per-frame allocations, ensuring silky-smooth 60 FPS UI performance.

---

## 5. Roadmap Status & Milestone Progress

```mermaid
flowchart TD
    M1["Milestone 1: Core Engine & Hardware Canvas"] -->|Done| M2["Milestone 2: Layers & Multi-Track Timeline"]
    M2 -->|Done| M3["Milestone 3: Color Engine, Swaps & Dithering"]
    M3 -->|Done| M4["Milestone 4: Professional FX & Sheet Slicer"]
    M4 -->|Done| M5["Milestone 5: 37 Locales, 35 Themes & Companion I/O"]
    M5 -->|Done| M6["Milestone 6: Multi-Platform CI/CD & v1.0.0 Release"]
    M6 --> PostV1["Post-v1.0.0 Backlog & Future Expansions"]
```

### Completed Milestones (All Shipped in v1.0.0)

- [x] **Milestone 1: Core Engine & Hardware Canvas (Complete)**
  - Atlas-first data model, infinite viewport pan/zoom, nearest-neighbor GPU texture rendering, pixel grid, transparent checkerboard.
  - Core tools: Pencil (Pixel-Perfect), Eraser, Eyedropper, Line, Curve, Rectangle, Ellipse.
- [x] **Milestone 2: Multi-Layer Timeline & Onion Skinning (Complete)**
  - Multi-track timeline dock with per-frame hold multipliers, drag-and-drop reordering, duplicate/delete.
  - Animation tags with custom colors and playback directions (Forward, Reverse, Ping-Pong).
  - Multi-frame onion-skin ghosting with customizable past/future tints.
- [x] **Milestone 3: Advanced Color Engine & Palette System (Complete)**
  - 25+ retro palettes (DB8, DB16, DB32, Windows 95, NES, PICO-8, etc.).
  - Instant character skin swapping with atlas remapping.
  - Bayer & Blue Noise dithering, Shading Brush (Dodge/Burn), color ramp generator, GPL/PAL/HEX import/export.
- [x] **Milestone 4: Professional FX & Game Engine Exports (Complete)**
  - RotSprite arbitrary angle rotation algorithm.
  - 3x3 convolution filters (blur, sharpen, edge detect, emboss).
  - Automatic pixel outline generator (Outside, Inside, Centered).
  - Sheet Slicer with autocorrelation boundary detection.
  - 9-grid (9-slice) UI scalable preview modal.
  - Extruded border PNG, animated GIF, and standard game engine JSON export.
- [x] **Milestone 5: Internationalization, Theming & Reliability (Complete)**
  - Full native UI localization across 37 languages with 100% key parity.
  - 35 curated themes (modern, retro consoles, vintage computers, CRT phosphors).
  - Atomic file saving (`.tmp` + rename) and 45-second background autosave crash recovery.
  - Non-blocking asynchronous GitHub release update checker (`ehttp`).
- [x] **Milestone 6: Multi-Platform Release & GitHub Pages Deployment (Complete)**
  - GitHub Actions CI/CD matrix:
    - Linux (`OniAnvil-linux-x86_64.tar.gz` + `onianvil_*_amd64.deb`)
    - macOS Universal (`OniAnvil-macos-universal.zip` with Apple Silicon + Intel binary)
    - Windows (`OniAnvil-windows-x86_64.zip` with embedded icon)
    - WebAssembly build deployed to GitHub Pages (`docs/app/`)
  - Automated categorized release notes via `tools/generate_changelog/src/main.rs`.
  - Production Release `v1.0.0` tagged and published.

---

## 6. Deferred Features & Backlog (Post-v1.0.0 Ideas)

These items were analyzed, designed, or discussed during development and intentionally deferred for future minor/major releases:

1. **Issue 2.2 — WebAssembly Dual File Download (Deferred):**
   - In browser builds, saving both `.png` and `.json` in quick succession can trigger browser multi-download blockers or prompt the user twice.
   - *Status:* Deferred because native desktop builds are the primary production targets, while the web version remains an experimental preview. Future solution: package into a single `.zip` file on WASM.
2. **Audio Sync Track for Animation Timeline:**
   - Ability to import `.wav`/`.ogg` audio files and display a waveform track on the bottom timeline.
   - Allows synchronizing pixel animation frames with audio cues (footsteps, weapon swings, spell impacts).
3. **Tilemap & Autotile Mode (16-Pipe / Wang Bitmasking):**
   - Specialized canvas view for painting repeating terrain tiles with live 3x3 neighbor connection rules and collision mask tagging.
4. **2D Skeletal / Mesh Warping (Puppet Animation):**
   - Lightweight 2D bone deformation system allowing keyframing rotation of character limbs without manually repainting every frame from scratch.
5. **Scripting & Extension API (Lua or Rhai):**
   - Embedded scripting environment enabling the community to write procedural pixel generators, custom dither brushes, batch processing scripts, and custom engine export formats.
6. **Native Game Engine Import Plugins:**
   - Official Godot GDExtension / editor plugin and Unity package that directly watches `.onianvil.json` and automatically imports sprite frames, collision shapes, pivot points, and animations without manual setup.
7. **Real-Time P2P Collaborative Editing:**
   - Multi-cursor networked painting using CRDT (Conflict-free Replicated Data Types) or state synchronization over WebRTC for pair sprite art.

### 6.1. Technical Debt & Code Audit Findings (Audit of v1.2.1, November 2026)

Baseline at audit time: `cargo clippy --all-targets` is clean for `src/` (only 2 `unused variable` warnings for `target_os`/`target_env` in `build.rs` on non-Windows hosts); `cargo test` passes 106/106. Items are grouped by priority.

#### 🔴 Critical — Data Loss Risks

1. **Corrupted JSON silently replaced with defaults** (`src/io/storage.rs`, `build_project_from_bytes`):
   - A `serde_json::from_slice` failure falls back to `ProjectMetadata::new_config(...)` (1×1 grid) without notifying the user. The next save overwrites all tags, frames, pivots and layers in the companion JSON.
   - *Fix:* surface the parse error to the user and block silent overwrite of the original JSON.
2. **Failed active-layer decode duplicates the composite** (`src/io/storage.rs`, `build_project_from_bytes`):
   - If the active layer's `embedded_base64` fails to decode, `active_rgba` stays equal to the PNG, which is the **composite of all layers**. All layers then render twice. Broken inactive layers silently become blank.
   - *Fix:* validate every layer decode (and its dimensions) and report failures.
3. **Non-atomic PNG + JSON save** (`src/io/storage.rs`, `save_to_native_path`):
   - On `rename` failure the fallback calls `remove_file(original)` and retries. If the retry also fails, the original is already gone. A crash between the two renames leaves a new PNG paired with an old JSON.
   - *Fix:* use a replacing rename (`tempfile::persist` / `MoveFileEx` on Windows), never delete the original first; consider a version/checksum link between the pair.
4. **Autosave protects only one document** (`src/app.rs`, `src/io/autosave.rs`):
   - Only the active document is autosaved, and all documents share one `autosave_recovery.*` slot.
   - Saving **any** document calls `clear_recovery`, which wipes recovery data of other unsaved tabs.
   - *Fix:* one recovery slot per document (e.g. keyed by a document ID).
5. **Web autosave loses layers and hits storage limits** (`src/io/autosave.rs`, wasm branch):
   - Only `project.atlas_rgba` (the active layer) is encoded. Metadata is written without layer `embedded_base64` (`layer_rgba` is `#[serde(skip)]`), so restoring a multi-layer project yields blank inactive layers.
   - Base64 is stored via eframe `Storage` (localStorage, ~5 MB limit), so autosave silently fails for large atlases.
   - *Fix:* reuse the layer-embedding logic of the regular save; consider IndexedDB.

#### 🟠 Serious — Stability & Correctness

6. **No input size limits:** `decode_png_bytes`, `decode_image_bytes` and base64 layers are decoded without `image::Limits`. `ProjectMetadata::frame_origin` computes `col * frame_width` without `saturating_mul`, so huge JSON values overflow (panic in debug, wrong coordinates in release).
7. **Wrong sketch lookup order** (`build_project_from_bytes`): a relative sketch path is first checked against the **current working directory** (`candidate.exists()`) and only then against the project folder, so an unrelated file with the same name can be picked up. Sketches outside the project folder are saved as absolute paths, which breaks portability and exposes the local disk layout.
8. **Linked frames sync only the active layer:** `Project::sync_linked_frames` operates on `atlas_rgba` only, so linked frames diverge in other layers.
9. **Panic on a broken embedded locale:** `expect("Failed to parse assets/locales/en.json")` in `src/i18n.rs` runs outside tests. *Fix:* fall back to keys or an empty map.

#### 🟡 Performance Bottlenecks

10. **Every canvas change rebuilds everything** (main bottleneck). On `canvas_dirty`, i.e. on every brush stamp, `CanvasRenderer::ensure_texture` does:
    - `ensure_layers_initialized()` — a full atlas clone into the active layer;
    - `sync_linked_frames()` — frame copying;
    - `sync_active_layer()` — **another** full atlas clone;
    - `to_color_image()` — a CPU composite of all layers via `get_pixel`/`put_pixel` with f32 blending;
    - a full GPU upload of the atlas **and all L layers**, each copied into a `ColorImage`.

    That is ~3+2L full-image copies, one composite and L+1 texture uploads per painting frame. *Fix:* dirty-rect tracking with `TextureHandle::set_partial`, re-upload only the modified layer.
11. **The active layer is stored twice** (`atlas_rgba` and `layers[active].layer_rgba`). Each history snapshot (`ProjectDocument::current_snapshot`) clones the atlas, all layers and the active layer again. The depth limit (`max_depth_for_resolution`) ignores layer count: a 1024² canvas with 8 layers costs ~36 MB per step, ~1 GB at 30 steps. *Fix:* delta/tile-based snapshots or `Arc` copy-on-write layers; single source of truth for the active layer.
12. **`HistoryStack::push`** evicts with `Vec::remove(0)` (O(n)); use `VecDeque`. Snapshots are often taken **before** checking whether anything changed (e.g. action-point operations in `app.rs`), wasting a full clone when nothing changes.
13. **Selections as `HashSet<(i32, i32)>`** (`src/tools/fill.rs`, filters) are slow and memory-heavy for large selections. A bitmask (`Vec<bool>` / bitset) would be an order of magnitude faster.
14. **Heavy work on the UI thread:** saving (PNG + base64 per layer + pretty JSON), autosave every 45 s, sketch loading (decode → re-encode PNG → base64) and sketch baking all cause visible freezes. *Fix:* move to a worker thread and deliver results via `IoEvent`.
15. **Sketch sample cache** (`Project::bake_sketch_advanced`) performs a redundant `grid.clone()` on both cache hit and miss.
16. **Minor:**
    - the window title (`ViewportCommand::Title`) is sent every frame even when unchanged;
    - per-pixel `get_pixel`/`put_pixel` loops are used everywhere (`packer`, `export`, `merge_layer_down`, `ensure_layers_initialized`) where row-slice copies would do.

#### 🔵 Maintainability & Infrastructure

17. **Oversized files:** `src/ui/modals.rs` (~5.7k lines), `src/app.rs` (~3.5k), `src/model/project.rs` (~2.7k), `src/canvas/renderer.rs` (~2k). Split by modal and subsystem.
18. **Two ways to record history:** some code calls `doc.history.push(snap)`, other code calls `record_history()`. Only `record_history()` sets `has_unsaved_changes = true`, so operations that use `push` may leave the project marked as clean, skipping the close warning and autosave. *Fix:* a single transaction/command entry point (`src/history/command.rs` is a starting point).
19. **Duplicated code:** the layer/sketch base64 embedding logic is repeated in the native and wasm branches of `storage.rs`. The alpha-blending formula is duplicated in `merge_layer_down` and `composited_atlas_rgba`.
20. **CI gaps:** `.github/workflows/build.yml` runs only on `v*` tags and manual dispatch. It has no `cargo test`, `clippy` or `fmt --check` steps and does not run on push/PR, so regressions surface only at release time.
21. **`Cargo.toml`:**
    - no `[profile.release]` (`lto`, `codegen-units = 1`, `strip`; `opt-level = "z"` for wasm);
    - no `rust-version`;
    - `gen_locales` is a `[[bin]]` and gets built and installed with the app (move to `examples/` or an `xtask`);
    - `MAX_HISTORY_DEPTH` is marked `#[allow(dead_code)]` and unused.
22. **Tests depend on the working directory:** they read fixtures by relative paths (`web/fonts/*.ttf`, `cat_walk.png`). Use `env!("CARGO_MANIFEST_DIR")`.

#### Recommended Order of Work

1. Items 1–3: explicit error on broken JSON, validated layer decoding, atomic save without deleting the original.
2. Items 4, 5 and 18: a recovery slot per document, layers in web autosave, a single history entry point.
3. Items 10–11: partial texture updates and a single source of truth for the active layer (largest performance win).
4. Item 20: run `cargo test` + `clippy` in CI on every push/PR.

---

## 7. Mandatory Release Protocol & Operational Rules

Whenever preparing or cutting a new release, all contributors and agents **must strictly adhere** to the 3-phase release procedure specified in [`.agents/skills/release-checklist/SKILL.md`](.agents/skills/release-checklist/SKILL.md):

### Phase 1: Local Preflight & Version Tagging
1. Run local test suite:
   ```powershell
   cargo test --release
   cargo check --target wasm32-unknown-unknown
   cargo clippy --all-targets -- -D warnings
   ```
   *Must pass with 0 errors and 0 warnings.*
2. Bump `version = "X.Y.Z"` in `Cargo.toml`.
3. Commit and push:
   ```powershell
   git commit -am "chore(release): bump version to vX.Y.Z"
   git push origin main
   ```
4. Tag and push:
   ```powershell
   git tag -a vX.Y.Z -m "OniAnvil vX.Y.Z: <Summary>"
   git push origin vX.Y.Z
   ```

### Phase 2: GitHub Actions CI Verification
1. Monitor GitHub Actions release pipeline. Wait until Linux, macOS, Windows, and Release jobs succeed.
2. Confirm presence of all 4 published binary assets:
   - `OniAnvil-X.Y.Z-windows-x86_64.zip`
   - `onianvil_X.Y.Z_amd64.deb`
   - `OniAnvil-X.Y.Z-linux-x86_64.tar.gz`
   - `OniAnvil-X.Y.Z-macos-universal.zip`

### Phase 3: WebAssembly Rebuild & Docs Sync (Branch `main` Only)
1. Recompile WebAssembly app into `docs/app/`:
   ```powershell
   .\build_wasm.ps1
   ```
2. Update version references and download links across `README.md`, `docs/README-*.md`, and `docs/*.html`.
3. Commit and push to `main`:
   ```powershell
   git add docs/app/
   git commit -am "docs(release): sync documentation and deploy web app for vX.Y.Z"
   git push origin main
   ```
4. **CRITICAL RULE:** **NEVER move, re-tag, or force-push the existing `vX.Y.Z` tag!** Changes to documentation and web app assets belong strictly in `main`. Moving a tag re-triggers expensive, redundant GitHub Actions matrix builds.

---

## 8. Summary of Recent Fixes (Leading to v1.0.0)

- **ReGrid Modal:** Added clamping guard (`self.new_columns.clamp(1, total.max(1))`) preventing division-by-zero panics when resizing grids.
- **New Project Wizard:** Added 8192×8192 maximum dimension guard preventing accidental allocation of multi-gigabyte texture atlases.
- **Autosave Performance:** Replaced expensive pixel parsing with raw 4-byte chunk iteration and bypass on unchanged projects.
- **WASM Build Guard:** Conditional compilation in `build.rs` to stop `winresource` execution on `wasm32-unknown-unknown`.
- **Typo Corrections:** Fixed misspelled screenshot assets (`checkerboard`, `scroll`) across 75 markdown and HTML documents.
- **Tools Table Formatting:** Stripped unicode escape literals (`\u{...}`) next to emojis in all 37 documentation tables.
- **Repository Branding:** Configured GitHub repository About description, homepage URL, and 17 search topics via GitHub REST API.

---

## 9. Major Additions in v1.2.0

- **Dedicated Palette Extraction Dialog:**
  - Replaced immediate 64-color extraction with an interactive dialog for both *Extract from Sheet* and *Import from (png)*.
  - Added support for extracting up to 1024 colors with customizable limit slider and quick-select buttons (`16`, `32`, `64`, `128`, `256`, `512`, `1024`).
  - Added four color extraction algorithms: *Most Frequent* (default), *Median Cut* (color box quantization), *Perceptual Diversity* (max-distance emphasis for rare accents), and *First Appearance* (scanline order).
  - Live interactive swatch preview with hover tooltips showing slot, hex, pixel count, and image coverage percentage.
  - Zero UI latency: single-pass occurrence histogram aggregation on modal open ensures sub-millisecond slider and algorithm adjustments.
  - Fully translated across all 37 supported languages.

- **High-Performance Palette Remapping (`PaletteColorMatcher`):**
  - Resolved UI stutter when opening *Remap to Palette* on projects with 512 or 1024 palette colors.
  - Added `PaletteColorMatcher` with a 4096-entry direct-mapped L1 CPU cache (32 KB footprint) for RGB triplet lookups, yielding a 95%+ cache hit rate.
  - Converted redmean perceptual distance to 32-bit integer arithmetic with exact-match early-exit and green-channel difference pruning.
  - Added dirty-check caching to the preview pipeline in `app.rs`: preview calculations only run when settings change, completely eliminating redundant 60 FPS texture re-renders and GPU uploads.

- **Release Automation & Archive Versioning:**
  - Changed GitHub Actions CI trigger from push-on-main to release-tags (`v*`) and manual dispatch (`workflow_dispatch`), preventing redundant workflow runs.
  - Archive outputs now include the application version in their filenames across all platforms (`OniAnvil-1.2.0-windows-x86_64.zip`, `OniAnvil-1.2.0-linux-x86_64.tar.gz`, `OniAnvil-1.2.0-macos-universal.zip`).
  - Added automated WebAssembly (HTML5) compilation via Trunk in CI, packaging `OniAnvil-<version>-html5.zip` with relative public URLs (`./`) for browser hosting.
  - Automated cross-platform itch.io deployment via Butler CLI on every tagged release (`v*`), uploading to `rbm13s/onianvil` across 4 channels: `windows`, `linux`, `osx`, and `html5`.

---

## 10. Major Additions in v1.2.1 & Ongoing Features

- **Production Release v1.2.1 Stabilization:**
  - Multi-platform packaging fixes for itch.io and GitHub Releases.
  - Cleaned up release channels across itch.io (windows, linux, osx, html5 browser play).
- **Frame Inbetweening & Tweening Suite:**
  - Introduced `src/model/inbetween.rs` with `PixelFlow` (Bidirectional, Forward, Reverse), `DitherMorph`, and `CrossDissolve`.
  - Implemented both `SinglePair` and `AllFrames` timeline insertion modes with tag boundary preservation.
  - Timeline identification for generated frames with `(g)` indicator and amber filmstrip badges.
  - Interactive two-column modal dialog with live preview player and horizontal filmstrip thumbnails.
  - Full 37-language localization parity.
