<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Pixel Sprite &amp; Onion-Skin animationsstudie bygget omkring spilklare atlasser**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klassisk-ergonomi-35-temaer-37-sprog--gendannelse-efter-nedbrud)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#kom-i-gang)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=da)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Prøv OniAnvil i browseren (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=da)** *(⚠️ Eksperimentel udgave: kan indeholde WebGL/WASM-begrænsninger og fejl)* • **[🌐 Officiel dokumentationsside](https://rbm13s.github.io/OniAnvil/da.html)**

<br/>

**Languages / Языки / Мови / Sprachen / 语言:**<br/>
[English](../README.md) •
[Русский](README-ru.md) •
[Українська](README-uk.md) •
[Беларуская](README-be.md) •
[Қазақша](README-kk.md) •
[ქართული](README-ka.md) •
[Հայերեն](README-hy.md) •
[Azərbaycan](README-az.md) •
[Oʻzbekcha](README-uz.md) •
[Deutsch](README-de.md) •
[Français](README-fr.md) •
[Español](README-es.md) •
[Italiano](README-it.md) •
[Português](README-pt.md) •
[Polski](README-pl.md) •
[Čeština](README-cs.md) •
[Slovenčina](README-sk.md) •
[Slovenščina](README-sl.md) •
[Български](README-bg.md) •
[Српски](README-sr.md) •
[Hrvatski](README-hr.md) •
[Nederlands](README-nl.md) •
**Dansk** •
[Norsk](README-no.md) •
[Svenska](README-sv.md) •
[Suomi](README-fi.md) •
[Eesti](README-et.md) •
[Latviešu](README-lv.md) •
[Lietuvių](README-lt.md) •
[Magyar](README-hu.md) •
[Română](README-ro.md) •
[Türkçe](README-tr.md) •
[Ελληνικά](README-el.md) •
[简体中文](README-zh-cn.md) •
[繁體中文](README-zh-tw.md) •
[日本語](README-ja.md) •
[한국어](README-ko.md)

</div>

---

## Indholdsfortegnelse

