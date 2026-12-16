# OniAnvil — Comprehensive Project Context & Architectural Specification

> **Purpose of this Document:**
> This document serves as the single source of truth for the **OniAnvil** project. It provides an exhaustive synthesis of the architectural foundations, technical decisions, engine design, completed milestones, release protocols, and deferred roadmap items. Any AI agent or software engineer joining this project can read this document to instantly recover complete contextual awareness and continue development seamlessly.

---

## 1. Executive Summary & Core Philosophy

- **Project Name:** OniAnvil (`onianvil`)
- **Repository:** `https://github.com/rbm13s/OniAnvil`
- **Current Version:** `v1.4.0` (Released; Phase 1 & Phase 2 Waves 1, 2A, 2B + Full Security, Performance, UI & Localization Audit complete)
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
| **Language** | Rust | 2021 Edition (1.88+) | Safe memory management, zero-cost abstractions, multi-threading. |
| **GUI Framework** | `egui` / `eframe` | `0.37` | Immediate mode GUI library with custom vector widgets and low latency. |
| **Desktop Graphics** | `wgpu` | Via `eframe` desktop feature | DirectX 12, Vulkan, and Metal hardware-accelerated pipeline. |
| **Web Graphics** | `glow` (WebGL2) | Via `eframe` wasm32 feature | Hardware-accelerated OpenGL ES 3.0 / WebGL2 canvas in modern browsers. |
| **Image Processing** | `image` | `0.25` | Lossless PNG encoding/decoding, GIF animation, WebP, JPEG, ICO. |
| **PNG / APNG Codec** | `png`, `crc32fast` | `0.18`, `1.5` | Raw PNG/APNG animation chunk encoding/decoding and ZIP/APNG CRC-32 checksums. |
| **Compression** | `flate2` | `1.1` (`rust_backend`) | RFC 1950 ZLIB compression/decompression for `.aseprite` cels and `.zip` archives. |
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
│       └── build.yml                   # CI/CD: ci-check (tests & clippy on push/PR), Linux (deb+tar.gz),
│                                       # macOS Universal, Windows, WASM, Release & 5-channel itch.io deploy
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
├── scripts/
│   └── gen_locales.rs                  # Locale generation & maintenance helper (`[[example]]`)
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
│   │   ├── aseprite_import.rs          # Binary .ase / .aseprite importer (layers, groups, blend modes, cels, tags, slices)
│   │   ├── mcp_server.rs               # Local desktop MCP HTTP/1.1 server (Streamable HTTP, background bridge, 15 core tools)
│   │   ├── mcp_tools_ext.rs            # 25 extended MCP tools (PNG vision, pixel grid, primitives, layers, filters, proc anim, inbetween, export)
│   │   ├── storage.rs                  # Atomic companion file saving (.png + .onianvil.json)
│   │   ├── autosave.rs                 # 45-second background autosave and crash recovery
│   │   ├── export.rs                   # Extruded PNG, GIF, APNG, ICO/CUR, PNG ZIP, Batch Export ZIP, .aseprite, Godot .tres, JSON
│   │   ├── packer.rs                   # Tight texture atlas packing (trimming, POT sizing, frame deduplication, skip-empty)
│   │   ├── updater.rs                  # Asynchronous GitHub Releases update check
│   │   └── settings.rs                 # App settings, global canvas BG mode/color, recent files/colors, custom hotkeys, tool presets
│   ├── model/
│   │   ├── mod.rs
│   │   ├── project.rs                  # Core Project: atlas buffer, 16-mode layer compositing, clipping masks, groups, slicing
│   │   ├── document.rs                 # Document container with undo history
│   │   ├── frame.rs                    # Frame metadata, cel opacities, tag directions, layer/group metadata
│   │   ├── fire_gen.rs                 # Seamless periodic Fire / VFX loop generator
│   │   ├── inbetween.rs                # Frame interpolation: Pixel Flow, Coherent Motion, Dither Morph, Cross Dissolve
│   │   ├── metadata.rs                 # Companion JSON serialization schema
│   │   ├── palette.rs                  # 25+ retro palettes, live swaps/skins, Bayer dithering
│   │   ├── proc_anim.rs                # Procedural animation generators (Colour Cycling, Auto-Idle, Hit, Afterimage, Shadow, Slash Arc)
│   │   └── sketch.rs                   # Background reference sketch state and sampling
│   ├── tools/
│   │   ├── mod.rs                      # 18-tool definition, brush sizes, stamp brushes, dynamics & presets
│   │   ├── stroke.rs                   # Bresenham lines, 1px Pixel-Perfect corner cleaner
│   │   ├── fill.rs                     # BFS queue flood fill, gradients, HSV adjustments
│   │   ├── shapes.rs                   # Rectangles, ellipses, 3-click quadratic Bézier curves
│   │   ├── selection.rs                # Rect marquee, 8-connected polygon lasso, magic wand
│   │   ├── filters.rs                  # 3x3 convolutions + Curves, Posterize, Desaturate, Despeckle
│   │   └── transforms.rs               # RotSprite, arbitrary rotation, Scale2x upscaling
│   └── ui/
│       ├── mod.rs
│       ├── top_bar.rs                  # Fitted icon-aligned menu bar (File, Edit, Select, Filters, Pen [Experimental], Generate, View, Language, Help)
│       ├── left_dock.rs                # 18-tool icons-only sidebar with hover tooltips
│       ├── center_workspace.rs         # Hardware canvas viewport host
│       ├── right_dock.rs               # Layers (groups, blend modes, clipping), frame tags, palette skins, preview player
│       ├── bottom_dock.rs              # Multi-track animation timeline with hold multipliers & cel opacity
│       ├── color_picker.rs             # RGB/HSV sliders, two-point color ramp generator
│       ├── fire_modal.rs               # Interactive Fire / VFX Loop Generator dialog
│       ├── mcp_modal.rs                # Local MCP Server control modal (port, Bearer token, JSON config copy, audit log)
│       ├── phase1_modals.rs            # Phase 1 modals (Command Palette, Visual History, 9-Slice, Proc Anim, Slash Arc, Offset Wrap)
│       ├── start_screen.rs             # Recents, New Project Wizard, Cat demo starter
│       └── modals.rs                   # Advanced dialogs (Slicer, 9-Grid, RotSprite, Palette Remap, Pixel Filters, Batch Export, Configure Hotkeys, 3-column Shortcuts)
├── AGENTS.md                           # Workspace build rules (WinLibs GNU), pre-commit checks & UI/i18n conventions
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
- Each frame in the atlas supports multiple discrete layers and hierarchical layer groups (`src/model/frame.rs`):
  - Layer properties: `name`, `visible`, `opacity` ($0.0..=1.0$), `locked`, `blend_mode` (16 modes: `Normal`, `Multiply`, `Screen`, `Overlay`, `Darken`, `Lighten`, `ColorDodge`, `ColorBurn`, `HardLight`, `SoftLight`, `Difference`, `Exclusion`, `Hue`, `Saturation`, `Color`, `Luminosity`), `clip_to_below` (clipping mask), `is_group` / `parent_group_id` / `group_collapsed`, and per-frame `cel_opacities`.
  - When editing a specific layer, strokes only mutate pixels belonging to that layer.
  - The composite view is generated on CPU via multi-layer pixel blend equations (respecting group visibility/opacity, clipping masks, and per-frame cel opacity) and uploaded to the GPU texture cache.

