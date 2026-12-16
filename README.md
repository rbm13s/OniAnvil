<div align="center">

<img src="docs/assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Pixel Sprite & Onion-Skin Animation Studio built around Game-Ready Atlases**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#10-35-ergonomic-themes-draggable-dialogs--multilingual-localization)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#getting-started)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

<br/>

👉 **[🚀 Try OniAnvil in Browser (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/)** *(⚠️ Experimental build: may contain WebGL/WASM limitations and bugs)* • **[🌐 Official Documentation Website](https://rbm13s.github.io/OniAnvil/)**

<br/>

**Languages / Языки / Мови / Sprachen / 语言:**<br/>
**English** •
[Русский](docs/README-ru.md) •
[Українська](docs/README-uk.md) •
[Беларуская](docs/README-be.md) •
[Қазақша](docs/README-kk.md) •
[ქართული](docs/README-ka.md) •
[Հայերեն](docs/README-hy.md) •
[Azərbaycan](docs/README-az.md) •
[Oʻzbekcha](docs/README-uz.md) •
[Deutsch](docs/README-de.md) •
[Français](docs/README-fr.md) •
[Español](docs/README-es.md) •
[Italiano](docs/README-it.md) •
[Português](docs/README-pt.md) •
[Polski](docs/README-pl.md) •
[Čeština](docs/README-cs.md) •
[Slovenčina](docs/README-sk.md) •
[Slovenščina](docs/README-sl.md) •
[Български](docs/README-bg.md) •
[Српски](docs/README-sr.md) •
[Hrvatski](docs/README-hr.md) •
[Nederlands](docs/README-nl.md) •
[Dansk](docs/README-da.md) •
[Norsk](docs/README-no.md) •
[Svenska](docs/README-sv.md) •
[Suomi](docs/README-fi.md) •
[Eesti](docs/README-et.md) •
[Latviešu](docs/README-lv.md) •
[Lietuvių](docs/README-lt.md) •
[Magyar](docs/README-hu.md) •
[Română](docs/README-ro.md) •
[Türkçe](docs/README-tr.md) •
[Ελληνικά](docs/README-el.md) •
[简体中文](docs/README-zh-cn.md) •
[繁體中文](docs/README-zh-tw.md) •
[日本語](docs/README-ja.md) •
[한국어](docs/README-ko.md)

</div>

---

## Table of Contents

- [Introduction](#introduction)
- [Core Pillars at a Glance](#core-pillars-at-a-glance)
- [Screenshots & Visual Tour](#screenshots--visual-tour)
- [Comprehensive Tools Reference (18 Tools)](#comprehensive-tools-reference-18-tools)
- [Functional Documentation](#functional-documentation)
  - [1. Atlas-First Architecture & Zero-Lock-In Storage](#1-atlas-first-architecture--zero-lock-in-storage)
  - [2. Layer Groups, 16 Blend Modes, Clipping Masks & Timeline](#2-layer-groups-16-blend-modes-clipping-masks--timeline)
  - [3. Real-Time Animation Live Preview & Fullscreen Mode](#3-real-time-animation-live-preview--fullscreen-mode)
  - [4. Onion Skinning & Frame Inbetweening](#4-onion-skinning--frame-inbetweening)
  - [5. Reference Underlay & Bake Sketch to Sprite](#5-reference-underlay--bake-sketch-to-sprite)
  - [6. Procedural VFX & Animation Generators](#6-procedural-vfx--animation-generators)
  - [7. Precision Selection, RotSprite & Scale2x](#7-precision-selection-rotsprite--scale2x)
  - [8. Pixel Filters, Live FX & Experimental Pen Menu](#8-pixel-filters-live-fx--experimental-pen-menu)
  - [9. Palette Management, Character Skins & Color Ramps](#9-palette-management-character-skins--color-ramps)
  - [10. Smart Atlas Packing, .aseprite Roundtrip & Game Engine Export](#10-smart-atlas-packing-aseprite-roundtrip--game-engine-export)
  - [11. Classical Ergonomics, 35 Themes, 37 Languages & Crash Recovery](#11-classical-ergonomics-35-themes-37-languages--crash-recovery)
  - [12. Tilemap & Tileset Studio](#12-tilemap--tileset-studio)
  - [13. Built-in Desktop MCP Server (40 AI Agent Tools & PNG Vision)](#13-built-in-desktop-mcp-server-40-ai-agent-tools--png-vision)
- [Controls & Keyboard Shortcuts](#controls--keyboard-shortcuts)
- [Getting Started](#getting-started)
  - [Standalone Binaries](#standalone-binaries)
  - [Building from Source](#building-from-source)
- [File Format & Companion Architecture](#file-format--companion-architecture)
- [Contributing & Acknowledgements](#contributing--acknowledgements)
- [License](#license--disclaimer)

---

## Introduction

**OniAnvil** (*from **Oni**on-Skinning + **Anvil** Sprite Forge*) is a fast, open-source pixel art and sprite animation studio written in Rust. It runs natively with hardware acceleration (`wgpu`) on Windows, Linux, and macOS Universal, as well as zero-install inside modern browsers via WebAssembly (`glow`).

Most sprite editors treat animation as isolated layers you have to flatten, slice, and repack before they ever reach a game engine. **OniAnvil works atlas-first:** the sprite sheet texture (`atlas_rgba`) is the primary source of truth. Frames, layer groups, blend modes, animation tags, 9-slice margins, and gameplay sockets stay synchronized with the atlas at all times.

## Core Pillars at a Glance

- **Classical, Distraction-Free Interface**: Familiar workspace layout (18 icon-first tools on the left, canvas in the center, live preview & palette on the right, multi-track timeline below), <kbd>Tab</kbd> Focus Mode, searchable **Command Palette**, and full hotkey rebinding with conflict detection.
- **Fast, Lightweight & Everywhere**: Instant native Rust startup, incremental Pixel-Perfect rendering, **Windows / Linux (`.tar.gz` & `.deb`) / macOS Universal / Browser (WASM)**, **37 native languages**, and **35 WCAG AA-checked themes**.
- **Onion Skinning & Inbetweening**: Multi-frame ghosting (previous/next tinting, opacity falloff, loop wrap-around) paired with **4 frame interpolation modes** (*Pixel Flow*, *Coherent Motion*, *Dither Morph*, *Cross Dissolve*).
- **Reference Underlay & Flexible Sketch Rasterizer**: Trace over PNG/JPEG/WebP references (`1:1 Pixels`, scale, rotation, opacity) or rasterize concept/AI art directly into crisp pixel sprites using **7 sampling modes**, **10 dithering algorithms**, and Chroma Key background removal.
- **Procedural VFX, 2.5D Lighting & Physics Generators**: Seamless looping **Fire / VFX Generator** (with Action Point tracking), **Cloth Physics FX**, **2.5D Light & Texture Engine** (paintable depth/glow/tilt maps & up to 4 palette-snapped colored lights), **Sprite-Colliding Physics Particles**, **Styled Pixel Text**, **Slash Arc**, *Hit Flash*, *Afterimage*, *Auto-Idle*, *Colour Cycling*, *Ground Shadow*, and live-preview **Offset Canvas with Wrap**.
- **Tilemap & Tileset Studio**: Convert pixel layers to tilemaps and back, toggle `Tiles` / `Pixels` modes (editing tile pixels updates all instances live), flip/rotate tile brushes (`H`/`V`/`90°`), deduplicate tiles (`Merge Duplicates` with symmetry matching, `Remove Unused`), and export tileset sheets or JSON.
- **Pro Layer Stack, `.aseprite` Roundtrip & WebM Export**: Nested **layer groups**, **16 blend modes**, **clipping masks**, per-frame **cel opacity**, binary `.aseprite` / `.ase` **import & export**, pure-Rust **WebM video export**, smart atlas deduplication, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur`, and Batch `.zip` export.
- **Built-in Desktop MCP Server (40 AI Tools)**: Local `127.0.0.1:7842/mcp` Model Context Protocol server with **40 tools**, **PNG vision**, background bridge, optional Bearer token auth, and full Undo/Redo so AI agents (Claude, Cursor, Antigravity) can inspect, draw, animate, and export sprites safely.
- **Built-In Safety**: Non-blocking **45-second background autosave** with crash recovery, atomic `.png` + `.onianvil.json` saves, multi-tab documents, and **Visual History** Undo/Redo.

---

## Screenshots & Visual Tour

> 🎬 **Watch Video Demos Online:** Interactive HTML5 players for all 8 workflow, tool & generator demos are available at **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (or directly in [`docs/video/`](docs/video)):
> [Workflow & Onion Skin](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Bake Sketch to Sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Inbetweening](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Fire VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Slash Arc](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Procedural Animations](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [Tiled 3×3 & Symmetry](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézier Curve](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Main Canvas & Studio Workspace
*High-performance pixel workspace featuring hardware-accelerated viewport, multi-track timeline, real-time live preview, palette swatches, and precision toolbars.*

<p align="center">
  <img src="docs/screenshots/main.png" alt="OniAnvil Main Workspace Dark" width="950" /><br/><br/>
<img src="docs/screenshots/main_light.png" alt="OniAnvil Main Workspace Light" width="950" />
</p>

<br/><br/>

### 2. Multi-Track Animation Timeline
*Non-linear multi-track timeline with stacked layer rows (`V1, V2...`), linked frame cel instances (`🔗`), hold multipliers, and named color-coded animation tags.*

<p align="center">
  <img src="docs/screenshots/timeline.png" alt="OniAnvil Multi-Track Timeline" width="950" />
</p>

<br/><br/>

### 3. Precision Tools & Action Toolbar
*Full 18-tool drawing suite with icon-first 1-column and 2-column docking modes (`34×28` icon buttons with hover tooltips), paired with a clean contextual toolbar for brush size, pixel-perfect, lock alpha, symmetry (Horiz, Vert, Quad, Diagonal, 8×), and view toggles.*
<p align="center">
  <img src="docs/screenshots/toolbar.png" alt="OniAnvil Action Toolbar" width="750" /><br/><br/>
  <img src="docs/screenshots/tools.png" alt="OniAnvil Tools 2-Column" />
</p>

<br/><br/>

### 4. Real-Time Live Animation & Fullscreen Preview
*Dedicated live playback dock with tag filtering, Reverse/Ping-Pong modes, variable FPS, zoom/scroll controls, and a clipped Fullscreen Sprite Preview modal (`Fit` / zoom).*
<p align="center">
  <img src="docs/screenshots/live_preview.png" alt="OniAnvil Live Preview" />
  &nbsp;&nbsp;
  <img src="docs/screenshots/live_preview_scroll_test.png" alt="OniAnvil Live Preview Zoom" />
  &nbsp;&nbsp;
  <img src="docs/screenshots/fullscreen_preview.png" alt="Fullscreen Sprite Preview" width="320" />
</p>

<br/><br/>

### 5. Palette Management, Swapping & Color Ramps
*Comprehensive color engine with Foreground/Background swatch boxes, automated two-point color ramp generation, and named palette skin swaps.*

<p align="center">
  <img src="docs/screenshots/palette_and_swaps.png" alt="OniAnvil Palette and Swaps" />
</p>

<br/><br/>

### 6. Reference Sketch Tracing & Advanced "Bake Sketch to Sprite"
*Load concept sketches or photographs as an underlay/overlay with transform controls, smart color sampling with palette snap, and multi-frame onion skin ghosting.*

<p align="center">
  <img src="docs/screenshots/sketch_and_onion_skin.png" alt="OniAnvil Sketch and Onion Skin" />
</p>

<br/>

#### Bake Sketch to Sprite (Concept & AI Art Rasterizer)
*Convert reference sketches and AI art directly into crisp pixel sprites with 7 precision sampling algorithms (Dominant, Median, Contrast Priority, Max Chroma, Gaussian, Area Average, Center Point), 10 dithering modes (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Blue Noise, Scanlines) with outline edge protection, and Chroma Key background removal (supporting both pixelated sprite and original sketch sampling).*

<p align="center">
  <img src="docs/screenshots/Bake_sketch_to_sprite_1.png" alt="Bake Sketch to Sprite Modal" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="docs/screenshots/Bake_sketch_to_sprite_2.png" alt="Bake Sketch Live Preview" />
</p>

<p align="center">
  <img src="docs/screenshots/Bake_sketch_to_sprite_sampling.png" alt="Sampling Modes" />
  &nbsp;&nbsp;
  <img src="docs/screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 Dithering Modes" />
  &nbsp;&nbsp;
  <img src="docs/screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Background Removal & Color Tuning" />
</p>

<br/><br/>

### 7. Pivot Points & Collision Action Points
*Define sprite origin center and custom named gameplay points (weapon anchors, projectile emitters, head, footstep) with interactive canvas gizmos.*

<p align="center">
  <img src="docs/screenshots/pivot_and_action_points.png" alt="OniAnvil Pivot and Action Points" />
</p>

<br/><br/>

### 8. Sprite Sheet Slicer, 9-Grid Scaler & Interactive 9-Slice Preview
*Automated sprite boundary autocorrelation slicing, 9-slice UI margin configuration, and Interactive 9-Slice resizing preview with one-click JSON copy.*
<p align="center">
  <img src="docs/screenshots/slicer.png" alt="OniAnvil Sheet Slicer" />
  &nbsp;&nbsp;
  <img src="docs/screenshots/3x3.png" alt="OniAnvil 9-Slice Sizer" />
  &nbsp;&nbsp;
  <img src="docs/screenshots/nine_slice_preview.png" alt="Interactive 9-Slice Preview" width="300" />
</p>

<br/><br/>

### 9. Real-Time Image FX & Pixel Filters (with Live Preview)
*All effect dialogs feature live canvas preview, interactive eyedroppers, Curves/Posterize/Desaturate/Despeckle Pixel Filters, and non-destructive cancellation.*
<p align="center">
  <img src="docs/screenshots/pixel_filters.png" alt="Pixel Filters" width="460" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="docs/screenshots/outline_generator.png" alt="Outline Generator" />
</p>
<p align="center">
  <img src="docs/screenshots/replace_color.png" alt="Replace Color" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="docs/screenshots/hue_saturation_contrast.png" alt="Hue Saturation Contrast" />
</p>
<p align="center">
  <img src="docs/screenshots/matrix_filter.png" alt="Matrix Filter" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="docs/screenshots/remap_to_palette.png" alt="Remap to Palette" />
</p>

<br/><br/>

### 10. Procedural VFX & Animation Generators
*Generate seamless looping fire/smoke/plasma with Action Point tracking, Hit Flash / Afterimage / Auto-Idle / Colour Cycling / Ground Shadow, Slash Arcs, and live-preview Offset Canvas with Wrap.*
<p align="center">
  <img src="docs/screenshots/fire_generator.png" alt="Fire / VFX Generator" width="460" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="docs/screenshots/proc_anim.png" alt="Procedural Animation Generators" width="460" />
</p>
<p align="center">
  <img src="docs/screenshots/slash_arc.png" alt="Slash Arc Generator" width="460" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="docs/screenshots/offset_wrap.png" alt="Offset Canvas with Wrap" width="460" />
</p>

<br/><br/>

### 10. Canvas Grid & Background Modes
*Switch seamlessly between pixel grids, tile grids, dark checkerboard, light checkerboard, and custom solid backdrop colors.*
<p align="center">
  <img src="docs/screenshots/grid_and_dark_checkerboard.png" alt="Grid and Dark Checkerboard" />
  &nbsp;&nbsp;
  <img src="docs/screenshots/no_grid_light_checkerboard.png" alt="Light Checkerboard" />
  &nbsp;&nbsp;
  <img src="docs/screenshots/custom_solid_background.png" alt="Custom Solid Background" />
</p>

<br/><br/>

### 11. New Project Creation Wizard
*Configure project canvas dimensions, frames, column grid layout, and pick from over 20 authentic retro palettes on project startup.*
<p align="center">
  <img src="docs/screenshots/new_project.png" alt="New Project Wizard" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="docs/screenshots/new_project_palettes.png" alt="New Project Palettes" />
</p>

<br/><br/>

### 12. 35 Authentic Retro & Modern Themes
*Includes DaisyUI-style visual color dot swatches, compact scrollable dropdown, Studio Dark, Studio Light, CRT Amber/Green/Cyan phosphors, refined retro consoles (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis), and designer themes.*
<p align="center">
  <img src="docs/screenshots/themes.png" alt="Themes Menu" />
  &nbsp;&nbsp;
  <img src="docs/screenshots/crt_orange_theme.png" alt="CRT Amber Theme" width="300" />
  &nbsp;&nbsp;
  <img src="docs/screenshots/psx_theme.png" alt="PSX Theme" width="300" />
</p>

<br/><br/>

### 13. Menu System, Command Palette & Configurable Hotkeys
*Compact icon-aligned top menus (`File`, `Edit`, `Select`, `Filters`, `Pen`, `Generate`, `View`, `Language`, `Help`), searchable Command Palette, full hotkey customization with conflict protection, and a grouped single-screen Shortcuts cheat sheet.*
<p align="center">
  <img src="docs/screenshots/file_menu.png" alt="File Menu" />
  <img src="docs/screenshots/edit_menu.png" alt="Edit Menu" />
  <img src="docs/screenshots/select_menu.png" alt="Select Menu" />
  <img src="docs/screenshots/filters_menu.png" alt="Filters Menu" />
  <img src="docs/screenshots/pen_menu.png" alt="Pen Menu (Experimental)" />
  <img src="docs/screenshots/generate_menu.png" alt="Generate Menu" />
  <img src="docs/screenshots/view_menu.png" alt="View Menu" />
</p>
<p align="center">
  <img src="docs/screenshots/command_palette.png" alt="Command Palette" width="460" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="docs/screenshots/configure_hotkeys.png" alt="Configure Hotkeys" width="460" />
</p>
<p align="center">
  <img src="docs/screenshots/help.png" alt="Keyboard Shortcuts Help Modal" width="700" />
</p>

<br/><br/>

### 14. 9-Grid Canvas Resize (Anchor Pinning)
*Interactive 9-point directional anchor grid (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) to expand or crop canvas dimensions with pixel content pinned to any quadrant or center.*
<p align="center">
  <img src="docs/screenshots/canvas_size.png" alt="9-Grid Canvas Resize Modal" />
</p>

<br/><br/>

### 15. Animation Inbetweening & Motion Synthesis
*Synthesize intermediate inbetween frames using 4 specialized motion algorithms (Pixel Flow vector displacement, Coherent Motion cluster tracking, Dither Morphing, Cross Dissolve) with live playback preview.*
<p align="center">
  <img src="docs/screenshots/Generate_Inbetween_Frames_experimental.png" alt="Inbetweening Generator Modal" />
</p>

</div>

---

## Comprehensive Tools Reference (18 Tools)

OniAnvil includes 18 precision drawing, brush, shape, selection, and metadata tools. Icons are rendered using the open-source **Font Awesome Free** icon suite *(Icons: CC BY 4.0, Fonts: SIL OFL 1.1)*.

| Tool | Icon | Hotkey | Brush Size | Pixel Perfect | Description |
|:---|:---:|:---:|:---:|:---:|:---|
| **Pencil** | ✏️ | <kbd>B</kbd> | 1..32 px | Yes | Primary drawing tool with incremental **Pixel-Perfect** corner cleanup, custom selection stamp brushes (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>), and stamp rotation. |
| **Eraser** | 🧹 | <kbd>E</kbd> | 1..32 px | Yes | Erases pixels back to transparency (`[0, 0, 0, 0]`), supports Pixel-Perfect at 1px and right-click color replacement. |
| **Eyedropper** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | No | Left-click samples Primary color; Right-click samples Secondary color from canvas, layers, or reference sketch. |
| **Flood Fill** | 🪣 | <kbd>G</kbd> | N/A | No | Queue-based BFS fill with configurable Color Tolerance (`0..=255`) and selection bounds. |
| **Gradient** | 🌈 | <kbd>G</kbd> *(toggle)* | N/A | No | Linear, Radial, and Angular gradients between Primary and Secondary colors with presets and Bayer/dither options. |
| **Line** | 📏 | <kbd>L</kbd> | 1..16 px | No | Bresenham line tool with live drag preview and <kbd>Shift</kbd> 45°/90° axis lock. |
| **Curve** | 〰️ | <kbd>C</kbd> | 1..16 px | Yes | 3-click quadratic Bézier curve (Pixel-Perfect supported at 1px). |
| **Rectangle** | ⬜ | <kbd>U</kbd> | 1..16 px | No | Outlined or Filled rectangles. Hold <kbd>Shift</kbd> for 1:1 square. |
| **Ellipse** | ⭕ | <kbd>O</kbd> | 1..16 px | No | Midpoint ellipses and circles. Hold <kbd>Shift</kbd> for a perfect circle. |
| **Dither Brush** | 🏁 | <kbd>D</kbd> | 1..32 px | No | Paints alternating checkerboard dither patterns between Foreground and Background colors. |
| **Shading Brush** | 🌓 | <kbd>S</kbd> | 1..32 px | No | Incremental Dodge (lighten) and Burn (darken) shading along active palette ramps. |
| **Spray** | 💨 | <kbd>Y</kbd> | 1..32 px | No | Randomized pixel spray with adjustable density/radius and tiled wrap support. |
| **Smudge** | 👆 | <kbd>K</kbd> | 1..32 px | No | Premultiplied alpha-safe pixel smudging without dark edge halos. |
| **Scatter** | ✨ | <kbd>J</kbd> | 1..32 px | No | Scatters brush dabs or captured custom stamps with jitter and rotation. |
| **Rect Select** | ⬚ | <kbd>M</kbd> | N/A | No | Rectangular marquee with animated marching ants, Add/Subtract/Intersect modifiers, and drag move. |
| **Lasso Select** | ➰ | <kbd>Q</kbd> | N/A | No | Freehand polygon lasso with frame-clipped scanline non-zero winding fill across self-intersecting loops. |
| **Magic Wand** | 🪄 | <kbd>W</kbd> | N/A | No | Contiguous or global matching-color selection with adjustable RGB tolerance. |
| **Pivot & Action** | 🎯 | <kbd>P</kbd> | N/A | No | Interactive placement of Sprite Origin (`0..=fw`, `0..=fh`) and named gameplay Action Points (`weapon`, `head`, `emitter`, etc.). |

---

## Functional Documentation

### 1. Atlas-First Architecture & Zero-Lock-In Storage

In OniAnvil, the master texture atlas (`atlas_rgba`) represents the true sprite sheet texture as loaded by your game engine:
- **Frame Mode (`1`)**: Focuses on a single active animation frame while updating its cell in the atlas immediately.
- **Atlas Mode (`2`)**: Displays the entire sprite sheet grid for macro alignment checks and batch edits.
- **Dual Companion Storage**: Projects save as a standard lossless `.png` sprite sheet plus a lightweight `.onianvil.json` sidecar storing layer groups, blend modes, tags, hold multipliers, pivots, 9-slice margins, and palette skins.
- **9-Grid Canvas Resize, Re-Grid & Auto-Crop**: Expand or crop canvas dimensions anchored to any of 9 quadrants (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), re-slice grid dimensions, or auto-trim empty borders from `Edit`.

### 2. Layer Groups, 16 Blend Modes, Clipping Masks & Timeline

The bottom timeline combines NLE-style frame tracks with pro compositing controls:
- **Layer Groups & Hierarchy**: Organize layers into collapsible folders with indent/outdent controls.
- **16 Blend Modes, Clipping Masks & Cel Opacity**: Composite with Normal, Multiply, Screen, Overlay, Darken, Lighten, Color Dodge, Color Burn, Hard Light, Soft Light, Difference, Exclusion, Hue, Saturation, Color, and Luminosity; clip layers to the layer below; and dial per-frame Cel Opacity without duplicating tracks.
- **Track & Frame Controls**: Visibility, editing lock, merge down, hold multipliers (`2×`, `3×`), linked frame cels (`🔗`), color-coded animation tags (`idle`, `walk`, `attack`), and Forward / Reverse / Ping-Pong playback (`1..=120` FPS).

### 3. Real-Time Animation Live Preview & Fullscreen Mode

- **Live Preview Dock**: Plays animations independently of canvas zoom/pan, with tag filtering, variable speeds, Zoom/Scroll controls, and synced viewport backgrounds (Dark/Light Checkerboard, Custom Solid Color, or Magenta `#FF00FF`).
- **Fullscreen Sprite Preview**: Dedicated distraction-free modal for inspecting silhouette and animation timing at full screen with `Fit` / zoom scaling.

### 4. Onion Skinning & Frame Inbetweening

- **Advanced Onion Skinning**: Independent previous/next frame tinting, configurable opacity falloff curves, loop wrap-around across frame 1 and the last frame, and <kbd>Space</kbd> quick-peek.
- **Frame Inbetweening (Experimental)**: Synthesize intermediate frames between two key poses using **4 motion algorithms**:
  - **Pixel Flow** (vector displacement trajectories),
  - **Coherent Motion** (rigid cluster tracking preserving solid silhouettes),
  - **Dither Morph** (ordered Bayer transition),
  - **Cross Dissolve** (smooth alpha blend),
  with Bidirectional / Forward / Reverse direction modes, active-layer or all-layer scope, and interactive playback preview.

### 5. Reference Underlay & Bake Sketch to Sprite

- **Reference Layer**: Load PNG, JPEG, or WebP references as an Underlay or Overlay with zoom, offset, rotation, opacity, `1:1 Pixels` toggle, and palette-snapped eyedropper sampling.
- **Bake Sketch to Sprite**: Convert concept art or AI images into crisp pixel sprites using **7 sampling modes** (*Dominant*, *Median*, *Contrast Priority*, *Max Chroma*, *Gaussian*, *Area Average*, *Center Point*), **10 dithering algorithms** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Blue Noise*, *Scanlines*) with outline edge protection, Chroma Key background removal (flood-fill or global on original or pixelated source), and Contrast/Saturation tuning.

### 6. Procedural VFX & Animation Generators

- **Fire / VFX Generator**: Seamless looping fire, smoke, and plasma with presets, dithering, wind/turbulence sliders, `Action Point` emitter tracking, and one-click baking into a new layer.
- **Cloth Physics FX**: Animate capes, flags, banners, hair, and skirts with 5 presets, interactive pin placement directly on preview, wind/wave/gust physics, dynamic fold shading, palette snapping, and seamless `4/6/8/12/16`-frame loop baking.
- **2.5D Light & Texture Engine**: Auto-beveled and paintable depth/relief/tilt maps (`Raised`, `Flat`, `Deep`, `Glow`, `Tilt`), up to **4 draggable colored lights** quantized strictly to the active palette, 5 procedural micro-relief textures (`Stone`, `Metal`, `Wood`, `Brick`, `Scales`), and seamless `Static / Orbit / Sweep / Pulse` animated light-loop baking.
- **Sprite-Colliding Physics Particle Generator**: 6 presets (`Sparks`, `Rain`, `Snow`, `Dust`, `Slime`, `Embers`), 4 emitters (`Point`, `Line`, `Circle`, `Sprite Edge`), sub-stepped pixel collision & surface-normal bounce against opaque sprite silhouettes and floor, 3-color life gradients, palette snapping, and seamless loop baking.
- **Styled Pixel Text**: 3 built-in pure-Rust pixel-perfect bitmap fonts (`Classic 5×7` with full Latin & Cyrillic, `Compact 3×5`, `Bold 7×7`), 5 style presets (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), gradients with Bayer 2×2 dithering, outlines, drop shadows, and optional wave animation.
- **Procedural Animation Generators**: Create *Hit Flash*, *Afterimage*, *Auto-Idle*, *Colour Cycling*, and *Ground Shadow* animations directly into the atlas.
- **Slash Arc Generator**: Synthesize swooshing melee weapon arcs with customizable sweep, thickness, and fade.
- **Offset Canvas with Wrap**: Shift canvas pixels horizontally/vertically with wrap-around and live preview to build seamless tiles.

### 7. Precision Selection, RotSprite & Scale2x

- **Selection Suite**: Rectangular marquee, scanline non-zero winding Polygon Lasso, Magic Wand, Expand / Contract / Border (Circle, Square, Diamond), Invert, Delete, and cross-frame Clipboard Copy/Cut/Paste.
- **Pixel-Safe Transforms**: Arbitrary-angle rotation via **RotSprite** or Nearest Neighbor (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) plus **Scale2x** upscaling without blurring.
- **Canvas Ergonomics**: Lock Alpha, temporary horizontal view flip (<kbd>Alt</kbd>+<kbd>F</kbd>), rulers & guides (<kbd>Ctrl</kbd>+<kbd>R</kbd>), and **8-way / diagonal symmetry** alongside `3×3`, Horizontal, and Vertical tiled wrap-around painting.

### 8. Pixel Filters, Live FX & Experimental Pen Menu

- **Pixel Filters**: Curves (RGB + R/G/B channels), Posterize, Desaturate (Luminance Rec.709), and Despeckle with real-time canvas preview.
- **Live FX**: Color Replace (<kbd>Shift</kbd>+<kbd>R</kbd>) with canvas/palette eyedroppers, HSV Color Adjust (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Auto-Outline Generator (Outside/Inside, Circle/Square/Diamond joins), 3×3 Convolution Kernels (Blur, Sharpen, Edge Detect, Emboss), and 1-click Stray-Pixel Cleanup.
- **Pen Menu (Experimental)**: Cleanly separated top menu for tablet pressure dynamics (Size / Opacity), brush stabilizer slider + numeric input, and brush presets.

### 9. Palette Management, Character Skins & Color Ramps

- **25+ Built-In Palettes**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16, and more.
- **Import & Export**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`), and `.png` swatches.
- **Character Skins (Palette Swaps) & Ramps**: Define named skins (Default, Gold, Shadow, etc.) with instant atlas-wide remapping, Remap to Palette with dithering, and automatic 2-point Color Ramp generation.

### 10. Smart Atlas Packing, .aseprite Roundtrip & Game Engine Export

- **Smart Atlas Packer**: Trim empty margins, Power-of-Two (POT) sizing, border extrusion (eliminating texture bleeding), **skip empty frames**, and **store identical frames once** while remapping tags and slices accurately.
- **Binary `.aseprite` / `.ase` Import & Export**: Roundtrip layers, groups, linked cels, blend modes, frame durations, tags, and slices (8-bit indexed and RGBA).
- **Engine & Asset Exports**: Pure-Rust **WebM Video Export** (`.webm` VP8 encoder with quality/scale/FPS presets), Godot 4 `SpriteFrames` (`.tres`), standard Sprite Sheet JSON, animated `GIF` (background disposal), animated `APNG`, Windows `.ico` / `.cur` (with Pivot hotspots), PNG sequence `.zip`, and **Batch Export (.zip)** per animation tag, layer, or 9-slice parts.
- **Sheet Slicer & Interactive 9-Slice**: Auto-detect frame bounds from raw sheets and test scalable 9-slice UI boxes with 1-click JSON export.

### 11. Classical Ergonomics, 35 Themes, 37 Languages & Crash Recovery

- **Command Palette & Custom Hotkeys**: Search any action via Command Palette, rebind shortcuts with conflict protection, and check all bindings in the grouped single-screen Shortcuts modal (<kbd>F1</kbd>).
- **Focus Mode & Multi-Tab**: Hide all docks with <kbd>Tab</kbd>, work across multiple open projects in tabs, and access recent files from the Start Screen or `File → Open Recent`.
- **35 Themes & 37 Languages**: Studio Dark/Light, System (auto-syncing Light timeline), CRT terminals, and retro console/PC themes — all WCAG AA contrast-checked — plus full native UI translations in **37 languages**.
- **Autosave & Visual History**: 45-second non-blocking background autosave with crash recovery, atomic companion writes, and Visual History Undo/Redo.

### 12. Tilemap & Tileset Studio

- **Two-Way Layer Conversion**: Convert any pixel layer into a `8×8`, `16×16`, `24×24`, or `32×32` tilemap and bake back to pixels (active or new layer) with full Undo.
- **`Tiles` & `Pixels` Live-Synced Modes**: Place, erase, and pick tiles with `Flip H`, `Flip V`, and `Rotate 90°` transforms in `Tiles Mode`, or paint individual tile pixels in `Pixels Mode` to update every instance across the entire map instantaneously.
- **Tileset Optimization & Export**: Deduplicate tiles via **Merge Duplicates** (optionally matching flipped/rotated symmetries), prune unused tiles via **Remove Unused**, copy compact **Tilemap JSON**, or bake the optimized **Tileset Sheet** onto a new layer.

### 13. Built-in Desktop MCP Server (40 AI Agent Tools & PNG Vision)

OniAnvil ships with an embedded local **Model Context Protocol (MCP)** server (`Help → MCP Server (AI Agents)...`) in desktop builds, enabling AI coding and art agents (Claude, Cursor, Antigravity, and any MCP client) to inspect, draw, animate, filter, and export open sprite projects safely.

- **Local-First & Safe**: Binds strictly to `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), disabled by default, supports optional **Bearer token** authentication, displays a live **Recent Agent Activity** audit log, includes a 1-click **Copy MCP Config JSON** button, runs a background bridge so agents work even when the window is unfocused, and wraps every mutating tool in full **Undo/Redo**.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Category | Count | Implemented MCP Tools |
|:---|:---:|:---|
| **Project, Navigation & History** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Vision & Pixel Inspection** | 3 | `render_frame_png` *(base64 PNG image content)*, `render_spritesheet_png` *(base64 PNG atlas)*, `get_frame_pixels` |
| **Drawing Primitives & Pixel Grid** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII palette art)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Frame Operations & Transforms** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Layers & Blending** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(visibility, opacity, blend mode, lock)*, `move_layer`, `merge_layer_down` |
| **Palettes** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filters, Procedural FX & Inbetweening** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Pivot, Sockets & Export** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Controls & Keyboard Shortcuts

> [!NOTE]
> On macOS, use **<kbd>Command (⌘)</kbd>** everywhere **<kbd>Ctrl</kbd>** is indicated below.

| Shortcut | Tool / Action | Description |
|:---|:---|:---|
| <kbd>B</kbd> | **Pencil** | 1px precision drawing with optional Pixel-Perfect mode |
| <kbd>E</kbd> | **Eraser** | Erase pixels back to transparency |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Eyedropper** | Sample color from canvas pixels or reference sketch |
| <kbd>G</kbd> | **Flood Fill / Gradient** | Toggle between Flood Fill and Dither Gradient |
| <kbd>L</kbd> | **Line** | Draw straight lines with live preview and Shift snap |
| <kbd>C</kbd> | **Curve** | 3-click quadratic Bézier curve tool |
| <kbd>U</kbd> | **Rectangle** | Geometric rectangle and square outline/fill |
| <kbd>O</kbd> | **Ellipse** | Geometric ellipse and circle outline/fill |
| <kbd>D</kbd> | **Dither Brush** | Paint checkerboard dither matrix patterns |
| <kbd>S</kbd> | **Shading Brush** | Incremental Dodge / Burn shading across palette ramp |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Spray / Smudge / Scatter** | Texture spray, premultiplied smudge, and custom stamp scatter |
| <kbd>M</kbd> | **Rect Select** | Rectangular area selection with marching ants |
| <kbd>Q</kbd> | **Lasso Select** | Freehand solid polygon selection |
| <kbd>W</kbd> | **Magic Wand** | Select contiguous color regions |
| <kbd>P</kbd> | **Pivot Points** | Position sprite origin and action points |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Focus Mode / Flip View** | Hide side panels (<kbd>Tab</kbd>) or mirror canvas view (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Swap Colors** | Swap Primary and Secondary colors |
| <kbd>[</kbd> / <kbd>]</kbd> | **Brush Size** | Decrease / Increase brush size (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Copy** | Copy selected pixels to system clipboard |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Cut** | Cut selected pixels to system clipboard |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Paste** | Paste clipboard pixels into active frame |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Delete** | Clear pixels inside active selection |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Select All** | Select all pixels in the active frame |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Deselect** | Clear active selection mask |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Invert Selection** | Invert active selection mask |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Duplicate Frame** | Duplicate active frame in timeline |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Canvas Resize** | Open 9-Grid canvas resize and anchor pinning modal |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Play / Pause** | Toggle animation playback in timeline |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Replace Color** | Open Color Replace modal with live preview |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Color Adjust** | Open HSV Hue / Saturation / Contrast modal |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Free Rotate** | Open arbitrary angle rotation modal (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Undo** | Undo last canvas stroke or tool action |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Redo** | Redo previously undone action |
| <kbd>Space</kbd> + Drag / MMB | **Pan Canvas** | Smooth infinite panning across canvas coordinates |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Wheel / <kbd>+</kbd> / <kbd>-</kbd> | **Zoom** | Pixel-crisp zoom centered around mouse cursor |
| <kbd>1</kbd> / <kbd>2</kbd> | **View Mode** | Toggle between Frame View (<kbd>1</kbd>) and Atlas View (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Fit Canvas** | Auto-fit active frame to workspace center |
| <kbd>F1</kbd> | **Help** | Open Keyboard Shortcuts modal |

---

## Getting Started

### Standalone Binaries

Download pre-compiled, self-contained binaries from **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** or install via **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Download `OniAnvil-1.5.0-windows-x86_64.zip`, extract, and double-click `OniAnvil.exe`.
- **Linux**: Download `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portable) or install the `onianvil_1.5.0_amd64.deb` Debian/Ubuntu package:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Download `OniAnvil-1.5.0-macos-universal.zip`, extract, and drag `OniAnvil.app` to your Applications folder. Universal binary runs natively on both Apple Silicon (M1/M2/M3/M4) and Intel Macs.
- **Web**: Run directly in your browser without installing anything: **[Launch WebAssembly App](https://rbm13s.github.io/OniAnvil/app/)**.
  > [!WARNING]
  > The WebAssembly (browser) build has an **Experimental** status. Due to browser sandbox constraints, WebGL/WebGPU differences, and clipboard limitations, you may encounter minor graphical glitches or performance bottlenecks compared to the native desktop version. For production work, native desktop builds are strongly recommended.

---

### Building from Source

#### Prerequisites
- **Rust Toolchain**: Install Rust (1.88+ recommended) via [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux Build Dependencies** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Compile & Run Native Desktop Version
```bash
# Clone the repository
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Run test suite
cargo test

# Build and run optimized release binary
cargo run --release
```

#### 2. Compile WebAssembly Version (via Trunk)
```bash
# Install wasm32 compilation target and Trunk builder
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Run local development server with hot-reload
trunk serve

# Build optimized release files into docs/app/
./build_wasm.sh        # On Linux/macOS
./build_wasm.ps1       # On Windows PowerShell
```

---

## File Format & Companion Architecture

OniAnvil avoids proprietary binary formats. Every project consists of two clean, version-controllable files:

```
my_character/
├── my_character.png            # Standard PNG sprite sheet atlas (openable in any engine or viewer)
└── my_character.onianvil.json   # Companion metadata sidecar
```

The `.onianvil.json` sidecar stores:
- Canvas grid configuration: frame dimensions, column count, frame count.
- Layer hierarchies: track names, opacity levels, visibility flags, locked states.
- Animation tags: name, start/end frame indices, playback direction (Forward, Reverse, Ping-Pong), frame durations.
- Palette definitions: active color swatches, named skin variations, active skin index.
- Reference sketch state: image path, scale, pan offset, rotation, opacity, layer mode.
- Pivot points: custom action points, weapon anchors, and collision centers.

---

## Contributing & Acknowledgements

Contributions, bug reports, and feature proposals are warmly welcome!
1. Fork the repository on GitHub.
2. Create a feature branch: `git checkout -b feature/my-new-feature`.
3. Commit your changes: `git commit -am 'Add new pixel tool'`.
4. Push to the branch: `git push origin feature/my-new-feature`.
5. Open a Pull Request.

### Acknowledgements
- Starter demo sprite **"Cat 2D Pixel Art"** created by **xzany** ([itch.io project page](https://xzany.itch.io/cat-2d-pixel-art)).
- Built with the fantastic **[egui](https://github.com/emilk/egui)** GUI library and **[wgpu](https://wgpu.rs/)** graphics ecosystem.
- UI iconography powered by **[Font Awesome Free](https://fontawesome.com)** by @fontawesome (Icons: CC BY 4.0, Fonts: SIL OFL 1.1, Code: MIT License).
- Curated retro palettes include **DB8**, **DB16**, and **DB32** created by **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)), and the classic **Windows 95 (256)** palette.

---

## License & Disclaimer

This project is licensed under the **[MIT License](LICENSE)**. You are free to use, modify, distribute, and integrate OniAnvil into commercial and personal game development pipelines.

### Disclaimer of Warranty & Limitation of Liability
> [!IMPORTANT]
> **OniAnvil** is distributed **free of charge** on an **"AS IS"** and **"AS AVAILABLE"** basis, without warranties or conditions of any kind, either express or implied.
> 
> Under no circumstances shall the author(s), copyright holders, or contributors be held liable for any direct, indirect, incidental, special, exemplary, or consequential damages (including, but not limited to, loss of data, file corruption, hardware failure, lost profits, or business interruption) arising in any way out of the use of or inability to use this software, even if advised of the possibility of such damage. You assume all responsibility and risk for using this program.