- [Introduktion](#introduktion)
- [Kernefunktioner i overblik](#kernefunktioner-i-overblik)
- [Skærmbilleder & visuel rundvisning](#skærmbilleder--visuel-rundvisning)
- [Komplet værktøjsoversigt (18 værktøjer)](#komplet-værktøjsoversigt-18-værktøjer)
- [Funktionel dokumentation](#funktionel-dokumentation)
  - [1. Atlas-først arkitektur & lagring uden binding](#1-atlas-først-arkitektur--lagring-uden-binding)
  - [2. Laggrupper, 16 blandingstilstande, klippemasker & tidslinje](#2-laggrupper-16-blandingstilstande-klippemasker--tidslinje)
  - [3. Live forhåndsvisning i realtid & fuldskærmstilstand](#3-live-forhåndsvisning-i-realtid--fuldskærmstilstand)
  - [4. Onion Skinning & mellembilleder (Inbetweening)](#4-onion-skinning--mellembilleder-inbetweening)
  - [5. Referenceunderlag & konvertering af skitse til sprite](#5-referenceunderlag--konvertering-af-skitse-til-sprite)
  - [6. Procedurelle VFX- & animationsgeneratorer](#6-procedurelle-vfx---animationsgeneratorer)
  - [7. Præcisionsmarkering, RotSprite & Scale2x](#7-præcisionsmarkering-rotsprite--scale2x)
  - [8. Pixelfiltre, Live FX & eksperimentel Pen-menu](#8-pixelfiltre-live-fx--eksperimentel-pen-menu)
  - [9. Paletstyring, figurtemaer & farveovergange](#9-paletstyring-figurtemaer--farveovergange)
  - [10. Smart atlaspakning, .aseprite-udveksling & eksport til spilmotorer](#10-smart-atlaspakning-aseprite-udveksling--eksport-til-spilmotorer)
  - [11. Klassisk ergonomi, 35 temaer, 37 sprog & gendannelse efter nedbrud](#11-klassisk-ergonomi-35-temaer-37-sprog--gendannelse-efter-nedbrud)
  - [12. Tilemap & Tileset Studio](#12-tilemap--tileset-studio)
  - [13. Indbygget desktop MCP-server (40 AI-agentværktøjer & PNG-syn)](#13-indbygget-desktop-mcp-server-40-ai-agentværktøjer--png-syn)
- [Styring & tastaturgenveje](#styring--tastaturgenveje)
- [Kom i gang](#kom-i-gang)
  - [Selvstændige binære filer](#selvstændige-binære-filer)
  - [Byg fra kildekode](#byg-fra-kildekode)
- [Filformat & ledsagearkitektur](#filformat--ledsagearkitektur)
- [Bidrag & anerkendelser](#bidrag--anerkendelser)
- [Licens & ansvarsfraskrivelse](#licens--ansvarsfraskrivelse)

---

## Introduktion

**OniAnvil** (*af **Oni**on-Skinning + **Anvil** Sprite Forge*) er et hurtigt open source-studie til pixel art og sprite-animation skrevet i Rust. Det kører nativt med hardwareacceleration (`wgpu`) på Windows, Linux og macOS Universal samt uden installation direkte i moderne browsere via WebAssembly (`glow`).

De fleste sprite-editorer behandler animation som isolerede lag, man først skal flette, skære og pakke om, før de kan bruges i en spilmotor. **OniAnvil arbejder atlas-først:** sprite sheet-teksturen (`atlas_rgba`) er den primære kilde til sandheden. Billeder, laggrupper, blandingstilstande, animationsmærker, 9-slice margener og gameplay-handlingspunkter forbliver synkroniseret med atlasset hele tiden.

## Kernefunktioner i overblik

- **Klassisk, uforstyrret brugerflade**: Velkendt arbejdsområde (18 ikonværktøjer til venstre, lærred i midten, live forhåndsvisning & palet til højre, flersporet tidslinje forneden), <kbd>Tab</kbd> Fokustilstand, søgbar **Kommandopalette** og fuld genvejstilpasning med konfliktdetektion.
- **Hurtig, let & overalt**: Øjeblikkelig nativ Rust-opstart, inkrementel Pixel-Perfect gengivelse, **Windows / Linux (`.tar.gz` & `.deb`) / macOS Universal / Browser (WASM)**, **37 native sprog** og **35 WCAG AA-kontrollerede temaer**.
- **Onion Skinning & mellembilleder**: Flere billeders gennemskinnelighed (farvetoning for forrige/næste billede, uigennemsigtighedsfald, løkkeombrydning) kombineret med **4 billedinterpoleringstilstande** (*Pixel Flow*, *Coherent Motion*, *Dither Morph*, *Cross Dissolve*).
- **Referencelag & fleksibel skitserasterisering**: Kalker over PNG/JPEG/WebP-referencer (`1:1 pixels`, skalering, rotation, uigennemsigtighed) eller konverter koncept-/AI-kunst direkte til skarpe pixel-sprites med **7 samplingstilstande**, **10 dithering-algoritmer** og Chroma Key-baggrundsfjernelse.
- **Procedurelle VFX-, 2.5D-lyssætnings- & fysikgeneratorer**: Sømløst gentagende **Ild / VFX-generator** (med Action Point-sporing), **Stoffysik FX (Cloth Physics FX)**, **2.5D Lys- & Teksturmotor** (malbare dybde-/glød-/hældningskort & op til 4 farvede lys fastgjort til paletten), **Sprite-kolliderende fysikpartikler**, **Stiliseret pixeltekst**, **Hugbue (Slash Arc)**, *Slagglimt*, *Efterbillede*, *Auto-hvile*, *Farvecyklus*, *Jordskygge* og live-forhåndsvisning af **Forskyd lærred med ombrydning**.
- **Tilemap & Tileset Studio**: Konverter pixellag til tilemaps og tilbage, skift mellem `Fliser` / `Pixels`-tilstande (redigering af flisepixels opdaterer alle forekomster med det samme), vend/roter flisepensler (`H`/`V`/`90°`), deduplikér fliser (`Flet dubletter` med symmetrimatching, `Fjern ubrugte`) og eksporter tileset-ark eller JSON.
- **Pro lagstak, `.aseprite`-udveksling & WebM-eksport**: Indlejrede **laggrupper**, **16 blandingstilstande**, **klippemasker**, **celle-uigennemsigtighed pr. billede**, binær `.aseprite` / `.ase` **import & eksport**, ren Rust **WebM-videoeksport**, smart atlas-deduplikering, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` og Batch `.zip`-eksport.
- **Indbygget desktop MCP-server (40 AI-værktøjer)**: Lokal `127.0.0.1:7842/mcp` Model Context Protocol-server med **40 værktøjer**, **PNG-syn**, baggrundsbro, valgfri Bearer-tokengodkendelse og fuld Fortryd/Gentag, så AI-agenter (Claude, Cursor, Antigravity) sikkert kan inspicere, tegne, animere og eksportere sprites.
- **Indbygget sikkerhed**: Ikke-blokerende **automatisk baggrundslagring hvert 45. sekund** med gendannelse efter nedbrud, atomiske `.png` + `.onianvil.json`-filer, flere faner og **Visuel historik** Fortryd/Gentag.

---

## Skærmbilleder & visuel rundvisning

> 🎬 **Se videodemonstrationer online:** Interaktive HTML5-afspillere til alle 8 arbejdsgangs-, værktøjs- & generatordemoer findes på **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (eller direkte i [`docs/video/`](video)):
> [Arbejdsgang & Onion Skin](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Konverter skitse til sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Mellembilleder](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Ild VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Hugbue](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Procedurelle animationer](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 Fliser & Symmetri](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézier-kurve](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Hovedlærred & Studie-arbejdsområde
*Højtydende pixel-arbejdsområde med hardwareaccelereret visning, flersporet tidslinje, live forhåndsvisning i realtid, paletfarver og præcisionsværktøjslinjer.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil Hovedarbejdsområde Mørkt" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil Hovedarbejdsområde Lyst" width="950" />
</p>

<br/><br/>

### 2. Flersporet Animationstidslinje
*Ikke-lineær flersporet tidslinje med stablede lagrækker (`V1, V2...`), forbundne billedceller (`🔗`), varighedsmultiplikatorer og navngivne farvekodede animationsmærker.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil Flersporet Tidslinje" width="950" />
</p>

<br/><br/>

### 3. Præcisionsværktøjer & handlingsværktøjslinje
*Komplet sæt med 18 tegneværktøjer i 1- eller 2-kolonne dockvisning (`34×28` ikonknapper med værktøjstip), parret med en overskuelig kontekstværktøjslinje til penselstørrelse, Pixel-Perfect, lås alfa, symmetri (Vandret, Lodret, Kvadro, Diagonal, 8×) og visningsskift.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil Handlingsværktøjslinje" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil Værktøjer 2-Kolonne" />
</p>

<br/><br/>

### 4. Live Animation & Fuldskærmsvisning
*Dedikeret live afspilningspanel med mærkefiltrering, Baglæns/Ping-pong-tilstande, variabel FPS, zoom/rul-kontroller og en beskåret Fuldskærms sprite-forhåndsvisning (`Tilpas` / zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil Live Forhåndsvisning" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil Live Forhåndsvisning Zoom" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Fuldskærms Sprite-forhåndsvisning" />
</p>

<br/><br/>

### 5. Paletstyring, Temaer & Farveovergange
*Omfattende farvemotor med Forgrunds-/Baggrundsfarvefelter, automatisk topunkts farveovergangsgenerator og navngivne paletvarianter.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil Palet og Varianter" />
</p>

<br/><br/>

### 6. Kalkering af referenceskitse & Avanceret "Konverter skitse til sprite"
*Indlæs konceptskitser eller fotos som underlag/overlay med transformeringskontroller, smart farveprøvetagning med paletfastgørelse og flerbilleds onion skinning.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil Skitse og Onion Skin" />
</p>

<br/>

#### Konverter skitse til sprite (Koncept- & AI-kunst-rasterisering)
*Konverter referenceskitser og AI-kunst direkte til skarpe pixel-sprites med 7 præcise samplingsalgoritmer (Dominant, Median, Kontrastprioritet, Maks. Kroma, Gaussisk, Områdegennemsnit, Centerpunkt), 10 dithering-tilstande (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Blue Noise, Scanlines) med omridskantbeskyttelse og Chroma Key-baggrundsfjernelse (understøtter både pixeleret sprite og original skitse).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Konverter skitse til sprite Dialog" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Konverter skitse Live Forhåndsvisning" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Samplingstilstande" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 Dithering-tilstande" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Baggrundsfjernelse & Farvejustering" />
</p>

<br/><br/>

### 7. Drejepunkter & Handlingspunkter til kollision
*Definer sprite-origo og brugerdefinerede navngivne gameplay-punkter (våbenankre, projektil-emittere, hoved, fodtrin) med interaktive lærreds-gizmos.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil Drejepunkt og Handlingspunkter" />
</p>

<br/><br/>

### 8. Sprite Sheet-opdeler, 9-Grid Skalerer & Interaktiv 9-Slice forhåndsvisning
*Automatisk sprite-grænseregistrering, opsætning af skalerbare 9-slice UI-margener og Interaktiv 9-Slice forhåndsvisning med ét-kliks JSON-kopiering.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil Sheet-opdeler" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Slice Editor" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktiv 9-Slice Forhåndsvisning" />
</p>

<br/><br/>

### 9. Realtids billedeffekter & Pixelfiltre (med Live forhåndsvisning)
*Alle effektdialoger har live forhåndsvisning på lærredet, interaktive pipetter, Pixelfiltre (Kurver/Posteriser/Afmætning/Støjfjerning) og ikke-destruktiv annullering.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Pixelfiltre" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Omridsgenerator" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Erstat farve" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Tone Mætning Kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matrixfilter" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Tilknyt til palet" />
</p>

<br/><br/>

### 10. Procedurelle VFX- & Animationsgeneratorer
*Generer sømløst gentagende ild/røg/plasma med Action Point-sporing, Slagglimt / Efterbillede / Auto-hvile / Farvecyklus / Jordskygge, Hugbuer og live-forhåndsvisning Forskyd lærred med ombrydning.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Ild / VFX-generator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Procedurelle animationsgeneratorer" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Hugbue-generator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Forskyd lærred med ombrydning" />
</p>

<br/><br/>

### 11. Lærredsgitter & Baggrundstilstande
*Skift ubesværet mellem pixelgitre, flisegitre, mørkt skaktern, lyst skaktern og brugerdefinerede ensfarvede baggrunde.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Gitter og mørkt skaktern" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Lyst skaktern" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Brugerdefineret ensfarvet baggrund" />
</p>

<br/><br/>

### 12. Guide til nyt projekt
*Indstil lærredsdimensioner, billeder og kolonnelayout, og vælg blandt over 20 autentiske retropaletter ved projektopstart.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Guide til nyt projekt" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Nyt projekt paletter" />
</p>

<br/><br/>

### 13. 35 Autentiske Retro- & Moderne Temaer
*Inkluderer DaisyUI-inspirerede farveprikker, kompakt rullemenu, Studio Dark, Studio Light, CRT Amber/Grøn/Cyan fosfor, retrokonsoller (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) og designertemaer.*
<p align="center">
  <img src="screenshots/themes.png" alt="Temamenu" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT Amber Tema" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX Tema" />
</p>

<br/><br/>

### 14. Menusystem, Kommandopalette & Tilpasning af genveje
*Kompakte topmenuer med justerede ikoner (`Filer`, `Redigér`, `Markering`, `Filtre`, `Pen`, `Generér`, `Vis`, `Sprog`, `Hjælp`), søgbar Kommandopalette, fuld genvejstilpasning med konfliktbeskyttelse og en grupperet genvejsoversigt på én skærm.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Filer-menu" />
  <img src="screenshots/edit_menu.png" alt="Redigér-menu" />
  <img src="screenshots/select_menu.png" alt="Markering-menu" />
  <img src="screenshots/filters_menu.png" alt="Filtre-menu" />
  <img src="screenshots/pen_menu.png" alt="Pen-menu (Eksperimentel)" />
  <img src="screenshots/generate_menu.png" alt="Generér-menu" />
  <img src="screenshots/view_menu.png" alt="Vis-menu" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Kommandopalette" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Konfigurer genveje" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Tastaturgenveje Hjælpevindue" />
</p>

<br/><br/>

### 15. 9-Punkts Lærredstørrelse (Ankerfastgørelse)
*Interaktivt 9-punkts retningsanker (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) til at udvide eller beskære lærredet med pixelindhold fastgjort til enhver kvadrant eller midten.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9-Punkts Lærredstørrelse Dialog" />
</p>

<br/><br/>

### 16. Mellembilleder & Bevægelsessyntese
*Syntetiser mellembilleder med 4 specialiserede bevægelsesalgoritmer (Pixel Flow vektorforskydning, Coherent Motion klyngesporing, Dither Morphing, Cross Dissolve) med live afspilningsforhåndsvisning.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Mellembilleder Generator Dialog" />
</p>

</div>

---

## Komplet værktøjsoversigt (18 værktøjer)

OniAnvil indeholder 18 præcisionsværktøjer til tegning, pensler, former, markering og metadata. Ikoner leveres af open source-pakken **Font Awesome Free** *(Ikoner: CC BY 4.0, Skrifttyper: SIL OFL 1.1)*.

| Værktøj | Ikon | Genvej | Størrelse | Pixel-Perfect | Beskrivelse |
|:---|:---:|:---:|:---:|:---:|:---|
| **Blyant** | ✏️ | <kbd>B</kbd> | 1..32 px | Ja | Primært tegneværktøj med inkrementel **Pixel-Perfect** hjørneoprydning, brugerdefinerede stempler fra markering (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) og stempelrotation. |
| **Viskelæder** | 🧹 | <kbd>E</kbd> | 1..32 px | Ja | Sletter pixels tilbage til gennemsigtighed (`[0, 0, 0, 0]`), understøtter Pixel-Perfect ved 1px og farveudskiftning med højreklik. |
| **Pipette** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Nej | Venstreklik vælger Forgrundsfarve; Højreklik vælger Baggrundsfarve fra lærred, lag eller referenceskitse. |
| **Malingbøtte** | 🪣 | <kbd>G</kbd> | N/A | Nej | BFS-udfyldning med justerbar farvetolerance (`0..=255`) og markeringsgrænser. |
| **Farveovergang** | 🌈 | <kbd>G</kbd> *(skift)* | N/A | Nej | Lineære, radiale og vinklede farveovergange mellem Forgrunds- og Baggrundsfarve med forudindstillinger og Bayer-dithering. |
| **Linje** | 📏 | <kbd>L</kbd> | 1..16 px | Nej | Bresenham-linjeværktøj med live trækforhåndsvisning og <kbd>Shift</kbd> 45°/90° vinkellås. |
| **Kurve** | 〰️ | <kbd>C</kbd> | 1..16 px | Ja | 3-kliks kvadratisk Bézier-kurve (Pixel-Perfect understøttet ved 1px). |
| **Rektangel** | ⬜ | <kbd>U</kbd> | 1..16 px | Nej | Omrids eller udfyldte rektangler. Hold <kbd>Shift</kbd> nede for 1:1 kvadrat. |
| **Ellipse** | ⭕ | <kbd>O</kbd> | 1..16 px | Nej | Midpoint-ellipser og cirkler. Hold <kbd>Shift</kbd> nede for en perfekt cirkel. |
| **Dithering-pensel** | 🏁 | <kbd>D</kbd> | 1..32 px | Nej | Maler skiftende skakternede dithering-mønstre mellem Forgrunds- og Baggrundsfarve. |
| **Skyggeværktøj** | 🌓 | <kbd>S</kbd> | 1..32 px | Nej | Inkrementel Dodge (lysere) og Burn (mørkere) skyggelægning langs aktive paletovergange. |
| **Spray** | 💨 | <kbd>Y</kbd> | 1..32 px | Nej | Tilfældig pixelspray med justerbar tæthed/radius og understøttelse af fliseombrydning. |
| **Udtværing** | 👆 | <kbd>K</kbd> | 1..32 px | Nej | Præmultipliceret alfa-sikker pixeludtværing uden mørke kantglorier. |
| **Spredning** | ✨ | <kbd>J</kbd> | 1..32 px | Nej | Spreder penselstrøg eller gemte brugerdefinerede stempler med variation og rotation. |
| **Rektangulær markering** | ⬚ | <kbd>M</kbd> | N/A | Nej | Rektangulær markering med animerede myrer, Tilføj/Fjern/Snit-modifikatorer og træk-flytning. |
| **Lassomarkering** | ➰ | <kbd>Q</kbd> | N/A | Nej | Frihåndspolygon-lasso med billedafgrænset non-zero winding scanline-udfyldning over selvkrydsende løkker. |
| **Tryllestav** | 🪄 | <kbd>W</kbd> | N/A | Nej | Sammenhængende eller global markering af matchende farver med justerbar RGB-tolerance. |
| **Dreje- & handlingspunkt** | 🎯 | <kbd>P</kbd> | N/A | Nej | Interaktiv placering af Sprite-origo (`0..=fw`, `0..=fh`) og navngivne gameplay-handlingspunkter (`weapon`, `head`, `emitter`, osv.). |

---

## Funktionel dokumentation

### 1. Atlas-først arkitektur & lagring uden binding

I OniAnvil repræsenterer hovedteksturatlasset (`atlas_rgba`) den faktiske sprite sheet-tekstur, som din spilmotor indlæser:
- **Billedtilstand (`1`)**: Fokuserer på ét aktivt animationsbillede, mens dets celle i atlasset opdateres øjeblikkeligt.
- **Atlastilstand (`2`)**: Viser hele sprite sheet-gitteret til makrojusteringer og batch-redigering.
- **Dobbelt ledsagelagring**: Projekter gemmes som et standard tabsfrit `.png` sprite sheet plus en letvægts `.onianvil.json` sidecar, der gemmer laggrupper, blandingstilstande, mærker, varighedsmultiplikatorer, drejepunkter, 9-slice margener og palettemaer.
- **9-Punkts Lærredstørrelse, Omgitter & Automatisk beskæring**: Udvid eller beskær lærredsdimensioner fastgjort til enhver af 9 kvadranter (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), omarranger gitterkolonner, eller beskær tomme kanter automatisk fra `Redigér`.

### 2. Laggrupper, 16 blandingstilstande, klippemasker & tidslinje

Den nederste tidslinje kombinerer NLE-billedspor med professionelle kompositionskontroller:
- **Laggrupper & hierarki**: Organiser lag i sammenklappelige mapper med indryk/udryk-knapper.
- **16 blandingstilstande, klippemasker & celle-uigennemsigtighed**: Bland med Normal, Multiplicer, Skærm, Overlæg, Mørkere, Lysere, Farveundvigelse/brænding, Hårdt/Blødt lys, Forskel, Udelukkelse, Tone, Mætning, Farve og Luminans; klip lag til laget nedenunder; og juster celle-uigennemsigtighed pr. billede uden at duplikere spor.
- **Spor- & billedkontroller**: Synlighed, redigeringslås, flet nedad, varighedsmultiplikatorer (`2×`, `3×`), forbundne billedceller (`🔗`), farvekodede animationsmærker (`idle`, `walk`, `attack`) og Fremad / Baglæns / Ping-pong afspilning (`1..=120` FPS).

### 3. Live forhåndsvisning i realtid & fuldskærmstilstand

- **Live forhåndsvisningspanel**: Afspiller animationer uafhængigt af lærredets zoom/panorering med mærkefiltrering, variabel hastighed, zoom/rul-kontroller og synkroniserede baggrunde (Mørkt/Lyst skaktern, Brugerdefineret ensfarvet eller Magenta `#FF00FF`).
- **Fuldskærms sprite-forhåndsvisning**: Dedikeret uforstyrret vindue til at kontrollere silhuet og animationstiming i fuld skærm med `Tilpas` / zoom-skalering.

### 4. Onion Skinning & mellembilleder (Inbetweening)

- **Avanceret Onion Skinning**: Uafhængig toning af forrige/næste billede, konfigurerbare fald-kurver for uigennemsigtighed, løkkeombrydning mellem billede 1 og sidste billede samt <kbd>Space</kbd> hurtigkig.
- **Mellembilleder (Eksperimentel)**: Syntetiser mellembilleder mellem to nøgleposeringer med **4 bevægelsesalgoritmer**:
  - **Pixel Flow** (vektorforskydningsbaner),
  - **Coherent Motion** (stiv klyngesporing, der bevarer silhuetter),
  - **Dither Morph** (ordnet Bayer-overgang),
  - **Cross Dissolve** (jævn alfa-blanding),
  med Tovejs / Fremad / Baglæns retninger, aktivt lag eller alle lag og interaktiv afspilningsforhåndsvisning.

### 5. Referenceunderlag & konvertering af skitse til sprite

- **Referencelag**: Indlæs PNG-, JPEG- eller WebP-referencer som underlag eller overlay med zoom, forskydning, rotation, uigennemsigtighed, `1:1 pixels`-knap og paletfastgjort pipetteprøvetagning.
- **Konverter skitse til sprite**: Konverter konceptkunst eller AI-billeder til skarpe pixel-sprites med **7 samplingstilstande** (*Dominant*, *Median*, *Kontrastprioritet*, *Maks. Kroma*, *Gaussisk*, *Områdegennemsnit*, *Centerpunkt*), **10 dithering-algoritmer** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Blue Noise*, *Scanlines*) med omridskantbeskyttelse, Chroma Key-baggrundsfjernelse (fyld eller global på original eller pixeleret kilde) samt Kontrast/Mætning-finjustering.

### 6. Procedurelle VFX- & animationsgeneratorer

- **Ild / VFX-generator**: Sømløst gentagende ild, røg og plasma med forudindstillinger, dithering, vind-/turbulensskydere, `Action Point` emitter-sporing og ét-kliks bagning til et nyt lag.
- **Stoffysik FX (Cloth Physics FX)**: Animer kapper, flag, bannere, hår og nederdele med 5 forudindstillinger, interaktiv nåleplacering direkte på forhåndsvisningen, vind-/bølge-/vindstødsfysik, dynamisk foldeskygge, paletfastgørelse og sømløs løkkebagning i `4/6/8/12/16` billeder.
- **2.5D Lys- & Teksturmotor**: Automatisk affasede og malbare dybde-/relief-/hældningskort (`Raised`, `Flat`, `Deep`, `Glow`, `Tilt`), op til **4 trækbare farvede lys** strengt kvantiseret til den aktive palet, 5 procedurelle mikro-reliefteksturer (`Sten`, `Metal`, `Træ`, `Mursten`, `Skæl`) og sømløs bagning af animerede lysløkker `Static / Orbit / Sweep / Pulse`.
- **Sprite-kolliderende fysikpartikelgenerator**: 6 forudindstillinger (`Gnister`, `Regn`, `Sne`, `Støv`, `Slim`, `Gløder`), 4 emittere (`Punkt`, `Linje`, `Cirkel`, `Spritekant`), deltrins-pixelkollision & overfladenormal-opspring mod uigennemsigtige spritesilhuetter og gulv, 3-farvede livsforløb, paletfastgørelse og sømløs løkkebagning.
- **Stiliseret pixeltekst**: 3 indbyggede rene Rust pixel-perfect bitmap-skrifttyper (`Classic 5×7` med fuldt latinsk & kyrillisk, `Compact 3×5`, `Bold 7×7`), 5 stilforudindstillinger (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), farveovergange med Bayer 2×2-dithering, omrids, slagskygger og valgfri bølgeanimation.
- **Procedurelle animationsgeneratorer**: Opret *Slagglimt*, *Efterbillede*, *Auto-hvile*, *Farvecyklus* og *Jordskygge* direkte i atlasset.
- **Hugbue-generator**: Syntetiser dynamiske nærkampsvåbenbuer med justerbart sving, tykkelse og udtoning.
- **Forskyd lærred med ombrydning**: Forskyd lærredspixels vandret/lodret med ombrydning og live forhåndsvisning for at skabe sømløse fliser.

### 7. Præcisionsmarkering, RotSprite & Scale2x

- **Markeringssuite**: Rektangulær markering, scanline non-zero winding polygonlasso, Tryllestav, Udvid / Formindsk / Ramme (Cirkel, Kvadrat, Rombe), Inverter, Slet og udklipsholder Kopier/Klip/Indsæt på tværs af billeder.
- **Pixelsikre transformationer**: Vilkårlig rotationsvinkel via **RotSprite** eller Nærmeste nabo (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) samt **Scale2x**-opskalering uden sløring.
- **Lærredsergonomi**: Lås alfa, midlertidig vandret visningsvending (<kbd>Alt</kbd>+<kbd>F</kbd>), linealer & hjælpelinjer (<kbd>Ctrl</kbd>+<kbd>R</kbd>) og **8-vejs / diagonal symmetri** samt `3×3`, Vandret og Lodret fliseombrydning.

### 8. Pixelfiltre, Live FX & eksperimentel Pen-menu

- **Pixelfiltre**: Kurver (RGB + R/G/B-kanaler), Posteriser, Afmætning (Luminans Rec.709) og Støjfjerning med live forhåndsvisning på lærredet.
- **Live FX**: Erstat farve (<kbd>Shift</kbd>+<kbd>R</kbd>) med lærreds-/paletpipetter, HSV farvejustering (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Automatisk omridsgenerator (Udvendigt/Indvendigt, Cirkel/Kvadrat/Rombe-hjørner), 3×3 konvolutionsfiltre (Sløring, Skarphed, Kantdetektion, Relief) og 1-kliks oprydning af vildfarne pixels.
- **Pen-menu (Eksperimentel)**: Tydeligt adskilt topmenu til tegnetablet-trykdynamik (Størrelse / Gennemsigtighed), penselstabilisator og penselforudindstillinger.

### 9. Paletstyring, figurtemaer & farveovergange

- **25+ indbyggede paletter**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 og flere.
- **Import & Eksport**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) og `.png`-farveprøver.
- **Figurtemaer (Paletvarianter) & Overgange**: Definer navngivne temaer (Standard, Guld, Skygge osv.) med øjeblikkelig atlasdækkende tilknytning, Tilknyt til palet med dithering og automatisk 2-punkts farveovergangsgenerering.

### 10. Smart atlaspakning, .aseprite-udveksling & eksport til spilmotorer

- **Smart Atlas-pakker**: Beskær tomme margener, Power-of-Two (POT) dimensioner, kantekstrudering (eliminerer texture bleeding), **spring tomme frames over** og **gem identiske frames én gang**, mens mærker og slices opdateres nøjagtigt.
- **Binær `.aseprite` / `.ase` import & eksport**: Fuld udveksling af lag, grupper, forbundne celler, blandingstilstande, billedvarighed, mærker og 9-slice opdelinger (8-bit indekseret og RGBA).
- **Motor- & ressourceeksport**: Ren Rust **WebM-videoeksport** (`.webm` VP8-koder med kvalitets-/skalerings-/FPS-forudindstillinger), Godot 4 `SpriteFrames` (`.tres`), standard Sprite Sheet JSON, animeret `GIF` (med baggrundsrydning), animeret `APNG`, Windows `.ico` / `.cur` (med drejepunkt-hotspots), PNG-sekvens `.zip` og **Batch-eksport (.zip)** pr. animationsmærke, lag eller 9-slice dele.
- **Sheet-opdeler & Interaktiv 9-Slice**: Registrer automatisk billedgrænser fra rå sheets og test skalerbare 9-slice UI-bokse med 1-kliks JSON-kopiering.

### 11. Klassisk ergonomi, 35 temaer, 37 sprog & gendannelse efter nedbrud

- **Kommandopalette & brugerdefinerede genveje**: Søg efter enhver handling via Kommandopaletten, tilpas genveje med konfliktbeskyttelse og se alle bindinger i det grupperede genvejsvindue (<kbd>F1</kbd>).
- **Fokustilstand & flere faner**: Skjul alle sidepaneler med <kbd>Tab</kbd>, arbejd på tværs af flere åbne projekter i faner og åbn seneste filer fra startskærmen eller `Filer → Åbn seneste`.
- **35 temaer & 37 sprog**: Studio Dark/Light, Systemtema (synkroniserer automatisk lys tidslinje), CRT-terminaler og retrokonsol-/PC-temaer — alle WCAG AA-kontrastkontrollerede — plus fulde native UI-oversættelser på **37 sprog**.
- **Automatisk lagring & visuel historik**: Ikke-blokerende baggrundslagring hvert 45. sekund med gendannelse efter nedbrud, atomiske ledsagefiler og Visuel historik til Fortryd/Gentag.

### 12. Tilemap & Tileset Studio

- **Tovejs lagkonvertering**: Konverter ethvert pixellag til et `8×8`, `16×16`, `24×24` eller `32×32` tilemap og bag tilbage til pixels (aktivt eller nyt lag) med fuld Fortryd-understøttelse.
- **Live-synkroniserede `Fliser`- & `Pixels`-tilstande**: Placer, slet og vælg fliser med `Vend H`, `Vend V` og `Roter 90°`-transformationer i `Flisetilstand`, eller mal individuelle flisepixels i `Pixeltilstand` for øjeblikkeligt at opdatere hver forekomst på hele kortet.
- **Tileset-optimering & eksport**: Deduplikér fliser via **Flet dubletter** (valgfrit med spejlede/roterede symmetrier), fjern ubrugte fliser via **Fjern ubrugte**, kopier kompakt **Tilemap JSON** eller bag det optimerede **Tileset-ark** til et nyt lag.

### 13. Indbygget desktop MCP-server (40 AI-agentværktøjer & PNG-syn)

OniAnvil leveres med en indbygget lokal **Model Context Protocol (MCP)**-server (`Hjælp → MCP-server (AI-agenter)...`) i desktopversioner, så AI-kodnings- og kunstagenter (Claude, Cursor, Antigravity og enhver MCP-klient) sikkert kan inspicere, tegne, animere, filtrere og eksportere åbne spriteprojekter.

- **Lokal & sikker**: Binder udelukkende til `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), deaktiveret som standard, understøtter valgfri **Bearer-token**-godkendelse, viser en live **Seneste agentaktivitet**-revisionslog, har en 1-kliks **Kopier MCP-konfiguration JSON**-knap, kører en baggrundsbro så agenter fungerer selv når vinduet ikke er i fokus, og omslutter hvert ændrende værktøj med fuld **Undo/Redo**.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategori | Antal | Implementerede MCP-værktøjer |
|:---|:---:|:---|
| **Projekt, navigation & historik** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Syn & pixelinspektion** | 3 | `render_frame_png` *(base64 PNG-billede)*, `render_spritesheet_png` *(base64 PNG-atlas)*, `get_frame_pixels` |
| **Tegneprimitiver & pixelgitter** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII-paletgrafik)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Billedhandlinger & transformationer** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Lag & blanding** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(synlighed, uigennemsigtighed, blandingstilstand, lås)*, `move_layer`, `merge_layer_down` |
| **Paletter** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtre, procedurelle FX & mellembilleder** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Drejepunkt, sockets & eksport** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Styring & tastaturgenveje

> [!NOTE]
> På macOS skal du bruge **<kbd>Command (⌘)</kbd>** overalt, hvor **<kbd>Ctrl</kbd>** er angivet nedenfor.

| Genvej | Værktøj / Handling | Beskrivelse |
|:---|:---|:---|
| <kbd>B</kbd> | **Blyant** | 1px præcisionstegning med valgfri Pixel-Perfect tilstand |
| <kbd>E</kbd> | **Viskelæder** | Slet pixels tilbage til gennemsigtighed |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipette** | Hent farve fra lærred eller referenceskitse |
| <kbd>G</kbd> | **Malingbøtte / Farveovergang** | Skift mellem Malingbøtte og Dither-overgang |
| <kbd>L</kbd> | **Linje** | Tegn lige linjer med live forhåndsvisning og Shift-lås |
| <kbd>C</kbd> | **Kurve** | 3-kliks kvadratisk Bézier-kurve |
| <kbd>U</kbd> | **Rektangel** | Geometrisk rektangel og kvadrat med omrids eller fyld |
| <kbd>O</kbd> | **Ellipse** | Geometrisk ellipse og cirkel med omrids eller fyld |
| <kbd>D</kbd> | **Dithering-pensel** | Mal skakternede dithering-matrixmønstre |
| <kbd>S</kbd> | **Skyggeværktøj** | Inkrementel Dodge / Burn skyggelægning langs paletovergang |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Spray / Udtværing / Spredning** | Pixelspray, præmultipliceret udtværing og stempelspredning |
| <kbd>M</kbd> | **Rektangulær markering** | Rektangulær områdemarkering med animerede myrer |
| <kbd>Q</kbd> | **Lassomarkering** | Frihåndspolygon-markering |
| <kbd>W</kbd> | **Tryllestav** | Marker sammenhængende farveområder |
| <kbd>P</kbd> | **Drejepunkter** | Placer sprite-origo og handlingspunkter |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Fokustilstand / Vend visning** | Skjul sidepaneler (<kbd>Tab</kbd>) eller spejl lærredsvisning (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Byt farver** | Byt forgrunds- og baggrundsfarve |
| <kbd>[</kbd> / <kbd>]</kbd> | **Penselstørrelse** | Formindsk / Forøg penselstørrelse (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopiér** | Kopiér markerede pixels til udklipsholderen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Klip** | Klip markerede pixels til udklipsholderen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Indsæt** | Indsæt pixels fra udklipsholderen i aktivt billede |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Slet** | Ryd pixels inden for aktiv markering |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Vælg alt** | Marker alle pixels i det aktive billede |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Fravælg** | Ryd aktiv markeringsmaske |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Inverter markering** | Inverter aktiv markeringsmaske |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Dupliker billede** | Dupliker aktivt billede i tidslinjen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Lærredstørrelse** | Åbn 9-punkts lærredstørrelsesdialog |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Afspil / Pause** | Slå animationsafspilning i tidslinjen til/fra |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Erstat farve** | Åbn dialogen Erstat farve med live forhåndsvisning |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Farvejustering** | Åbn HSV Tone / Mætning / Kontrast dialog |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Fri rotation** | Åbn vilkårlig vinkelrotation (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Fortryd** | Fortryd sidste penselstrøg eller handling |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Gentag** | Gentag tidligere fortrudt handling |
| <kbd>Space</kbd> + Træk / Midterklik | **Panorer lærred** | Jævn uendelig panorering hen over lærredet |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Hjul / <kbd>+</kbd> / <kbd>-</kbd> | **Zoom** | Pixelskarp zoom centreret omkring musemarkøren |
| <kbd>1</kbd> / <kbd>2</kbd> | **Visningstilstand** | Skift mellem Billedvisning (<kbd>1</kbd>) og Atlasvisning (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Tilpas lærred** | Tilpas aktivt billede automatisk til arbejdsområdets midte |
| <kbd>F1</kbd> | **Hjælp** | Åbn vinduet med tastaturgenveje |

---

## Kom i gang

### Selvstændige binære filer

Hent prækompilerede, selvstændige binære filer fra **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** eller installer via **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Hent `OniAnvil-1.5.0-windows-x86_64.zip`, pak ud og dobbeltklik på `OniAnvil.exe`.
- **Linux**: Hent `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portabel) eller installer `onianvil_1.5.0_amd64.deb` Debian/Ubuntu-pakken:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Hent `OniAnvil-1.5.0-macos-universal.zip`, pak ud og træk `OniAnvil.app` til mappen Programmer. Universal-binærfilen kører nativt på både Apple Silicon (M1/M2/M3/M4) og Intel Macs.
- **Web**: Kør direkte i din browser uden at installere noget: **[Start WebAssembly-app](https://rbm13s.github.io/OniAnvil/app/?lang=da)**.
  > [!WARNING]
  > WebAssembly-versionen (browser) har status som **Eksperimentel**. På grund af browserens sandkassebegrænsninger, WebGL/WebGPU-forskelle og udklipsholderbegrænsninger kan der forekomme mindre grafikfejl eller lavere ydeevne sammenlignet med den native desktopversion. Til produktionsarbejde anbefales de native desktopversioner kraftigt.

---

### Byg fra kildekode

#### Forudsætninger
- **Rust Toolchain**: Installer Rust (1.88+ anbefales) via [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux Byggeafhængigheder** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Kompiler & kør nativ desktopversion
```bash
# Klon arkivet
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Kør testsuiten
cargo test

# Byg og kør optimeret release-binærfil
cargo run --release
```

#### 2. Kompiler WebAssembly-version (via Trunk)
```bash
# Installer wasm32-mål og Trunk-bygger
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Start lokal udviklingsserver med hot-reload
trunk serve

# Byg optimerede release-filer til docs/app/
./build_wasm.sh        # På Linux/macOS
./build_wasm.ps1       # På Windows PowerShell
```

---

## Filformat & ledsagearkitektur

OniAnvil undgår lukkede binære formater. Hvert projekt består af to rene, versionsstyringsvenlige filer:

```
my_character/
├── my_character.png            # Standard PNG sprite sheet-atlas (kan åbnes i enhver motor eller fremviser)
└── my_character.onianvil.json   # Ledsagende metadatafil
```

Filen `.onianvil.json` gemmer:
- Lærredsgitters konfiguration: billeddimensioner, antal kolonner, antal billeder.
- Laghierarki: spornavne, laggrupper, blandingstilstande, klippemasker, uigennemsigtighed, synlighed, låsning.
- Animationsmærker: navn, start-/slutbilledindeks, afspilningsretning (Fremad, Baglæns, Ping-pong), billedvarighed.
- Paletdefinitioner: aktive farvefelter, navngivne temavariationer, aktivt temaindeks.
- Referenceskitse-tilstand: billedsti, skalering, forskydning, rotation, uigennemsigtighed, lagtilstand.
- Drejepunkter: brugerdefinerede handlingspunkter, våbenankre og kollisionscentre.

---

## Bidrag & anerkendelser

Bidrag, fejlrapporter og funktionsforslag er meget velkomne!
1. Fork arkivet på GitHub.
2. Opret en funktionsgren: `git checkout -b feature/my-new-feature`.
3. Commit dine ændringer: `git commit -am 'Add new pixel tool'`.
4. Push til grenen: `git push origin feature/my-new-feature`.
5. Åbn en Pull Request.

### Anerkendelser
- Starter-demo sprite **"Cat 2D Pixel Art"** skabt af **xzany** ([itch.io projektside](https://xzany.itch.io/cat-2d-pixel-art)).
- Bygget med det fantastiske GUI-bibliotek **[egui](https://github.com/emilk/egui)** og **[wgpu](https://wgpu.rs/)** grafikøkosystemet.
- Brugerfladeikoner leveret af **[Font Awesome Free](https://fontawesome.com)** af @fontawesome (Ikoner: CC BY 4.0, Skrifttyper: SIL OFL 1.1, Kode: MIT-licens).
- Indbyggede retropaletter inkluderer **DB8**, **DB16** og **DB32** skabt af **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)), samt den klassiske **Windows 95 (256)** palet.

---

## Licens & ansvarsfraskrivelse

Dette projekt er licenseret under **[MIT-licensen](../LICENSE)**. Du må frit bruge, ændre, distribuere og integrere OniAnvil i kommercielle og personlige spiludviklingspipelines.

### Ansvarsfraskrivelse & ansvarsbegrænsning
> [!IMPORTANT]
> **OniAnvil** distribueres **gratis** på **"SOM DEN ER"** og **"SOM TILGÆNGELIG"** basis, uden nogen former for garantier, hverken udtrykkelige eller underforståede.
> 
> Under ingen omstændigheder kan forfatteren/forfatterne, rettighedshavere eller bidragydere holdes ansvarlige for nogen direkte, indirekte, hændelige, særlige, eksemplariske eller følgeskader (herunder, men ikke begrænset til, tab af data, filkorruption, hardwarefejl, tabt fortjeneste eller driftsafbrydelse), der opstår på nogen måde som følge af brugen af eller manglende evne til at bruge denne software, selv hvis der er blevet rådgivet om muligheden for sådanne skader. Du påtager dig det fulde ansvar og enhver risiko ved brugen af dette program.