### 4.3. Dual Companion Storage Architecture
- Projects are saved as `filename.png` and `filename.onianvil.json`.
- **Atomic File Writing (`src/io/storage.rs`):**
  - To prevent file corruption during OS crashes, unexpected power loss, or write interruptions, OniAnvil writes both the `.png` and `.json` to `.tmp` files first (`filename.png.tmp`, `filename.json.tmp`).
  - Pre-existing files are safely backed up to `.bak` before finalizing replacements, guaranteeing zero data loss or partial saves if any write or rename step fails.
- **Background Autosave & Crash Recovery (`src/io/autosave.rs`):**
  - Runs in the background on a 45-second timer.
  - Skips disk writes if no changes occurred (`unsaved_changes == false`).
  - Scans across all open tabs, preserving background unsaved documents.
  - Generates complete multi-layer `embedded_base64` payloads so crash recovery restores full multi-layer projects.
  - Native recovery files are stored in OS app-data directories (`directories::ProjectDirs`). WebAssembly builds serialize to browser `LocalStorage`.

### 4.4. Adaptive History Stack (OOM Prevention)
- History snapshots (`HistorySnapshot` in `src/history/command.rs`) store atlas state and metadata diffs for undo/redo.
- Storing full copies of large multi-layer atlases would consume several gigabytes and trigger Out-Of-Memory (OOM) crashes.
- OniAnvil employs **resolution- and layer-count adaptive depth scaling**:
  - `pixels = frame_width * frame_height * layer_count`
  - $\le 256 \times 256$ pixels $\rightarrow$ **100 undo steps** (`MAX_HISTORY_DEPTH`)
  - $\le 512 \times 512$ pixels $\rightarrow$ **60 undo steps**
  - $\le 1024 \times 1024$ pixels $\rightarrow$ **30 undo steps**
  - $> 1024 \times 1024$ pixels $\rightarrow$ **15 undo steps**
- Active layer buffers are deduplicated (`layer_rgba = None` in `HistorySnapshot`), eliminating double-memory storage.

### 4.5. Hardware Canvas & Viewport Rendering
- Infinite sub-pixel panning with mouse wheel drag or middle mouse button.
- Cursor-centered zooming from $10\%$ to $6400\%$.
- Custom shaders and overlay passes in `src/canvas/renderer.rs`:
  - Checkerboard transparency background with customizable light/dark/CRT/solid/chromakey patterns persisted globally in `AppSettings` (`canvas_bg_mode`, `canvas_bg_custom`) and synchronized across canvas, docks, and modal previews.
  - **Seamless Tiling Preview (`TiledPreviewMode`):** Supports `None`, `Grid3x3`, `Horizontal`, and `Vertical` modes with per-axis wrap-around painting gating and seam-crossing `wrapped_bresenham_segment` strokes.
  - Sub-pixel grid rendering that gracefully fades when zoomed out to prevent visual moiré noise.
  - **Multi-Frame Onion Skinning:** Configurable ghosting with colored tints (green for past frames, red for future frames) and adjustable opacity falloff.
  - **Selection Marching Ants:** Animated dual-tone boundary outline for active selections.
  - **Action & Pivot Gizmos (Per-Frame Action Points):** Global sprite `Origin` combined with per-frame `ActionPointCoord` coordinates stored in `FrameMeta`. Supports onion-skin trajectory lines and ghosted crosshairs for past/future frames, active frame badge in the right dock, `Copy from Prev` and `Apply to All` helpers, and per-frame `"pivot"` + `"actionPoints"` serialization in game engine JSON exports.

### 4.6. Precision Pixel Tools & Algorithms
1. **Pixel-Perfect Pencil (`src/tools/stroke.rs`):**
   - Automatically eliminates undesirable $2 \times 2$ "staircase L-corners" on 1-pixel line strokes while preserving intended pixel clusters.
   - Fully integrated with symmetry axes and batch timeline mode, reverting all mirrored stamps cleanly.
2. **Robust Polygon Lasso (`src/tools/selection.rs`):**
   - Implements 8-connected boundary rasterization with 4-connected exterior flood-fill.
   - Eliminates interior hole dropouts even on complex self-intersecting lasso loops.
3. **Queue-Based BFS Flood Fill (`src/tools/fill.rs`):**
   - High-performance queue-based breadth-first search with configurable color tolerance ($0..=255$). Supports contiguous vs. global color replacement across all project layers.
4. **RotSprite Arbitrary Rotation (`src/tools/transforms.rs`):**
   - Implements the classic RotSprite algorithm (Scale8x + directional sampling + intermediate error reduction), allowing arbitrary angle rotation of pixel art without blurring.
   - Memory-optimized: directly samples upscaled buffers without redundant 33 MB intermediate allocations, using stack-based frequency tables.
5. **3x3 Matrix Convolutions & Pixel Adjustments (`src/tools/filters.rs`):**
   - Blur, Sharpen, Edge Detect, and Emboss filters with transparency/alpha preservation.
   - Interactive `Pixel Filters` dialog with live canvas preview for `Curves` (RGB/R/G/B/Alpha LUT), `Posterize`, `Desaturate` (luminosity/lightness/average/max), and `Despeckle` (alpha-aware median filter).
6. **Extruded Atlas, Binary `.aseprite` Import/Export & Extended Formats (`src/io/export.rs`, `src/io/aseprite_import.rs`, `src/io/packer.rs`):**
   - Duplicates outer frame pixel borders into transparent margins to prevent texture bleed during bilinear filtering and mipmapping in 3D and 2D game engines.
   - **Smart Atlas Packing (`packer.rs`):** Optional frame deduplication (`Store identical frames once`) and empty-frame filtering (`Skip empty frames`) alongside tight trimming and POT sizing.
   - **Aseprite JSON Array Standard (`encode_sprite_sheet_json` / `encode_packed_atlas_json`):** Includes normalized `frames[i].pivot` (`0.0..=1.0` for Unity/TexturePacker), pixel `frames[i].origin`, per-frame `frames[i].actionPoints`, `meta.frameTags`, `meta.layers`, and `meta.slices` with per-frame `keys`.
   - **Direct Binary Aseprite Import & Export (`aseprite_import.rs`, `encode_aseprite_bytes`):** Imports and exports standalone `.aseprite` / `.ase` binary files (layers, hierarchical groups, blend modes, cels, tags, palettes, and slices) for zero-plugin workflow with Unity's official *2D Aseprite Importer* and Godot's *Aseprite Wizard*.
   - **Extended Media & Batch Exports:** Animated `APNG`, multi-size Windows `.ico` / `.cur`, numbered PNG sequences in `.zip`, `Batch Export` `.zip` (per-tag / per-layer / per-slice), and native Godot 4 `SpriteFrames` (`.tres`, `format=3`).
