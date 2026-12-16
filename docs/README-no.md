<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Pixel Sprite &amp; Onion-Skin animasjonsstudio bygget rundt spillklare atlasser**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klassisk-ergonomi-35-temaer-37-språk--gjenoppretting-etter-krasj)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#kom-i-gang)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=no)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Prøv OniAnvil i nettleseren (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=no)** *(⚠️ Eksperimentell utgave: kan inneholde WebGL/WASM-begrensninger og feil)* • **[🌐 Offisiell dokumentasjonsnettside](https://rbm13s.github.io/OniAnvil/no.html)**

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
**Norsk** •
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

## Innholdsfortegnelse

- [Introduksjon](#introduksjon)
- [Kjernefunksjoner i overblikk](#kjernefunksjoner-i-overblikk)
- [Skjermbilder & visuell omvisning](#skjermbilder--visuell-omvisning)
- [Komplett verktøyoversikt (18 verktøy)](#komplett-verktøyoversikt-18-verktøy)
- [Funksjonell dokumentasjon](#funksjonell-dokumentasjon)
  - [1. Atlas-først arkitektur & lagring uten innlåsing](#1-atlas-først-arkitektur--lagring-uten-innlåsing)
  - [2. Laggrupper, 16 blandingsmoduser, klippemasker & tidslinje](#2-laggrupper-16-blandingsmoduser-klippemasker--tidslinje)
  - [3. Direktesendt forhåndsvisning i sanntid & fullskjermmodus](#3-direktesendt-forhåndsvisning-i-sanntid--fullskjermmodus)
  - [4. Onion Skinning & mellombilder (Inbetweening)](#4-onion-skinning--mellombilder-inbetweening)
  - [5. Referanseunderlag & konvertering av skisse til sprite](#5-referanseunderlag--konvertering-av-skisse-til-sprite)
  - [6. Prosedyriske VFX- & animasjonsgeneratorer](#6-prosedyriske-vfx---animasjonsgeneratorer)
  - [7. Presisjonsmarkering, RotSprite & Scale2x](#7-presisjonsmarkering-rotsprite--scale2x)
  - [8. Pikselfiltre, Live FX & eksperimentell Pen-meny](#8-pikselfiltre-live-fx--eksperimentell-pen-meny)
  - [9. Palettstyring, figurdrakter & fargeoverganger](#9-palettstyring-figurdrakter--fargeoverganger)
  - [10. Smart atlaspakking, .aseprite-utveksling & eksport til spillmotorer](#10-smart-atlaspakking-aseprite-utveksling--eksport-til-spillmotorer)
  - [11. Klassisk ergonomi, 35 temaer, 37 språk & gjenoppretting etter krasj](#11-klassisk-ergonomi-35-temaer-37-språk--gjenoppretting-etter-krasj)
  - [12. Tilemap & Tileset Studio](#12-tilemap--tileset-studio)
  - [13. Innebygd desktop MCP-server (40 AI-agentverktøy & PNG-syn)](#13-innebygd-desktop-mcp-server-40-ai-agentverktøy--png-syn)
- [Styring & tastatursnarveier](#styring--tastatursnarveier)
- [Kom i gang](#kom-i-gang)
  - [Selvstendige binærfiler](#selvstendige-binærfiler)
  - [Bygg fra kildekode](#bygg-fra-kildekode)
- [Filformat & følgearkitektur](#filformat--følgearkitektur)
- [Bidrag & anerkjennelser](#bidrag--anerkjennelser)
- [Lisens & ansvarsfraskrivelse](#lisens--ansvarsfraskrivelse)

---

## Introduksjon

**OniAnvil** (*av **Oni**on-Skinning + **Anvil** Sprite Forge*) er et raskt open source-studio for pikselkunst og sprite-animasjon skrevet i Rust. Det kjører nativt med maskinvareakselerasjon (`wgpu`) på Windows, Linux og macOS Universal, samt uten installasjon rett i moderne nettlesere via WebAssembly (`glow`).

De fleste sprite-redigeringsprogrammer behandler animasjon som isolerte lag du må slå sammen, skjære opp og pakke på nytt før de når en spillmotor. **OniAnvil jobber atlas-først:** sprite sheet-teksturen (`atlas_rgba`) er den primære sannhetskilden. Bilder, laggrupper, blandingsmoduser, animasjonstagger, 9-slice marger og handlingspunkter for spill forblir synkronisert med atlasset hele tiden.

## Kjernefunksjoner i overblikk

- **Klassisk, uforstyrret grensesnitt**: Velkjent arbeidsområde (18 ikonverktøy til venstre, lerret i midten, direkte forhåndsvisning & palett til høyre, flersporet tidslinje nederst), <kbd>Tab</kbd> Fokusmodus, søkbar **Kommandopalett** og full snarveitilpasning med konfliktdeteksjon.
- **Rask, lett & overalt**: Umiddelbar nativ Rust-oppstart, inkrementell Pixel-Perfect gjengivelse, **Windows / Linux (`.tar.gz` & `.deb`) / macOS Universal / Nettleser (WASM)**, **37 native språk** og **35 WCAG AA-kontrollerte temaer**.
- **Onion Skinning & mellombilder**: Flere bilders gjennomskinnelighet (fargetoning for forrige/neste bilde, dekkevnefall, løkkebryting) kombinert med **4 bildeinterpoleringsmoduser** (*Pixel Flow*, *Coherent Motion*, *Dither Morph*, *Cross Dissolve*).
- **Referanselag & fleksibel skisserasterisering**: Kalker over PNG/JPEG/WebP-referanser (`1:1 piksler`, skalering, rotasjon, ugjennomsiktighet) eller konverter konsept-/AI-kunst direkte til skarpe piksel-sprites med **7 samplingsmoduser**, **10 dithering-algoritmer** og Chroma Key-bakgrunnsfjerning.
- **Prosedyriske VFX-, 2.5D-lyssettings- & fysikkgeneratorer**: Sømløst repeterende **Ild- / VFX-generator** (med Action Point-sporing), **Stoffysikk FX (Cloth Physics FX)**, **2.5D Lys- & Teksturmotor** (malbare dybde-/glød-/helningkart & opptil 4 fargede lys festet til paletten), **Sprite-kolliderende fysikkpartikler**, **Stilisert pikseltekst**, **Hugg-bue (Slash Arc)**, *Treffglimt*, *Etterbilde*, *Auto-hvile*, *Fargesyklus*, *Bakkeskygge* og direkte forhåndsvisning av **Forskyv lerret med bryting**.
- **Tilemap & Tileset Studio**: Konverter piksellag til tilemaps og tilbake, veksle mellom `Fliser` / `Piksler`-moduser (redigering av flispiksler oppdaterer alle forekomster umiddelbart), speilvend/roter flispensler (`H`/`V`/`90°`), dedupliser fliser (`Slå sammen duplikater` med symmetritreff, `Fjern ubrukte`) og eksporter tileset-ark eller JSON.
- **Pro lagstabel, `.aseprite`-utveksling & WebM-eksport**: Nøstede **laggrupper**, **16 blandingsmoduser**, **klippemasker**, **celle-ugjennomsiktighet per bilde**, binær `.aseprite` / `.ase` **import & eksport**, ren Rust **WebM-videoeksport**, smart atlas-deduplisering, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` og Batch `.zip`-eksport.
- **Innebygd desktop MCP-server (40 AI-verktøy)**: Lokal `127.0.0.1:7842/mcp` Model Context Protocol-server med **40 verktøy**, **PNG-syn**, bakgrunnsbro, valgfri Bearer-tokenautentisering og full Angre/Gjør om, slik at AI-agenter (Claude, Cursor, Antigravity) trygt kan inspisere, tegne, animere og eksportere sprites.
- **Innebygd sikkerhet**: Ikke-blokkerende **automatisk bakgrunnslagring hvert 45. sekund** med krasjgjenoppretting, atomiske `.png` + `.onianvil.json`-filer, flere faner og **Visuell historikk** Angre/Gjør om.

---

## Skjermbilder & visuell omvisning

> 🎬 **Se videodemonstrasjoner på nett:** Interaktive HTML5-spillere for alle 8 arbeidsflyts-, verktøy- & generatordemoer er tilgjengelige på **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (eller direkte i [`docs/video/`](video)):
> [Arbeidsflyt & Onion Skin](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Konverter skisse til sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Mellombilder](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Ild VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Hugg-bue](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Prosedyriske animasjoner](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 Fliser & Symmetri](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézier-kurve](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Hovedlerret & Studie-arbeidsområde
*Høytytende piksel-arbeidsområde med maskinvareakselerert visning, flersporet tidslinje, direkte forhåndsvisning i sanntid, palettfarger og presisjonsverktøylinjer.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil Hovedarbeidsområde Mørkt" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil Hovedarbeidsområde Lyst" width="950" />
</p>

<br/><br/>

### 2. Flersporet Animasjonstidslinje
*Ikke-lineær flersporet tidslinje med stablede lagrader (`V1, V2...`), koblede bildeceller (`🔗`), varighetsmultiplikatorer og navngitte fargekodede animasjonstagger.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil Flersporet Tidslinje" width="950" />
</p>

<br/><br/>

### 3. Presisjonsverktøy & handlingsverktøylinje
*Fullt sett med 18 tegneverktøy i 1- eller 2-kolonners dokkvisning (`34×28` ikonknapper med verktøytips), koblet til en oversiktlig kontekstverktøylinje for penselstørrelse, Pixel-Perfect, lås alfa, symmetri (Vannrett, Loddrett, Kvadro, Diagonal, 8×) og visningsbrytere.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil Handlingsverktøylinje" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil Verktøy 2-Kolonner" />
</p>

<br/><br/>

### 4. Direktesendt Animasjon & Fullskjermvisning
*Dedikert panel for direkte avspilling med taggfiltrering, Baklengs/Ping-pong-moduser, variabel FPS, zoom/rulle-kontroller og en beskåret Fullskjerms sprite-forhåndsvisning (`Tilpass` / zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil Direkte Forhåndsvisning" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil Direkte Forhåndsvisning Zoom" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Fullskjerms Sprite-forhåndsvisning" />
</p>

<br/><br/>

### 5. Palettstyring, Drakter & Fargeoverganger
*Omfattende fargemotor med Forgrunns-/Bakgrunnsfargefelter, automatisk topunkts fargeovergangsgenerator og navngitte palettvarianter.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil Palett og Drakter" />
</p>

<br/><br/>

### 6. Kalkering av referanseskisse & Avansert "Konverter skisse til sprite"
*Last inn konseptskisser eller bilder som underlag/overlay med transformeringskontroller, smart fargeprøvetaking med palettfesting og flerbilde onion skinning.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil Skisse og Onion Skin" />
</p>

<br/>

#### Konverter skisse til sprite (Konsept- & AI-kunst-rasterisering)
*Konverter referanseskisser og AI-kunst direkte til skarpe piksel-sprites med 7 presise samplingsalgoritmer (Dominant, Median, Kontrastprioritet, Maks. Kroma, Gaussisk, Områdegjennomsnitt, Senterpunkt), 10 dithering-moduser (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Blue Noise, Scanlines) med omrisskantbeskyttelse og Chroma Key-bakgrunnsfjerning (støtter både pikselert sprite og original skisse).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Konverter skisse til sprite Dialog" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Konverter skisse Direkte Forhåndsvisning" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Samplingsmoduser" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 Dithering-moduser" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Bakgrunnsfjerning & Fargejustering" />
</p>

<br/><br/>

### 7. Dreiepunkter & Handlingspunkter for kollisjon
*Definer sprite-origo og egendefinerte navngitte spillpunkter (våpenankre, prosjektil-emittere, hode, fottrinn) med interaktive lerrets-gizmos.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil Dreiepunkt og Handlingspunkter" />
</p>

<br/><br/>

### 8. Sprite Sheet-oppdeler, 9-Grid Skalerer & Interaktiv 9-Slice-forhåndsvisning
*Automatisk sprite-grensegjenkjenning, oppsett av skalerbare 9-slice UI-marger og Interaktiv 9-Slice-forhåndsvisning med ett-klikks JSON-kopiering.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil Sheet-oppdeler" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Slice Editor" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktiv 9-Slice-forhåndsvisning" />
</p>

<br/><br/>

### 9. Sanntids bildeeffekter & Pikselfiltre (med Direkte forhåndsvisning)
*Alle effektdialoger har direkte forhåndsvisning på lerretet, interaktive pipetter, Pikselfiltre (Kurver/Posteriser/Avmetning/Flekkfjerning) og ikke-destruktiv avbryting.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Pikselfiltre" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Omrissgenerator" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Erstatt farge" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Fargetone Metning Kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matrisefilter" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Tilordne til palett" />
</p>

<br/><br/>

### 10. Prosedyriske VFX- & Animasjonsgeneratorer
*Generer sømløst repeterende ild/røyk/plasma med Action Point-sporing, Treffglimt / Etterbilde / Auto-hvile / Fargesyklus / Bakkeskygge, Hugg-buer og direkte forhåndsvisning Forskyv lerret med bryting.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Ild- / VFX-generator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Prosedyriske animasjonsgeneratorer" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Hugg-buegenerator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Forskyv lerret med bryting" />
</p>

<br/><br/>

### 11. Lerretsrutenett & Bakgrunnsmoduser
*Bytt sømløst mellom pikselrutenett, fliserutenett, mørkt sjakkbrett, lyst sjakkbrett og egendefinerte ensfargede bakgrunner.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Rutenett og mørkt sjakkbrett" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Lyst sjakkbrett" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Egendefinert ensfarget bakgrunn" />
</p>

<br/><br/>

### 12. Veiviser for nytt prosjekt
*Konfigurer lerretsdimensjoner, bilder og kolonnelayout, og velg blant over 20 autentiske retropaletter ved prosjektoppstart.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Veiviser for nytt prosjekt" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Nytt prosjekt paletter" />
</p>

<br/><br/>

### 13. 35 Autentiske Retro- & Moderne Temaer
*Inkluderer DaisyUI-inspirerte fargeprikker, kompakt rullemeny, Studio Dark, Studio Light, CRT Amber/Grønn/Cyan fosfor, retrokonsoller (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) og designertemaer.*
<p align="center">
  <img src="screenshots/themes.png" alt="Temameny" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT Amber Tema" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX Tema" />
</p>

<br/><br/>

### 14. Menysystem, Kommandopalett & Tilpasning av snarveier
*Kompakte toppmenyer med justerte ikoner (`Fil`, `Rediger`, `Utvalg`, `Filtre`, `Penn`, `Generer`, `Vis`, `Språk`, `Hjelp`), søkbar Kommandopalett, full snarveitilpasning med konfliktbeskyttelse og en gruppert snarveioversikt på én skjerm.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Fil-meny" />
  <img src="screenshots/edit_menu.png" alt="Rediger-meny" />
  <img src="screenshots/select_menu.png" alt="Utvalg-meny" />
  <img src="screenshots/filters_menu.png" alt="Filtre-meny" />
  <img src="screenshots/pen_menu.png" alt="Penn-meny (Eksperimentell)" />
  <img src="screenshots/generate_menu.png" alt="Generer-meny" />
  <img src="screenshots/view_menu.png" alt="Vis-meny" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Kommandopalett" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Konfigurer snarveier" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Tastatursnarveier Hjelpevindu" />
</p>

<br/><br/>

### 15. 9-Punkts Lerretsstørrelse (Ankerfesting)
*Interaktivt 9-punkts retningsanker (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) for å utvide eller beskjære lerretet med pikselinnhold festet til enhver kvadrant eller midten.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9-Punkts Lerretsstørrelse Dialog" />
</p>

<br/><br/>

### 16. Mellombilder & Bevegelsessyntese
*Syntetiser mellombilder med 4 spesialiserte bevegelsesalgoritmer (Pixel Flow vektorforskyvning, Coherent Motion klyngesporing, Dither Morphing, Cross Dissolve) med direkte avspillingsforhåndsvisning.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Mellombilder Generator Dialog" />
</p>

</div>

---

## Komplett verktøyoversikt (18 verktøy)

OniAnvil inneholder 18 presisjonsverktøy for tegning, pensler, former, markering og metadata. Ikoner leveres av open source-pakken **Font Awesome Free** *(Ikoner: CC BY 4.0, Skrifttyper: SIL OFL 1.1)*.

| Verktøy | Ikon | Snarvei | Størrelse | Pixel-Perfect | Beskrivelse |
|:---|:---:|:---:|:---:|:---:|:---|
| **Blyant** | ✏️ | <kbd>B</kbd> | 1..32 px | Ja | Primært tegneverktøy med inkrementell **Pixel-Perfect** hjørneopprydding, egendefinerte stempler fra markering (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) og stempelrotasjon. |
| **Viskelær** | 🧹 | <kbd>E</kbd> | 1..32 px | Ja | Sletter piksler tilbake til gjennomsiktighet (`[0, 0, 0, 0]`), støtter Pixel-Perfect ved 1px og fargebytte med høyreklikk. |
| **Pipette** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Nei | Venstreklikk henter Forgrunnsfarge; Høyreklikk henter Bakgrunnsfarge fra lerret, lag eller referanseskisse. |
| **Malingspann** | 🪣 | <kbd>G</kbd> | N/A | Nei | BFS-utfylling med justerbar fargetoleranse (`0..=255`) og markeringsgrenser. |
| **Fargeovergang** | 🌈 | <kbd>G</kbd> *(veksle)* | N/A | Nei | Lineære, radielle og vinklede fargeoverganger mellom Forgrunns- og Bakgrunnsfarge med forhåndsinnstillinger og Bayer-dithering. |
| **Linje** | 📏 | <kbd>L</kbd> | 1..16 px | Nei | Bresenham-linjeverktøy med direkte dra-forhåndsvisning og <kbd>Shift</kbd> 45°/90° vinkellås. |
| **Kurve** | 〰️ | <kbd>C</kbd> | 1..16 px | Ja | 3-klikks kvadratisk Bézier-kurve (Pixel-Perfect støttet ved 1px). |
| **Rektangel** | ⬜ | <kbd>U</kbd> | 1..16 px | Nei | Omriss eller fylte rektangler. Hold <kbd>Shift</kbd> inne for 1:1 kvadrat. |
| **Ellipse** | ⭕ | <kbd>O</kbd> | 1..16 px | Nei | Midpoint-ellipser og sirkler. Hold <kbd>Shift</kbd> inne for en perfekt sirkel. |
| **Dithering-pensel** | 🏁 | <kbd>D</kbd> | 1..32 px | Nei | Maler vekslende sjakkbrett-dithermønstre mellom Forgrunns- og Bakgrunnsfarge. |
| **Skyggeverktøy** | 🌓 | <kbd>S</kbd> | 1..32 px | Nei | Inkrementell Dodge (lysere) og Burn (mørkere) skyggelegging langs aktive palettoverganger. |
| **Spray** | 💨 | <kbd>Y</kbd> | 1..32 px | Nei | Tilfeldig pikselspray med justerbar tetthet/radius og støtte for flisebryting. |
| **Utsmøring** | 👆 | <kbd>K</kbd> | 1..32 px | Nei | Premultiplisert alfa-sikker pikselutsmøring uten mørke kantglorier. |
| **Spredning** | ✨ | <kbd>J</kbd> | 1..32 px | Nei | Sprer penselstrøk eller lagrede egendefinerte stempler med variasjon og rotasjon. |
| **Rektangulær markering** | ⬚ | <kbd>M</kbd> | N/A | Nei | Rektangulær markering med animerte maur, Legg til/Trekk fra/Snitt-modifikatorer og dra-flytting. |
| **Lassomarkering** | ➰ | <kbd>Q</kbd> | N/A | Nei | Frihåndspolygon-lasso med bildeavgrenset non-zero winding scanline-fyll over selvkryssende løkker. |
| **Tryllestav** | 🪄 | <kbd>W</kbd> | N/A | Nei | Sammenhengende eller global markering av matchende farger med justerbar RGB-toleranse. |
| **Dreie- & handlingspunkt** | 🎯 | <kbd>P</kbd> | N/A | Nei | Interaktiv plassering av Sprite-origo (`0..=fw`, `0..=fh`) og navngitte spillhandlingspunkter (`weapon`, `head`, `emitter`, osv.). |

---

## Funksjonell dokumentasjon

### 1. Atlas-først arkitektur & lagring uten innlåsing

I OniAnvil representerer hovedteksturatlasset (`atlas_rgba`) den faktiske sprite sheet-teksturen slik spillmotoren din laster den inn:
- **Bildemodus (`1`)**: Fokuserer på ett aktivt animasjonsbilde mens cellen i atlasset oppdateres umiddelbart.
- **Atlasmodus (`2`)**: Viser hele sprite sheet-rutenettet for makrojusteringer og partiredigering.
- **Dobbel følgelagring**: Prosjekter lagres som et standard tapsfritt `.png` sprite sheet pluss en lett `.onianvil.json` sidecar som lagrer laggrupper, blandingsmoduser, tagger, varighetsmultiplikatorer, dreiepunkter, 9-slice marger og palettdrakter.
- **9-Punkts Lerretsstørrelse, Endre rutenett & Automatisk beskjæring**: Utvid eller beskjær lerretsdimensjoner festet til enhver av 9 kvadranter (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), omorganiser rutenettkolonner, eller beskjær tomme kanter automatisk fra `Rediger`.

### 2. Laggrupper, 16 blandingsmoduser, klippemasker & tidslinje

Den nederste tidslinjen kombinerer NLE-bildespor med profesjonelle komposisjonskontroller:
- **Laggrupper & hierarki**: Organiser lag i sammenleggbare mapper med innrykk/utrykk-knapper.
- **16 blandingsmoduser, klippemasker & celle-ugjennomsiktighet**: Bland med Normal, Multipliser, Skjerm, Overlegg, Mørkere, Lysere, Fargeunngåelse/brenning, Hardt/Mykt lys, Forskjell, Utelukkelse, Fargetone, Metning, Farge og Luminans; klipp lag til laget under; og juster celle-ugjennomsiktighet per bilde uten å duplisere spor.
- **Spor- & bildekontroller**: Synlighet, redigeringslås, slå sammen nedover, varighetsmultiplikatorer (`2×`, `3×`), koblede bildeceller (`🔗`), fargekodede animasjonstagger (`idle`, `walk`, `attack`) og Fremover / Bakover / Ping-pong avspilling (`1..=120` FPS).

### 3. Direktesendt forhåndsvisning i sanntid & fullskjermmodus

- **Direkte forhåndsvisningspanel**: Spiller av animasjoner uavhengig av lerretets zoom/panorering med taggfiltrering, variabel hastighet, zoom/rulle-kontroller og synkroniserte bakgrunner (Mørkt/Lyst sjakkbrett, Egendefinert ensfarget eller Magenta `#FF00FF`).
- **Fullskjerms sprite-forhåndsvisning**: Dedikert uforstyrret vindu for å kontrollere silhuett og animasjonstiming i fullskjerm med `Tilpass` / zoom-skalering.

### 4. Onion Skinning & mellombilder (Inbetweening)

- **Avansert Onion Skinning**: Uavhengig toning av forrige/neste bilde, konfigurerbare fallkurver for ugjennomsiktighet, løkkebryting mellom bilde 1 og siste bilde samt <kbd>Space</kbd> hurtigkikk.
- **Mellombilder (Eksperimentell)**: Syntetiser mellombilder mellom to nøkkelposeringer med **4 bevegelsesalgoritmer**:
  - **Pixel Flow** (vektorforskyvningsbaner),
  - **Coherent Motion** (stiv klyngesporing som bevarer silhuetter),
  - **Dither Morph** (ordnet Bayer-overgang),
  - **Cross Dissolve** (jevn alfa-blanding),
  med Toveis / Fremover / Bakover retninger, aktivt lag eller alle lag og interaktiv avspillingsforhåndsvisning.

### 5. Referanseunderlag & konvertering av skisse til sprite

- **Referanselag**: Last inn PNG-, JPEG- eller WebP-referanser som underlag eller overlay med zoom, forskyvning, rotasjon, ugjennomsiktighet, `1:1 piksler`-bryter og palettfestet pipetteprøvetaking.
- **Konverter skisse til sprite**: Konverter konseptkunst eller AI-bilder til skarpe piksel-sprites med **7 samplingsmoduser** (*Dominant*, *Median*, *Kontrastprioritet*, *Maks. Kroma*, *Gaussisk*, *Områdegjennomsnitt*, *Senterpunkt*), **10 dithering-algoritmer** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Blue Noise*, *Scanlines*) med omrisskantbeskyttelse, Chroma Key-bakgrunnsfjerning (fyll eller global på original eller pikselert kilde) samt Kontrast/Metning-finjustering.

### 6. Prosedyriske VFX- & animasjonsgeneratorer

- **Ild- / VFX-generator**: Sømløst repeterende ild, røyk og plasma med forhåndsinnstillinger, dithering, vind-/turbulensglidere, `Action Point` emitter-sporing og ett-klikks baking til et nytt lag.
- **Stoffysikk FX (Cloth Physics FX)**: Animer kapper, flagg, bannere, hår og skjørt med 5 forhåndsinnstillinger, interaktiv nåleplassering direkte på forhåndsvisningen, vind-/bølge-/vindkastfysikk, dynamisk foldeskygge, palettfesting og sømløs løkkebaking på `4/6/8/12/16` bilder.
- **2.5D Lys- & Teksturmotor**: Automatisk fasetterte og malbare dybde-/relieff-/helningkart (`Raised`, `Flat`, `Deep`, `Glow`, `Tilt`), opptil **4 flyttbare fargede lys** strengt kvantisert til den aktive paletten, 5 prosedyriske mikro-relieffteksturer (`Stein`, `Metall`, `Tre`, `Murstein`, `Skjell`) og sømløs baking av animerte lysløkker `Static / Orbit / Sweep / Pulse`.
- **Sprite-kolliderende fysikkpartikkelgenerator**: 6 forhåndsinnstillinger (`Gnister`, `Regn`, `Snø`, `Støv`, `Slim`, `Glør`), 4 emittere (`Punkt`, `Linje`, `Sirkel`, `Spritekant`), deltrinns pikselkollisjon & overflatenormal-sprett mot ugjennomsiktige spritesilhuetter og gulv, 3-fargers levetidsforløp, palettfesting og sømløs løkkebaking.
- **Stilisert pikseltekst**: 3 innebygde rene Rust pixel-perfect bitmap-skrifttyper (`Classic 5×7` med fullt latinsk & kyrillisk, `Compact 3×5`, `Bold 7×7`), 5 stilforhåndsinnstillinger (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), fargeoverganger med Bayer 2×2-dithering, omriss, slagskygger og valgfri bølgeanimasjon.
- **Prosedyriske animasjonsgeneratorer**: Opprett *Treffglimt*, *Etterbilde*, *Auto-hvile*, *Fargesyklus* og *Bakkeskygge* direkte i atlasset.
- **Hugg-buegenerator**: Syntetiser dynamiske nærkampvåpenbuer med justerbart sveip, tykkelse og uttoning.
- **Forskyv lerret med bryting**: Forskyv lerretspiksler vannrett/loddrett med bryting og direkte forhåndsvisning for å lage sømløse fliser.

### 7. Presisjonsmarkering, RotSprite & Scale2x

- **Markeringssuite**: Rektangulær markering, scanline non-zero winding polygonlasso, Tryllestav, Utvid / Forminsk / Ramme (Sirkel, Kvadrat, Rombe), Inverter, Slett og utklippstavle Kopier/Klipp/Lim inn på tvers av bilder.
- **Pikselsikre transformasjoner**: Vilkårlig rotasjonsvinkel via **RotSprite** eller Nærmeste nabo (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) samt **Scale2x**-oppskalering uten uskarphet.
- **Lerretsergonomi**: Lås alfa, midlertidig vannrett visningsvending (<kbd>Alt</kbd>+<kbd>F</kbd>), linjaler & hjelpelinjer (<kbd>Ctrl</kbd>+<kbd>R</kbd>) og **8-veis / diagonal symmetri** samt `3×3`, Vannrett og Loddrett flisebryting.

### 8. Pikselfiltre, Live FX & eksperimentell Pen-meny

- **Pikselfiltre**: Kurver (RGB + R/G/B-kanaler), Posteriser, Avmetning (Luminans Rec.709) og Flekkfjerning med direkte forhåndsvisning på lerretet.
- **Live FX**: Erstatt farge (<kbd>Shift</kbd>+<kbd>R</kbd>) med lerrets-/palettpipetter, HSV fargejustering (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Automatisk omrissgenerator (Utside/Innside, Sirkel/Kvadrat/Rombe-hjørner), 3×3 konvolusjonsfiltre (Uskarphet, Skarphet, Kantdeteksjon, Relieff) og 1-klikks opprydding av løse piksler.
- **Penn-meny (Eksperimentell)**: Tydelig adskilt toppmeny for tegnebrett-trykkdynamikk (Størrelse / Dekkevne), penselstabilisator og penselforhåndsinnstillinger.

### 9. Palettstyring, figurdrakter & fargeoverganger

- **25+ innebygde paletter**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 og flere.
- **Import & Eksport**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) og `.png`-fargeprøver.
- **Figurdrakter (Palettvarianter) & Overganger**: Definer navngitte drakter (Standard, Gull, Skygge osv.) med umiddelbar atlasdekkende tilordning, Tilordne til palett med dithering og automatisk 2-punkts fargeovergangsgenerering.

### 10. Smart atlaspakking, .aseprite-utveksling & eksport til spillmotorer

- **Smart Atlas-pakker**: Beskjær tomme marger, Power-of-Two (POT) dimensjoner, kantekstrudering (eliminerer texture bleeding), **hopp over tomme bilder** og **lagre identiske bilder én gang**, mens tagger og slices oppdateres nøyaktig.
- **Binær `.aseprite` / `.ase` import & eksport**: Full utveksling av lag, grupper, koblede celler, blandingsmoduser, bildevarighet, tagger og 9-slice oppdelinger (8-bit indeksert og RGBA).
- **Motor- & ressurseksport**: Ren Rust **WebM-videoeksport** (`.webm` VP8-koder med kvalitets-/skalerings-/FPS-forhåndsinnstillinger), Godot 4 `SpriteFrames` (`.tres`), standard Sprite Sheet JSON, animert `GIF` (med bakgrunnsrydding), animert `APNG`, Windows `.ico` / `.cur` (med dreiepunkt-hotspots), PNG-sekvens `.zip` og **Parti-eksport (.zip)** per animasjonstagg, lag eller 9-slice deler.
- **Sheet-oppdeler & Interaktiv 9-Slice**: Gjenkjenn automatisk bildegrenser fra rå sheets og test skalerbare 9-slice UI-bokser med 1-klikks JSON-kopiering.

### 11. Klassisk ergonomi, 35 temaer, 37 språk & gjenoppretting etter krasj

- **Kommandopalett & egendefinerte snarveier**: Søk etter enhver handling via Kommandopaletten, tilpass snarveier med konfliktbeskyttelse og se alle bindinger i det grupperte snarveivinduet (<kbd>F1</kbd>).
- **Fokusmodus & flere faner**: Skjul alle sidepaneler med <kbd>Tab</kbd>, jobb på tvers av flere åpne prosjekter i faner og åpne nylige filer fra startskjermen eller `Fil → Åpne nylige`.
- **35 temaer & 37 språk**: Studio Dark/Light, Systemtema (synkroniserer automatisk lys tidslinje), CRT-terminaler og retrokonsoll-/PC-temaer — alle WCAG AA-kontrastkontrollerte — pluss fulle native UI-oversettelser på **37 språk**.
- **Automatisk lagring & visuell historikk**: Ikke-blokkerende bakgrunnslagring hvert 45. sekund med gjenoppretting etter krasj, atomiske følgefiler og Visuell historikk for Angre/Gjør om.

### 12. Tilemap & Tileset Studio

- **Toveis lagkonvertering**: Konverter ethvert piksellag til et `8×8`, `16×16`, `24×24` eller `32×32` tilemap og bak tilbake til piksler (aktivt eller nytt lag) med full Angre-støtte.
- **Direktesynkroniserte `Fliser`- & `Piksler`-moduser**: Plasser, slett og velg fliser med `Speil H`, `Speil V` og `Roter 90°`-transformasjoner i `Flismodus`, eller mal individuelle flispiksler i `Pikselmodus` for umiddelbart å oppdatere hver forekomst over hele kartet.
- **Tileset-optimalisering & eksport**: Dedupliser fliser via **Slå sammen duplikater** (valgfritt med speilvendte/roterte symmetrier), fjern ubrukte fliser via **Fjern ubrukte**, kopier kompakt **Tilemap JSON** eller bak det optimaliserte **Tileset-arket** til et nytt lag.

### 13. Innebygd desktop MCP-server (40 AI-agentverktøy & PNG-syn)

OniAnvil leveres med en innebygd lokal **Model Context Protocol (MCP)**-server (`Hjelp → MCP-server (AI-agenter)...`) i desktopversjoner, slik at AI-kodings- og kunstagenter (Claude, Cursor, Antigravity og enhver MCP-klient) trygt kan inspisere, tegne, animere, filtrere og eksportere åpne spriteprosjekter.

- **Lokal & sikker**: Binder utelukkende til `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), deaktivert som standard, støtter valgfri **Bearer-token**-autentisering, viser en direkte **Siste agentaktivitet**-revisjonslogg, inkluderer en 1-klikks **Kopier MCP-konfigurasjon JSON**-knapp, kjører en bakgrunnsbro slik at agenter fungerer selv når vinduet ikke er i fokus, og pakker hvert endrende verktøy inn i full **Undo/Redo**.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategori | Antall | Implementerte MCP-verktøy |
|:---|:---:|:---|
| **Prosjekt, navigasjon & historikk** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Syn & pikselinspeksjon** | 3 | `render_frame_png` *(base64 PNG-bilde)*, `render_spritesheet_png` *(base64 PNG-atlas)*, `get_frame_pixels` |
| **Tegneprimitiver & pikselrutenett** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII-palettgrafikk)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Bildehandlinger & transformasjoner** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Lag & blanding** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(synlighet, ugjennomsiktighet, blandingsmodus, lås)*, `move_layer`, `merge_layer_down` |
| **Paletter** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtre, prosedyriske FX & mellombilder** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Dreiepunkt, sockets & eksport** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Styring & tastatursnarveier

> [!NOTE]
> På macOS bruker du **<kbd>Command (⌘)</kbd>** overalt der **<kbd>Ctrl</kbd>** er angitt nedenfor.

| Snarvei | Verktøy / Handling | Beskrivelse |
|:---|:---|:---|
| <kbd>B</kbd> | **Blyant** | 1px presisjonstegning med valgfri Pixel-Perfect modus |
| <kbd>E</kbd> | **Viskelær** | Slett piksler tilbake til gjennomsiktighet |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipette** | Hent farge fra lerret eller referanseskisse |
| <kbd>G</kbd> | **Malingspann / Fargeovergang** | Bytt mellom Malingspann og Dither-overgang |
| <kbd>L</kbd> | **Linje** | Tegn rette linjer med direkte forhåndsvisning og Shift-lås |
| <kbd>C</kbd> | **Kurve** | 3-klikks kvadratisk Bézier-kurve |
| <kbd>U</kbd> | **Rektangel** | Geometrisk rektangel og kvadrat med omriss eller fyll |
| <kbd>O</kbd> | **Ellipse** | Geometrisk ellipse og sirkel med omriss eller fyll |
| <kbd>D</kbd> | **Dithering-pensel** | Mal sjakkbrett-dithering-matrisemønstre |
| <kbd>S</kbd> | **Skyggeverktøy** | Inkrementell Dodge / Burn skyggelegging langs palettovergang |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Spray / Utsmøring / Spredning** | Pikselspray, premultiplisert utsmøring og stempelspredning |
| <kbd>M</kbd> | **Rektangulær markering** | Rektangulær områdemarkering med animerte maur |
| <kbd>Q</kbd> | **Lassomarkering** | Frihåndspolygon-markering |
| <kbd>W</kbd> | **Tryllestav** | Marker sammenhengende fargeområder |
| <kbd>P</kbd> | **Dreiepunkter** | Plasser sprite-origo og handlingspunkter |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Fokusmodus / Speil visning** | Skjul sidepaneler (<kbd>Tab</kbd>) eller speilvend lerretsvisning (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Bytt farger** | Bytt forgrunns- og bakgrunnsfarge |
| <kbd>[</kbd> / <kbd>]</kbd> | **Penselstørrelse** | Minsk / Øk penselstørrelse (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopier** | Kopier markerte piksler til utklippstavlen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Klipp ut** | Klipp ut markerte piksler til utklippstavlen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Lim inn** | Lim inn piksler fra utklippstavlen i aktivt bilde |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Slett** | Fjern piksler innenfor aktiv markering |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Merk alt** | Marker alle piksler i det aktive bildet |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Fravelg** | Fjern aktiv markeringsmaske |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Inverter markering** | Inverter aktiv markeringsmaske |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Dupliser bilde** | Dupliser aktivt bilde i tidslinjen |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Lerretsstørrelse** | Åpne 9-punkts lerretsstørrelsesdialog |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Spill av / Pause** | Slå av/på animasjonsavspilling i tidslinjen |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Erstatt farge** | Åpne dialogen Erstatt farge med direkte forhåndsvisning |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Fargejustering** | Åpne HSV Fargetone / Metning / Kontrast dialog |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Fri rotasjon** | Åpne vilkårlig vinkelrotasjon (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Angre** | Angre siste penselstrøk eller handling |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Gjør om** | Gjør om tidligere angret handling |
| <kbd>Space</kbd> + Dra / Midtklikk | **Panorer lerret** | Jevn uendelig panorering over lerretet |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Hjul / <kbd>+</kbd> / <kbd>-</kbd> | **Zoom** | Pikselskarp zoom sentrert rundt musepekeren |
| <kbd>1</kbd> / <kbd>2</kbd> | **Visningsmodus** | Bytt mellom Bildevisning (<kbd>1</kbd>) og Atlasvisning (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Tilpass lerret** | Tilpass aktivt bilde automatisk til arbeidsområdets midte |
| <kbd>F1</kbd> | **Hjelp** | Åpne vinduet med tastatursnarveier |

---

## Kom i gang

### Selvstendige binærfiler

Last ned forhåndskompilerte, selvstendige binærfiler fra **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** eller installer via **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Last ned `OniAnvil-1.5.0-windows-x86_64.zip`, pakk ut og dobbeltklikk på `OniAnvil.exe`.
- **Linux**: Last ned `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portabel) eller installer `onianvil_1.5.0_amd64.deb` Debian/Ubuntu-pakken:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Last ned `OniAnvil-1.5.0-macos-universal.zip`, pakk ut og dra `OniAnvil.app` til Programmer-mappen. Universal-binærfilen kjører nativt på både Apple Silicon (M1/M2/M3/M4) og Intel Macs.
- **Web**: Kjør direkte i nettleseren uten å installere noe: **[Start WebAssembly-app](https://rbm13s.github.io/OniAnvil/app/?lang=no)**.
  > [!WARNING]
  > WebAssembly-versjonen (nettleser) har status som **Eksperimentell**. På grunn av nettleserens sandkassebegrensninger, WebGL/WebGPU-forskjeller og utklippstavlebegrensninger kan det forekomme mindre grafikkfeil eller lavere ytelse sammenlignet med den native skrivebordsversjonen. Til produksjonsarbeid anbefales de native skrivebordsversjonene på det sterkeste.

---

### Bygg fra kildekode

#### Forutsetninger
- **Rust Toolchain**: Installer Rust (1.88+ anbefales) via [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux Byggeavhengigheter** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Kompiler & kjør nativ skrivebordsversjon
```bash
# Klon arkivet
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Kjør testsuiten
cargo test

# Bygg og kjør optimalisert release-binærfil
cargo run --release
```

#### 2. Kompiler WebAssembly-versjon (via Trunk)
```bash
# Installer wasm32-mål og Trunk-bygger
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Start lokal utviklingsserver med hot-reload
trunk serve

# Bygg optimaliserte release-filer til docs/app/
./build_wasm.sh        # På Linux/macOS
./build_wasm.ps1       # På Windows PowerShell
```

---

## Filformat & følgearkitektur

OniAnvil unngår lukkede binære formater. Hvert prosjekt består av to rene, versjonskontrollvennlige filer:

```
my_character/
├── my_character.png            # Standard PNG sprite sheet-atlas (kan åpnes i enhver motor eller bildeviser)
└── my_character.onianvil.json   # Medfølgende metadatafil
```

Filen `.onianvil.json` lagrer:
- Lerretsrutenettets konfigurasjon: bildedimensjoner, antall kolonner, antall bilder.
- Laghierarki: spornavn, laggrupper, blandingsmoduser, klippemasker, ugjennomsiktighet, synlighet, låsing.
- Animasjonstagger: navn, start-/sluttbildeindeks, avspillingsretning (Fremover, Bakover, Ping-pong), bildevarighet.
- Palettdefinisjoner: aktive fargefelter, navngitte draktvarianter, aktivt draktindeks.
- Referanseskisse-tilstand: bildesti, skalering, forskyvning, rotasjon, ugjennomsiktighet, lagmodus.
- Dreiepunkter: egendefinerte handlingspunkter, våpenankre og kollisjonssentre.

---

## Bidrag & anerkjennelser

Bidrag, feilrapporter og funksjonsforslag er hjertelig velkomne!
1. Fork arkivet på GitHub.
2. Opprett en funksjonsgren: `git checkout -b feature/my-new-feature`.
3. Commit endringene dine: `git commit -am 'Add new pixel tool'`.
4. Push til grenen: `git push origin feature/my-new-feature`.
5. Åpne en Pull Request.

### Anerkjennelser
- Starter-demo sprite **"Cat 2D Pixel Art"** laget av **xzany** ([itch.io prosjektside](https://xzany.itch.io/cat-2d-pixel-art)).
- Bygget med det fantastiske GUI-biblioteket **[egui](https://github.com/emilk/egui)** og **[wgpu](https://wgpu.rs/)** grafikkøkosystemet.
- Grensesnittikoner levert av **[Font Awesome Free](https://fontawesome.com)** av @fontawesome (Ikoner: CC BY 4.0, Skrifttyper: SIL OFL 1.1, Kode: MIT-lisens).
- Innebygde retropaletter inkluderer **DB8**, **DB16** og **DB32** laget av **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)), samt den klassiske **Windows 95 (256)** paletten.

---

## Lisens & ansvarsfraskrivelse

Dette prosjektet er lisensiert under **[MIT-lisensen](../LICENSE)**. Du står fritt til å bruke, endre, distribuere og integrere OniAnvil i kommersielle og personlige spillutviklingspipelines.

### Ansvarsfraskrivelse & ansvarsbegrensning
> [!IMPORTANT]
> **OniAnvil** distribueres **gratis** på **"SOM DEN ER"** og **"SOM TILGJENGELIG"** basis, uten noen form for garantier, verken uttrykkelige eller underforståtte.
> 
> Under ingen omstendigheter kan forfatteren/forfatterne, rettighetshavere eller bidragsytere holdes ansvarlige for noen direkte, indirekte, tilfeldige, spesielle, eksemplariske eller følgeskader (inkludert, men ikke begrenset til, tap av data, filkorrupsjon, maskinvarefeil, tapt fortjeneste eller driftsavbrudd) som oppstår på noen måte som følge av bruken av eller manglende evne til å bruke denne programvaren, selv om det er blitt informert om muligheten for slike skader. Du påtar deg alt ansvar og all risiko ved bruk av dette programmet.
