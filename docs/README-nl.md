<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil-logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Pixel-art & Onion-Skin animatiestudio gebouwd rond Game-Ready Atlassen**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klassieke-ergonomie-35-themas-37-talen--herstel-na-crash)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#aan-de-slag)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=nl)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Probeer OniAnvil in je browser (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=nl)** *(⚠️ Experimentele build: kan WebGL/WASM-beperkingen en bugs bevatten)* • **[🌐 Officiële documentatiewebsite](https://rbm13s.github.io/OniAnvil/nl.html)**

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
**Nederlands** •
[Dansk](README-da.md) •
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

## Inhoudsopgave

- [Introductie](#introductie)
- [Kernpunten in één oogopslag](#kernpunten-in-één-oogopslag)
- [Screenshots & visuele rondleiding](#screenshots--visuele-rondleiding)
- [Volledig gereedschapsoverzicht (18 gereedschappen)](#volledig-gereedschapsoverzicht-18-gereedschappen)
- [Functionele documentatie](#functionele-documentatie)
  - [1. Atlas-first architectuur & opslag zonder lock-in](#1-atlas-first-architectuur--opslag-zonder-lock-in)
  - [2. Laaggroepen, 16 overvloeimodi, uitknipmaskers & tijdlijn](#2-laaggroepen-16-overvloeimodi-uitknipmaskers--tijdlijn)
  - [3. Realtime live animatievoorvertoning & volledig scherm](#3-realtime-live-animatievoorvertoning--volledig-scherm)
  - [4. Uienschil (Onion Skinning) & tussenframes genereren](#4-uienschil-onion-skinning--tussenframes-genereren)
  - [5. Referentieschets & schets naar sprite bakken](#5-referentieschets--schets-naar-sprite-bakken)
  - [6. Procedurele VFX & animatiegeneratoren](#6-procedurele-vfx--animatiegeneratoren)
  - [7. Nauwkeurige selectie, RotSprite & Scale2x](#7-nauwkeurige-selectie-rotsprite--scale2x)
  - [8. Pixelfilters, Live FX & experimenteel Pen-menu](#8-pixelfilters-live-fx--experimenteel-pen-menu)
  - [9. Paletbeheer, personage-skins & kleurverlopen](#9-paletbeheer-personage-skins--kleurverlopen)
  - [10. Slimme atlas-packing, .aseprite-uitwisseling & game-engine export](#10-slimme-atlas-packing-aseprite-uitwisseling--game-engine-export)
  - [11. Klassieke ergonomie, 35 thema's, 37 talen & herstel na crash](#11-klassieke-ergonomie-35-themas-37-talen--herstel-na-crash)
  - [12. Tilemap & Tileset Studio](#12-tilemap--tileset-studio)
  - [13. Ingebouwde desktop MCP-server (40 AI-agenttools & PNG-visie)](#13-ingebouwde-desktop-mcp-server-40-ai-agenttools--png-visie)
- [Besturing & sneltoetsen](#besturing--sneltoetsen)
- [Aan de slag](#aan-de-slag)
  - [Zelfstandige binaire bestanden](#zelfstandige-binaire-bestanden)
  - [Zelf compileren vanuit broncode](#zelf-compileren-vanuit-broncode)
- [Bestandsformaat & companion-architectuur](#bestandsformaat--companion-architectuur)
- [Bijdragen & dankwoord](#bijdragen--dankwoord)
- [Licentie & disclaimer](#licentie--disclaimer)

---

## Introductie

**OniAnvil** (*van **Oni**on-Skinning + **Anvil** Sprite Forge*) is een snelle, open-source pixel-art en sprite-animatiestudio geschreven in Rust. Het draait native met hardwareversnelling (`wgpu`) op Windows, Linux en macOS Universal, én zonder installatie in moderne browsers via WebAssembly (`glow`).

De meeste sprite-editors behandelen animatie als losse lagen die je eerst moet samenvoegen, snijden en opnieuw inpakken voordat ze naar een game-engine kunnen. **OniAnvil werkt atlas-first:** de sprite-sheettextuur (`atlas_rgba`) is de primaire bron van waarheid. Frames, laaggroepen, overvloeimodi, animatietags, 9-slice marges en gameplay-actiepunten blijven altijd gesynchroniseerd met de atlas.

## Kernpunten in één oogopslag

- **Klassieke, afleidingsvrije interface**: Vertrouwde werkruimte-indeling (18 pictogramgereedschappen links, canvas in het midden, live voorvertoning & palet rechts, meertracks tijdlijn onderin), <kbd>Tab</kbd> Focusmodus, doorzoekbaar **Opdrachtenpalet** en volledige sneltoetsaanpassing met conflictdetectie.
- **Snel, lichtgewicht & overal**: Directe native Rust-opstart, incrementele Pixel-Perfect weergave, **Windows / Linux (`.tar.gz` & `.deb`) / macOS Universal / Browser (WASM)**, **37 native talen** en **35 op WCAG AA gecontroleerde thema's**.
- **Uienschil (Onion Skinning) & Tussenframes**: Ghosting over meerdere frames (kleurtint voor vorige/volgende frames, dekkingsafname, lus-omloop) gecombineerd met **4 frame-interpolatiemodi** (*Pixel Flow*, *Coherent Motion*, *Dither Morph*, *Cross Dissolve*).
- **Referentielaag & flexibele schetsrasterizer**: Trek PNG/JPEG/WebP-referenties over (`1:1 pixels`, schaal, rotatie, dekking) of zet concept-/AI-art direct om in scherpe pixel-sprites met **7 bemonsteringsmodi**, **10 dithering-algoritmen** en Chroma Key-achtergrondverwijdering.
- **Procedurele VFX, 2.5D-belichting & fysicageneratoren**: Naadloos herhalende **Vuur / VFX-generator** (met Action Point-tracking), **Stoffysica FX (Cloth Physics FX)**, **2.5D Licht- & Textuurengine** (beschilderbare diepte-/gloed-/kantelkaarten & tot 4 gekleurde lichten uitgelijnd op het palet), **Sprite-botsende fysicadeeltjes**, **Gestileerde pixeltekst**, **Houwboog (Slash Arc)**, *Treffersflits*, *Nabeeld*, *Automatische rust*, *Kleurcyclus*, *Grondschaduw* en live-voorvertoning **Canvas verschuiven met herhaling**.
- **Tilemap & Tileset Studio**: Zet pixellagen om naar tilemaps en terug, wissel tussen `Tegels` / `Pixels`-modi (tegelpixels bewerken werkt direct alle instanties bij), spiegel/roteer tegelpenselen (`H`/`V`/`90°`), dedupliceer tegels (`Duplicaten samenvoegen` met symmetriematching, `Ongebruikte verwijderen`) en exporteer tileset-sheets of JSON.
- **Professionele lagenstapel, `.aseprite`-uitwisseling & WebM-export**: Geneste **laaggroepen**, **16 overvloeimodi**, **uitknipmaskers**, **celdekking per frame**, binaire `.aseprite` / `.ase` **import & export**, pure-Rust **WebM-video-export**, slimme atlas-deduplicatie, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` en Batch `.zip`-export.
- **Ingebouwde desktop MCP-server (40 AI-tools)**: Lokale `127.0.0.1:7842/mcp` Model Context Protocol-server met **40 tools**, **PNG-visie**, achtergrondbrug, optionele Bearer-tokenauthenticatie en volledige Undo/Redo zodat AI-agenten (Claude, Cursor, Antigravity) sprites veilig kunnen inspecteren, tekenen, animeren en exporteren.
- **Ingebouwde veiligheid**: Niet-blokkerende **automatische opslag elke 45 seconden** op de achtergrond met crashherstel, atomaire `.png` + `.onianvil.json`-opslag, meerdere tabbladen en **Visuele geschiedenis** Ongedaan maken/Opnieuw.

---

## Screenshots & visuele rondleiding

> 🎬 **Bekijk videodemo's online:** Interactieve HTML5-spelers voor alle 8 workflow-, gereedschap- & generatordemo's zijn beschikbaar op **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (of direct in [`docs/video/`](video)):
> [Workflow & Uienschil](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Schets naar sprite bakken](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Tussenframes](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Vuur VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Houwboog](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Procedurele animaties](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 Tegels & Symmetrie](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézier-curve](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Hoofdcanvas & Studio-werkruimte
*Krachtige pixelwerkruimte met hardwareversnelde weergave, meertracks tijdlijn, realtime live voorvertoning, paletstalen en nauwkeurige werkbalken.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil Hoofdwerkruimte Donker" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil Hoofdwerkruimte Licht" width="950" />
</p>

<br/><br/>

### 2. Meertracks Animatietijdlijn
*Niet-lineaire meertracks tijdlijn met gestapelde laagsporen (`V1, V2...`), gekoppelde framecellen (`🔗`), duurvermenigvuldigers en benoemde kleurgecodeerde animatielabels.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil Meertracks Tijdlijn" width="950" />
</p>

<br/><br/>

### 3. Nauwkeurige gereedschappen & actiewerkbalk
*Volledige set van 18 tekengereedschappen met 1-koloms en 2-koloms dockweergave (`34×28` pictogramknoppen met tooltips), gekoppeld aan een overzichtelijke contextwerkbalk voor penseelgrootte, Pixel-Perfect, alfa vergrendelen, symmetrie (Horiz, Vert, Quad, Diagonaal, 8×) en weergaveschakelaars.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil Actiewerkbalk" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil Gereedschappen 2-Koloms" />
</p>

<br/><br/>

### 4. Realtime Live Animatie & Volledig Scherm
*Speciaal dock voor live afspelen met labelfiltering, Achteruit/Pingpong-modi, variabele FPS, zoom-/scrollregelaars en een uitgesneden Volledig Scherm Spritevoorbeeld (`Passend` / zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil Live Voorvertoning" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil Live Voorvertoning Zoom" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Volledig Scherm Spritevoorbeeld" />
</p>

<br/><br/>

### 5. Paletbeheer, Skins & Kleurverlopen
*Uitgebreide kleurenmotor met Voorgrond-/Achtergrondkleurvakjes, automatische tweepunts-kleurverloopgenerator en benoemde palet-skins.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil Palet en Skins" />
</p>

<br/><br/>

### 6. Referentieschets overtrekken & Geavanceerd "Schets naar sprite bakken"
*Laad conceptschetsen of foto's als onderlaag/overlay met transformatieregelaars, slimme kleurbemonstering met paletuitlijning en uienschil over meerdere frames.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil Schets en Uienschil" />
</p>

<br/>

#### Schets naar sprite bakken (Concept & AI-art rasterizer)
*Zet referentieschetsen en AI-art direct om in scherpe pixel-sprites met 7 bemonsteringsalgoritmen (Dominant, Mediaan, Contrastprioriteit, Max. Chroma, Gaussiaans, Gebiedsgemiddelde, Middelpunt), 10 dithering-modi (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Blue Noise, Scanlines) met randbescherming voor omtrekken en Chroma Key-achtergrondverwijdering (ondersteunt zowel gepixelde sprite als originele schets).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Schets naar sprite bakken Dialoog" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Schets bakken Live Voorvertoning" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Bemonsteringsmodi" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 Dithering-modi" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Achtergrondverwijdering & Kleurafstemming" />
</p>

<br/><br/>

### 7. Draaipunten & Actiepunten voor Botsingen
*Definieer het sprite-nulpunt en benoemde gameplay-actiepunten (wapenankers, projectiel-emitters, hoofd, voetstap) met interactieve canvas-gizmo's.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil Draaipunt en Actiepunten" />
</p>

<br/><br/>

### 8. Sprite Sheet-snijder, 9-Grid Schaler & Interactief 9-Slice-voorbeeld
*Automatische grensdetectie voor sprite-sheets, instelling voor schaalbare 9-slice UI-marges en Interactief 9-Slice-voorbeeld met kopiëren van JSON in één klik.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil Sheet-snijder" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Slice Editor" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interactief 9-Slice-voorbeeld" />
</p>

<br/><br/>

### 9. Realtime Beeldeffecten & Pixelfilters (met Live Voorvertoning)
*Alle effectdialoogvensters bieden live canvasvoorvertoning, interactieve pipetten, Pixelfilters (Kleurcurven/Posteriseren/Verzadiging verwijderen/Spikkels verwijderen) en niet-destructief annuleren.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Pixelfilters" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Omtrekgenerator" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Kleur vervangen" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Tint Verzadiging Contrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matrixfilter" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Opnieuw toewijzen aan palet" />
</p>

<br/><br/>

### 10. Procedurele VFX & Animatiegeneratoren
*Genereer naadloos herhalend vuur/rook/plasma met Action Point-tracking, Treffersflits / Nabeeld / Automatische rust / Kleurcyclus / Grondschaduw, Houwbogen en live-voorvertoning Canvas verschuiven met herhaling.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Vuur / VFX-generator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Procedurele animatiegeneratoren" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Houwbooggenerator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Canvas verschuiven met herhaling" />
</p>

<br/><br/>

### 11. Canvasraster & Achtergrondmodi
*Schakel moeiteloos tussen pixelrasters, tegelrasters, donker dambord, licht dambord en aangepaste egale achtergrondkleuren.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Raster en donker dambord" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Licht dambord" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Aangepaste egale achtergrond" />
</p>

<br/><br/>

### 12. Wizard Nieuw Project
*Stel canvasafmetingen, frames en kolomindeling in en kies bij de start uit meer dan 20 authentieke retropaletten.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Wizard Nieuw Project" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Nieuw Project Paletten" />
</p>

<br/><br/>

### 13. 35 Authentieke Retro & Moderne Thema's
*Inclusief DaisyUI-stijl gekleurde stippen, compact schuifmenu, Studio Dark, Studio Light, CRT Amber/Groen/Cyaan fosfors, retro consoles (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) en designerthema's.*
<p align="center">
  <img src="screenshots/themes.png" alt="Themamenu" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT Amber Thema" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX Thema" />
</p>

<br/><br/>

### 14. Menusysteem, Opdrachtenpalet & Sneltoetsen instellen
*Compacte bovenmenu's met uitgelijnde pictogrammen (`Bestand`, `Bewerken`, `Selectie`, `Filters`, `Pen`, `Genereren`, `Beeld`, `Taal`, `Help`), doorzoekbaar Opdrachtenpalet, volledige sneltoetsaanpassing met conflictbeveiliging en een gegroepeerd sneltoetsenoverzicht op één scherm.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Bestand-menu" />
  <img src="screenshots/edit_menu.png" alt="Bewerken-menu" />
  <img src="screenshots/select_menu.png" alt="Selectie-menu" />
  <img src="screenshots/filters_menu.png" alt="Filters-menu" />
  <img src="screenshots/pen_menu.png" alt="Pen-menu (Experimenteel)" />
  <img src="screenshots/generate_menu.png" alt="Genereren-menu" />
  <img src="screenshots/view_menu.png" alt="Beeld-menu" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Opdrachtenpalet" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Sneltoetsen instellen" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Sneltoetsen Helpvenster" />
</p>

<br/><br/>

### 15. 9-Punts Canvasformaat wijzigen (Anker-uitlijning)
*Interactief 9-punts richtingsanker (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) om het canvas uit te breiden of bij te snijden terwijl de inhoud aan elk kwadrant of het midden verankerd blijft.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9-Punts Canvasformaat Dialoog" />
</p>

<br/><br/>

### 16. Tussenframes genereren & Bewegingssynthese
*Synthetiseer tussenframes met 4 gespecialiseerde bewegingsalgoritmen (Pixel Flow vectorverplaatsing, Coherent Motion cluster-tracking, Dither Morphing, Cross Dissolve) met live afspeelvoorvertoning.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Tussenframes Generator Dialoog" />
</p>

</div>

---

## Volledig gereedschapsoverzicht (18 gereedschappen)

OniAnvil bevat 18 nauwkeurige teken-, penseel-, vorm-, selectie- en metadatagereedschappen. Pictogrammen zijn afkomstig uit de open-source **Font Awesome Free**-set *(Pictogrammen: CC BY 4.0, Lettertypen: SIL OFL 1.1)*.

| Gereedschap | Pictogram | Sneltoets | Grootte | Pixel-Perfect | Beschrijving |
|:---|:---:|:---:|:---:|:---:|:---|
| **Potlood** | ✏️ | <kbd>B</kbd> | 1..32 px | Ja | Primair tekengereedschap met incrementele **Pixel-Perfect** hoekopschoning, aangepaste stempels uit selectie (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) en stempelrotatie. |
| **Gum** | 🧹 | <kbd>E</kbd> | 1..32 px | Ja | Wist pixels terug naar transparantie (`[0, 0, 0, 0]`), ondersteunt Pixel-Perfect op 1px en kleurvervanging met rechtermuisknop. |
| **Pipet** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Nee | Linksklik kiest Voorgrondkleur; Rechtsklik kiest Achtergrondkleur van canvas, lagen of referentieschets. |
| **Vulemmer** | 🪣 | <kbd>G</kbd> | N.v.t. | Nee | BFS-vulling met instelbare kleurtolerantie (`0..=255`) en selectiegrenzen. |
| **Kleurverloop** | 🌈 | <kbd>G</kbd> *(wissel)* | N.v.t. | Nee | Lineaire, radiale en hoekige verlopen tussen Voor- en Achtergrondkleur met voorinstellingen en Bayer-dithering. |
| **Lijn** | 📏 | <kbd>L</kbd> | 1..16 px | Nee | Bresenham-lijngereedschap met live sleepvoorvertoning en <kbd>Shift</kbd> 45°/90° asvergrendeling. |
| **Kromme** | 〰️ | <kbd>C</kbd> | 1..16 px | Ja | 3-kliks kwadratische Bézier-curve (Pixel-Perfect ondersteund op 1px). |
| **Rechthoek** | ⬜ | <kbd>U</kbd> | 1..16 px | Nee | Omlijnde of gevulde rechthoeken. Houd <kbd>Shift</kbd> ingedrukt voor een 1:1 vierkant. |
| **Ellips** | ⭕ | <kbd>O</kbd> | 1..16 px | Nee | Midpoint-ellipsen en cirkels. Houd <kbd>Shift</kbd> ingedrukt voor een perfecte cirkel. |
| **Ditherpenseel** | 🏁 | <kbd>D</kbd> | 1..32 px | Nee | Schildert afwisselende dambord-ditherpatronen tussen Voor- en Achtergrondkleur. |
| **Schakeergereedschap** | 🌓 | <kbd>S</kbd> | 1..32 px | Nee | Incrementeel Dodge (lichter) en Burn (donkerder) schakeren langs actieve paletverlopen. |
| **Spuitbus** | 💨 | <kbd>Y</kbd> | 1..32 px | Nee | Willekeurige pixelspray met instelbare dichtheid/straal en ondersteuning voor tegelherhaling. |
| **Uitsmeren** | 👆 | <kbd>K</kbd> | 1..32 px | Nee | Voorvermenigvuldigde alfa-veilige pixelvervaging zonder donkere randhalo's. |
| **Spreiden** | ✨ | <kbd>J</kbd> | 1..32 px | Nee | Verspreidt penseelstempels of opgeslagen selectiestempels met variatie en rotatie. |
| **Rechthoekige selectie** | ⬚ | <kbd>M</kbd> | N.v.t. | Nee | Rechthoekig selectiekader met geanimeerde stippellijn, Toevoegen/Aftrekken/Doorsnede en verslepen. |
| **Lassoselectie** | ➰ | <kbd>Q</kbd> | N.v.t. | Nee | Vrije veelhoeklasso met frame-begrensde non-zero winding scanline-vulling over zichzelf kruisende lussen. |
| **Toverstaf** | 🪄 | <kbd>W</kbd> | N.v.t. | Nee | Aangrenzende of globale selectie van overeenkomende kleuren met instelbare RGB-tolerantie. |
| **Draai- & actiepunten** | 🎯 | <kbd>P</kbd> | N.v.t. | Nee | Interactieve plaatsing van het sprite-nulpunt (`0..=fw`, `0..=fh`) en benoemde gameplay-actiepunten (`weapon`, `head`, `emitter`, enz.). |

---

## Functionele documentatie

### 1. Atlas-first architectuur & opslag zonder lock-in

In OniAnvil vormt de hoofdtextuuratlas (`atlas_rgba`) de daadwerkelijke sprite-sheettextuur zoals je game-engine die laadt:
- **Framemodus (`1`)**: Richt zich op één actief animatieframe terwijl de cel in de atlas direct wordt bijgewerkt.
- **Atlasmodus (`2`)**: Toont het volledige sprite-sheetraster voor globale uitlijningscontroles en batchbewerkingen.
- **Dubbele companion-opslag**: Projecten worden opgeslagen als een standaard verliesvrije `.png` sprite-sheet plus een lichtgewicht `.onianvil.json` sidecar met laaggroepen, overvloeimodi, labels, duurvermenigvuldigers, draaipunten, 9-slice marges en palet-skins.
- **9-Punts Canvasformaat, Opnieuw indelen & Automatisch bijsnijden**: Breid het canvas uit of snijd het bij vanuit elk van de 9 kwadranten (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), deel de rasterkolommen opnieuw in of trim lege randen automatisch via `Bewerken`.

### 2. Laaggroepen, 16 overvloeimodi, uitknipmaskers & tijdlijn

De onderste tijdlijn combineert NLE-framesporen met professionele compositie-instellingen:
- **Laaggroepen & hiërarchie**: Organiseer lagen in inklapbare mappen met inspring- en uitspringknoppen.
- **16 overvloeimodi, uitknipmaskers & celdekking**: Meng lagen met Normaal, Vermenigvuldigen, Bleken, Bedekken, Donkerder, Lichter, Kleur tegenhouden/doordrukken, Hard/Zacht licht, Verschil, Uitsluiting, Tint, Verzadiging, Kleur en Helderheid; maskeer lagen op de onderliggende laag; en stel celdekking per frame in zonder sporen te dupliceren.
- **Spoor- & framebesturing**: Zichtbaarheid, bewerkingsvergrendeling, omlaag samenvoegen, duurvermenigvuldigers (`2×`, `3×`), gekoppelde framecellen (`🔗`), kleurgecodeerde animatielabels (`idle`, `walk`, `attack`) en Vooruit / Achteruit / Pingpong afspelen (`1..=120` FPS).

### 3. Realtime live animatievoorvertoning & volledig scherm

- **Live voorvertoningsdock**: Speelt animaties onafhankelijk van canvaszoom/pan af, met labelfiltering, variabele snelheden, zoom-/scrollregelaars en gesynchroniseerde achtergronden (Donker/Licht dambord, Aangepaste egale kleur of Magenta `#FF00FF`).
- **Volledig scherm-spritevoorbeeld**: Afleidingsvrij venster om silhouet en animatietiming schermvullend te controleren met `Passend` / zoom.

### 4. Uienschil (Onion Skinning) & tussenframes genereren

- **Geavanceerde uienschil**: Onafhankelijke kleurtint voor vorige/volgende frames, instelbare dekkingsafname, lus-omloop tussen frame 1 en het laatste frame, en <kbd>Spatie</kbd> snelblik.
- **Tussenframes genereren (Experimenteel)**: Synthetiseer tussenframes tussen twee sleutelposes met **4 bewegingsalgoritmen**:
  - **Pixel Flow** (vectorverplaatsingstrajecten),
  - **Coherent Motion** (starre cluster-tracking die silhouetten behoudt),
  - **Dither Morph** (geordende Bayer-overgang),
  - **Cross Dissolve** (vloeiende alfa-overvloeiing),
  met Tweerichtings / Vooruit / Achteruit-modi, bereik voor actieve of alle lagen en interactieve afspeelvoorvertoning.

### 5. Referentieschets & schets naar sprite bakken

- **Referentielaag**: Laad PNG, JPEG of WebP-referenties als onderlaag of overlay met zoom, verschuiving, rotatie, dekking, `1:1 pixels`-schakelaar en palet-uitgelijnde pipetbemonstering.
- **Schets naar sprite bakken**: Zet concept-art of AI-afbeeldingen om in scherpe pixel-sprites met **7 bemonsteringsmodi** (*Dominant*, *Mediaan*, *Contrastprioriteit*, *Max. Chroma*, *Gaussiaans*, *Gebiedsgemiddelde*, *Middelpunt*), **10 dithering-algoritmen** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Blue Noise*, *Scanlines*) met randbescherming, Chroma Key-achtergrondverwijdering (vullend of globaal op origineel of gepixeld beeld) en Contrast/Verzadigingsafstemming.

### 6. Procedurele VFX & animatiegeneratoren

- **Vuur / VFX-generator**: Naadloos herhalend vuur, rook en plasma met voorinstellingen, dithering, wind-/turbulentieschuifregelaars, `Action Point` emitter-tracking en bakken naar een nieuwe laag met één klik.
- **Stoffysica FX (Cloth Physics FX)**: Animeer capes, vlaggen, banieren, haar en rokken met 5 voorinstellingen, interactieve pinplaatsing direct op de voorvertoning, wind-/golf-/windstootfysica, dynamische plooischaduw, paletuitlijning en naadloze lusbaking van `4/6/8/12/16` frames.
- **2.5D Licht- & Textuurengine**: Automatisch afgeschuinde en beschilderbare diepte-/reliëf-/kantelkaarten (`Raised`, `Flat`, `Deep`, `Glow`, `Tilt`), tot **4 versleepbare gekleurde lichten** strikt gekwantiseerd op het actieve palet, 5 procedurele micro-reliëftexturen (`Steen`, `Metaal`, `Hout`, `Baksteen`, `Schubben`) en naadloze geanimeerde lichtlussen `Static / Orbit / Sweep / Pulse`.
- **Sprite-botsende fysicadeeltjesgenerator**: 6 voorinstellingen (`Vonken`, `Regen`, `Sneeuw`, `Stof`, `Slijm`, `Gloed`), 4 emitters (`Punt`, `Lijn`, `Cirkel`, `Spriterand`), substap-pixelbotsing & oppervlaktenormaal-stuiteren tegen dekkende spritesilhouetten en vloer, 3-kleurige levensverlopen, paletuitlijning en naadloze lusbaking.
- **Gestileerde pixeltekst**: 3 ingebouwde pure-Rust pixel-perfect bitmaplettertypen (`Classic 5×7` met volledig Latijn & Cyrillisch, `Compact 3×5`, `Bold 7×7`), 5 stijlvoorinstellingen (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), verlopen met Bayer 2×2-dithering, omtrekken, slagschaduwen en optionele golfanimatie.
- **Procedurele animatiegeneratoren**: Maak *Treffersflits*, *Nabeeld*, *Automatische rust*, *Kleurcyclus* en *Grondschaduw* animaties rechtstreeks in de atlas.
- **Houwbooggenerator**: Synthetiseer vloeiende slagbogen voor slagwapens met instelbare boog, dikte en vervaging.
- **Canvas verschuiven met herhaling**: Verschuif canvaspixels horizontaal/verticaal met omloop en live voorvertoning voor naadloze tegels.

### 7. Nauwkeurige selectie, RotSprite & Scale2x

- **Selectiesuite**: Rechthoekige selectie, scanline non-zero winding veelhoeklasso, Toverstaf, Vergroten / Verkleinen / Rand (Cirkel, Vierkant, Ruit), Omkeren, Verwijderen en klembord kopiëren/knippen/plakken over frames heen.
- **Pixelveilige transformaties**: Willekeurige rotatiehoek via **RotSprite** of Nearest-Neighbor (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) plus **Scale2x** vergroting zonder vervaging.
- **Canvasergonomie**: Alfa vergrendelen, tijdelijk horizontaal spiegelen (<kbd>Alt</kbd>+<kbd>F</kbd>), linialen & hulplijnen (<kbd>Ctrl</kbd>+<kbd>R</kbd>) en **8-weg / diagonale symmetrie** naast `3×3`, Horizontale en Verticale tegelherhaling.

### 8. Pixelfilters, Live FX & experimenteel Pen-menu

- **Pixelfilters**: Kleurcurven (RGB + R/G/B-kanalen), Posteriseren, Verzadiging verwijderen (Luminantie Rec.709) en Spikkels verwijderen met realtime canvasvoorvertoning.
- **Live FX**: Kleur vervangen (<kbd>Shift</kbd>+<kbd>R</kbd>) met canvas-/paletpipetten, HSV-kleurcorrectie (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Automatische omtrekgenerator (Buiten/Binnen, Cirkel/Vierkant/Ruit-hoeken), 3×3 convolutiefilters (Vervagen, Verscherpen, Randdetectie, Reliëf) en 1-klik verdwaalde-pixels opschonen.
- **Pen-menu (Experimenteel)**: Netjes gescheiden bovenmenu voor tekentablet-drukdynamiek (Grootte / Dekking), penseelstabilisator en penseelvoorinstellingen.

### 9. Paletbeheer, personage-skins & kleurverlopen

- **25+ ingebouwde paletten**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 en meer.
- **Import & Export**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) en `.png`-stalen.
- **Personage-skins (Paletvariaties) & Verlopen**: Definieer benoemde skins (Standaard, Goud, Schaduw, enz.) met directe atlasbrede toewijzing, Opnieuw toewijzen aan palet met dithering en automatische 2-punts kleurverloopgeneratie.

### 10. Slimme atlas-packing, .aseprite-uitwisseling & game-engine export

- **Slimme Atlas-packer**: Lege randen bijsnijden, Power-of-Two (POT) afmetingen, randextrusie (voorkomt texture bleeding), **lege frames overslaan** en **identieke frames één keer opslaan** terwijl labels en slices nauwkeurig worden bijgewerkt.
- **Binaire `.aseprite` / `.ase` import & export**: Volledige uitwisseling van lagen, groepen, gekoppelde cellen, overvloeimodi, frameduur, labels en 9-slice delen (8-bit geïndexeerd en RGBA).
- **Engine- & asset-exports**: Pure-Rust **WebM-video-export** (`.webm` VP8-encoder met kwaliteits-/schaal-/FPS-voorinstellingen), Godot 4 `SpriteFrames` (`.tres`), standaard Sprite Sheet JSON, geanimeerde `GIF` (met achtergrondverwijdering), geanimeerde `APNG`, Windows `.ico` / `.cur` (met draaipunt-hotspots), PNG-reeks `.zip` en **Batch-export (.zip)** per animatielabel, laag of 9-slice onderdelen.
- **Sheet-snijder & Interactieve 9-Slice**: Detecteer automatisch framegrenzen uit ruwe sheets en test schaalbare 9-slice UI-kaders met 1-klik JSON-kopie.

### 11. Klassieke ergonomie, 35 thema's, 37 talen & herstel na crash

- **Opdrachtenpalet & aangepaste sneltoetsen**: Zoek elke actie via het Opdrachtenpalet, pas sneltoetsen aan met conflictbeveiliging en bekijk alle sneltoetsen in het gegroepeerde overzicht (<kbd>F1</kbd>).
- **Focusmodus & meerdere tabbladen**: Verberg alle zijpanelen met <kbd>Tab</kbd>, werk in meerdere geopende projecten in tabbladen en open recente bestanden vanaf het startscherm of `Bestand → Recent openen`.
- **35 thema's & 37 talen**: Studio Dark/Light, Systeemthema (synchroniseert automatisch lichte tijdlijn), CRT-terminals en retro console-/pc-thema's — allemaal WCAG AA-gecontroleerd — plus volledige native vertalingen in **37 talen**.
- **Automatisch opslaan & visuele geschiedenis**: Niet-blokkerende achtergrondopslag elke 45 seconden met crashherstel, atomaire companion-opslag en Visuele geschiedenis voor Ongedaan maken/Opnieuw.

### 12. Tilemap & Tileset Studio

- **Tweerichtings laagconversie**: Zet elke pixellaag om in een `8×8`, `16×16`, `24×24` of `32×32` tilemap en bak terug naar pixels (actieve of nieuwe laag) met volledige Undo-ondersteuning.
- **Live-gesynchroniseerde `Tegels`- & `Pixels`-modi**: Plaats, wis en kies tegels met `Spiegel H`, `Spiegel V` en `Roteer 90°`-transformaties in `Tegelmodus`, of schilder individuele tegelpixels in `Pixelmodus` om elke instantie op de hele kaart direct bij te werken.
- **Tileset-optimalisatie & export**: Dedupliceer tegels via **Duplicaten samenvoegen** (optioneel met gespiegelde/geroteerde symmetrieën), verwijder ongebruikte tegels via **Ongebruikte verwijderen**, kopieer compacte **Tilemap JSON** of bak het geoptimaliseerde **Tileset-sheet** naar een nieuwe laag.

### 13. Ingebouwde desktop MCP-server (40 AI-agenttools & PNG-visie)

OniAnvil beschikt over een ingebouwde lokale **Model Context Protocol (MCP)**-server (`Help → MCP-server (AI-agenten)...`) in desktopversies, waarmee AI-codeer- en kunstagenten (Claude, Cursor, Antigravity en elke MCP-client) geopende spriteprojecten veilig kunnen inspecteren, tekenen, animeren, filteren en exporteren.

- **Lokaal & veilig**: Bindt strikt aan `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), standaard uitgeschakeld, ondersteunt optionele **Bearer-token**-authenticatie, toont een live **Recente agentactiviteit**-auditlogboek, bevat een 1-klik **Kopieer MCP-configuratie JSON**-knop, draait een achtergrondbrug zodat agenten ook werken wanneer het venster niet gefocust is, en verpakt elke wijzigende tool in volledige **Undo/Redo**.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Categorie | Aantal | Geïmplementeerde MCP-tools |
|:---|:---:|:---|
| **Project, navigatie & geschiedenis** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Visie & pixelinspectie** | 3 | `render_frame_png` *(base64 PNG-afbeelding)*, `render_spritesheet_png` *(base64 PNG-atlas)*, `get_frame_pixels` |
| **Tekenprimitieven & pixelraster** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII-paletkunst)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Framebewerkingen & transformaties** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Lagen & overvloeien** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(zichtbaarheid, dekking, overvloeimodus, vergrendeling)*, `move_layer`, `merge_layer_down` |
| **Paletten** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filters, procedurele FX & tussenframes** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Draaipunt, sockets & export** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Besturing & sneltoetsen

> [!NOTE]
> Gebruik op macOS **<kbd>Command (⌘)</kbd>** overal waar hieronder **<kbd>Ctrl</kbd>** staat.

| Sneltoets | Gereedschap / Actie | Beschrijving |
|:---|:---|:---|
| <kbd>B</kbd> | **Potlood** | 1px nauwkeurig tekenen met optionele Pixel-Perfect modus |
| <kbd>E</kbd> | **Gum** | Pixels wissen naar transparant |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipet** | Kleur kiezen van canvas of referentieschets |
| <kbd>G</kbd> | **Vulemmer / Kleurverloop** | Schakelen tussen Vulemmer en Dither-verloop |
| <kbd>L</kbd> | **Lijn** | Rechte lijnen tekenen met live voorvertoning en Shift-vergrendeling |
| <kbd>C</kbd> | **Kromme** | 3-kliks kwadratische Bézier-curve |
| <kbd>U</kbd> | **Rechthoek** | Geometrische rechthoek en vierkant omlijnd of gevuld |
| <kbd>O</kbd> | **Ellips** | Geometrische ellips en cirkel omlijnd of gevuld |
| <kbd>D</kbd> | **Ditherpenseel** | Dambord-dithermatrixpatronen schilderen |
| <kbd>S</kbd> | **Schakeergereedschap** | Incrementeel Dodge / Burn schakeren langs paletverloop |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Spuitbus / Uitsmeren / Spreiden** | Pixelspray, voorvermenigvuldigd uitsmeren en stempels spreiden |
| <kbd>M</kbd> | **Rechthoekige selectie** | Rechthoekige gebiedsselectie met stippellijn |
| <kbd>Q</kbd> | **Lassoselectie** | Vrije veelhoekselectie |
| <kbd>W</kbd> | **Toverstaf** | Aangrenzende kleurgebieden selecteren |
| <kbd>P</kbd> | **Draaipunten** | Sprite-nulpunt en actiepunten plaatsen |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Focusmodus / Weergave spiegelen** | Zijpanelen verbergen (<kbd>Tab</kbd>) of canvasweergave spiegelen (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Kleuren omwisselen** | Voor- en achtergrondkleur omwisselen |
| <kbd>[</kbd> / <kbd>]</kbd> | **Penseelgrootte** | Penseelgrootte verkleinen / vergroten (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopiëren** | Geselecteerde pixels naar klembord kopiëren |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Knippen** | Geselecteerde pixels naar klembord knippen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Plakken** | Pixels van klembord in actief frame plakken |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Verwijderen** | Pixels binnen actieve selectie wissen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Alles selecteren** | Alle pixels in het actieve frame selecteren |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Deselecteren** | Actief selectiemasker wissen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Selectie omkeren** | Actief selectiemasker omkeren |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Frame dupliceren** | Actief frame in tijdlijn dupliceren |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Canvasgrootte** | 9-punts canvasformaat-dialoog openen |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Afspelen / Pauzeren** | Animatie afspelen in tijdlijn in-/uitschakelen |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Kleur vervangen** | Dialoog Kleur vervangen met live voorvertoning openen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Kleurcorrectie** | HSV Tint / Verzadiging / Contrast dialoog openen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Vrij roteren** | Willekeurige rotatiehoek (RotSprite) openen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Ongedaan maken** | Laatste penseelstreek of actie ongedaan maken |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Opnieuw** | Eerder ongedaan gemaakte actie opnieuw uitvoeren |
| <kbd>Space</kbd> + Slepen / Middelklik | **Canvas pannen** | Vloeiend oneindig pannen over het canvas |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Scrollwiel / <kbd>+</kbd> / <kbd>-</kbd> | **Zoomen** | Pixelscherp zoomen rond de muiscursor |
| <kbd>1</kbd> / <kbd>2</kbd> | **Weergavemodus** | Schakelen tussen Frameweergave (<kbd>1</kbd>) en Atlasweergave (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Canvas passend maken** | Actief frame automatisch centreren in werkruimte |
| <kbd>F1</kbd> | **Help** | Sneltoetsenoverzicht openen |

---

## Aan de slag

### Zelfstandige binaire bestanden

Download voorgecompileerde, zelfstandige binaire bestanden van **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** of installeer via **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Download `OniAnvil-1.5.0-windows-x86_64.zip`, pak uit en dubbelklik op `OniAnvil.exe`.
- **Linux**: Download `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portable) of installeer het `onianvil_1.5.0_amd64.deb` Debian/Ubuntu-pakket:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Download `OniAnvil-1.5.0-macos-universal.zip`, pak uit en sleep `OniAnvil.app` naar je map Programma's. Universeel binair bestand werkt native op zowel Apple Silicon (M1/M2/M3/M4) als Intel Macs.
- **Web**: Draai direct in je browser zonder installatie: **[WebAssembly-app starten](https://rbm13s.github.io/OniAnvil/app/?lang=nl)**.
  > [!WARNING]
  > De WebAssembly-build (browser) heeft de status **Experimenteel**. Vanwege browsersandbox-beperkingen, WebGL/WebGPU-verschillen en klembordbeperkingen kunnen er kleine grafische foutjes of prestatieverschillen optreden vergeleken met de native desktopversie. Voor productiewerk worden de native desktopbuilds sterk aanbevolen.

---

### Zelf compileren vanuit broncode

#### Vereisten
- **Rust Toolchain**: Installeer Rust (1.88+ aanbevolen) via [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux Build-afhankelijkheden** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Native Desktopversie compileren & starten
```bash
# Repository klonen
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Testsuite uitvoeren
cargo test

# Geoptimaliseerde release bouwen en starten
cargo run --release
```

#### 2. WebAssembly-versie compileren (via Trunk)
```bash
# wasm32-doel en Trunk-builder installeren
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Lokale ontwikkelserver met hot-reload starten
trunk serve

# Geoptimaliseerde release bouwen naar docs/app/
./build_wasm.sh        # Op Linux/macOS
./build_wasm.ps1       # Op Windows PowerShell
```

---

## Bestandsformaat & companion-architectuur

OniAnvil vermijdt propriëtaire binaire formaten. Elk project bestaat uit twee overzichtelijke, versiebeheer-vriendelijke bestanden:

```
my_character/
├── my_character.png            # Standaard PNG sprite sheet-atlas (te openen in elke engine of viewer)
└── my_character.onianvil.json   # Bijbehorend metadatabestand
```

Het `.onianvil.json`-bestand slaat op:
- Canvasraster-configuratie: frameafmetingen, aantal kolommen, aantal frames.
- Laaghiërarchie: spoornamen, laaggroepen, overvloeimodi, uitknipmaskers, dekking, zichtbaarheid, vergrendeling.
- Animatielabels: naam, begin-/eindframe-index, afspeelrichting (Vooruit, Achteruit, Pingpong), frameduur.
- Paletdefinities: actieve kleurstalen, benoemde skin-variaties, actieve skin-index.
- Referentieschets-status: afbeeldingspad, schaal, verschuiving, rotatie, dekking, laagmodus.
- Draaipunten: aangepaste actiepunten, wapenankers en botsingscentra.

---

## Bijdragen & dankwoord

Bijdragen, bugrapporten en functievoorstellen zijn van harte welkom!
1. Fork de repository op GitHub.
2. Maak een feature-branch aan: `git checkout -b feature/my-new-feature`.
3. Commit je wijzigingen: `git commit -am 'Add new pixel tool'`.
4. Push naar de branch: `git push origin feature/my-new-feature`.
5. Open een Pull Request.

### Dankwoord
- Startdemo-sprite **"Cat 2D Pixel Art"** gemaakt door **xzany** ([itch.io-projectpagina](https://xzany.itch.io/cat-2d-pixel-art)).
- Gebouwd met de fantastische GUI-bibliotheek **[egui](https://github.com/emilk/egui)** en het **[wgpu](https://wgpu.rs/)** grafische ecosysteem.
- Interface-pictogrammen geleverd door **[Font Awesome Free](https://fontawesome.com)** door @fontawesome (Pictogrammen: CC BY 4.0, Lettertypen: SIL OFL 1.1, Code: MIT-licentie).
- Meegeleverde retropaletten omvatten **DB8**, **DB16** en **DB32** gemaakt door **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)), en het klassieke **Windows 95 (256)**-palet.

---

## Licentie & disclaimer

Dit project is gelicentieerd onder de **[MIT-licentie](../LICENSE)**. Je bent vrij om OniAnvil te gebruiken, te wijzigen, te distribueren en te integreren in commerciële en persoonlijke game-ontwikkelingspijplijnen.

### Uitsluiting van garantie & beperking van aansprakelijkheid
> [!IMPORTANT]
> **OniAnvil** wordt **gratis** gedistribueerd op **"AS IS"**- en **"AS AVAILABLE"**-basis, zonder enige vorm van garantie, expliciet noch impliciet.
> 
> Onder geen enkele omstandigheid kunnen de auteur(s), auteursrechthebbenden of bijdragers aansprakelijk worden gesteld voor enige directe, indirecte, incidentele, speciale, exemplarische of gevolgschade (inclusief, maar niet beperkt tot, gegevensverlies, bestandsbeschadiging, hardwarestoring, winstderving of bedrijfsonderbreking) die op enigerlei wijze voortvloeit uit het gebruik of het niet kunnen gebruiken van deze software, zelfs indien gewezen op de mogelijkheid van dergelijke schade. Je aanvaardt alle verantwoordelijkheid en risico's voor het gebruik van dit programma.