7. **Dynamic Brushes, Presets & Configurable Hotkeys (`src/tools/mod.rs`, `src/canvas/renderer.rs`, `src/io/settings.rs`, `src/ui/modals.rs`):**
   - 18 tools (`ToolKind::ALL`), including `Spray`, `Smudge`, and `Scatter`, plus stroke stabilizer, stylus pressure-to-size/opacity dynamics, stroke-angle stamp rotation, and localized built-in `ToolPreset`s under the top-bar `Pen` (Experimental) menu.
   - Interactive `Configure Hotkeys` modal with modifier-key guard (`is_modifier_key`), duplicate-binding auto-unbinding (`set_hotkey_unique`), and persistent `AppSettings`, paired with a 3-column single-screen `Keyboard Shortcuts` reference modal that highlights customized bindings.

### 4.7. Advanced Color Engine & Palette System
- Over 25 authentic retro palettes:
  - **DawnBringer:** DB8 (8 colors), DB16 (16 colors), DB32 (32 colors) by Richard Fhager.
  - **Windows 95 (256):** Complete classic 256-color system palette.
  - **Retro Consoles & Systems:** PICO-8, NES (55), SNES (32), Game Boy (4), GBC (31), Sega Genesis (34), Atari 2600 (104), Commodore 64 (16), ZX Spectrum (15), CGA (16), EGA (64), Amstrad CPC (27), MSX (15), Apple II (15).
- **Instant Palette Swapping (Skins):** Allows defining multiple skin variants (e.g. Default, Golden Armor, Shadow, Frozen). Swapping skins performs an instant single-pass remap across all project layers with undo history recording.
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
  1. **Pixel Flow (`PixelFlow`):** Discrete particle matching engine with strict color thresholding (`MAX_COLOR_DIST`), 4-neighbor context scoring, and vector median field regularization. Accelerates pixel vector lookups using a spatial 2D cell grid (8×8 px buckets) within a configurable search radius (default 16 px).
     - **Flow Directions (`FlowDirection`):**
       - `Bidirectional`: Forward pass from Frame A to B, combined with a reverse fill pass from B to A and centroid radial projection to eliminate empty holes (best for motion, jumps, walk cycles).
       - `Forward`: Frame A $\rightarrow$ Frame B vector projection with context filtering preventing dark border artifacts.
       - `Reverse`: Matches target pixels back to source pixels (Frame B $\leftarrow$ Frame A), smoothly expanding unmatched particles outward from the source centroid. **Essential for explosions, particle bursts, and blooming magic effects**.
  2. **Coherent Motion (`CoherentMotion`):** Connected component cluster matching engine. Detects 8-connected sprite components (head, torso, limbs, weapons) and calculates consensus translation vectors. Moves complete features as solid rigid pieces, **completely eliminating face tearing and smearing on character walk cycles**.
  3. **Dither Morph (`DitherMorph`):** Authentic 8×8 Bayer threshold matrix dithering without color blending or arbitrary RGB offsets. Transparent backgrounds dissolve cleanly without generating stray black dots or dirty edges.
  4. **Cross Dissolve (`CrossDissolve`):** Linear color blend $(1 - t) A + t B$ with safe alpha fading and perceptual redmean distance snapping against the active palette, ensuring zero out-of-gamut colors.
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

---

## 7. Mandatory Release Protocol & Operational Rules

Whenever preparing or cutting a new release, all contributors and agents **must strictly adhere** to the 3-phase release procedure specified in [`.agents/skills/release-checklist/SKILL.md`](.agents/skills/release-checklist/SKILL.md):

### Phase 1: Local Preflight & Version Tagging
1. Run local test suite (on Windows, use `+stable-x86_64-pc-windows-gnu` with WinLibs `mingw64\bin` prepended per `AGENTS.md`):
   ```powershell
   cargo +stable-x86_64-pc-windows-gnu test --release
   cargo +stable-x86_64-pc-windows-gnu clippy --all-targets -- -D warnings
   cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings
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
2. Confirm presence of all 5 published assets on GitHub Release and 5 itch.io Butler channels (`windows`, `linux`, `linux-deb`, `osx`, `html5`):
   - `OniAnvil-X.Y.Z-windows-x86_64.zip`
   - `onianvil_X.Y.Z_amd64.deb`
   - `OniAnvil-X.Y.Z-linux-x86_64.tar.gz`
   - `OniAnvil-X.Y.Z-macos-universal.zip`
   - `OniAnvil-X.Y.Z-html5.zip`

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
  - Added support for extracting up to 1024 colors with customizable limit slider and quick-select buttons (`16`, `32`, `64`, `128`, `256`, `1024`).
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
- **Post-v1.2.1 UI Polish & Core Performance Passes (`60d7b1f`, `408f737`):**
  - Added `256×256` and `480×270` frame size presets, direct PNG palette import in the New Project Wizard (`+ Import...`), persistent New Project settings with a Reset button, and 3 chromakey solid background presets (`#FF00FF`, `#00FF00`, `#0000FF`).
  - Cached live preview rasterization across 5 FX modal dialogs (`Outline`, `DropShadow`, `ColorRamp`, `ShiftHsl`, `ProceduralTexture`) and added a 120 ms slider debounce to the `Inbetween` modal.
  - Fixed Sheet Slicer division-by-zero panic, offloaded native recovery autosave PNG encoding to a background thread, added WASM `localStorage` quota check, converted `HistoryStack` to `VecDeque` (`max_depth: 50`), and optimized `composited_atlas_rgba`, `transform_all_layers_frames`, `SelectionMask::expand`, and GIF frame scaling.

---

## 11. Deep Technical Audit Resolutions (All 8 Issues Resolved)

All 8 technical issues identified during deep codebase audits (CPU/RAM/GPU bottlenecks, multi-layer synchronization, Pixel-Perfect symmetry artifacts, and 90° rotation geometry) have been resolved:

### 11.1. Performance & Memory Optimizations (CPU / RAM / GPU)

- [x] **1. Eliminated Unconditional 60 FPS `atlas_rgba` Cloning in `show_bottom_dock`**
  - In `Project::ensure_layers_initialized` (`src/model/project.rs`), the active layer's `layer_rgba` buffer is only initialized by cloning `atlas_rgba` when `needs_init == true` (`None` or dimension mismatch), completely eliminating idle allocations during regular UI rendering.
- [x] **2. Cached Live Preview in `ModifySelectionModal`**
  - Added `last_modify_selection_preview: Option<(ModifySelectionMode, SelectionModifyShape, i32, bool)>` to `OniAnvilApp` (`src/app.rs`), ensuring mask morphology operations (`expand` / `contract` / `border`) and marching-ants boundary recomputation only execute when modal parameters change.
- [x] **3. Unified `HistorySnapshot` Memory Deduplication Across All Modules**
  - Added `Project::current_snapshot(&self)` (`src/model/project.rs`), which sets active layer `layer_rgba = None` in undo snapshots (preventing duplicate storage alongside `atlas_rgba`). All 21 manual `HistorySnapshot { ... }` constructions in `src/canvas/renderer.rs` and `src/ui/bottom_dock.rs` now call `project.current_snapshot()`.
- [x] **4. Optimized Peak RAM & Removed `HashMap` Overhead in `RotSprite`**
  - In `rotate_image_rotsprite` (`src/tools/transforms.rs`), removed the intermediate 64x upscale buffer `rotated_up` (coordinate transforms sample directly from `upscaled` in the `8×8` downscale loop), and replaced `HashMap<[u8; 4], u32>` with a stack-allocated `[([0u8; 4], 0u8); 64]` array.

### 11.2. Multi-Layering, Rendering & State Synchronization

