<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Pixel-Sprite- & Onion-Skin-Animationsstudio auf Basis spielbereiter Atlanten**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klassische-ergonomie-35-themes-37-sprachen--absturz-wiederherstellung)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#erste-schritte)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=de)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 OniAnvil im Browser testen (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=de)** *(⚠️ Experimentelle Version: WebGL/WASM-Einschränkungen und Fehler möglich)* • **[🌐 Offizielle Dokumentations-Website](https://rbm13s.github.io/OniAnvil/de.html)**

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
**Deutsch** •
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

## Inhaltsverzeichnis

- [Einführung](#einführung)
- [Kernfunktionen auf einen Blick](#kernfunktionen-auf-einen-blick)
- [Screenshots & Visuelle Tour](#screenshots--visuelle-tour)
- [Umfassende Werkzeugreferenz (18 Werkzeuge)](#umfassende-werkzeugreferenz-18-werkzeuge)
- [Funktionale Dokumentation](#funktionale-dokumentation)
  - [1. Atlas-basierte Architektur & Offene Speicherung](#1-atlas-basierte-architektur--offene-speicherung)
  - [2. Ebenengruppen, 16 Mischmodi, Schnittmasken & Zeitleiste](#2-ebenengruppen-16-mischmodi-schnittmasken--zeitleiste)
  - [3. Echtzeit-Live-Vorschau & Vollbildmodus](#3-echtzeit-live-vorschau--vollbildmodus)
  - [4. Zwiebelschalen (Onion Skinning) & Zwischenbild-Erzeugung](#4-zwiebelschalen-onion-skinning--zwischenbild-erzeugung)
  - [5. Referenzebene & Skizze in Sprite umwandeln](#5-referenzebene--skizze-in-sprite-umwandeln)
  - [6. Prozedurale VFX- & Animations-Generatoren](#6-prozedurale-vfx---animations-generatoren)
  - [7. Präzise Auswahl, RotSprite & Scale2x](#7-präzise-auswahl-rotsprite--scale2x)
  - [8. Pixelfilter, Live-FX & Experimentelles Stift-Menü](#8-pixelfilter-live-fx--experimentelles-stift-menü)
  - [9. Palettenverwaltung, Charakter-Skins & Farbverläufe](#9-palettenverwaltung-charakter-skins--farbverläufe)
  - [10. Intelligentes Atlas-Packing, .aseprite-Austausch & Engine-Export](#10-intelligentes-atlas-packing-aseprite-austausch--engine-export)
  - [11. Klassische Ergonomie, 35 Themes, 37 Sprachen & Absturz-Wiederherstellung](#11-klassische-ergonomie-35-themes-37-sprachen--absturz-wiederherstellung)
  - [12. Tilemap- & Tileset-Studio](#12-tilemap---tileset-studio)
  - [13. Integrierter Desktop-MCP-Server (40 KI-Agenten-Tools & PNG-Vision)](#13-integrierter-desktop-mcp-server-40-ki-agenten-tools--png-vision)
- [Steuerung & Tastenkürzel](#steuerung--tastenkürzel)
- [Erste Schritte](#erste-schritte)
  - [Fertige Binärdateien](#fertige-binärdateien)
  - [Aus dem Quellcode kompilieren](#aus-dem-quellcode-kompilieren)
- [Dateiformat & Begleitarchitektur](#dateiformat--begleitarchitektur)
- [Mitwirken & Danksagungen](#mitwirken--danksagungen)
- [Lizenz & Haftungsausschluss](#lizenz--haftungsausschluss)

---

## Einführung

**OniAnvil** (*von **Oni**on-Skinning + **Anvil** Sprite Forge*) ist ein schnelles Open-Source-Studio für Pixel-Art und Sprite-Animationen, geschrieben in Rust. Es läuft nativ mit Hardware-Beschleunigung (`wgpu`) auf Windows, Linux und macOS Universal sowie ohne Installation direkt in modernen Browsern über WebAssembly (`glow`).

Die meisten Sprite-Editoren behandeln Animationen als isolierte Ebenen, die vor dem Einsatz in einer Game-Engine erst zusammengeführt, zerschnitten und neu gepackt werden müssen. **OniAnvil arbeitet Atlas-zuerst:** Die Spritesheet-Textur (`atlas_rgba`) ist die primäre Quelle der Wahrheit. Einzelbilder, Ebenengruppen, Mischmodi, Animations-Tags, 9-Slice-Ränder und Gameplay-Aktionspunkte bleiben jederzeit mit dem Atlas synchronisiert.

## Kernfunktionen auf einen Blick

- **Klassische, ablenkungsfreie Oberfläche**: Vertrautes Workspace-Layout (18 Symbol-Werkzeuge links, Leinwand in der Mitte, Live-Vorschau & Palette rechts, Mehrspur-Zeitleiste unten), <kbd>Tab</kbd> Fokus-Modus, durchsuchbare **Befehlspalette** und vollständige Tastenbelegung mit Konflikterkennung.
- **Schnell, leichtgewichtig & überall**: Sofortiger nativer Rust-Start, inkrementelles Pixel-Perfect-Rendering, **Windows / Linux (`.tar.gz` & `.deb`) / macOS Universal / Browser (WASM)**, **37 native Sprachen** und **35 WCAG-AA-geprüfte Themes**.
- **Zwiebelschalen (Onion Skinning) & Zwischenbilder**: Mehrbild-Geisterbilder (Vorher-/Nachher-Einfärbung, Deckkraft-Abfall, Schleifenumbruch) kombiniert mit **4 Interpolationsmodi** (*Pixel Flow*, *Coherent Motion*, *Dither Morph*, *Cross Dissolve*).
- **Referenzebene & Flexibler Skizzen-Rasterizer**: PNG/JPEG/WebP-Vorlagen nachzeichnen (`1:1 Pixel`, Skalierung, Drehung, Deckkraft) oder Konzept-/KI-Grafiken mit **7 Sampling-Modi**, **10 Dithering-Algorithmen** und Chroma-Key-Hintergrundentfernung direkt in scharfe Pixel-Sprites umwandeln.
- **Prozedurale VFX-, 2.5D-Licht- & Physik-Generatoren**: Nahtlos schleifender **Feuer- / VFX-Generator** (mit Aktionspunkt-Tracking), **Stoffphysik-FX**, **2.5D-Licht- & Textur-Engine** (bemalbare Tiefen-/Glüh-/Neigungskarten & bis zu 4 palettengebundene Farblichter), **Sprite-kollidierende Physik-Partikel**, **Stilisierter Pixeltext**, **Schlagbogen**, *Trefferblitz*, *Nachbild*, *Auto-Idle*, *Farbzyklus*, *Bodenschatten* und **Versatz mit Umbruch** mit Live-Vorschau.
- **Tilemap- & Tileset-Studio**: Pixelebenen in Tilemaps und zurück umwandeln, zwischen `Tiles`- und `Pixel`-Modus umschalten (Änderungen an Tile-Pixeln aktualisieren alle Instanzen live), Tile-Pinsel spiegeln/drehen (`H`/`V`/`90°`), Tiles deduplizieren (`Duplikate zusammenführen` mit Symmetrieabgleich, `Unbenutzte entfernen`) und Tileset-Sheets oder JSON exportieren.
- **Profi-Ebenenstapel, `.aseprite`-Austausch & WebM-Export**: Verschachtelte **Ebenengruppen**, **16 Mischmodi**, **Schnittmasken**, bildweise **Cel-Deckkraft**, binärer `.aseprite` / `.ase` **Import & Export**, reiner Rust-**WebM-Videoexport**, intelligentes Atlas-Deduplizieren, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` und Stapel-Export als `.zip`.
- **Integrierter Desktop-MCP-Server (40 KI-Tools)**: Lokaler `127.0.0.1:7842/mcp` Model-Context-Protocol-Server mit **40 Tools**, **PNG-Vision**, Hintergrund-Bridge, optionaler Bearer-Token-Authentifizierung und vollständigem Rückgängig/Wiederholen, damit KI-Agenten (Claude, Cursor, Antigravity) Sprites sicher prüfen, zeichnen, animieren und exportieren können.
- **Eingebaute Sicherheit**: Nicht-blockierende **45-Sekunden-Hintergrund-Autosave** mit Absturz-Wiederherstellung, atomares Speichern (`.png` + `.onianvil.json`), Multi-Tab-Dokumente und **Verlauf** (Visuelle Historie) für Rückgängig/Wiederholen.

---

## Screenshots & Visuelle Tour

> 🎬 **Video-Demos online ansehen:** Interaktive HTML5-Player für alle 8 Workflow-, Werkzeug- und Generator-Demos sind unter **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** verfügbar (oder direkt im Ordner [`video/`](video)):
> [Workflow & Zwiebelschalen](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Skizze in Sprite umwandeln](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Zwischenbilder](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Feuer-VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Schlagbogen](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Prozedurale Animationen](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 Kacheln & Symmetrie](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézier-Kurve](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Hauptleinwand & Studio-Arbeitsbereich
*Hochleistungsfähiger Pixel-Arbeitsbereich mit hardwarebeschleunigtem Viewport, Mehrspur-Zeitleiste, Echtzeit-Live-Vorschau, Palettenfeldern und präzisen Werkzeugleisten.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil Hauptarbeitsbereich Dunkel" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil Hauptarbeitsbereich Hell" width="950" />
</p>

<br/><br/>

### 2. Mehrspur-Animationszeitleiste
*Nichtlineare Mehrspur-Zeitleiste mit gestapelten Ebenenreihen (`V1, V2...`), verknüpften Einzelbild-Cels (`🔗`), Halte-Multiplikatoren und farbcodierten Animations-Tags.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil Mehrspur-Zeitleiste" width="950" />
</p>

<br/><br/>

### 3. Präzisionswerkzeuge & Aktionsleiste
*Komplettes 18-Werkzeuge-Set mit 1-spaltigem und 2-spaltigem Dock-Modus (`34×28` Icon-Buttons mit Tooltips), ergänzt durch eine aufgeräumte Kontextleiste für Pinselgröße, Pixelgenau, Alpha sperren, Symmetrie (Horiz., Vert., Quad, Diagonal, 8×) und Ansichtsmodi.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil Aktionsleiste" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil 2-Spalten-Werkzeuge" />
</p>

<br/><br/>

### 4. Echtzeit-Live-Animation & Vollbild-Vorschau
*Dediziertes Live-Wiedergabe-Dock mit Tag-Filterung, Rückwärts-/Ping-Pong-Modi, variabler FPS, Zoom-/Scroll-Steuerung und Vollbild-Sprite-Vorschau (`Einpassen` / Zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil Live-Vorschau" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil Live-Vorschau Zoom" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Vollbild-Sprite-Vorschau" />
</p>

<br/><br/>

### 5. Palettenverwaltung, Swaps & Farbverläufe
*Umfassende Farb-Engine mit Vordergrund-/Hintergrund-Farbfeldern, automatischer Zweipunkt-Farbverlaufserstellung und benannten Paletten-Skins.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil Palette und Swaps" />
</p>

<br/><br/>

### 6. Referenzskizze nachzeichnen & „Skizze in Sprite umwandeln“
*Konzeptskizzen oder Fotos als Unter-/Überlagerung laden – mit Transformationssteuerung, intelligentem Farb-Sampling mit Paletten-Einrasten und Mehrbild-Zwiebelschalen.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil Skizze und Zwiebelschalen" />
</p>

<br/>

#### Skizze in Sprite umwandeln (Konzept- & KI-Art-Rasterizer)
*Wandeln Sie Referenzskizzen und KI-Grafiken direkt in scharfe Pixel-Sprites um – mit 7 präzisen Sampling-Algorithmen (Dominant, Median, Kontrastpriorität, Max. Chroma, Gauß, Flächenmittelwert, Mittelpunkt), 10 Dithering-Modi (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Blaues Rauschen, Scanlines) mit Konturenschutz und Chroma-Key-Hintergrundentfernung (für pixeliertes Sprite und Originalskizze).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Skizze in Sprite umwandeln Dialog" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Skizze umwandeln Live-Vorschau" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Sampling-Modi" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 Dithering-Modi" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Hintergrundentfernung & Farbfeinabstimmung" />
</p>

<br/><br/>

### 7. Drehpunkte & Aktionspunkte
*Legen Sie den Sprite-Ursprung und benannte Gameplay-Punkte (Waffenanker, Projektil-Emitter, Kopf, Fußschritt) mit interaktiven Leinwand-Gizmos fest.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil Drehpunkt und Aktionspunkte" />
</p>

<br/><br/>

### 8. Spritesheet-Slicer, 9-Grid-Skalierer & Interaktive 9-Slice-Vorschau
*Automatische Sprite-Grenzerkennung, 9-Slice-UI-Randkonfiguration und interaktive 9-Slice-Größenänderungsvorschau mit Ein-Klick-JSON-Kopie.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil Spritesheet-Slicer" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Slice-Editor" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktive 9-Slice-Vorschau" />
</p>

<br/><br/>

### 9. Echtzeit-Bild-FX & Pixelfilter (mit Live-Vorschau)
*Alle Effektdialoge bieten Live-Leinwandvorschau, interaktive Pipetten, Pixelfilter (Kurven/Tontrennung/Entsättigen/Entflecken) und zerstörungsfreies Abbrechen.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Pixelfilter" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Umriss-Generator" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Farbe ersetzen" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Farbton Sättigung Kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matrix-Filter" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Auf Palette abbilden" />
</p>

<br/><br/>

### 10. Prozedurale VFX- & Animations-Generatoren
*Erzeugen Sie nahtlos schleifendes Feuer/Rauch/Plasma mit Aktionspunkt-Tracking, Trefferblitz / Nachbild / Auto-Idle / Farbzyklus / Bodenschatten, Schlagbögen und Versatz mit Umbruch mit Live-Vorschau.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Feuer- / VFX-Generator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Prozedurale Animations-Generatoren" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Schlagbogen-Generator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Versatz mit Umbruch" />
</p>

<br/><br/>

### 11. Leinwandraster & Hintergrundmodi
*Wechseln Sie nahtlos zwischen Pixelrastern, Kachelrastern, dunklem Schachbrett, hellem Schachbrett und benutzerdefinierten Vollton-Hintergrundfarben.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Raster und dunkles Schachbrett" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Helles Schachbrett" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Benutzerdefinierter Vollton-Hintergrund" />
</p>

<br/><br/>

### 12. Projekt-Assistent (Neues Projekt)
*Konfigurieren Sie Leinwandmaße, Einzelbilder und Spaltenraster beim Start und wählen Sie aus über 20 authentischen Retro-Paletten.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Neues Projekt Assistent" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Neues Projekt Paletten" />
</p>

<br/><br/>

### 13. 35 Authentische Retro- & Moderne Themes
*Enthält visuelle Farbpunkt-Swatches im DaisyUI-Stil, kompaktes scrollbares Dropdown, Studio Dark, Studio Light, CRT Amber/Green/Cyan, klassische Konsolen (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) und Designer-Themes.*
<p align="center">
  <img src="screenshots/themes.png" alt="Themes-Menü" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT Bernstein Theme" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX Theme" />
</p>

<br/><br/>

### 14. Menüsystem, Befehlspalette & Konfigurierbare Tastenkürzel
*Kompakte, symbolbündige Hauptmenüs (`Datei`, `Bearbeiten`, `Auswahl`, `Filter`, `Stift`, `Generieren`, `Ansicht`, `Sprache`, `Hilfe`), durchsuchbare Befehlspalette, vollständige Hotkey-Anpassung mit Konfliktschutz und gruppierte Übersicht aller Tastenkürzel.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Datei-Menü" />
  <img src="screenshots/edit_menu.png" alt="Bearbeiten-Menü" />
  <img src="screenshots/select_menu.png" alt="Auswahl-Menü" />
  <img src="screenshots/filters_menu.png" alt="Filter-Menü" />
  <img src="screenshots/pen_menu.png" alt="Stift-Menü (Experimentell)" />
  <img src="screenshots/generate_menu.png" alt="Generieren-Menü" />
  <img src="screenshots/view_menu.png" alt="Ansicht-Menü" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Befehlspalette" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Tastenkürzel konfigurieren" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Tastenkombinationen Hilfe-Fenster" />
</p>

<br/><br/>

### 15. 9-Grid-Leinwandgröße ändern (Anker-Fixierung)
*Interaktives 9-Punkt-Richtungsankerraster (<kbd>Strg</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) zum Erweitern oder Zuschneiden der Leinwand, wobei Pixelinhalte an jedem Quadranten oder der Mitte fixiert werden können.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9-Grid-Leinwandgröße ändern" />
</p>

<br/><br/>

### 16. Zwischenbilder-Erzeugung & Bewegungssynthese
*Synthetisieren Sie Zwischenbilder mit 4 spezialisierten Bewegungsalgorithmen (Pixel Flow Vektorverschiebung, Coherent Motion Cluster-Tracking, Dither Morphing, Cross Dissolve) samt Live-Wiedergabevorschau.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Zwischenbilder-Generator Dialog" />
</p>

</div>

---

## Umfassende Werkzeugreferenz (18 Werkzeuge)

OniAnvil umfasst 18 präzise Zeichen-, Pinsel-, Form-, Auswahl- und Metadaten-Werkzeuge. Icons werden über das Open-Source-Paket **Font Awesome Free** dargestellt *(Icons: CC BY 4.0, Schriftarten: SIL OFL 1.1)*.

| Werkzeug | Icon | Kürzel | Pinselgröße | Pixelgenau | Beschreibung |
|:---|:---:|:---:|:---:|:---:|:---|
| **Bleistift** | ✏️ | <kbd>B</kbd> | 1..32 px | Ja | Primäres Zeichenwerkzeug mit inkrementeller **Pixel-Perfect**-Eckenbereinigung, benutzerdefinierten Auswahl-Stempeln (<kbd>Strg</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) und Stempeldrehung. |
| **Radiergummi** | 🧹 | <kbd>E</kbd> | 1..32 px | Ja | Löscht Pixel zurück zu Transparenz (`[0, 0, 0, 0]`), unterstützt Pixel-Perfect bei 1px und Rechtsklick-Farbersatz. |
| **Pipette** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Nein | Linksklick wählt Primärfarbe; Rechtsklick wählt Sekundärfarbe von Leinwand, Ebenen oder Referenzskizze. |
| **Füllwerkzeug** | 🪣 | <kbd>G</kbd> | k. A. | Nein | Warteschlangen-basiertes BFS-Füllen mit einstellbarer Farbtoleranz (`0..=255`) und Auswahlbegrenzung. |
| **Farbverlauf** | 🌈 | <kbd>G</kbd> *(Umschalten)* | k. A. | Nein | Lineare, radiale und winkelförmige Verläufe zwischen Primär- und Sekundärfarbe mit Presets und Bayer-/Dithering-Optionen. |
| **Linie** | 📏 | <kbd>L</kbd> | 1..16 px | Nein | Bresenham-Linienwerkzeug mit Live-Vorschau und <kbd>Umschalt</kbd>-Achsenrastung (45°/90°). |
| **Kurve** | 〰️ | <kbd>C</kbd> | 1..16 px | Ja | Quadratische 3-Klick-Bézierkurve (Pixel-Perfect bei 1px unterstützt). |
| **Rechteck** | ⬜ | <kbd>U</kbd> | 1..16 px | Nein | Umrissene oder gefüllte Rechtecke. <kbd>Umschalt</kbd> gedrückt halten für 1:1-Quadrat. |
| **Kreis / Ellipse** | ⭕ | <kbd>O</kbd> | 1..16 px | Nein | Mittelpunkt-Ellipsen und -Kreise. <kbd>Umschalt</kbd> gedrückt halten für exakten Kreis. |
| **Dither-Pinsel** | 🏁 | <kbd>D</kbd> | 1..32 px | Nein | Malt abwechselnde Schachbrett-Dither-Muster zwischen Vorder- und Hintergrundfarbe. |
| **Schattierung** | 🌓 | <kbd>S</kbd> | 1..32 px | Nein | Inkrementelles Aufhellen (Dodge) und Abdunkeln (Burn) entlang aktiver Palettenverläufe. |
| **Sprühdose** | 💨 | <kbd>Y</kbd> | 1..32 px | Nein | Zufälliges Pixelsprühen mit einstellbarer Dichte/Radius und Unterstützung für gekachelten Umbruch. |
| **Wischfinger** | 👆 | <kbd>K</kbd> | 1..32 px | Nein | Prämultipliziertes Alpha-sicheres Pixelverwischen ohne dunkle Randartefakte. |
| **Streupinsel** | ✨ | <kbd>J</kbd> | 1..32 px | Nein | Streut Pinselabdrücke oder erfasste benutzerdefinierte Stempel mit Jitter und Drehung. |
| **Rechteckauswahl** | ⬚ | <kbd>M</kbd> | k. A. | Nein | Rechteckiger Auswahlrahmen mit animierten Laufameisen, Hinzufügen/Abziehen/Schneiden-Modi und Drag-Verschieben. |
| **Lasso-Auswahl** | ➰ | <kbd>Q</kbd> | k. A. | Nein | Freihand-Polygonlasso mit bildbeschnittener Scanline-Füllung über selbstschneidende Schleifen. |
| **Zauberstab** | 🪄 | <kbd>W</kbd> | k. A. | Nein | Zusammenhängende oder globale Farbauswahl mit einstellbarer RGB-Toleranz. |
| **Drehpunkt** | 🎯 | <kbd>P</kbd> | k. A. | Nein | Interaktive Platzierung von Sprite-Ursprung (`0..=fw`, `0..=fh`) und benannten Aktionspunkten (`weapon`, `head`, `emitter` usw.). |

---

## Funktionale Dokumentation

### 1. Atlas-basierte Architektur & Offene Speicherung

In OniAnvil repräsentiert der Master-Texturatlas (`atlas_rgba`) die echte Spritesheet-Textur, wie sie von Ihrer Game-Engine geladen wird:
- **Einzelbild-Modus (`1`)**: Fokussiert auf ein einzelnes aktives Animationsbild und aktualisiert dessen Zelle im Atlas sofort.
- **Atlas-Modus (`2`)**: Zeigt das gesamte Spritesheet-Raster für Makro-Ausrichtung und Stapelbearbeitungen.
- **Duale Begleitspeicherung**: Projekte werden als verlustfreie Standard-`.png`-Spritesheets plus eine kompakte `.onianvil.json`-Begleitdatei gespeichert, die Ebenengruppen, Mischmodi, Tags, Halte-Multiplikatoren, Drehpunkte, 9-Slice-Ränder und Paletten-Skins enthält.
- **9-Grid-Leinwandgröße, Neu anordnen & Auto-Zuschneiden**: Leinwand vergrößern oder zuschneiden mit Verankerung an 9 Quadranten (<kbd>Strg</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), Rastermaße neu aufteilen oder leere Ränder über `Bearbeiten` automatisch zuschneiden.

### 2. Ebenengruppen, 16 Mischmodi, Schnittmasken & Zeitleiste

Die untere Zeitleiste verbindet NLE-Spuren mit professioneller Compositing-Steuerung:
- **Ebenengruppen & Hierarchie**: Ebenen in einklappbare Ordner mit Ein-/Ausrück-Steuerung organisieren.
- **16 Mischmodi, Schnittmasken & Cel-Deckkraft**: Mischen mit Normal, Multiplizieren, Negativ multiplizieren, Ineinanderkopieren, Abdunkeln, Aufhellen, Farbig abwedeln, Farbig nachbelichten, Hartes Licht, Weiches Licht, Differenz, Ausschluss, Farbton, Sättigung, Farbe und Luminanz; Ebenen auf die darunterliegende Ebene beschneiden; und bildweise Cel-Deckkraft einstellen, ohne Spuren zu duplizieren.
- **Spur- & Bildsteuerung**: Sichtbarkeit, Bearbeitungssperre, Nach unten zusammenführen, Halte-Multiplikatoren (`2×`, `3×`), verknüpfte Einzelbilder (`🔗`), farbcodierte Animations-Tags (`idle`, `walk`, `attack`) und Vorwärts-/Rückwärts-/Ping-Pong-Wiedergabe (`1..=120` FPS).

### 3. Echtzeit-Live-Vorschau & Vollbildmodus

- **Live-Vorschau-Dock**: Spielt Animationen unabhängig vom Leinwand-Zoom/Pan ab – mit Tag-Filterung, variabler Geschwindigkeit, Zoom-/Scroll-Steuerung und synchronisierten Hintergründen (Dunkles/Helles Schachbrett, Benutzerdefinierter Vollton oder Magenta `#FF00FF`).
- **Vollbild-Sprite-Vorschau**: Ablenkungsfreies Modal zur Überprüfung von Silhouette und Animationstiming im Vollbild mit `Einpassen` / Zoom.

### 4. Zwiebelschalen (Onion Skinning) & Zwischenbild-Erzeugung

- **Erweiterte Zwiebelschalen**: Unabhängige Einfärbung vorheriger/nächster Bilder, konfigurierbare Deckkraft-Abfallkurven, Schleifenumbruch zwischen Bild 1 und letztem Bild sowie <kbd>Leertaste</kbd>-Schnellblick.
- **Zwischenbilder einfügen (Experimentell)**: Synthetisieren Sie Zwischenbilder zwischen zwei Schlüsselposen mit **4 Bewegungsalgorithmen**:
  - **Pixel Flow** (Vektorverschiebungs-Trajektorien),
  - **Coherent Motion** (starres Cluster-Tracking zum Erhalt solider Silhouetten),
  - **Dither Morph** (geordneter Bayer-Übergang),
  - **Cross Dissolve** (weiche Alpha-Überblendung),
  mit Bidirektional / Vorwärts / Rückwärts, Aktiv- oder Alle-Ebenen-Bereich und interaktiver Wiedergabevorschau.

### 5. Referenzebene & Skizze in Sprite umwandeln

- **Referenzebene**: PNG-, JPEG- oder WebP-Vorlagen als Unter- oder Überlagerung laden – mit Zoom, Versatz, Drehung, Deckkraft, `1:1 Pixel`-Schalter und Pipetten-Aufnahme mit Paletten-Einrasten.
- **Skizze in Sprite umwandeln**: Konzept- oder KI-Grafiken in scharfe Pixel-Sprites konvertieren mit **7 Sampling-Modi** (*Dominant*, *Median*, *Kontrastpriorität*, *Max. Chroma*, *Gauß*, *Flächenmittelwert*, *Mittelpunkt*), **10 Dithering-Algorithmen** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Blaues Rauschen*, *Scanlines*) mit Konturenschutz, Chroma-Key-Hintergrundentfernung (Füllen oder Global auf Original oder pixelierter Quelle) und Kontrast-/Sättigungsanpassung.

### 6. Prozedurale VFX- & Animations-Generatoren

- **Feuer- / VFX-Generator**: Nahtlos schleifendes Feuer, Rauch und Plasma mit Presets, Dithering, Wind-/Turbulenz-Reglern, `Aktionspunkt`-Emitter-Tracking und Ein-Klick-Übernahme in eine neue Ebene.
- **Stoffphysik-FX**: Animieren Sie Umhänge, Flaggen, Banner, Haare und Röcke mit 5 Presets, interaktiver Pin-Platzierung direkt in der Vorschau, Wind-/Wellen-/Böen-Physik, dynamischer Faltenschattierung, Paletten-Einrasten und nahtlosem `4/6/8/12/16`-Frame-Loop-Baking.
- **2.5D-Licht- & Textur-Engine**: Automatisch abgeschrägte und bemalbare Tiefen-/Relief-/Neigungskarten (`Erhaben`, `Flach`, `Tief`, `Glühen`, `Neigung`), bis zu **4 verschiebbare Farblichter** streng auf die aktive Palette quantisiert, 5 prozedurale Mikro-Relieftexturen (`Stein`, `Metall`, `Holz`, `Ziegel`, `Schuppen`) und nahtloses `Statisch / Orbit / Schwenk / Puls`-Lichtschleifen-Baking.
- **Sprite-kollidierender Physik-Partikel-Generator**: 6 Presets (`Funken`, `Regen`, `Schnee`, `Staub`, `Schleim`, `Glut`), 4 Emitter (`Punkt`, `Linie`, `Kreis`, `Sprite-Kante`), Sub-Step-Pixelkollision & Oberflächennormalen-Abprall an undurchsichtigen Sprite-Silhouetten und Boden, 3-Farben-Lebensverläufe, Paletten-Einrasten und nahtloses Loop-Baking.
- **Stilisierter Pixeltext**: 3 integrierte reine Rust-Bitmap-Schriften (`Klassik 5×7` mit vollem Latein & Kyrillisch, `Kompakt 3×5`, `Fett 7×7`), 5 Stil-Presets (`Arcade Gold`, `RPG-Dialog`, `Cyber Neon`, `Schadens-Pop`, `Stein Gravur`), Verläufe mit Bayer-2×2-Dithering, Umrisse, Schlagschatten und optionale Wellenanimation.
- **Prozedurale Animations-Generatoren**: Erzeugen Sie *Trefferblitz*, *Nachbild*, *Auto-Idle*, *Farbzyklus* und *Bodenschatten* direkt in den Atlas.
- **Schlagbogen-Generator**: Synthetisieren Sie dynamische Nahkampfwaffen-Schlagbögen mit einstellbarem Schwung, Dicke und Ausblenden.
- **Versatz mit Umbruch**: Verschieben Sie Leinwandpixel horizontal/vertikal mit Umbruch und Live-Vorschau für nahtlose Kacheln.

### 7. Präzise Auswahl, RotSprite & Scale2x

- **Auswahl-Suite**: Rechteckauswahl, Scanline-Polygonlasso, Zauberstab, Erweitern / Verkleinern / Rahmen (Kreis, Quadrat, Raute), Umkehren, Löschen und bildübergreifendes Kopieren/Ausschneiden/Einfügen.
- **Pixelsichere Transformationen**: Freie Drehung über **RotSprite** oder Nächster Nachbar (<kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>R</kbd>) sowie **Scale2x**-Hochskalierung ohne Unschärfe.
- **Leinwand-Ergonomie**: Alpha sperren, temporäre horizontale Ansichtsspiegelung (<kbd>Alt</kbd>+<kbd>F</kbd>), Lineale & Hilfslinien (<kbd>Strg</kbd>+<kbd>R</kbd>) sowie **8-fach- / Diagonalsymmetrie** neben `3×3`, Horizontal- und Vertikal-Kachelumbruch.

### 8. Pixelfilter, Live-FX & Experimentelles Stift-Menü

- **Pixelfilter**: Kurven (RGB + R/G/B-Kanäle), Tontrennung, Entsättigen (Luminanz Rec.709) und Entflecken mit Echtzeit-Leinwandvorschau.
- **Live-FX**: Farbe ersetzen (<kbd>Umschalt</kbd>+<kbd>R</kbd>) mit Leinwand-/Palettenpipette, HSV-Farbanpassung (<kbd>Strg</kbd>+<kbd>U</kbd>), Auto-Umriss-Generator (Außen/Innen, Kreis/Quadrat/Raute), 3×3-Faltungsmatrizen (Weichzeichnen, Schärfen, Kantenerkennung, Prägen) und Ein-Klick-Bereinigung von Einzelpixeln.
- **Stift-Menü (Experimentell)**: Sauber getrenntes Hauptmenü für Tablet-Druckdynamik (Größe / Deckkraft), Pinsel-Stabilisator-Regler + Zahleneingabe und Pinsel-Presets.

### 9. Palettenverwaltung, Charakter-Skins & Farbverläufe

- **25+ Integrierte Paletten**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 und mehr.
- **Import & Export**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) und `.png`-Farbfelder.
- **Charakter-Skins (Paletten-Swaps) & Verläufe**: Benannte Skins (Standard, Gold, Schatten usw.) mit sofortiger Atlas-Neufärbung, Auf Palette abbilden mit Dithering und automatische Zweipunkt-Farbverlaufserstellung.

### 10. Intelligentes Atlas-Packing, .aseprite-Austausch & Engine-Export

- **Intelligenter Atlas-Packer**: Leere Ränder beschneiden, Zweierpotenz-Größen (POT), Rand-Extrusion (verhindert Texturbluten), **leere Einzelbilder überspringen** und **identische Bilder nur einmal speichern**, während Tags und Slices exakt neu zugeordnet werden.
- **Binärer `.aseprite` / `.ase` Import & Export**: Verlustfreier Austausch von Ebenen, Gruppen, verknüpften Cels, Mischmodi, Bilddauern, Tags und Slices (8-Bit indiziert und RGBA).
- **Engine- & Asset-Exporte**: Reiner Rust-**WebM-Videoexport** (`.webm`-VP8-Encoder mit Qualitäts-/Skalierungs-/FPS-Presets), Godot 4 `SpriteFrames` (`.tres`), Standard-Spritesheet-JSON, animiertes `GIF` (mit Hintergrund-Disposal), animiertes `APNG`, Windows `.ico` / `.cur` (mit Drehpunkt-Hotspots), PNG-Sequenz `.zip` und **Stapel-Export (.zip)** nach Animations-Tag, Ebene oder 9-Slice-Teilen.
- **Spritesheet-Slicer & Interaktives 9-Slice**: Bildgrenzen automatisch aus Roh-Sheets erkennen und skalierbare 9-Slice-UI-Boxen mit Ein-Klick-JSON-Export testen.

### 11. Klassische Ergonomie, 35 Themes, 37 Sprachen & Absturz-Wiederherstellung

- **Befehlspalette & Eigene Tastenkürzel**: Jede Aktion über die Befehlspalette suchen, Kürzel mit Konfliktschutz neu belegen und alle Bindungen im gruppierten Tastenkürzel-Modal (<kbd>F1</kbd>) prüfen.
- **Fokus-Modus & Multi-Tab**: Alle Docks mit <kbd>Tab</kbd> ausblenden, in Tabs an mehreren offenen Projekten arbeiten und über Startbildschirm oder `Datei → Zuletzt geöffnet` auf letzte Dateien zugreifen.
- **35 Themes & 37 Sprachen**: Studio Dark/Light, System (automatische helle Zeitleiste), CRT-Terminals und Retro-Konsolen-/PC-Themes — alle WCAG-AA-kontrastgeprüft — plus vollständige native UI-Übersetzungen in **37 Sprachen**.
- **Autosave & Verlauf**: Nicht-blockierende 45-Sekunden-Hintergrund-Autosave mit Absturz-Wiederherstellung, atomarem Begleitdatei-Schreiben und visuellem Verlauf für Rückgängig/Wiederholen.

### 12. Tilemap- & Tileset-Studio

- **Zwei-Wege-Ebenenkonvertierung**: Wandeln Sie jede Pixelebene in eine `8×8`-, `16×16`-, `24×24`- oder `32×32`-Tilemap um und backen Sie sie mit vollständigem Rückgängig zurück in Pixel (aktive oder neue Ebene).
- **Live-synchronisierte `Tiles`- & `Pixel`-Modi**: Platzieren, löschen und wählen Sie Tiles mit `Horizontal spiegeln`, `Vertikal spiegeln` und `90° drehen` im `Tiles-Modus`, oder bemalen Sie einzelne Tile-Pixel im `Pixel-Modus`, um alle Instanzen auf der gesamten Karte sofort zu aktualisieren.
- **Tileset-Optimierung & Export**: Deduplizieren Sie Tiles mit **Duplikate zusammenführen** (optional mit Erkennung gespiegelter/gedrehter Symmetrien), bereinigen Sie ungenutzte Tiles mit **Unbenutzte entfernen**, kopieren Sie kompaktes **Tilemap-JSON** oder backen Sie das optimierte **Tileset-Sheet** auf eine neue Ebene.

### 13. Integrierter Desktop-MCP-Server (40 KI-Agenten-Tools & PNG-Vision)

OniAnvil enthält in Desktop-Builds einen eingebetteten lokalen **Model Context Protocol (MCP)**-Server (`Hilfe → MCP-Server (KI-Agenten)...`), mit dem KI-Coding- und Kunst-Agenten (Claude, Cursor, Antigravity und jeder MCP-Client) geöffnete Sprite-Projekte sicher inspizieren, zeichnen, animieren, filtern und exportieren können.

- **Lokal & Sicher**: Bindet streng an `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), standardmäßig deaktiviert, unterstützt optionale **Bearer-Token**-Authentifizierung, zeigt ein Live-Audit-Protokoll **Letzte Agenten-Aktivität**, bietet eine 1-Klick-Schaltfläche **MCP-Konfigurations-JSON kopieren**, betreibt eine Hintergrund-Bridge für den Betrieb bei unfokussiertem Fenster und umschließt jedes verändernde Tool mit vollständigem **Undo/Redo**.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategorie | Anzahl | Implementierte MCP-Tools |
|:---|:---:|:---|
| **Projekt, Navigation & Verlauf** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Vision & Pixel-Inspektion** | 3 | `render_frame_png` *(base64-PNG-Bildinhalt)*, `render_spritesheet_png` *(base64-PNG-Atlas)*, `get_frame_pixels` |
| **Zeichen-Primitive & Pixel-Raster** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII-Palettenkunst)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Frame-Operationen & Transformationen** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Ebenen & Mischen** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(Sichtbarkeit, Deckkraft, Mischmodus, Sperre)*, `move_layer`, `merge_layer_down` |
| **Paletten** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filter, Prozedurale FX & Zwischenbilder** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Drehpunkt, Sockets & Export** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Steuerung & Tastenkürzel

> [!NOTE]
> Verwenden Sie unter macOS überall dort **<kbd>Command (⌘)</kbd>**, wo unten **<kbd>Strg</kbd>** angegeben ist.

| Tastenkürzel | Werkzeug / Aktion | Beschreibung |
|:---|:---|:---|
| <kbd>B</kbd> | **Bleistift** | 1px Präzisionszeichnen mit optionalem Pixel-Perfect-Modus |
| <kbd>E</kbd> | **Radiergummi** | Pixel zurück zu Transparenz löschen |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipette** | Farbe von Leinwandpixeln oder Referenzskizze aufnehmen |
| <kbd>G</kbd> | **Füllwerkzeug / Farbverlauf** | Zwischen Füllwerkzeug und Dither-Farbverlauf umschalten |
| <kbd>L</kbd> | **Linie** | Gerade Linien mit Live-Vorschau und Umschalt-Einrasten |
| <kbd>C</kbd> | **Kurve** | Quadratische 3-Klick-Bézierkurve |
| <kbd>U</kbd> | **Rechteck** | Geometrisches Rechteck und Quadrat (Umriss/Gefüllt) |
| <kbd>O</kbd> | **Kreis / Ellipse** | Geometrische Ellipse und Kreis (Umriss/Gefüllt) |
| <kbd>D</kbd> | **Dither-Pinsel** | Schachbrett-Dithering-Matrixmuster malen |
| <kbd>S</kbd> | **Schattierung** | Inkrementelles Aufhellen / Abdunkeln entlang der Palette |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Sprühdose / Wischfinger / Streupinsel** | Textur-Spray, Alpha-sicheres Verwischen und Stempel-Streuung |
| <kbd>M</kbd> | **Rechteckauswahl** | Rechteckige Bereichsauswahl mit Laufameisen |
| <kbd>Q</kbd> | **Lasso-Auswahl** | Freihand-Polygonauswahl |
| <kbd>W</kbd> | **Zauberstab** | Zusammenhängende Farbbereiche auswählen |
| <kbd>P</kbd> | **Drehpunkt** | Sprite-Ursprung und Aktionspunkte platzieren |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Fokus-Modus / Ansicht spiegeln** | Seitenleisten ausblenden (<kbd>Tab</kbd>) oder Leinwand spiegeln (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Farben tauschen** | Primär- und Sekundärfarbe tauschen |
| <kbd>[</kbd> / <kbd>]</kbd> | **Pinselgröße** | Pinselgröße verringern / erhöhen (`1..=32`) |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopieren** | Ausgewählte Pixel in die Zwischenablage kopieren |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Ausschneiden** | Ausgewählte Pixel in die Zwischenablage ausschneiden |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Einfügen** | Pixel aus Zwischenablage in aktives Bild einfügen |
| <kbd>Entf</kbd> / <kbd>Rücktaste</kbd> | **Löschen** | Pixel innerhalb der aktiven Auswahl löschen |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Alles auswählen** | Alle Pixel im aktiven Bild auswählen |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Auswahl aufheben** | Aktive Auswahlmaske löschen |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Umschalt</kbd> + <kbd>I</kbd> | **Auswahl umkehren** | Aktive Auswahlmaske invertieren |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Umschalt</kbd> + <kbd>D</kbd> | **Bild duplizieren** | Aktives Einzelbild in der Zeitleiste duplizieren |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Leinwandgröße** | 9-Grid-Dialog für Leinwandgröße und Anker-Fixierung öffnen |
| <kbd>Enter</kbd> / <kbd>Strg</kbd>+<kbd>Leertaste</kbd> | **Wiedergabe / Pause** | Animationswiedergabe in der Zeitleiste umschalten |
| <kbd>Umschalt</kbd> + <kbd>R</kbd> | **Farbe ersetzen** | Dialog „Farbe ersetzen“ mit Live-Vorschau öffnen |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Farbanpassung** | Dialog für HSV Farbton / Sättigung / Kontrast öffnen |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Umschalt</kbd> + <kbd>R</kbd> | **Freie Drehung** | Dialog für beliebige Winkeldrehung (RotSprite) öffnen |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Rückgängig** | Letzten Leinwandstrich oder Werkzeugaktion rückgängig machen |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Strg</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Umschalt</kbd>+<kbd>Z</kbd> | **Wiederholen** | Zuvor rückgängig gemachte Aktion wiederholen |
| <kbd>Leertaste</kbd> + Ziehen / MMT | **Leinwand verschieben** | Stufenloses Verschieben über die Leinwand |
| <kbd>Strg</kbd> / <kbd>Command (⌘)</kbd> + Mausrad / <kbd>+</kbd> / <kbd>-</kbd> | **Zoom** | Pixelscharfer Zoom um den Mauszeiger zentriert |
| <kbd>1</kbd> / <kbd>2</kbd> | **Ansichtsmodus** | Zwischen Einzelbild-Ansicht (<kbd>1</kbd>) und Atlas-Ansicht (<kbd>2</kbd>) wechseln |
| <kbd>F</kbd> | **Leinwand einpassen** | Aktives Bild automatisch im Arbeitsbereich zentrieren |
| <kbd>F1</kbd> | **Hilfe** | Tastenkombinationen-Fenster öffnen |

---

## Erste Schritte

### Fertige Binärdateien

Laden Sie vorkompilierte, eigenständige Binärdateien von **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** herunter oder installieren Sie über **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: `OniAnvil-1.5.0-windows-x86_64.zip` herunterladen, entpacken und `OniAnvil.exe` starten.
- **Linux**: `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portabel) herunterladen oder das Debian/Ubuntu-Paket `onianvil_1.5.0_amd64.deb` installieren:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: `OniAnvil-1.5.0-macos-universal.zip` herunterladen, entpacken und `OniAnvil.app` in den Ordner „Programme“ ziehen. Die Universal-Binary läuft nativ auf Apple Silicon (M1/M2/M3/M4) und Intel Macs.
- **Web**: Direkt ohne Installation im Browser starten: **[WebAssembly-App starten](https://rbm13s.github.io/OniAnvil/app/?lang=de)**.
  > [!WARNING]
  > Der WebAssembly-Build (Browser) hat den Status **Experimentell**. Aufgrund von Browser-Sandbox-Einschränkungen, WebGL/WebGPU-Unterschieden und Zwischenablage-Limits können im Vergleich zur nativen Desktop-Version kleinere Grafikfehler oder Leistungsengpässe auftreten. Für produktive Arbeit werden native Desktop-Builds dringend empfohlen.

---

### Aus dem Quellcode kompilieren

#### Voraussetzungen
- **Rust-Toolchain**: Rust (1.88+ empfohlen) über [rustup.rs](https://rustup.rs/) installieren:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux-Build-Abhängigkeiten** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Native Desktop-Version kompilieren & ausführen
```bash
# Repository klonen
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Testsuite ausführen
cargo test

# Optimiertes Release-Binary bauen und starten
cargo run --release
```

#### 2. WebAssembly-Version kompilieren (über Trunk)
```bash
# wasm32-Ziel und Trunk-Builder installieren
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Lokalen Entwicklungsserver mit Hot-Reload starten
trunk serve

# Optimierte Release-Dateien nach docs/app/ bauen
./build_wasm.sh        # Unter Linux/macOS
./build_wasm.ps1       # Unter Windows PowerShell
```

---

## Dateiformat & Begleitarchitektur

OniAnvil vermeidet proprietäre Binärformate. Jedes Projekt besteht aus zwei sauberen, versionierbaren Dateien:

```
my_character/
├── my_character.png            # Standard-PNG-Spritesheet-Atlas (in jeder Engine zu öffnen)
└── my_character.onianvil.json  # Begleit-Metadatendatei
```

Die `.onianvil.json`-Begleitdatei speichert:
- Leinwandraster-Konfiguration: Einzelbildmaße, Spaltenanzahl, Bildanzahl.
- Ebenenhierarchien: Spurnamen, Deckkraftstufen, Sichtbarkeits-Flags, Sperrzustände.
- Animations-Tags: Name, Start-/End-Bildindizes, Wiedergaberichtung (Vorwärts, Rückwärts, Ping-Pong), Bilddauern.
- Palettendefinitionen: aktive Farbfelder, benannte Skin-Variationen, aktiver Skin-Index.
- Referenzskizzen-Status: Bildpfad, Skalierung, Versatz, Drehung, Deckkraft, Ebenenmodus.
- Drehpunkte: benutzerdefinierte Aktionspunkte, Waffenanker und Kollisionszentren.

---

## Mitwirken & Danksagungen

Beiträge, Fehlerberichte und Funktionsvorschläge sind herzlich willkommen!
1. Repository auf GitHub forken.
2. Feature-Branch erstellen: `git checkout -b feature/my-new-feature`.
3. Änderungen committen: `git commit -am 'Add new pixel tool'`.
4. Branch pushen: `git push origin feature/my-new-feature`.
5. Pull Request öffnen.

### Danksagungen
- Starter-Demo-Sprite **"Cat 2D Pixel Art"** erstellt von **xzany** ([itch.io Projektseite](https://xzany.itch.io/cat-2d-pixel-art)).
- Entwickelt mit der fantastischen GUI-Bibliothek **[egui](https://github.com/emilk/egui)** und dem Grafik-Ökosystem **[wgpu](https://wgpu.rs/)**.
- UI-Icons bereitgestellt von **[Font Awesome Free](https://fontawesome.com)** von @fontawesome (Icons: CC BY 4.0, Schriftarten: SIL OFL 1.1, Code: MIT-Lizenz).
- Kuratierte Retro-Paletten umfassen **DB8**, **DB16** und **DB32** von **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)) sowie die klassische **Windows 95 (256)**-Palette.

---

## Lizenz & Haftungsausschluss

Dieses Projekt steht unter der **[MIT-Lizenz](../LICENSE)**. Sie können OniAnvil frei in kommerziellen und privaten Spielentwicklungs-Pipelines verwenden, modifizieren, verbreiten und integrieren.

### Gewährleistungsausschluss & Haftungsbeschränkung
> [!IMPORTANT]
> **OniAnvil** wird **kostenlos** „**WIE BESEHEN**“ und „**WIE VERFÜGBAR**“ ohne jegliche ausdrückliche oder stillschweigende Gewährleistung oder Bedingung bereitgestellt.
> 
> Unter keinen Umständen haften der/die Autor(en), Urheberrechtsinhaber oder Mitwirkenden für direkte, indirekte, zufällige, besondere, exemplarische oder Folgeschäden (einschließlich, aber nicht beschränkt auf Datenverlust, Dateibeschädigung, Hardwareausfall, entgangenen Gewinn oder Betriebsunterbrechung), die sich in irgendeiner Weise aus der Nutzung oder Unmöglichkeit der Nutzung dieser Software ergeben. Sie übernehmen die volle Verantwortung und das volle Risiko für die Nutzung dieses Programms.
