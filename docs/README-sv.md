<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logotyp" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Pixel Sprite &amp; Onion-Skin animationsstudio byggd kring spelklara atlaser**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klassisk-ergonomi-35-teman-37-språk--kraschåterställning)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#kom-igång)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=sv)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Prova OniAnvil i webbläsaren (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=sv)** *(⚠️ Experimentell version: kan innehålla WebGL/WASM-begränsningar och buggar)* • **[🌐 Officiell dokumentationswebbplats](https://rbm13s.github.io/OniAnvil/sv.html)**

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
[Dansk](README-da.md) •
[Norsk](README-no.md) •
**Svenska** •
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

## Innehållsförteckning

- [Introduktion](#introduktion)
- [Kärnfunktioner i korthet](#kärnfunktioner-i-korthet)
- [Skärmbilder & visuell rundtur](#skärmbilder--visuell-rundtur)
- [Komplett verktygsreferens (18 verktyg)](#komplett-verktygsreferens-18-verktyg)
- [Funktionell dokumentation](#funktionell-dokumentation)
  - [1. Atlas-först arkitektur & lagring utan inlåsning](#1-atlas-först-arkitektur--lagring-utan-inlåsning)
  - [2. Lagergrupper, 16 blandningslägen, urklippsmasker & tidslinje](#2-lagergrupper-16-blandningslägen-urklippsmasker--tidslinje)
  - [3. Realtidsförhandsvisning & helskärmsläge](#3-realtidsförhandsvisning--helskärmsläge)
  - [4. Onion Skinning & mellanbilder (Inbetweening)](#4-onion-skinning--mellanbilder-inbetweening)
  - [5. Referensunderlag & rastrisera skiss till sprite](#5-referensunderlag--rastrisera-skiss-till-sprite)
  - [6. Procedurella VFX- & animationsgeneratorer](#6-procedurella-vfx---animationsgeneratorer)
  - [7. Precisionsmarkering, RotSprite & Scale2x](#7-precisionsmarkering-rotsprite--scale2x)
  - [8. Pixelfilter, Live FX & experimentell Pen-meny](#8-pixelfilter-live-fx--experimentell-pen-meny)
  - [9. Paletthantering, karaktärsskal & färgövertoningar](#9-paletthantering-karaktärsskal--färgövertoningar)
  - [10. Smart atlaspackning, .aseprite-utbyte & spelmotorexport](#10-smart-atlaspackning-aseprite-utbyte--spelmotorexport)
  - [11. Klassisk ergonomi, 35 teman, 37 språk & kraschåterställning](#11-klassisk-ergonomi-35-teman-37-språk--kraschåterställning)
  - [12. Tilemap & Tileset Studio](#12-tilemap--tileset-studio)
  - [13. Inbyggd desktop MCP-server (40 AI-agentverktyg & PNG-syn)](#13-inbyggd-desktop-mcp-server-40-ai-agentverktyg--png-syn)
- [Kontroller & kortkommandon](#kontroller--kortkommandon)
- [Kom igång](#kom-igång)
  - [Fristående binärfiler](#fristående-binärfiler)
  - [Bygga från källkod](#bygga-från-källkod)
- [Filformat & följeslagararkitektur](#filformat--följeslagararkitektur)
- [Bidrag & tack](#bidrag--tack)
- [Licens & ansvarsfriskrivning](#licens--ansvarsfriskrivning)

---

## Introduktion

**OniAnvil** (*från **Oni**on-Skinning + **Anvil** Sprite Forge*) är en snabb, öppen källkodsstudio för pixelkonst och sprite-animation skriven i Rust. Den körs nativt med hårdvaruacceleration (`wgpu`) på Windows, Linux och macOS Universal, samt utan installation direkt i moderna webbläsare via WebAssembly (`glow`).

De flesta sprite-redigerare behandlar animation som isolerade lager du måste slå samman, skära ut och packa om innan de når en spelmotor. **OniAnvil arbetar atlas-först:** spriteark-texturen (`atlas_rgba`) är den primära källan till sanningen. Bildrutor, lagergrupper, blandningslägen, animationstaggar, 9-slice marginaler och spel-åtgärdspunkter förblir synkroniserade med atlasen hela tiden.

## Kärnfunktioner i korthet

- **Klassiskt, distraktionsfritt gränssnitt**: Bekant arbetsyta (18 ikonverktyg till vänster, duk i mitten, realtidsförhandsvisning & palett till höger, flerspårs tidslinje nedtill), <kbd>Tab</kbd> Fokusläge, sökbar **Kommandopalett** och fullständig anpassning av kortkommandon med konfliktskydd.
- **Snabb, lätt & överallt**: Omedelbar nativ Rust-start, inkrementell Pixel-Perfect rendering, **Windows / Linux (`.tar.gz` & `.deb`) / macOS Universal / Webbläsare (WASM)**, **37 nativa språk** och **35 WCAG AA-kontrollerade teman**.
- **Onion Skinning & mellanbilder**: Genomskinlighet över flera bildrutor (färgtoning för föregående/nästa ruta, opacitetsfall, loopomslutning) kombinerat med **4 interpoleringslägen** (*Pixel Flow*, *Coherent Motion*, *Dither Morph*, *Cross Dissolve*).
- **Referenslager & flexibel skissrastrisering**: Kalkera över PNG/JPEG/WebP-referenser (`1:1-pixlar`, skalning, rotation, opacitet) eller konvertera koncept-/AI-konst direkt till skarpa pixelsprites med **7 samplingslägen**, **10 dithering-algoritmer** och Chroma Key-bakgrundsborttagning.
- **Procedurella VFX-, 2.5D-belysnings- & fysikgeneratorer**: Sömlöst loopande **Eld- / VFX-generator** (med Action Point-spårning), **Tygfysik FX (Cloth Physics FX)**, **2.5D Ljus- & Texturmotor** (målbara djup-/glöd-/lutningskartor & upp till 4 färgade ljus snäppta till paletten), **Sprite-kolliderande fysikpartiklar**, **Stiliserad pixeltext**, **Huggbåge (Slash Arc)**, *Träffblixt*, *Efterbild*, *Automatisk vila*, *Färgcykel*, *Markskugga* och realtidsförhandsvisning av **Förskjut arbetsyta med omlott**.
- **Tilemap & Tileset Studio**: Konvertera pixellager till tilemaps och tillbaka, växla mellan `Rutor` / `Pixlar`-lägen (redigering av rutpixlar uppdaterar alla instanser direkt), spegelvänd/rotera rutpenslar (`H`/`V`/`90°`), deduplicera rutor (`Slå ihop dubbletter` med symmetrimatchning, `Ta bort oanvända`) och exportera tileset-ark eller JSON.
- **Pro lagerstack, `.aseprite`-utbyte & WebM-export**: Kapslade **lagergrupper**, **16 blandningslägen**, **urklippsmasker**, **cellopacitet per ruta**, binär `.aseprite` / `.ase` **import & export**, ren Rust **WebM-videoexport**, smart atlas-deduplicering, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` och Batch `.zip`-export.
- **Inbyggd desktop MCP-server (40 AI-verktyg)**: Lokal `127.0.0.1:7842/mcp` Model Context Protocol-server med **40 verktyg**, **PNG-syn**, bakgrundsbrygga, valfri Bearer-tokenautentisering och full Ångra/Gör om så att AI-agenter (Claude, Cursor, Antigravity) säkert kan inspektera, rita, animera och exportera sprites.
- **Inbyggd säkerhet**: Icke-blockerande **automatisk bakgrundssparning var 45:e sekund** med kraschåterställning, atomiska `.png` + `.onianvil.json`-filer, flera flikar och **Visuell historik** Ångra/Gör om.

---

## Skärmbilder & visuell rundtur

> 🎬 **Se videodemonstrationer online:** Interaktiva HTML5-spelare för alla 8 arbetsflödes-, verktygs- & generatordemos finns på **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (eller direkt i [`docs/video/`](video)):
> [Arbetsflöde & Onion Skin](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Rastrisera skiss till sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Mellanbilder](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Eld VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Huggbåge](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Procedurella animationer](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 Rutupprepning & Symmetri](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézier-kurva](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Huvudduk & Studio-arbetsyta
*Högpresterande pixelarbetsyta med hårdvaruaccelererad vy, flerspårs tidslinje, realtidsförhandsvisning, palettfärger och precisionsverktygsfält.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil Huvudarbetsyta Mörk" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil Huvudarbetsyta Ljus" width="950" />
</p>

<br/><br/>

### 2. Flerspårs Animationstidslinje
*Icke-linjär flerspårs tidslinje med staplade lagerrader (`V1, V2...`), länkade bildruteceller (`🔗`), varaktighetsmultiplikatorer och namngivna färgkodade animationstaggar.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil Flerspårs Tidslinje" width="950" />
</p>

<br/><br/>

### 3. Precisionsverktyg & åtgärdsverktygsfält
*Komplett uppsättning av 18 ritverktyg i 1- eller 2-kolumns dockningsläge (`34×28` ikonknappar med verktygstips), parat med ett rent kontextverktygsfält för penselstorlek, Pixel-Perfect, lås alfa, symmetri (Vågrätt, Lodrätt, Kvadro, Diagonal, 8×) och vyreglage.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil Åtgärdsverktygsfält" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil Verktyg 2-Kolumner" />
</p>

<br/><br/>

### 4. Realtidsanimation & Helskärmsvisning
*Dedikerad panel för realtidsuppspelning med taggfiltrering, Bakåt/Ping-pong-lägen, variabel FPS, zoom/rullningskontroller och en beskuren Helskärmsförhandsvisning av sprite (`Anpassa` / zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil Realtidsförhandsvisning" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil Realtidsförhandsvisning Zoom" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Helskärmsförhandsvisning av sprite" />
</p>

<br/><br/>

### 5. Paletthantering, Skal & Färgövertoningar
*Omfattande färgmotor med Förgrunds-/Bakgrundsfärgfält, automatisk tvåpunkts färgövertoningsgenerator och namngivna palettskal.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil Palett och Skal" />
</p>

<br/><br/>

### 6. Kalkering av referensskiss & Avancerad "Rastrisera skiss till sprite"
*Läs in konceptskisser eller foton som underlag/överlägg med transformeringskontroller, smart färgprovtagning med palettsnäppning och onion skinning över flera bildrutor.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil Skiss och Onion Skin" />
</p>

<br/>

#### Rastrisera skiss till sprite (Koncept- & AI-konst-rastriserare)
*Konvertera referensskisser och AI-konst direkt till skarpa pixelsprites med 7 precisa samplingsalgoritmer (Dominant, Median, Kontrastprioritet, Max. Kroma, Gaussisk, Områdesmedelvärde, Mittpunkt), 10 dithering-lägen (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Blue Noise, Scanlines) med konturkantskydd och Chroma Key-bakgrundsborttagning (stöder både pixelerad sprite och originalskiss).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Rastrisera skiss till sprite Dialog" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Rastrisera skiss Realtidsförhandsvisning" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Samplingslägen" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 Dithering-lägen" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Bakgrundsborttagning & Färgjustering" />
</p>

<br/><br/>

### 7. Fästpunkter & Åtgärdspunkter för kollision
*Definiera sprite-origo och anpassade namngivna spelpunkter (vapenankare, projektil-emitters, huvud, fotsteg) med interaktiva duk-gizmos.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil Fästpunkt och Åtgärdspunkter" />
</p>

<br/><br/>

### 8. Spriteark-uppdelare, 9-Grid Skalare & Interaktiv 9-Slice-förhandsvisning
*Automatisk sprite-gränsidentifiering, inställning av skalbara 9-slice UI-marginaler och Interaktiv 9-Slice-förhandsvisning med ett-klicks JSON-kopiering.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil Spriteark-uppdelare" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Slice Editor" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktiv 9-Slice-förhandsvisning" />
</p>

<br/><br/>

### 9. Realtids Bildeffekter & Pixelfilter (med Realtidsförhandsvisning)
*Alla effektdialoger har realtidsförhandsvisning på duken, interaktiva pipetter, Pixelfilter (Kurvor/Posterisera/Avfärga/Fläckborttagning) och icke-destruktivt avbrytande.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Pixelfilter" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Konturgenerator" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Ersätt färg" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Nyans Mättnad Kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matrisfilter" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Mappa till palett" />
</p>

<br/><br/>

### 10. Procedurella VFX- & Animationsgeneratorer
*Generera sömlöst loopande eld/rök/plasma med Action Point-spårning, Träffblixt / Efterbild / Automatisk vila / Färgcykel / Markskugga, Huggbågar och realtidsförhandsvisning Förskjut arbetsyta med omlott.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Eld- / VFX-generator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Procedurella animationsgeneratorer" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Huggbågegenerator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Förskjut arbetsyta med omlott" />
</p>

<br/><br/>

### 11. Dukrutnät & Bakgrundslägen
*Växla sömlöst mellan pixelrutnät, rutupprepning, mörkt schackmönster, ljust schackmönster och anpassade enfärgade bakgrunder.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Rutnät och mörkt schackmönster" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Ljust schackmönster" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Anpassad enfärgad bakgrund" />
</p>

<br/><br/>

### 12. Guide för nytt projekt
*Konfigurera dukmått, bildrutor och kolumnlayout, och välj bland över 20 autentiska retropaletter vid projektstart.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Guide för nytt projekt" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Nytt projekt paletter" />
</p>

<br/><br/>

### 13. 35 Autentiska Retro- & Moderna Teman
*Inkluderar DaisyUI-inspirerade färgprickar, kompakt rullningsmeny, Studio Dark, Studio Light, CRT Amber/Grön/Cyan fosfor, retrokonsoler (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) och designerteman.*
<p align="center">
  <img src="screenshots/themes.png" alt="Temameny" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT Amber Tema" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX Tema" />
</p>

<br/><br/>

### 14. Menysystem, Kommandopalett & Anpassning av kortkommandon
*Kompakta toppmenyer med justerade ikoner (`Arkiv`, `Redigera`, `Markering`, `Filter`, `Penna`, `Generera`, `Visa`, `Språk`, `Hjälp`), sökbar Kommandopalett, fullständig anpassning av kortkommandon med konfliktskydd och en grupperad översikt på en skärm.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Arkiv-meny" />
  <img src="screenshots/edit_menu.png" alt="Redigera-meny" />
  <img src="screenshots/select_menu.png" alt="Markering-meny" />
  <img src="screenshots/filters_menu.png" alt="Filter-meny" />
  <img src="screenshots/pen_menu.png" alt="Penna-meny (Experimentell)" />
  <img src="screenshots/generate_menu.png" alt="Generera-meny" />
  <img src="screenshots/view_menu.png" alt="Visa-meny" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Kommandopalett" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Konfigurera kortkommandon" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Kortkommandon Hjälpfönster" />
</p>

<br/><br/>

### 15. 9-Punkts Dukstorlek (Ankarfästning)
*Interaktivt 9-punkts riktningsankare (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) för att utöka eller beskära duken med pixelinnehåll fäst vid valfri kvadrant eller mitten.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9-Punkts Dukstorlek Dialog" />
</p>

<br/><br/>

### 16. Mellanbilder & Rörelsesyntes
*Syntetisera mellanbilder med 4 specialiserade rörelsealgoritmer (Pixel Flow vektorförskjutning, Coherent Motion klusterspårning, Dither Morphing, Cross Dissolve) med realtidsförhandsvisning.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Mellanbilder Generator Dialog" />
</p>

</div>

---

## Komplett verktygsreferens (18 verktyg)

OniAnvil innehåller 18 precisionsverktyg för ritning, penslar, former, markering och metadata. Ikoner tillhandahålls av open source-sviten **Font Awesome Free** *(Ikoner: CC BY 4.0, Typsnitt: SIL OFL 1.1)*.

| Verktyg | Ikon | Kortkommando | Storlek | Pixel-Perfect | Beskrivning |
|:---|:---:|:---:|:---:|:---:|:---|
| **Penna** | ✏️ | <kbd>B</kbd> | 1..32 px | Ja | Primärt ritverktyg med inkrementell **Pixel-Perfect** hörnrensning, anpassade stämplar från markering (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) och stämpelrotation. |
| **Suddgummi** | 🧹 | <kbd>E</kbd> | 1..32 px | Ja | Raderar pixlar tillbaka till transparens (`[0, 0, 0, 0]`), stöder Pixel-Perfect vid 1px och färgbyte med högerklick. |
| **Pipett** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Nej | Vänsterklick hämtar Förgrundsfärg; Högerklick hämtar Bakgrundsfärg från duk, lager eller referensskiss. |
| **Färghink** | 🪣 | <kbd>G</kbd> | N/A | Nej | BFS-fyllning med justerbar färgtolerans (`0..=255`) och markeringsgränser. |
| **Toning** | 🌈 | <kbd>G</kbd> *(växla)* | N/A | Nej | Linjära, radiella och vinklade övertoningar mellan Förgrunds- och Bakgrundsfärg med förval och Bayer-dithering. |
| **Linje** | 📏 | <kbd>L</kbd> | 1..16 px | Nej | Bresenham-linjeverktyg med realtidsförhandsvisning och <kbd>Shift</kbd> 45°/90° vinkellåsning. |
| **Kurva** | 〰️ | <kbd>C</kbd> | 1..16 px | Ja | 3-klicks kvadratisk Bézier-kurva (Pixel-Perfect stöds vid 1px). |
| **Rektangel** | ⬜ | <kbd>U</kbd> | 1..16 px | Nej | Rektanglar med kontur eller fyllning. Håll <kbd>Shift</kbd> nedtryckt för 1:1 kvadrat. |
| **Ellips** | ⭕ | <kbd>O</kbd> | 1..16 px | Nej | Midpoint-ellipser och cirklar. Håll <kbd>Shift</kbd> nedtryckt för en perfekt cirkel. |
| **Dithering-pensel** | 🏁 | <kbd>D</kbd> | 1..32 px | Nej | Målar alternerande schackrutiga dithering-mönster mellan Förgrunds- och Bakgrundsfärg. |
| **Skuggningsverktyg** | 🌓 | <kbd>S</kbd> | 1..32 px | Nej | Inkrementell Dodge (ljusare) och Burn (mörkare) skuggning längs aktiva palettövertoningar. |
| **Sprej** | 💨 | <kbd>Y</kbd> | 1..32 px | Nej | Slumpmässig pixelspray med justerbar täthet/radie och stöd för rutomslutning. |
| **Smeta ut** | 👆 | <kbd>K</kbd> | 1..32 px | Nej | Premultiplicerad alfa-säker pixelutsmetning utan mörka kantglorior. |
| **Spridning** | ✨ | <kbd>J</kbd> | 1..32 px | Nej | Sprider penseldrag eller sparade anpassade stämplar med variation och rotation. |
| **Rektangulär markering** | ⬚ | <kbd>M</kbd> | N/A | Nej | Rektangulär markering med animerade myror, Lägg till/Ta bort/Snitt-modifierare och dra-flytt. |
| **Lassomarkering** | ➰ | <kbd>Q</kbd> | N/A | Nej | Frihandspolygon-lasso med bildruteavgränsad non-zero winding scanline-fyllning över självkorsande slingor. |
| **Trollspö** | 🪄 | <kbd>W</kbd> | N/A | Nej | Sammanhängande eller global markering av matchande färger med justerbar RGB-tolerans. |
| **Fästpunkt & åtgärdspunkt** | 🎯 | <kbd>P</kbd> | N/A | Nej | Interaktiv placering av Sprite-origo (`0..=fw`, `0..=fh`) och namngivna spel-åtgärdspunkter (`weapon`, `head`, `emitter`, osv.). |

---

## Funktionell dokumentation

### 1. Atlas-först arkitektur & lagring utan inlåsning

I OniAnvil representerar huvudtexturatlasen (`atlas_rgba`) den verkliga spriteark-texturen så som din spelmotor läser in den:
- **Bildruteläge (`1`)**: Fokuserar på en aktiv animationsbildruta medan dess cell i atlasen uppdateras omedelbart.
- **Atlasläge (`2`)**: Visar hela spriteark-rutnätet för makrojusteringar och batchredigering.
- **Dubbel följeslagarlagring**: Projekt sparas som ett standard förlustfritt `.png` spriteark plus en lätt `.onianvil.json`-följeslagare som lagrar lagergrupper, blandningslägen, taggar, varaktighetsmultiplikatorer, fästpunkter, 9-slice marginaler och palettskal.
- **9-Punkts Dukstorlek, Ändra rutnät & Automatisk beskärning**: Utöka eller beskär dukmått förankrade vid valfri av 9 kvadranter (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), ordna om rutnätskolumner, eller beskär tomma kanter automatiskt från `Redigera`.

### 2. Lagergrupper, 16 blandningslägen, urklippsmasker & tidslinje

Den nedre tidslinjen kombinerar NLE-bildrutespår med professionella kompositionskontroller:
- **Lagergrupper & hierarki**: Organisera lager i hopfällbara mappar med indrags-/utdragsknappar.
- **16 blandningslägen, urklippsmasker & cellopacitet**: Blanda med Normal, Multiplicera, Skärm, Överlagra, Mörkare, Ljusare, Färgskugga/Färgbränning, Hårt/Mjukt ljus, Skillnad, Uteslutning, Nyans, Mättnad, Färg och Luminans; klipp lager mot lagret nedanför; och justera cellopacitet per bildruta utan att duplicera spår.
- **Spår- & bildrutekontroller**: Synlighet, redigeringslås, slå samman nedåt, varaktighetsmultiplikatorer (`2×`, `3×`), länkade bildruteceller (`🔗`), färgkodade animationstaggar (`idle`, `walk`, `attack`) och Framåt / Bakåt / Ping-pong uppspelning (`1..=120` FPS).

### 3. Realtidsförhandsvisning & helskärmsläge

- **Realtidsförhandsvisningspanel**: Spelar upp animationer oberoende av dukens zoom/panorering med taggfiltrering, variabel hastighet, zoom/rullningskontroller och synkroniserade bakgrunder (Mörkt/Ljust schackmönster, Anpassad enfärgad eller Magenta `#FF00FF`).
- **Helskärmsförhandsvisning av sprite**: Dedikerat distraktionsfritt fönster för att kontrollera siluett och animationstiming i helskärm med `Anpassa` / zoom-skalning.

### 4. Onion Skinning & mellanbilder (Inbetweening)

- **Avancerad Onion Skinning**: Oberoende toning av föregående/nästa bildruta, konfigurerbara fallkurvor för opacitet, loopomslutning mellan bildruta 1 och sista bildrutan samt <kbd>Space</kbd> snabbkik.
- **Mellanbilder (Experimentell)**: Syntetisera mellanbilder mellan två nyckelposer med **4 rörelsealgoritmer**:
  - **Pixel Flow** (vektorförskjutningsbanor),
  - **Coherent Motion** (stel klusterspårning som bevarar siluetter),
  - **Dither Morph** (ordnad Bayer-övergång),
  - **Cross Dissolve** (mjuk alfa-blandning),
  med Dubbelriktad / Framåt / Bakåt riktningar, aktivt lager eller alla lager samt interaktiv uppspelningsförhandsvisning.

### 5. Referensunderlag & rastrisera skiss till sprite

- **Referenslager**: Läs in PNG-, JPEG- eller WebP-referenser som underlag eller överlägg med zoom, förskjutning, rotation, opacitet, `1:1-pixlar`-växlare och palettsnäppt pipettprovtagning.
- **Rastrisera skiss till sprite**: Konvertera konceptkonst eller AI-bilder till skarpa pixelsprites med **7 samplingslägen** (*Dominant*, *Median*, *Kontrastprioritet*, *Max. Kroma*, *Gaussisk*, *Områdesmedelvärde*, *Mittpunkt*), **10 dithering-algoritmer** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Blue Noise*, *Scanlines*) med konturkantskydd, Chroma Key-bakgrundsborttagning (fyllning eller global på original eller pixelerad källa) samt Kontrast/Mättnads-finjustering.

### 6. Procedurella VFX- & animationsgeneratorer

- **Eld- / VFX-generator**: Sömlöst loopande eld, rök och plasma med förval, dithering, vind-/turbulensreglage, `Action Point` emitter-spårning och ett-klicks bakning till ett nytt lager.
- **Tygfysik FX (Cloth Physics FX)**: Animera mantlar, flaggor, banderoller, hår och kjolar med 5 förval, interaktiv nålplacering direkt på förhandsvisningen, vind-/våg-/vindbyfysik, dynamisk veckskuggning, palettsnäppning och sömlös loopbakning i `4/6/8/12/16` rutor.
- **2.5D Ljus- & Texturmotor**: Automatiskt fasade och målbara djup-/relief-/lutningskartor (`Raised`, `Flat`, `Deep`, `Glow`, `Tilt`), upp till **4 flyttbara färgade ljus** strikt kvantiserade till den aktiva paletten, 5 procedurella mikro-relieftexturer (`Sten`, `Metall`, `Trä`, `Tegel`, `Fjäll`) och sömlös bakning av animerade ljusloopar `Static / Orbit / Sweep / Pulse`.
- **Sprite-kolliderande fysikpartikelgenerator**: 6 förval (`Gnistor`, `Regn`, `Snö`, `Damm`, `Slem`, `Glöd`), 4 emittrar (`Punkt`, `Linje`, `Cirkel`, `Spritekant`), delstegs pixelkollision & ytnormal-studs mot opaka spritesilhuetter och golv, 3-färgers livsövertoningar, palettsnäppning och sömlös loopbakning.
- **Stiliserad pixeltext**: 3 inbyggda rena Rust pixel-perfect bitmap-typsnitt (`Classic 5×7` med fullt latinskt & kyrilliskt, `Compact 3×5`, `Bold 7×7`), 5 stilförval (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), övertoningar med Bayer 2×2-dithering, konturer, slagskuggor och valfri våganimation.
- **Procedurella animationsgeneratorer**: Skapa *Träffblixt*, *Efterbild*, *Automatisk vila*, *Färgcykel* och *Markskugga* direkt i atlasen.
- **Huggbågegenerator**: Syntetisera dynamiska närstridsvapenbågar med justerbart svep, tjocklek och toning.
- **Förskjut arbetsyta med omlott**: Förskjut dukpixlar vågrätt/lodrätt med omlott och realtidsförhandsvisning för att bygga sömlösa rutor.

### 7. Precisionsmarkering, RotSprite & Scale2x

- **Markeringssvit**: Rektangulär markering, scanline non-zero winding polygonlasso, Trollspö, Utöka / Minska / Ram (Cirkel, Kvadrat, Romb), Invertera, Ta bort och urklipp Kopiera/Klipp ut/Klistra in mellan bildrutor.
- **Pixelsäkra transformeringar**: Valfri rotationsvinkel via **RotSprite** eller Närmaste granne (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) samt **Scale2x**-uppskalning utan oskärpa.
- **Dukergonomi**: Lås alfa, tillfällig vågrät vyvändning (<kbd>Alt</kbd>+<kbd>F</kbd>), linjaler & hjälplinjer (<kbd>Ctrl</kbd>+<kbd>R</kbd>) samt **8-vägs / diagonal symmetri** tillsammans med `3×3`, Vågrät och Lodrät rutupprepning.

### 8. Pixelfilter, Live FX & experimentell Pen-meny

- **Pixelfilter**: Kurvor (RGB + R/G/B-kanaler), Posterisera, Avfärga (Luminans Rec.709) och Fläckborttagning med realtidsförhandsvisning på duken.
- **Live FX**: Ersätt färg (<kbd>Shift</kbd>+<kbd>R</kbd>) med duk-/palettpipetter, HSV färgjustering (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Automatisk konturgenerator (Utsida/Insida, Cirkel/Kvadrat/Romb-hörn), 3×3 faltningsfilter (Oskärpa, Skärpa, Kantdetektering, Relief) och 1-klicks rensning av vilsna pixlar.
- **Penna-meny (Experimentell)**: Tydligt åtskild toppmeny för ritplattans tryckdynamik (Storlek / Opacitet), penselstabilisator och penselförval.

### 9. Paletthantering, karaktärsskal & färgövertoningar

- **25+ inbyggda paletter**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 med flera.
- **Import & Export**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) och `.png`-färgprover.
- **Karaktärsskal (Palettvariationer) & Övertoningar**: Definiera namngivna skal (Standard, Guld, Skugga osv.) med omedelbar atlasomfattande mappning, Mappa till palett med dithering och automatisk 2-punkts färgövertoningsgenerering.

### 10. Smart atlaspackning, .aseprite-utbyte & spelmotorexport

- **Smart Atlaspackare**: Beskär tomma marginaler, Power-of-Two (POT) dimensioner, kantextrudering (eliminerar texture bleeding), **hoppa över tomma rutor** och **spara identiska rutor en gång**, medan taggar och slices uppdateras exakt.
- **Binär `.aseprite` / `.ase` import & export**: Fullständigt utbyte av lager, grupper, länkade celler, blandningslägen, bildrutelängd, taggar och 9-slice uppdelningar (8-bit indexerad och RGBA).
- **Motor- & resursexport**: Ren Rust **WebM-videoexport** (`.webm` VP8-kodare med kvalitets-/skalnings-/FPS-förval), Godot 4 `SpriteFrames` (`.tres`), standard Sprite Sheet JSON, animerad `GIF` (med bakgrundsrensning), animerad `APNG`, Windows `.ico` / `.cur` (med fästpunkts-hotspots), PNG-sekvens `.zip` och **Batch-export (.zip)** per animationstagg, lager eller 9-slice delar.
- **Spriteark-uppdelare & Interaktiv 9-Slice**: Identifiera automatiskt bildrutegränser från råa ark och testa skalbara 9-slice UI-rutor med 1-klicks JSON-kopiering.

### 11. Klassisk ergonomi, 35 teman, 37 språk & kraschåterställning

- **Kommandopalett & anpassade kortkommandon**: Sök efter valfri åtgärd via Kommandopaletten, anpassa kortkommandon med konfliktskydd och se alla bindningar i det grupperade genvägsfönstret (<kbd>F1</kbd>).
- **Fokusläge & flera flikar**: Dölj alla sidopaneler med <kbd>Tab</kbd>, arbeta över flera öppna projekt i flikar och öppna senaste filer från startskärmen eller `Arkiv → Öppna senaste`.
- **35 teman & 37 språk**: Studio Dark/Light, Systemtema (synkroniserar automatiskt ljus tidslinje), CRT-terminaler och retrokonsol-/PC-teman — alla WCAG AA-kontrastkontrollerade — plus fullständiga nativa UI-översättningar på **37 språk**.
- **Automatisk sparning & visuell historik**: Icke-blockerande bakgrundssparning var 45:e sekund med kraschåterställning, atomiska följeslagarfiler och Visuell historik för Ångra/Gör om.

### 12. Tilemap & Tileset Studio

- **Tvåvägs lagerkonvertering**: Konvertera valfritt pixellager till en `8×8`, `16×16`, `24×24` eller `32×32` tilemap och baka tillbaka till pixlar (aktivt eller nytt lager) med fullt Ångra-stöd.
- **Realtidssynkade `Rutor`- & `Pixlar`-lägen**: Placera, radera och välj rutor med `Spegelvänd H`, `Spegelvänd V` och `Rotera 90°`-transformeringar i `Rutläge`, eller måla enskilda rutpixlar i `Pixelläge` för att omedelbart uppdatera varje instans på hela kartan.
- **Tileset-optimering & export**: Deduplicera rutor via **Slå ihop dubbletter** (valfritt med spegelvända/roterade symmetrier), rensa bort oanvända rutor via **Ta bort oanvända**, kopiera kompakt **Tilemap JSON** eller baka det optimerade **Tileset-arket** till ett nytt lager.

### 13. Inbyggd desktop MCP-server (40 AI-agentverktyg & PNG-syn)

OniAnvil levereras med en inbyggd lokal **Model Context Protocol (MCP)**-server (`Hjälp → MCP-server (AI-agenter)...`) i desktopversioner, så att AI-kodnings- och konst-agenter (Claude, Cursor, Antigravity och valfri MCP-klient) säkert kan inspektera, rita, animera, filtrera och exportera öppna spriteprojekt.

- **Lokal & säker**: Binder strikt till `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), inaktiverad som standard, stöder valfri **Bearer-token**-autentisering, visar en realtidslogg över **Senaste agentaktivitet**, har en 1-klicks **Kopiera MCP-konfiguration JSON**-knapp, kör en bakgrundsbrygga så att agenter fungerar även när fönstret saknar fokus, och omsluter varje ändrande verktyg i full **Undo/Redo**.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategori | Antal | Implementerade MCP-verktyg |
|:---|:---:|:---|
| **Projekt, navigering & historik** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Syn & pixelinspektion** | 3 | `render_frame_png` *(base64 PNG-bild)*, `render_spritesheet_png` *(base64 PNG-atlas)*, `get_frame_pixels` |
| **Ritprimitiver & pixelrutnät** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII-palettgrafik)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Bildruteåtgärder & transformeringar** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Lager & blandning** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(synlighet, opacitet, blandningsläge, lås)*, `move_layer`, `merge_layer_down` |
| **Paletter** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filter, procedurella FX & mellanbilder** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Fästpunkt, sockets & export** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Kontroller & kortkommandon

> [!NOTE]
> På macOS använder du **<kbd>Command (⌘)</kbd>** överallt där **<kbd>Ctrl</kbd>** anges nedan.

| Kortkommando | Verktyg / Åtgärd | Beskrivning |
|:---|:---|:---|
| <kbd>B</kbd> | **Penna** | 1px precisionsritning med valfritt Pixel-Perfect läge |
| <kbd>E</kbd> | **Suddgummi** | Radera pixlar tillbaka till transparens |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipett** | Hämta färg från duk eller referensskiss |
| <kbd>G</kbd> | **Färghink / Toning** | Växla mellan Färghink och Dither-toning |
| <kbd>L</kbd> | **Linje** | Rita raka linjer med realtidsförhandsvisning och Shift-låsning |
| <kbd>C</kbd> | **Kurva** | 3-klicks kvadratisk Bézier-kurva |
| <kbd>U</kbd> | **Rektangel** | Geometrisk rektangel och kvadrat med kontur eller fyllning |
| <kbd>O</kbd> | **Ellips** | Geometrisk ellips och cirkel med kontur eller fyllning |
| <kbd>D</kbd> | **Dithering-pensel** | Måla schackrutiga dithering-matrismönster |
| <kbd>S</kbd> | **Skuggningsverktyg** | Inkrementell Dodge / Burn skuggning längs palettövertoning |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Sprej / Smeta ut / Spridning** | Pixelspray, premultiplicerad utsmetning och stämpelspridning |
| <kbd>M</kbd> | **Rektangulär markering** | Rektangulär områdesmarkering med animerade myror |
| <kbd>Q</kbd> | **Lassomarkering** | Frihandspolygon-markering |
| <kbd>W</kbd> | **Trollspö** | Markera sammanhängande färgområden |
| <kbd>P</kbd> | **Fästpunkter** | Placera sprite-origo och åtgärdspunkter |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Fokusläge / Vänd vy** | Dölj sidopaneler (<kbd>Tab</kbd>) eller spegelvänd dukvy (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Växla färger** | Växla förgrunds- och bakgrundsfärg |
| <kbd>[</kbd> / <kbd>]</kbd> | **Penselstorlek** | Minska / Öka penselstorlek (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopiera** | Kopiera markerade pixlar till urklipp |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Klipp ut** | Klipp ut markerade pixlar till urklipp |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Klistra in** | Klistra in pixlar från urklipp i aktiv bildruta |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Ta bort** | Rensa pixlar inom aktiv markering |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Markera allt** | Markera alla pixlar i den aktiva bildrutan |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Avmarkera** | Rensa aktiv markeringsmask |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Invertera markering** | Invertera aktiv markeringsmask |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Duplicera bildruta** | Duplicera aktiv bildruta i tidslinjen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Dukstorlek** | Öppna 9-punkts dukstorleksdialog |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Spela / Pausa** | Växla animationsuppspelning i tidslinjen |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Ersätt färg** | Öppna dialogen Ersätt färg med realtidsförhandsvisning |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Färgjustering** | Öppna HSV Nyans / Mättnad / Kontrast dialog |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Fri rotation** | Öppna valfri vinkelrotation (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Ångra** | Ångra senaste penseldrag eller åtgärd |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Gör om** | Gör om tidigare ångrad åtgärd |
| <kbd>Space</kbd> + Dra / Mittklick | **Panorera duk** | Mjuk oändlig panorering över duken |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Hjul / <kbd>+</kbd> / <kbd>-</kbd> | **Zooma** | Pixelskarp zoom centrerad kring muspekaren |
| <kbd>1</kbd> / <kbd>2</kbd> | **Vyläge** | Växla mellan Bildrutevy (<kbd>1</kbd>) och Atlasvy (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Anpassa duk** | Anpassa aktiv bildruta automatiskt till arbetsytans mitt |
| <kbd>F1</kbd> | **Hjälp** | Öppna fönstret med kortkommandon |

---

## Kom igång

### Fristående binärfiler

Ladda ner förkompilerade, fristående binärfiler från **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** eller installera via **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Ladda ner `OniAnvil-1.5.0-windows-x86_64.zip`, packa upp och dubbelklicka på `OniAnvil.exe`.
- **Linux**: Ladda ner `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portabel) eller installera Debian/Ubuntu-paketet `onianvil_1.5.0_amd64.deb`:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Ladda ner `OniAnvil-1.5.0-macos-universal.zip`, packa upp och dra `OniAnvil.app` till mappen Program. Universal-binärfilen körs nativt på både Apple Silicon (M1/M2/M3/M4) och Intel Macs.
- **Webb**: Kör direkt i webbläsaren utan att installera något: **[Starta WebAssembly-app](https://rbm13s.github.io/OniAnvil/app/?lang=sv)**.
  > [!WARNING]
  > WebAssembly-versionen (webbläsare) har statusen **Experimentell**. På grund av webbläsarens sandlådebegränsningar, WebGL/WebGPU-skillnader och urklippsbegränsningar kan mindre grafikfel eller lägre prestanda förekomma jämfört med den nativa skrivbordsversionen. För produktionsarbete rekommenderas de nativa skrivbordsversionerna starkt.

---

### Bygga från källkod

#### Förutsättningar
- **Rust Toolchain**: Installera Rust (1.88+ rekommenderas) via [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux Byggberoenden** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Kompilera & kör nativ skrivbordsversion
```bash
# Klona arkivet
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Kör testsviten
cargo test

# Bygg och kör optimerad release-binärfil
cargo run --release
```

#### 2. Kompilera WebAssembly-version (via Trunk)
```bash
# Installera wasm32-mål och Trunk-byggare
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Starta lokal utvecklingsserver med hot-reload
trunk serve

# Bygg optimerade release-filer till docs/app/
./build_wasm.sh        # På Linux/macOS
./build_wasm.ps1       # På Windows PowerShell
```

---

## Filformat & följeslagararkitektur

OniAnvil undviker stängda binära format. Varje projekt består av två rena, versionshanteringsvänliga filer:

```
my_character/
├── my_character.png            # Standard PNG spriteark-atlas (kan öppnas i valfri motor eller visare)
└── my_character.onianvil.json   # Medföljande metadatafil
```

Filen `.onianvil.json` lagrar:
- Dukrutnätets konfiguration: bildrutemått, antal kolumner, antal bildrutor.
- Lagerhierarki: spårnamn, lagergrupper, blandningslägen, urklippsmasker, opacitet, synlighet, låsning.
- Animationstaggar: namn, start-/slutbildruteindex, uppspelningsriktning (Framåt, Bakåt, Ping-pong), bildrutelängd.
- Palettdefinitioner: aktiva färgfält, namngivna skalvariationer, aktivt skalindex.
- Referensskiss-tillstånd: bildsökväg, skalning, förskjutning, rotation, opacitet, lagerläge.
- Fästpunkter: anpassade åtgärdspunkter, vapenankare och kollisionscentrum.

---

## Bidrag & tack

Bidrag, felrapporter och funktionsförslag är varmt välkomna!
1. Forka arkivet på GitHub.
2. Skapa en funktionsgren: `git checkout -b feature/my-new-feature`.
3. Committa dina ändringar: `git commit -am 'Add new pixel tool'`.
4. Pusha till grenen: `git push origin feature/my-new-feature`.
5. Öppna en Pull Request.

### Tack
- Startdemo-sprite **"Cat 2D Pixel Art"** skapad av **xzany** ([itch.io projektsida](https://xzany.itch.io/cat-2d-pixel-art)).
- Byggd med det fantastiska GUI-biblioteket **[egui](https://github.com/emilk/egui)** och **[wgpu](https://wgpu.rs/)** grafikekosystemet.
- Gränssnittsikoner tillhandahålls av **[Font Awesome Free](https://fontawesome.com)** av @fontawesome (Ikoner: CC BY 4.0, Typsnitt: SIL OFL 1.1, Kod: MIT-licens).
- Inbyggda retropaletter inkluderar **DB8**, **DB16** och **DB32** skapade av **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)), samt den klassiska **Windows 95 (256)** paletten.

---

## Licens & ansvarsfriskrivning

Detta projekt är licensierat under **[MIT-licensen](../LICENSE)**. Du är fri att använda, ändra, distribuera och integrera OniAnvil i kommersiella och personliga spelutvecklingspipelines.

### Ansvarsfriskrivning & ansvarsbegränsning
> [!IMPORTANT]
> **OniAnvil** distribueras **gratis** i **"BEFINTLIGT SKICK"** och **"SOM TILLGÄNGLIG"**, utan några som helst garantier, vare sig uttryckliga eller underförstådda.
> 
> Under inga omständigheter kan författaren/författarna, upphovsrättsinnehavare eller bidragsgivare hållas ansvariga för några direkta, indirekta, tillfälliga, särskilda, exemplariska eller följdskador (inklusive, men inte begränsat till, förlust av data, filkorruption, hårdvarufel, utebliven vinst eller driftavbrott) som uppstår på något sätt till följd av användning av eller oförmåga att använda denna programvara, även om de har informerats om möjligheten till sådana skador. Du tar på dig allt ansvar och all risk för användningen av detta program.