- [x] **5. Fixed GPU Texture Synchronization for Inactive Layers (`layer_textures`)**
  - Added `layers_dirty: bool` to `Project`, set on all layer mutations (`add_layer`, `duplicate_layer`, `delete_layer`, `swap_layers`, `merge_layer_down`, `rebuild_atlas_from_frames`, `restore_snapshot`). In `CanvasRenderer::ensure_texture` (`src/canvas/renderer.rs`), layer textures re-upload whenever `project.layers_dirty` is true or texture dimensions mismatch.
- [x] **6. Fixed Incremental `Pixel-Perfect` Reverts with `Symmetry`, `Batch Mode`, and `Custom Brush`**
  - In `CanvasRenderer::render` (`src/canvas/renderer.rs`), disabled `Pixel-Perfect` when a custom brush is active (`custom_brush.is_some()`), and updated incremental L-corner reverts to restore all `expand_stamp_points` (including mirror axes) across all affected frames (`frames_to_revert` in `batch_mode`).
- [x] **7. Multi-Layer Color Replacement & Undo Recording for `Global Color Replace` and `Palette Swaps`**
  - Added `Project::replace_color_all_layers` and `Project::apply_palette_swap_all_layers` (`src/model/project.rs`), updating both `atlas_rgba` and all inactive `layer.layer_rgba` buffers while marking `layers_dirty = true`. In `src/ui/right_dock.rs` and `src/app.rs`, undo snapshots are pushed to `doc.history` prior to color/skin changes.

### 11.3. Algorithmic & Geometric Corrections

- [x] **8. Eliminated 1-Pixel Gap when Rotating Mixed-Parity Selections/Regions by 90°**
  - In `rotate_region_90_cw` and `rotate_selection_90_cw` (`src/tools/transforms.rs`), replaced floating-point `.round()` center arithmetic with exact integer index offsets (`offset_x = (w - h) / 2`, `offset_y = (h - w) / 2`), preventing skipped coordinate `0` on odd-by-even regions (verified by unit test `test_rotate_selection_90_cw_mixed_parity_no_gap`).

---

## 12. Stability, Data Loss Prevention & Infrastructure Hardening

Architectural improvements and resolutions for critical data loss risks, autosave edge cases, multi-layer linked frame divergence, and project infrastructure:

### 12.1. Data Loss & Corruption Prevention
- [x] **Protection Against Silent Overwrite of Corrupted `.onianvil.json` (`src/io/storage.rs`)**
  - When companion JSON parsing fails, `build_project_from_bytes` now returns `Err(format!("Corrupted companion metadata JSON: {}", e))` instead of silently substituting a blank `1×1` default project. This prevents accidental permanent overwrites on subsequent `Ctrl+S` operations (`test_corrupted_companion_json_returns_error`).
- [x] **Protection Against Layer Duplication on Corrupted Base64 (`src/io/storage.rs`)**
  - Layer decoding returns explicit errors on invalid base64 or corrupted PNG streams (`test_corrupted_layer_base64_returns_error`). The active layer is no longer replaced with the flattened composite when layer data is corrupt.
- [x] **Two-File Atomic Commit with Backup & Rollback (`src/io/storage.rs`)**
  - When saving `png` + `json` companion files, existing files are first renamed to `.bak`. If any step of writing or renaming temporary files fails, automatic rollback restores originals from backups. Prevents file loss and companion pair mismatch.
- [x] **Multi-Document Autosave & Safe Recovery Clearing (`src/app.rs`)**
  - Autosave scans across all open documents and backs up unsaved tabs, ensuring background tabs are preserved even when the user is focused on a clean tab.
  - `AutosaveService::clear_recovery` is only triggered when all open documents are clean (`documents.iter().all(|d| !d.project.has_unsaved_changes)`).
- [x] **Full Layer Preservation in Crash Recovery (`src/io/autosave.rs`)**
  - Prior to autosaving metadata, `embedded_base64` strings are generated for all layers, and the full multi-layer composite is encoded to PNG. On recovery, projects restore with their complete layer hierarchy intact.

### 12.2. Synchronization & Robustness
- [x] **Multi-Layer Synchronization for Linked Frames (`src/model/project.rs`)**
  - `Project::sync_linked_frames` precomputes target group frames and synchronizes pixels in `atlas_rgba` as well as all inactive layers (`layer.layer_rgba`), preventing linked frame divergence across layers (`test_sync_linked_frames_multi_layer`).
- [x] **Project Directory Prioritized in Reference Sketch Search (`src/io/storage.rs`)**
  - Relative sketch paths are resolved against the project parent directory (`parent.join(rel)`) before falling back to the process CWD.
- [x] **Image Decoding Limits & Overflow Protection (`src/io/storage.rs`, `src/model/metadata.rs`)**
  - Added `image::Limits` (max `8192×8192` dimensions and `256 MB` RAM) to `decode_image_bytes` and `decode_png_bytes`.
  - Converted offset coordinate multiplications in `ProjectMetadata::frame_origin` to `saturating_mul`.
- [x] **Safe Embedded Locale Parsing (`src/i18n.rs`)**
  - Replaced `.expect(...)` during fallback `en.json` parsing with `unwrap_or_default()`.

### 12.3. Performance & Infrastructure
- [x] **Layer-Aware Resolution-Adaptive History Depth (`src/history/command.rs`)**
  - History depth calculation now accounts for total pixel volume: `pixels = w * h * layers`. The constant `MAX_HISTORY_DEPTH = 100` is directly utilized without dead-code allowances.
- [x] **Window Title IPC Optimization (`src/app.rs`)**
  - `send_viewport_cmd(ViewportCommand::Title)` is only invoked when the formatted title string changes (`last_window_title`).
- [x] **Clean Non-Windows Build Diagnostics (`build.rs`)**
  - Scoped `target_os` and `target_env` inside `#[cfg(windows)]`, eliminating `unused variable` compiler warnings on Linux and macOS.
- [x] **CWD-Independent Web Font Unit Tests (`src/web.rs`)**
  - Web font disk existence tests resolve paths using `env!("CARGO_MANIFEST_DIR")`.
- [x] **Cargo.toml & GitHub Actions CI (`Cargo.toml`, `.github/workflows/build.yml`)**
  - Pinned `rust-version = "1.88"`, moved `gen_locales` to `[[example]]`, and configured `[profile.release]` with `lto = "thin"`, `codegen-units = 1`, and `strip = "debuginfo"`.
  - Added a fast `ci-check` job (`cargo test --all-targets`, `cargo clippy --all-targets -- -D warnings`) to GitHub Actions CI running on every `push` to `main` and pull request.

---

## 13. Inbetween PixelFlow Enhancements & Live Preview Responsiveness

Comprehensive overhaul of the `PixelFlow` inbetweening algorithm in `src/model/inbetween.rs` and live preview pipeline in `src/ui/modals.rs`:

### 13.1. Optical Flow & Pixel Morphing Hardening (`src/model/inbetween.rs`)
- **Aperture Problem & Hole Elimination:**
  - Flat interior pixels (`is_flat_interior_pixel`) are protected against 0-displacement false matches and instead inherit smooth displacement vectors from surrounding boundary/feature edges via BFS wavefront propagation and harmonic Laplacian relaxation.
  - Added watertight bilinear rasterization (`splat_flow_mesh`) across expanding, rotating, and shearing `2×2` quads, preventing tearing and interior gaps.
  - Added multi-zone velocity gradient smoothing across color boundaries within the same connected component (e.g. yellow core vs orange flame vs dark smoke in explosions), eliminating interior tears on fireball expansion (`test_pixel_flow_explosion_fireball_multi_zone_no_holes`).
  - Implemented multi-pixel inverse (backward) flow reconstruction in `fill_flow_gaps` to close sub-pixel coordinate stepping gaps and internal cavities up to 4 px wide.
- **Stray Pixel & Outlier Suppression:**
  - Multi-pass local median vector field regularization (`regularize_flow_field`) now applies uniformly across all three flow directions (`Bidirectional`, `Forward`, and `Reverse`), including canvas boundaries.
  - Replaced arbitrary centroid projections with component-coherent prior offsets in `extract_components_and_priors`.
  - Added `remove_stray_pixels` to clean up isolated 1-pixel artifacts that detach from solid source/target regions while preserving authentic sparks and particles.
- **Performance Optimization:**
  - Implemented branch-and-bound pruning in `find_grid_match` and early-exit thresholds in `neighbor_context_diff`, cutting redundant distance evaluations by ~90%.
  - Added two-stage coarse-to-fine displacement estimation (step 2 px + refinement) in `extract_components_and_priors` with precomputed flat-interior boolean masks (`compute_flat_interior_mask`).

### 13.2. Asynchronous Live Preview & UI Progress Indicator (`src/ui/modals.rs`)
- **Non-blocking Live Preview Computation:**
  - Live preview regeneration is executed incrementally (1 frame pair per UI tick via `gen_in_progress`, `gen_pair_index`, `gen_total_pairs`), keeping the modal and timeline completely interactive without freezing the main thread.
- **Visual Progress & Status Feedback:**
  - Added an interactive progress overlay on the preview viewport with a smooth progress bar, frame step counters `(k/N)`, and spinning indicator (`egui::Spinner`), providing immediate visual feedback when switching algorithms, directions, or parameters.

---

## 14. Interactive Canvas Size & 9-Grid Anchor Dialog (Crop & Expand)

Dedicated, full-featured Canvas Size dialog allowing artists to enlarge or crop their existing sprite frames with 9-point directional anchoring, proportional constraints, and instant visual layout preview:

### 14.1. Core Engine & Safety Guards (`src/model/project.rs`, `src/canvas/renderer.rs`)
- **Multi-Layer Frame Resizing & Anchor Offset (`src/model/project.rs`):**
  - `resize_frames_9grid` resizes all animation frames across every layer according to the 3×3 anchor grid:
    - Anchor columns: 0 (Left), 1 (Center), 2 (Right).
    - Anchor rows: 0 (Top), 1 (Center), 2 (Bottom).
  - Shifts sprite origin (`pivot.origin_x`, `pivot.origin_y`) and gameplay action points across all frames by `(offset_x, offset_y)`.
  - Accurately triggers `canvas_dirty = true`, `layers_dirty = true`, and `has_unsaved_changes = true`.
- **Texture Size Invalidation & egui Dimension Safety (`src/canvas/renderer.rs`):**
  - Added `CanvasRenderer::invalidate_textures(&mut self)` to drop atlas and layer GPU texture handles upon canvas dimension changes.
  - Hardened `ensure_texture` to compare `handle.size() == color_image.size` before invoking `handle.set()`, dynamically reloading GPU textures if dimensions differ to prevent `egui` texture dimension mismatch panics.

### 14.2. Modal Window & Visual Layout Diagram (`src/ui/modals.rs`)
- **Proportional Constraints & Dimension Controls:**
  - Width and Height inputs with drag values (range `1..=2048`).
  - Proportional lock toggle (`FA_LOCK` / `FA_LOCK_OPEN`) maintaining the canvas aspect ratio on width/height edit.
  - Quick delta indicators (`(+ΔW, +ΔH)` in green, `(-ΔW, -ΔH)` in warning orange/red).
  - Quick presets: `+8`, `+16`, `×2`, `/2`, and `Reset`.
  - Prominent warning banner when new canvas is smaller than the original, alerting that out-of-bounds pixels will be clipped.
- **Interactive 9-Point Anchor Selector & Visual Layout Diagram:**
  - 3×3 grid selector (`↖`, `↑`, `↗`, `←`, `•`, `→`, `↙`, `↓`, `↘`).
  - Real-time layout diagram (`draw_canvas_resize_preview`):
    - White boundary outline for the target canvas.
    - Blue fill for retained original sprite content.
    - Green fill & border for expansion margins (added space).
    - Red fill & border for truncated regions outside the new bounds.
    - Yellow pin indicating the selected anchor point.

### 14.3. Navigation, Hotkeys & Internationalization (`src/ui/top_bar.rs`, `src/app.rs`, `assets/locales/`)
- Accessible via:
  - `Edit -> Canvas Size...` (Project menu items merged into `Edit`)
  - Global keyboard shortcut: `Ctrl+Alt+C` (Windows/Linux) / `Cmd+Alt+C` (macOS).
- Clears active selection, triggers fit-to-view, records undo history, and displays status notification.
- 100% key parity across all 37 languages verified by `test_locale_dictionaries_key_parity`.

---

## 15. Dynamic Project Title Synchronization & First-Save Workflow

Hardened project title synchronization and first-save semantics across desktop and web:

### 15.1. Dynamic Title Synchronization on "Save As" (`src/io/storage.rs`, `src/app.rs`)
- **Metadata Synchronization:**
  - `IoManager::save_to_native_path` automatically updates `meta_to_save.project_name` to match the target file stem (using `IoManager::project_name_from_path`), ensuring the companion `.onianvil.json` file is written with the exact newly selected name.
  - When `IoEvent::ProjectSaved(Some(path))` is received, `doc.project.metadata.project_name` is updated to the chosen file stem.
  - The document tab header and main window title immediately update from default `"sprite"` (or previous name) to the new saved project name.

### 15.2. First-Time "Save Project" Delegation to "Save Project As" (`src/app.rs`, `src/io/storage.rs`)
- **Seamless First Save Experience:**
  - If a user creates a new project (or restores a recovery snapshot) where `project.file_path` is `None`, invoking "Save Project" (via menu or `Ctrl+S` / `Cmd+S`) automatically delegates to "Save Project As" (`force_dialog = true`), opening the native file dialog to choose target folder and name.
  - Pre-populates the dialog starting folder with the existing file's directory if previously saved elsewhere.
  - Upon saving, `project.file_path` is established so subsequent `Ctrl+S` invocations save directly to disk without prompting.

---

## 16. DaisyUI-Style Theme Swatch Icons & Scrollable Menu

Overhaul of the theme selector in `src/theme.rs` and `src/ui/top_bar.rs`:

### 16.1. DaisyUI-Style Theme Preview Swatches (`src/theme.rs`)
- **Visual Identity Swatch (`AppTheme::swatch_colors`):**
  - Each of the 35 retro, console, classic computer, and modern studio themes defines a background color matching its panel surface and a signature 4-color palette tuple (`[Color32; 4]`).
  - Rendered via `draw_theme_swatch_icon`: a rounded capsule (`4 px` corner radius) with subtle stroke and a 2×2 grid of distinct circular accent dots.
  - Active theme highlights with an accent checkmark (`✓`) at the right edge of the row.
  - Authentic light console palettes and swatches for SNES (light lavender chassis + ABXY buttons), Sony PlayStation 1 (1994 light gray console + Green/Red/Blue/Pink gamepad symbols), and Sega Dreamcast (chalk white/gray + spiral orange/blue/yellow/green).
  - Windows 98 theme features authentic light gray panels (`#C6C6C6`), standard Win32 `COLOR_APPWORKSPACE` medium gray canvas backdrop (`#808080`, replacing distracting teal), navy blue titlebar highlights (`#000080`), and high-contrast white text on selection.

### 16.2. Viewport-Adaptive Scrollable Theme Menu (`src/ui/top_bar.rs`)
- **Overflow & Clipping Elimination:**
  - Wrapped theme items in `egui::ScrollArea::vertical()` with dynamic max height constrained by `(viewport_rect().height() - 30.0).clamp(480.0, 780.0)` and `.auto_shrink([true, false])`.
  - Fixed compact width of `245.0 px` (eliminating wide empty margins) with spacious `24.0 px` row height, readable `13.0 pt` typography, and standard `18×18 px` swatches, showing 20+ themes simultaneously with zero horizontal waste.

---

## 17. v1.3.0 Release & Post-v1.3.0 Critical Audit Fixes

### 17.1. v1.3.0 Release Highlights (`61a6fc3`, `8d5229d`, `dbd7cb1`, `39cfab3`, `8f8805f`)
- **Open Recent Projects Submenu (`src/ui/top_bar.rs`, `src/app.rs`):**
  - Added `File -> Open Recent` submenu with quick access to recent `.png` projects and a `Clear Recent Projects` action.
- **Complete 37-Locale Translations (`034b1ca`):**
  - Completed native translations for frame inbetweening and palette extraction across all 37 supported languages.
- **WebAssembly Release Profile Fix (`Cargo.toml`, `dbd7cb1`):**
  - Switched `[profile.release]` to `strip = "debuginfo"` so LLVM `target_features` custom sections remain intact for `wasm-opt` during Trunk release builds.
- **Expanded itch.io Butler Deployment (`.github/workflows/build.yml`, `8f8805f`):**
  - Added automatic Butler deployment of the Debian `.deb` package (`onianvil_*_amd64.deb`) to the `linux-deb` channel alongside `windows`, `linux`, `osx`, and `html5`.

### 17.2. Post-v1.3.0 Audit — Stage 1 Critical Fixes (`a3a4bf8`)
- **Alpha Compositing & Premultiplied Color Fixes (`src/model/project.rs`, `src/ui/color_picker.rs`, `src/tools/fill.rs`):**
  - Fixed erroneous `* 255` numerator multiplier in `Project::composited_atlas_rgba` when blending semi-transparent layers.
  - Added `hsva_to_straight_rgba` in `color_picker.rs` and unmultiplied RGB conversion in `adjust_hsv_in_region` to prevent premultiplied-alpha darkening on semi-transparent colors.
- **UTF-8 Slicing Safety (`src/ui/color_picker.rs`, `src/model/palette.rs`):**
  - Added `.is_ascii()` guards in `parse_hex` and `parse_palette_text` before byte-index slicing, eliminating panics on non-ASCII inputs.
- **Modal Live Preview Backup Hardening (`src/app.rs`):**
  - Extended `modal_preview_backup` to track `(doc_idx, layer_idx, orig_rgba)`, restoring backups on document/layer switches, tab closes (`close_doc_now`), and FX modal Apply actions (`restore_modal_preview_backup`, `restore_modal_selection_preview_backup`).
- **Save Flow & Export Dirty-State Separation (`src/io/storage.rs`, `src/app.rs`):**
  - Added `IoEvent::SaveCancelled` and `IoEvent::ExportedSpriteSheetJsonSaved` so cancelled/failed saves abort pending closes cleanly (`PendingAfterSave::CloseDocThenApp`) and JSON sprite-sheet exports no longer clear `has_unsaved_changes`.
- **Canvas Input, Selection & Bounds Safety (`src/canvas/renderer.rs`):**
  - Switched tool and symmetry handle activation to `button_pressed`, added `ActiveStroke` handling for `Eyedropper`, implemented non-destructive selection dragging via `floating_pixels`, and added bounds guards for Pixel-Perfect buffer reads.
- **Multi-Layer Completeness & FX Correctness (`src/io/autosave.rs`, `src/io/packer.rs`, `src/tools/fill.rs`):**
  - Added `AutosaveService::project_has_any_pixels` to inspect all layers (preventing skipped recovery saves when active layer is blank).
  - Updated `pack_project_atlas` to pack from `composited_atlas_rgba()`.
  - Fixed `OutlinePlacement::Outside` in `generate_outline_in_region` to respect selections and avoid overwriting unselected opaque art; resolved `wasm32` Clippy warnings in `src/app.rs` and `src/ui/modals.rs`.

### 17.3. v1.3.1 Maintenance Release (`2ba4440`, Stages 2–4 Audit Fixes)
- **Stage 2 High-Priority Fixes (`f19993e`, `546a2bf`, `5a47dbb`):**
  - Hardened storage validation (`build_project_from_bytes`, atomic native saves via `.tmp`, `decode_image_bytes` limits, document-ID ownership checks for async `IoEvent`s and delete modals).
  - Fixed `flood_fill_region` (`lock_alpha`, `SelectionMask`, tolerance metric), `apply_convolution_matrix` (`preserve_alpha` & alpha-weighted blur), and `rotate_selection_arbitrary` (even-sized centroid drift).
  - Fixed `Inbetween` flow-gap hole preservation and performance, `Sheet Slicer` 1×1 clamp & zero-frame handling, `StartScreen` cached path checks, `ActionPoint` inline editing, timeline horizontal wheel scroll, `LeftDock` vertical `ScrollArea`, and WCAG theme contrast / `Monospace` font separation.
- **Stage 3 Medium-Priority Fixes (`e96b798`, `a3eb4ef`, `1013310`):**
  - Expanded Theme dropdown height (`min_scrolled_height`) & width, and replaced Canvas Size 3×3 anchor Unicode glyphs with uniform painted vector arrows.
  - Fixed `packer.rs` non-POT elongated sprites, `scale > 1` JSON/dimension bounds, `.aseprite` bottom-to-top layer order and uninitialized layer fallback, `auto_crop_canvas` hidden-layer bounds, redmean weights in `inbetween.rs`, symmetry stamp deduplication, and premultiplied gradient interpolation.
  - Fixed multi-layer Eyedropper compositing, `Alt+Shift` Lasso Subtract, pointer capture outside canvas bounds, clipboard cut/paste/non-pixel text safety, Cyrillic `physical_key` hotkeys, `Recovery` `Esc` safety, `ColorPicker` external sync, WASM `localStorage` Base64 quota guard, and added `app.status.copied`/`app.status.pasted` across all 37 locales.
- **Stage 4 Performance, Minor Fixes & CI (`63c466c`):**
  - Added Marching Ants viewport culling (`overlays.rs`), `128 MB` `HistoryStack` memory cap (`command.rs`), `O(1)` `HashMap` palette swaps, async desktop autosave layer encoding, cached desktop system fonts (`OnceLock`), genuine void-and-cluster `BLUE_NOISE_8X8`, one-shot startup min-window sizing, stable `CollapsingHeader` `.id_salt`s, checked `.ttc` parser math, synced `cat_walk.onianvil.json`, and `wasm32` Clippy gating in `.github/workflows/build.yml`.

### 17.4. v1.4.0 Release, 37-Language Docs Refresh & Post-Release Polish (`70c05c6..4786d7a`)
- **Pre-Release 4-Stage Audit (`70c05c6`):** Hardened import/export/packer bounds (`8192×8192`, ZIP32 overflow checks, GIF background disposal, `.cur` hotspots), incremental O(1) Pixel-Perfect strokes, empty-buffer avoidance on `is_group` layers, async background autosave & settings writes, WCAG AA contrast across all 35 themes (including System Light timeline sync), and genuine native translations across all 37 locales (`1,096` keys).
- **v1.4.0 Release & Deploy (`d722147`, `4c39a85`):** Published all 5 desktop/web packages on GitHub Releases (`v1.4.0`), 5 channels on itch.io via Butler, and updated the live WASM build in `docs/app/`.
- **37-Language Docs & Website Refresh (`9db76d5..ce51c09`):** Synced all 37 `README` files and 37 `docs/*.html` pages to `v1.4.0` parity (18 tools, accurate hotkeys, sequential `.showcase-block` HTML layout replacing tabs, 1:1 small screenshot rendering, `#imageModal` click-to-zoom lightbox, 8 demo videos in `docs/video/` with `#videoModal` lightbox).
- **Post-Release UI & Theme Polish (`109e7d5`, `4786d7a`):**
  - `InbetweenModalState`: widened modal (`760px`), fixed height/status row (`20px`) preventing layout jitter, enlarged `260×260` preview, multi-row wrapped filmstrip with vertical scroll, `0.7s` open delay, `inbetween.large_batch_warning` across all 37 locales, and `8192×8192` atlas auto-reflow + group skip in `project.rs`.
  - `Canvas Size`: removed `.small()` on `modal.resize9.crop_warning` for full readability.
  - `FireGenModalState`: compact auto-sized modal (`max_width(740.0)`) with large `380×380` preview and `310px` `Layout::top_down` controls column, `Reset` button, style/physics `Randomize`, and headless layout test `test_fire_modal_layout_compact_and_vertical`.
  - `AppTheme`: tuned `DosCga` (Norton Commander deep blue/teal/yellow), `Windows98` (`#008080` teal backdrop), and `ZxSpectrum` hover/active states.

---

## 18. Planned Roadmap — v1.5.0+ Procedural Animation & Game-Dev FX Suite

*Status: `v1.4.0` Released + Post-Release & Phase 3 MCP Expansion (`259` passing native tests, `0` native/WASM Clippy warnings) — Phase 1, Phase 2 Waves 1/2A/2B, and Built-in Desktop MCP Server (40 tools) complete.*

### 18.1. Phase 1 — v1.4.0 Core Workflow, UX & 1-Click Animation Generators
- [x] **8-Way Diagonal Symmetry (`╲`/`╱`/`8×`) & Quick Selections (`Select Layer Content`, `Select Primary Color`) & `Cleanup Stray Pixels` (`a59548d`):**
  - Added diagonal main (`╲`), anti-diagonal (`╱`), and 8-way radial (`8×`) brush symmetry with clipped canvas axis guides, `Select Layer Content`, `Select Primary Color`, and 1-click isolated pixel cleanup across active/batch frames.
- [x] **Large Palette Expand / Collapse Toggle (`77b7a35`, `ca604de`):**
  - Added an inline `Expand / Collapse` toggle next to `Delete Slot` in the right dock so palettes over 32 colors can expand vertically to display every swatch without scrolling.
- [x] **Focus Mode (`Tab`) & Palette Hygiene (`Remove Duplicates`, `Remove Unused Colors`):**
  - Toggle all workspace docks (`Tab` / `View -> Focus Mode`) while remembering prior dock visibility, plus 1-click palette deduplication and unused-color pruning.
- [x] **Flip View Horizontally (`Alt+F`), Workspace Layout Presets & Fullscreen Preview (`Ctrl+Alt+F`):**
  - Non-destructive viewport-only horizontal mirror (`Alt+F`) with synchronized overlays and input mapping, workspace layout presets (`Default`, `Animation`, `Focus`), and animated fullscreen sprite preview modal.
- [x] **Seamless Tiling Preview (`3×3`, Horizontal, Vertical), Wrap-Around Drawing & `Offset with Wrap`:**
  - Extended `TiledPreviewMode` (`Grid3x3`, `Horizontal`, `Vertical`) in `src/canvas/viewport.rs` and `src/canvas/renderer.rs`, wrap-around brush/stamp painting across frame edges, and cyclic `Offset with Wrap` modal dialog.
- [x] **Command Palette (`Ctrl+K`), Visual History Panel (`Ctrl+Alt+H`) & Precision Helpers (`Rulers`, `Guides`):**
  - Quick-search `CommandPaletteState` (`Ctrl+K`), `VisualHistoryModalState` (`Ctrl+Alt+H`) with step jump and memory meter, toggleable pixel `Rulers` (click to add guides) and `Guides` with grid/shape snapping.
- [x] **Batch Outline by Tag & Interactive Click-to-Outline:**
  - Extended `OutlineFxModalState` with animation tag scoping and `Click Object on Canvas` 8-connected island outlining (`outline_connected_component_at`).
- [x] **Extended Gradients (`Angular`, `Diamond`), Preset Gradient Library & Adobe `.act` Export:**
  - Added `Angular` and `Diamond` gradient modes in `src/tools/fill.rs`, `GRADIENT_PRESETS` selector, and binary Adobe Color Table (`.act`) palette export.
- [x] **1-Click Procedural Sprite Animation Generators (`src/model/proc_anim.rs`, `src/ui/phase1_modals.rs`):**
  - *Palette Colour Cycling*, *Auto-Idle (Breathing)*, *Hit Effect (Flash + Shake)*, *Afterimage Trail*, and *Ground Shadow* with live animated preview and 1-click atlas baking + full Undo.
- [x] **Interactive 9-Slice Live Stretch Preview:**
  - Visual margin guides with live stretched UI preview (`target_w × target_h`) and 1-click JSON metadata copy.
- [x] **Slash Arc Tool (Headline Feature):**
  - Interactive 3-point Bézier weapon/magic swing arc (`p0`, `p1`, `p2`) with configurable width, trail length, gradient presets (with visual gradient swatches), Bayer dither alpha, optional outline, optional sync across existing frames, active-palette quantization, animated preview, and 1-click frame baking.
- [x] **Fire / VFX Loop Generator (`src/model/fire_gen.rs`, `src/ui/fire_modal.rs`):**
  - Seamless periodic tileable-noise pixel-art fire, embers, and smoke generator with interactive preview handles (origin + burn direction/length), emitter shapes (`Point`, `Line`, `Circle`), 8 visual presets, configurable width/length/taper/wind/turbulence/flicker/speed/seed, Bayer 4×4 / Checker dithering, 1px outline, active-palette quantization, per-frame Action Point tracking, existing-frame sync, and 1-click bake to current or dedicated new layer (`Fire VFX`).

### 18.2. Phase 2 — v1.4.0+ / v1.5.0+ Artist Pro Tools, Formats & Advanced Procedural FX
- [x] **Wave 1 — 16 Layer Blend Modes, Clipping Masks, Layer Groups, Per-Frame Cel Opacity & Binary `.aseprite` Import (`7fa8a35`):**
  - Full compositor support for 16 blend modes (`Normal`, `Multiply`, `Screen`, `Overlay`, `Darken`, `Lighten`, `ColorDodge`, `ColorBurn`, `HardLight`, `SoftLight`, `Difference`, `Exclusion`, `Hue`, `Saturation`, `Color`, `Luminosity`), clipping masks (`clip_to_below`), hierarchical layer groups, per-frame cel opacity multipliers, and full binary `.ase` / `.aseprite` import (`src/io/aseprite_import.rs`) wired alongside existing export and JSON formats.
- [x] **Global Canvas Background Persistence (`9dd06af`):**
  - Persists `canvas_bg_mode` and `canvas_bg_custom` globally in `AppSettings`, keeping canvas, docks, and modal previews in sync across sessions.
- [x] **Wave 2A — Smart Atlas Packing & Extended Export Formats (`0c92394`):**
  - Packing options for `Store identical frames once` (frame deduplication) and `Skip empty frames`.
  - Per-tag / per-layer / per-slice `Batch Export` `.zip`, plus animated `APNG`, Windows `.ico` / `.cur`, and numbered PNG sequence `.zip` exports.
- [x] **Wave 2B — Pixel Filters, New Brushes, Brush Dynamics, Configurable Hotkeys & UI Polish:**
  - `Pixel Filters` modal (`Curves`, `Posterize`, `Desaturate`, `Despeckle`) with live preview and full undo.
  - New brush tools (`Spray`, `Smudge`, `Scatter`, bringing total to 18), pointer stroke stabilizer (slider + numeric input), stylus pressure-to-size/opacity, stroke-angle stamp rotation, and localized `ToolPreset`s moved into the `Pen` (Experimental) menu.
  - Interactive `Configure Hotkeys` modal (right-pinned scrollbar, modifier-key guard, duplicate conflict resolution, persistence in `AppSettings`) and revamped 3-column single-screen `Keyboard Shortcuts` modal highlighting customized shortcuts.
  - UI & tiling fixes: icons-only left dock (`34×28`) with hover tooltips; reorganized top menu bar (`File`, `Edit`, `Select`, `Filters`, `Pen`, `Generate`, `View`, `Language`, `Help`) with compact fitted menus, uniform icon gutter, and theme-contrasted checkmarks; per-axis wrap gating and seam-crossing `wrapped_bresenham_segment` fix; native translations across all 37 `assets/locales/*.json` files.
- [ ] **`WebM` Video Export:**
  - Direct `.webm` animation export alongside GIF/APNG.
- [ ] **Cloth Physics FX (`Cloth → Loop Frames`):**
  - Presets (`Cape`, `Flag`, `Banner`, `Hair`, `Skirt`), interactive pin placement, wind/wave/gust parameters, fold shading, and seamless loop baking (`4/6/8/12/16` frames).
- [ ] **2.5D Light & Texture Engine:**
  - Paintable depth/relief/tilt map (`Raised`, `Flat`, `Deep`, `Glow`, `Tilt`), up to 4 colored lights quantized strictly to the active palette, procedural relief textures, and animated light-loop baking to spritesheet.
- [ ] **Sprite-Colliding Physics Particle Generator:**
  - Multi-emitter presets (fire, smoke, sparks, rain with splashes, snow sticking to sprite silhouettes, magic, loot) with sprite/floor collision, dither transparency, palette snapping, and seamless loop baking.
- [ ] **Styled Pixel Text:**
  - Reorderable effect stack (`Gradient → Light/Relief → Outline → Glow`) with game-UI material presets (`Gold`, `Steel`, `Stone`, `Blood`, `Ice`) for logos and HUD titles.

### 18.3. Phase 3 — Strategic Ecosystem & Architecture (v1.6.0+ / v2.0.0)
- [x] **Built-in Desktop MCP Server (`a8765bd`, `50694f0`, `ee76fdd`):**
  - Embedded local HTTP/1.1 Model Context Protocol server (`src/io/mcp_server.rs`, `src/io/mcp_tools_ext.rs`, `src/ui/mcp_modal.rs`, default `http://127.0.0.1:7842/mcp`, `/health`, `OPTIONS`, `DELETE`, `405` on `GET /mcp`), supporting MCP Streamable HTTP (`2025-03-26` / `2024-11-05`), `Mcp-Session-Id`, optional Bearer token auth, `Expect: 100-continue`, `Transfer-Encoding: chunked`, Windows blocking-socket reset + clean `Shutdown::Write`, and bounded multi-threaded worker handling (`MAX_CONCURRENT_CLIENTS = 16`).
  - Synchronized background bridge (`McpBridgeState`, `McpSyncKey`, `McpBackgroundMutation`, atomic `AtomicBool` claim handoff, background `undo`/`redo` stacks) so AI agents never time out when OniAnvil is minimized, occluded, or on the start screen — automatically merging changes (or opening newly created documents) with Undo preservation when the UI thread resumes.
  - **40 MCP tools** covering the full pixel-art and animation pipeline:
    - *Multimodal Vision (native MCP `image/png` content):* `render_frame_png`, `render_spritesheet_png`.
    - *Project, History & Export:* `new_project`, `get_project_info`, `undo`, `redo`, `export_asset` (`png`, `gif`, `apng`, `aseprite`, `json`, `godot_tres`).
    - *Drawing & Frame Ops:* `get_frame_pixels`, `set_pixels`, `draw_pixel_grid` (compact ASCII grid + palette map), `draw_rect`, `draw_line`, `draw_ellipse`, `flood_fill`, `clear_frame`, `add_frame`, `delete_frame`, `select_frame`, `duplicate_frame`, `copy_frame`, `flip_frame`, `shift_frame`, `set_fps`, `set_animation_tag`.
    - *Layers:* `add_layer`, `delete_layer`, `rename_layer`, `select_layer`, `move_layer`, `merge_layer_down`, `set_layer_props` (visibility, opacity, 16 blend modes, `clipping_mask` with bottom-layer safety guard).
    - *Palettes, Filters, Procedural FX & Gameplay Metadata:* `get_palette`, `set_palette`, `list_palettes` (works without open project), `apply_builtin_palette` (fuzzy alphanumeric matching + optional `remap_pixels`), `apply_filter` (`outline`, `replace_color`, `adjust_hsv`, `posterize`, `despeckle`), `run_proc_anim` (`breathing`, `hit`, `afterimage`, `shadow`), `generate_inbetween` (`pixel_flow`, `coherent`, `dither`, `dissolve`), `set_pivot`, `set_action_point`.
- [ ] **Full Tilemap / Tileset Layer Workflow:**
  - Convert pixel layers to tilemaps and back, toggle `Pixels / Tiles` editing modes, flip/rotate tile brushes (`H`/`V`/`90°`), and optimize tilesets via `Merge duplicate tiles` and `Remove unused tiles`.

