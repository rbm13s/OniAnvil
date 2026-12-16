<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Studio pro pixel art a onion-skin animaci navržené kolem atlasů připravených pro hry**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klasická-ergonomie-35-motivů-37-jazyků-a-obnova-po-pádu)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#začínáme)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=cs)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Vyzkoušet OniAnvil v prohlížeči (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=cs)** *(⚠️ Experimentální sestavení: může obsahovat omezení a chyby WebGL/WASM)* • **[🌐 Oficiální web dokumentace](https://rbm13s.github.io/OniAnvil/cs.html)**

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
**Čeština** •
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

## Obsah

- [Úvod](#úvod)
- [Hlavní pilíře v kostce](#hlavní-pilíře-v-kostce)
- [Snímky obrazovky a vizuální prohlídka](#snímky-obrazovky-a-vizuální-prohlídka)
- [Kompletní přehled nástrojů (18 nástrojů)](#kompletní-přehled-nástrojů-18-nástrojů)
- [Funkční dokumentace](#funkční-dokumentace)
  - [1. Architektura zaměřená na atlas a otevřené ukládání](#1-architektura-zaměřená-na-atlas-a-otevřené-ukládání)
  - [2. Skupiny vrstev, 16 režimů prolnutí, ořezové masky a časová osa](#2-skupiny-vrstev-16-režimů-prolnutí-ořezové-masky-a-časová-osa)
  - [3. Živý náhled animace v reálném čase a celoobrazovkový režim](#3-živý-náhled-animace-v-reálném-čase-a-celoobrazovkový-režim)
  - [4. Onion Skinning a interpolace mezisnímků](#4-onion-skinning-a-interpolace-mezisnímků)
  - [5. Referenční vrstva a převod skici na sprite](#5-referenční-vrstva-a-převod-skici-na-sprite)
  - [6. Procedurální generátory VFX a animací](#6-procedurální-generátory-vfx-a-animací)
  - [7. Přesný výběr, RotSprite a Scale2x](#7-přesný-výběr-rotsprite-a-scale2x)
  - [8. Pixelové filtry, živé efekty a experimentální menu Pero](#8-pixelové-filtry-živé-efekty-a-experimentální-menu-pero)
  - [9. Správa palet, varianty postav a barevné přechody](#9-správa-palet-varianty-postav-a-barevné-přechody)
  - [10. Chytré balení atlasu, podpora .aseprite a export do herních enginů](#10-chytré-balení-atlasu-podpora-aseprite-a-export-do-herních-enginů)
  - [11. Klasická ergonomie, 35 motivů, 37 jazyků a obnova po pádu](#11-klasická-ergonomie-35-motivů-37-jazyků-a-obnova-po-pádu)
  - [12. Studio Tilemap a Tilesetů](#12-studio-tilemap-a-tilesetů)
  - [13. Vestavěný desktopový MCP server (40 nástrojů pro AI agenty a PNG vize)](#13-vestavěný-desktopový-mcp-server-40-nástrojů-pro-ai-agenty-a-png-vize)
- [Ovládání a klávesové zkratky](#ovládání-a-klávesové-zkratky)
- [Začínáme](#začínáme)
  - [Samostatné binární balíčky](#samostatné-binární-balíčky)
  - [Sestavení ze zdrojového kódu](#sestavení-ze-zdrojového-kódu)
- [Formát souborů a doprovodná architektura](#formát-souborů-a-doprovodná-architektura)
- [Přispívání a poděkování](#přispívání-a-poděkování)
- [Licence a vyloučení odpovědnosti](#licence-a-vyloučení-odpovědnosti)

---

## Úvod

**OniAnvil** (*z **Oni**on-Skinning + **Anvil** Sprite Forge*) je rychlé, open-source studio pro pixel art a animaci spritů napsané v jazyce Rust. Běží nativně s hardwarovou akcelerací (`wgpu`) na Windows, Linuxu a macOS Universal i přímo v moderních prohlížečích přes WebAssembly (`glow`).

Většina editorů spritů zachází s animací jako s izolovanými vrstvami, které musíte před použitím v herním enginu sloučit, rozřezat a znovu zabalit. **OniAnvil pracuje s důrazem na atlas:** textura sprite sheetu (`atlas_rgba`) je hlavním zdrojem pravdy. Snímky, skupiny vrstev, režimy prolnutí, animační značky, okraje 9-slice i akční body zůstávají neustále synchronizovány s atlasem.

## Hlavní pilíře v kostce

- **Klasické rozhraní bez rušivých prvků**: Známé uspořádání pracovní plochy (18 ikonových nástrojů vlevo, plátno uprostřed, živý náhled a paleta vpravo, vícestopá časová osa dole), režim soustředění <kbd>Tab</kbd>, vyhledávací **Paleta příkazů** a plné přemapování klávesových zkratek s detekcí konfliktů.
- **Rychlý, lehký a dostupný všude**: Okamžitý nativní start v Rustu, přírůstkové vykreslování Pixel-Perfect, **Windows / Linux (`.tar.gz` a `.deb`) / macOS Universal / Prohlížeč (WASM)**, **37 nativních jazyků** a **35 motivů ověřených dle WCAG AA**.
- **Onion Skinning a mezisnímky**: Vícesnímkové prosvítání (tónování předchozího/následujícího snímku, pokles krytí, zacyklení) v kombinaci se **4 režimy interpolace snímků** (*Tok pixelů*, *Koherentní pohyb*, *Ditherový morfing*, *Prolnutí*).
- **Referenční vrstva a rasterizátor skic**: Obkreslujte předlohy PNG/JPEG/WebP (`Pixely 1:1`, měřítko, otočení, krytí) nebo převádějte koncepty a AI grafiku přímo na ostré pixelové sprity pomocí **7 režimů vzorkování**, **10 algoritmů ditheringu** a odstranění pozadí Chroma Key.
- **Procedurální generátory VFX, 2.5D osvětlení a fyziky**: Plynule zacyklený **Generátor ohně / VFX** (se sledováním akčního bodu), **Fyzika látek FX**, **Engine 2.5D světla a textur** (malovatelné mapy hloubky/záře/náklonu a až 4 barevná světla přichycená k paletě), **Fyzikální částice s kolizí se sprity**, **Stylizovaný pixelový text**, **Oblouk seku**, *Záblesk zásahu*, *Paobraz*, *Automatická nečinnost*, *Cyklus barev*, *Stín na zemi* a **Posun plátna se zavinutím** s živým náhledem.
- **Studio Tilemap a Tilesetů**: Převádějte pixelové vrstvy na tilemapy a zpět, přepínejte režimy `Dlaždice` / `Pixely` (úprava pixelů dlaždice okamžitě aktualizuje všechny její výskyty), převracejte a otáčejte štětce dlaždic (`H`/`V`/`90°`), deduplikujte dlaždice (`Sloučit duplicity` s detekcí symetrie, `Odstranit nepoužité`) a exportujte archy tilesetů nebo JSON.
- **Profesionální zásobník vrstev, `.aseprite` roundtrip a export WebM**: Vnořené **skupiny vrstev**, **16 režimů prolnutí**, **ořezové masky**, **krytí buňky (cel opacity)**, binární **import a export** `.aseprite` / `.ase`, **export videa WebM** v čistém Rustu, chytrá deduplikace atlasu, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` a dávkový export `.zip`.
- **Vestavěný desktopový MCP server (40 AI nástrojů)**: Lokální server Model Context Protocol na `127.0.0.1:7842/mcp` se **40 nástroji**, **PNG vizí**, můstkem na pozadí, volitelným ověřením Bearer tokenem a plným Zpět/Znovu, aby AI agenti (Claude, Cursor, Antigravity) mohli bezpečně prohlížet, kreslit, animovat a exportovat sprity.
- **Vestavěná bezpečnost**: Neblokující **automatické ukládání na pozadí každých 45 sekund** s obnovou po pádu, atomické zápisy `.png` + `.onianvil.json`, karty více dokumentů a **Vizuální historie** Zpět/Znovu.

---

## Snímky obrazovky a vizuální prohlídka

> 🎬 **Sledujte video ukázky online:** Interaktivní HTML5 přehrávače všech 8 ukázek pracovních postupů, nástrojů a generátorů najdete na **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (nebo přímo v [`docs/video/`](video)):
> [Pracovní postup a Onion Skin](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Převod skici na sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Mezisnímky](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Oheň / VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Oblouk seku](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Procedurální animace](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [Dlaždice 3×3 a symetrie](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézierova křivka](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Hlavní plátno a pracovní plocha
*Výkonné prostředí pro pixel art s hardwarově akcelerovaným náhledem, vícestopou časovou osou, živým náhledem, vzorky palety a přesnými panely nástrojů.*

<p align="center">
  <img src="screenshots/main.png" alt="Hlavní pracovní plocha OniAnvil Tmavá" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="Hlavní pracovní plocha OniAnvil Světlá" width="950" />
</p>

<br/><br/>

### 2. Vícestopá časová osa animace
*Nelineární vícestopá časová osa se vrstvenými stopami (`V1, V2...`), propojenými instancemi buněk (`🔗`), násobiteli trvání a barevně odlišenými animačními značkami.*

<p align="center">
  <img src="screenshots/timeline.png" alt="Vícestopá časová osa OniAnvil" width="950" />
</p>

<br/><br/>

### 3. Přesné nástroje a lišta akcí
*Kompletní sada 18 kreslicích nástrojů s 1- a 2-sloupcovým dokem založeným na ikonách (`34×28` tlačítka s nápovědou) a čistou kontextovou lištou pro velikost štětce, Pixel-Perfect, zamčení alfa kanálu, symetrii (Vodor., Svis., Čtyřnásobná, Diagonální, 8×) a režimy zobrazení.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="Lišta akcí OniAnvil" /><br/><br/>
  <img src="screenshots/tools.png" alt="Nástroje OniAnvil ve 2 sloupcích" />
</p>

<br/><br/>

### 4. Živý náhled animace a celoobrazovkový režim
*Samostatný dok živého přehrávání s filtrováním značek, režimy Pozpátku/Ping-Pong, nastavitelným FPS, ovládáním přiblížení/posunu a oříznutým celoobrazovkovým náhledem (`Přizpůsobit` / zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="Živý náhled OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="Zoom v živém náhledu" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Celoobrazovkový náhled" />
</p>

<br/><br/>

### 5. Správa palety, záměna barev a barevné přechody
*Komplexní barevný engine se vzorky Popředí/Pozadí, automatickým generováním dvoubodových barevných přechodů a pojmenovanými variantami palety.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="Paleta a záměny OniAnvil" />
</p>

<br/><br/>

### 6. Obkreslování referenční skici a pokročilý převod „Skica na sprite“
*Načtěte konceptové skici nebo fotografie jako podklad či překrytí s ovládáním transformace, chytrým vzorkováním s přichycením k paletě a vícesnímkovým Onion Skinningem.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="Skica a Onion Skin OniAnvil" />
</p>

<br/>

#### Převod skici na sprite (Rasterizátor konceptů a AI grafiky)
*Převeďte referenční skici a AI obrázky přímo na ostré pixelové sprity pomocí 7 vzorkovacích algoritmů (Dominantní, Medián, Priorita kontrastu, Max. sytost, Gaussovský, Průměr oblasti, Středový bod), 10 režimů ditheringu (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Modrý šum, Řádkování) s ochranou obrysů a odstraněním pozadí Chroma Key (na pixelizovaném spritu nebo původní skici).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Dialog Převést skicu na sprite" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Živý náhled převodu skici" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Režimy vzorkování" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 režimů ditheringu" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Odstranění pozadí a ladění barev" />
</p>

<br/><br/>

### 7. Body počátku (Pivot) a kolizní akční body
*Definujte střed otáčení spritu a pojmenované herní body (úchyty zbraní, emitory projektilů, hlava, kroky) pomocí interaktivních prvků přímo na plátně.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="Pivot a akční body OniAnvil" />
</p>

<br/><br/>

### 8. Řezačka archu, 9-Grid a interaktivní náhled 9-Slice
*Automatické dělení hranic spritů pomocí autokorelace, nastavení okrajů 9-slice pro UI a interaktivní náhled změny velikosti 9-Slice s kopírováním JSON jedním kliknutím.*
<p align="center">
  <img src="screenshots/slicer.png" alt="Řezačka archu OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="Editor 9-Slice OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktivní náhled 9-Slice" />
</p>

<br/><br/>

### 9. Efekty obrazu v reálném čase a pixelové filtry (s živým náhledem)
*Všechny dialogy efektů nabízejí živý náhled na plátně, interaktivní kapátka, pixelové filtry Křivky/Posterizace/Odbarvení/Odstranění šumu a nedestruktivní zrušení.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Pixelové filtry" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Generátor obrysu" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Nahradit barvu" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Odstín, sytost a kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Maticový filtr" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Přemapovat na paletu" />
</p>

<br/><br/>

### 10. Procedurální generátory VFX a animací
*Generujte plynule zacyklený oheň/kouř/plazmu se sledováním akčního bodu, Záblesk zásahu / Paobraz / Auto-nečinnost / Cyklus barev / Stín na zemi, Oblouky seku a Posun plátna se zavinutím.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Generátor ohně / VFX" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Generátory procedurálních animací" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Generátor oblouku seku" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Posun plátna se zavinutím" />
</p>

<br/><br/>

### 11. Mřížka plátna a režimy pozadí
*Plynule přepínejte mezi pixelovou mřížkou, mřížkou dlaždic, tmavou šachovnicí, světlou šachovnicí a vlastními jednolitými barvami pozadí.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Mřížka a tmavá šachovnice" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Světlá šachovnice" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Vlastní jednolité pozadí" />
</p>

<br/><br/>

### 12. Průvodce novým projektem
*Nastavte rozměry plátna, počet snímků, rozložení sloupců mřížky a vyberte si z více než 20 autentických retro palet při založení projektu.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Průvodce novým projektem" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Palety nového projektu" />
</p>

<br/><br/>

### 13. 35 autentických retro a moderních motivů
*Zahrnuje vizuální barevné tečky ve stylu DaisyUI, kompaktní posuvnou nabídku, Studio Dark, Studio Light, CRT Jantarový/Zelený/Azurový fosfor, retro konzole (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) a designové motivy.*
<p align="center">
  <img src="screenshots/themes.png" alt="Nabídka motivů" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="Motiv CRT Jantar" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="Motiv PSX" />
</p>

<br/><br/>

### 14. Systém nabídek, Paleta příkazů a nastavitelné zkratky
*Kompaktní horní nabídky zarovnané podle ikon (`Soubor`, `Úpravy`, `Výběr`, `Filtry`, `Pero`, `Generovat`, `Zobrazení`, `Jazyk`, `Nápověda`), vyhledávací Paleta příkazů, plné nastavení zkratek s ochranou proti konfliktům a přehledná obrazovka klávesových zkratek.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Nabídka Soubor" />
  <img src="screenshots/edit_menu.png" alt="Nabídka Úpravy" />
  <img src="screenshots/select_menu.png" alt="Nabídka Výběr" />
  <img src="screenshots/filters_menu.png" alt="Nabídka Filtry" />
  <img src="screenshots/pen_menu.png" alt="Nabídka Pero (Experimentální)" />
  <img src="screenshots/generate_menu.png" alt="Nabídka Generovat" />
  <img src="screenshots/view_menu.png" alt="Nabídka Zobrazení" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Paleta příkazů" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Nastavit klávesové zkratky" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Okno nápovědy a zkratek" />
</p>

<br/><br/>

### 15. Změna velikosti plátna 9-Grid a interpolace snímků
*Interaktivní 9bodová kotevní mřížka (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) pro rozšíření nebo oříznutí plátna s ukotvením obsahu do libovolného rohu či středu a syntéza mezisnímků pomocí 4 pohybových algoritmů.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="Změna velikosti 9-Grid" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Generátor mezisnímků" />
</p>

</div>

---

## Kompletní přehled nástrojů (18 nástrojů)

OniAnvil obsahuje 18 přesných nástrojů pro kreslení, štětce, tvary, výběr a metadata. Ikony pocházejí z open-source sady **Font Awesome Free** *(Ikony: CC BY 4.0, Písma: SIL OFL 1.1)*.

| Nástroj | Ikona | Zkratka | Velikost štětce | Pixel Perfect | Popis |
|:---|:---:|:---:|:---:|:---:|:---|
| **Tužka** | ✏️ | <kbd>B</kbd> | 1..32 px | Ano | Hlavní kreslicí nástroj s přírůstkovým čištěním rohů **Pixel-Perfect**, vlastními razítky z výběru (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) a rotací razítka. |
| **Guma** | 🧹 | <kbd>E</kbd> | 1..32 px | Ano | Maže pixely zpět na průhlednost (`[0, 0, 0, 0]`), podporuje Pixel-Perfect při 1px a náhradu barvy pravým tlačítkem. |
| **Kapátko** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Ne | Levé tlačítko nabere barvu Popředí; pravé tlačítko nabere barvu Pozadí z plátna, vrstev nebo referenční skici. |
| **Plechovka barvy** | 🪣 | <kbd>G</kbd> | Není | Ne | Frontové BFS vyplňování s nastavitelnou tolerancí barvy (`0..=255`) a respektováním hranic výběru. |
| **Přechod** | 🌈 | <kbd>G</kbd> *(přepnout)* | Není | Ne | Lineární, radiální a úhlové přechody mezi barvou Popředí a Pozadí s předvolbami a ditheringem Bayer. |
| **Čára** | 📏 | <kbd>L</kbd> | 1..16 px | Ne | Bresenhamova přímka s živým náhledem tažení a uzamčením úhlů 45°/90° klávesou <kbd>Shift</kbd>. |
| **Křivka** | 〰️ | <kbd>C</kbd> | 1..16 px | Ano | 3kliková kvadratická Bézierova křivka (podporuje Pixel-Perfect při 1px). |
| **Obdélník** | ⬜ | <kbd>U</kbd> | 1..16 px | Ne | Obrysové nebo vyplněné obdélníky. Podržte <kbd>Shift</kbd> pro čtverec 1:1. |
| **Elipsa** | ⭕ | <kbd>O</kbd> | 1..16 px | Ne | Středové elipsy a kružnice. Podržte <kbd>Shift</kbd> pro dokonalou kružnici. |
| **Štětec ditheringu** | 🏁 | <kbd>D</kbd> | 1..32 px | Ne | Kreslí střídavé šachovnicové vzory ditheringu mezi barvou Popředí a Pozadí. |
| **Nástroj stínování** | 🌓 | <kbd>S</kbd> | 1..32 px | Ne | Přírůstkové zesvětlování (Dodge) a ztmavování (Burn) podle barevných přechodů aktivní palety. |
| **Sprej** | 💨 | <kbd>Y</kbd> | 1..32 px | Ne | Náhodný rozprach pixelů s nastavitelnou hustotou/poloměrem a podporou dlaždicového zavinutí. |
| **Rozmazání** | 👆 | <kbd>K</kbd> | 1..32 px | Ne | Rozmazání pixelů bezpečné pro alfa kanál (premultiplied) bez tmavých lemů na okrajích. |
| **Rozptyl** | ✨ | <kbd>J</kbd> | 1..32 px | Ne | Rozptyluje stopy štětce nebo zachycená vlastní razítka s odchylkou polohy a rotací. |
| **Obdélníkový výběr** | ⬚ | <kbd>M</kbd> | Není | Ne | Obdélníkový výběr s animovaným okrajem, modifikátory Přidat/Odečíst/Průnik a přesunem tažením. |
| **Laso** | ➰ | <kbd>Q</kbd> | Není | Ne | Volné polygonální laso s řádkovým vyplněním oříznutým na snímek i přes křížící se smyčky. |
| **Kouzelná hůlka** | 🪄 | <kbd>W</kbd> | Není | Ne | Souvislý nebo globální výběr stejné barvy s nastavitelnou RGB tolerancí. |
| **Bod počátku (Pivot)** | 🎯 | <kbd>P</kbd> | Není | Ne | Interaktivní umístění počátku spritu (`0..=fw`, `0..=fh`) a pojmenovaných herních akčních bodů (`weapon`, `head`, `emitter` atd.). |

---

## Funkční dokumentace

### 1. Architektura zaměřená na atlas a otevřené ukládání

V OniAnvil představuje hlavní texturový atlas (`atlas_rgba`) skutečný sprite sheet načítaný herním enginem:
- **Režim snímku (`1`)**: Zaměří se na jeden aktivní animační snímek a okamžitě aktualizuje jeho buňku v atlasu.
- **Režim atlasu (`2`)**: Zobrazí celou mřížku sprite sheetu pro kontrolu zarovnání a hromadné úpravy.
- **Duální doprovodné ukládání**: Projekty se ukládají jako standardní bezztrátový `.png` spolu s lehkým doprovodným souborem `.onianvil.json` obsahujícím skupiny vrstev, režimy prolnutí, značky, násobitele trvání, pivoty, okraje 9-slice a varianty palety.
- **Změna velikosti 9-Grid, Re-Grid a Auto-ořez**: Rozšiřte nebo ořízněte plátno ukotvené k jednomu z 9 kvadrantů (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), přeuspořádejte mřížku nebo automaticky ořízněte prázdné okraje z nabídky `Úpravy`.

### 2. Skupiny vrstev, 16 režimů prolnutí, ořezové masky a časová osa

Spodní časová osa spojuje stopy snímků ve stylu NLE s profesionálním skládáním obrazu:
- **Skupiny vrstev a hierarchie**: Uspořádejte vrstvy do sbalitelných složek s ovládáním odsazení.
- **16 režimů prolnutí, ořezové masky a krytí buňky**: Skládejte pomocí Normální, Násobit, Závoj, Překrytí, Ztmavit, Zesvětlit, Zesvětlit barvy, Ztmavit barvy, Tvrdé světlo, Měkké světlo, Rozdíl, Vyloučení, Odstín, Sytost, Barva a Světlost; ořezávejte vrstvy podle vrstvy níže; a nastavujte krytí jednotlivých snímků bez duplikování stop.
- **Ovládání stop a snímků**: Viditelnost, zámek úprav, sloučení dolů, násobitele trvání (`2×`, `3×`), propojené snímky (`🔗`), barevné animační značky (`idle`, `walk`, `attack`) a přehrávání Vpřed / Pozpátku / Ping-Pong (`1..=120` FPS).

### 3. Živý náhled animace v reálném čase a celoobrazovkový režim

- **Dok živého náhledu**: Přehrává animace nezávisle na přiblížení/posunu plátna, s filtrováním značek, proměnlivou rychlostí, přiblížením/posouváním a synchronizovaným pozadím (Tmavá/Světlá šachovnice, Vlastní jednolitá barva nebo Purpurová `#FF00FF`).
- **Celoobrazovkový náhled**: Samostatné okno bez rušivých prvků pro kontrolu siluety a načasování animace na celé obrazovce s možností `Přizpůsobit` / zoom.

### 4. Onion Skinning a interpolace mezisnímků

- **Pokročilý Onion Skinning**: Nezávislé tónování předchozích/následujících snímků, nastavitelné křivky poklesu krytí, zacyklení mezi prvním a posledním snímkem a rychlý náhled klávesou <kbd>Mezerník</kbd>.
- **Interpolace mezisnímků (Experimentální)**: Vytvářejte mezisnímky mezi dvěma klíčovými pózami pomocí **4 pohybových algoritmů**:
  - **Tok pixelů** (vektorové trajektorie posunu),
  - **Koherentní pohyb** (sledování pevných shluků zachovávající čisté siluety),
  - **Ditherový morfing** (uspořádaný Bayerův přechod),
  - **Prolnutí** (plynulé alfa prolínání),
  s režimy směru Obousměrný / Vpřed / Pozpátku, rozsahem aktivní nebo všech vrstev a interaktivním náhledem.

### 5. Referenční vrstva a převod skici na sprite

- **Referenční vrstva**: Načtěte předlohy PNG, JPEG nebo WebP jako Podklad či Překrytí se zoomem, posunem, rotací, krytím, přepínačem `Pixely 1:1` a kapátkem přichyceným k paletě.
- **Převést skicu na sprite**: Převeďte koncepty nebo AI obrázky na ostré sprity pomocí **7 režimů vzorkování** (*Dominantní*, *Medián*, *Priorita kontrastu*, *Max. sytost*, *Gaussovský*, *Průměr oblasti*, *Středový bod*), **10 algoritmů ditheringu** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Modrý šum*, *Řádkování*) s ochranou okrajů obrysu, odstraněním pozadí Chroma Key (záplavově nebo globálně na originálu či pixelizovaném obrázku) a laděním Kontrastu/Sytosti.

### 6. Procedurální generátory VFX a animací

- **Generátor ohně / VFX**: Plynule zacyklený oheň, kouř a plazma s předvolbami, ditheringem, posuvníky větru/turbulence, sledováním `Akčního bodu` emitoru a zapečením do nové vrstvy jedním kliknutím.
- **Fyzika látek FX**: Animujte pláště, vlajky, prapory, vlasy a sukně s 5 předvolbami, interaktivním umisťováním špendlíků přímo v náhledu, fyzikou větru/vln/poryvů, dynamickým stínováním záhybů, přichycením k paletě a zapečením bezešvých smyček o `4/6/8/12/16` snímcích.
- **Engine 2.5D světla a textur**: Automaticky zkosené a malovatelné mapy hloubky/reliéfu/náklonu (`Vyvýšené`, `Ploché`, `Hluboké`, `Záře`, `Náklon`), až **4 přetahovatelná barevná světla** kvantizovaná přesně do aktivní palety, 5 procedurálních textur mikroreliéfu (`Kámen`, `Kov`, `Dřevo`, `Cihla`, `Šupiny`) a bezešvé zapečení animovaných světelných smyček `Statické / Oběh / Průchod / Pulz`.
- **Generátor fyzikálních částic s kolizí se sprity**: 6 předvoleb (`Jiskry`, `Déšť`, `Sníh`, `Prach`, `Sliz`, `Uhlíky`), 4 emitory (`Bod`, `Čára`, `Kruh`, `Okraj spritu`), subkroková kolize pixelů a odraz podle normály povrchu od neprůhledných siluet spritu a podlahy, 3barevné přechody životnosti, přichycení k paletě a bezešvé smyčky.
- **Stylizovaný pixelový text**: 3 vestavěná pixel-perfect bitmapová písma v čistém Rustu (`Klasické 5×7` s plnou latinkou a cyrilicí, `Kompaktní 3×5`, `Tučné 7×7`), 5 stylových předvoleb (`Arkádové zlato`, `RPG dialog`, `Kyber neon`, `Zásah`, `Tesáno do kamene`), přechody s ditheringem Bayer 2×2, obrysy, vržené stíny a volitelná vlnová animace.
- **Generátory procedurálních animací**: Vytvářejte animace *Záblesk zásahu*, *Paobraz*, *Auto-nečinnost*, *Cyklus barev* a *Stín na zemi* přímo do atlasu.
- **Generátor oblouku seku**: Syntetizujte švihové stopy zbraní s nastavitelným rozsahem, tloušťkou a dozníváním.
- **Posun plátna se zavinutím**: Posouvejte pixely plátna vodorovně a svisle se zavinutím a živým náhledem pro tvorbu bezešvých dlaždic.

### 7. Přesný výběr, RotSprite a Scale2x

- **Sada pro výběr**: Obdélníkový výběr, polygonální Laso, Kouzelná hůlka, Rozšířit / Zúžit / Okraj (Kruh, Čtverec, Kosočtverec), Invertovat, Smazat a Kopírovat/Vyjmout/Vložit napříč snímky.
- **Pixelově bezpečné transformace**: Otáčení o libovolný úhel pomocí **RotSprite** nebo Nejbližšího souseda (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) a zvětšení **Scale2x** bez rozmazání.
- **Ergonomie plátna**: Zamknout alfa kanál, dočasné vodorovné převrácení pohledu (<kbd>Alt</kbd>+<kbd>F</kbd>), pravítka a vodítka (<kbd>Ctrl</kbd>+<kbd>R</kbd>) a **8směrná / diagonální symetrie** společně s dlaždicovým kreslením `3×3`, Vodorovným a Svislým.

### 8. Pixelové filtry, živé efekty a experimentální menu Pero

- **Pixelové filtry**: Křivky (RGB + kanály R/G/B), Posterizace, Odbarvení (Jas Rec.709) a Odstranění šumu s živým náhledem na plátně.
- **Živé efekty**: Nahradit barvu (<kbd>Shift</kbd>+<kbd>R</kbd>) s kapátkem plátna/palety, Úprava barev HSV (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Automatický generátor obrysu (Vnější/Vnitřní, spoje Kruh/Čtverec/Kosočtverec), 3×3 konvoluční jádra (Rozmazání, Doostření, Detekce hran, Reliéf) a Čištění zbloudilých pixelů jedním kliknutím.
- **Menu Pero (Experimentální)**: Přehledně oddělená horní nabídka pro dynamiku přítlaku tabletu (Velikost / Krytí), stabilizátor štětce a předvolby štětců.

### 9. Správa palet, varianty postav a barevné přechody

- **Více než 25 vestavěných palet**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 a další.
- **Import a export**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) a vzorky `.png`.
- **Variace postav a přechody**: Definujte pojmenované vzhledy (Výchozí, Zlatá, Stín atd.) s okamžitým přemapováním celého atlasu, Přemapovat na paletu s ditheringem a automatickou tvorbu 2bodových barevných přechodů.

### 10. Chytré balení atlasu, podpora .aseprite a export do herních enginů

- **Chytrý balič atlasu**: Ořez prázdných okrajů, rozměry Mocniny dvou (POT), extruze okrajů (odstraňující prolínání textur), **přeskakování prázdných snímků** a **uložení shodných snímků pouze jednou** s přesným přemapováním značek a řezů.
- **Binární import a export `.aseprite` / `.ase`**: Plná výměna vrstev, skupin, propojených buněk, režimů prolnutí, délek snímků, značek a řezů (8bit indexované i RGBA).
- **Exporty pro enginy a zdroje**: **Export videa WebM** v čistém Rustu (kodér `.webm` VP8 s předvolbami kvality/měřítka/FPS), Godot 4 `SpriteFrames` (`.tres`), standardní JSON sprite sheetu, animovaný `GIF` (čištění pozadí), animovaný `APNG`, Windows `.ico` / `.cur` (s aktivními body z Pivotu), sekvence PNG `.zip` a **Dávkový export (.zip)** podle animační značky, vrstvy nebo částí 9-slice.
- **Řezačka archu a interaktivní 9-Slice**: Automatická detekce hranic spritů ze surových archů a testování škálovatelných UI prvků 9-slice s exportem JSON jedním kliknutím.

### 11. Klasická ergonomie, 35 motivů, 37 jazyků a obnova po pádu

- **Paleta příkazů a vlastní zkratky**: Vyhledejte libovolnou akci v Paletě příkazů, přenastavte zkratky s ochranou proti konfliktům a prohlédněte si všechna přiřazení v přehledném okně Zkratky (<kbd>F1</kbd>).
- **Režim soustředění a více karet**: Skryjte všechny doky klávesou <kbd>Tab</kbd>, pracujte s více otevřenými projekty na kartách a otevírejte nedávné soubory z úvodní obrazovky nebo z `Soubor → Otevřít nedávné`.
- **35 motivů a 37 jazyků**: Studio Dark/Light, Systémový (automaticky synchronizující světlou časovou osu), CRT terminály a retro motivy konzolí/PC — vše ověřeno pro kontrast WCAG AA — plus kompletní nativní překlady rozhraní do **37 jazyků**.
- **Automatické ukládání a vizuální historie**: Neblokující automatické ukládání na pozadí každých 45 sekund s obnovou po pádu, atomické zápisy a Vizuální historie Zpět/Znovu.

### 12. Studio Tilemap a Tilesetů

- **Obousměrný převod vrstev**: Převeďte libovolnou pixelovou vrstvu na tilemapu `8×8`, `16×16`, `24×24` nebo `32×32` a zapečte ji zpět na pixely (do aktivní nebo nové vrstvy) s plným Zpět.
- **Živě synchronizované režimy `Dlaždice` a `Pixely`**: Pokládejte, mažte a nabírejte dlaždice s transformacemi `Převrátit H`, `Převrátit V` a `Otočit o 90°` v režimu `Dlaždice`, nebo malujte jednotlivé pixely dlaždice v režimu `Pixely` a okamžitě aktualizujte všechny výskyty v celé mapě.
- **Optimalizace a export Tilesetu**: Deduplikujte dlaždice funkcí **Sloučit duplicity** (volitelně se shodou převrácených/otočených symetrií), odstraňte nepoužité dlaždice pomocí **Odstranit nepoužité**, zkopírujte kompaktní **JSON Tilemapy** nebo zapečte optimalizovaný **Arch Tilesetu** do nové vrstvy.

### 13. Vestavěný desktopový MCP server (40 nástrojů pro AI agenty a PNG vize)

OniAnvil v desktopových sestaveních obsahuje vestavěný lokální server **Model Context Protocol (MCP)** (`Nápověda → MCP server (AI agenti)...`), který umožňuje AI agentům pro kódování a grafiku (Claude, Cursor, Antigravity a jakémukoli MCP klientovi) bezpečně prohlížet, kreslit, animovat, filtrovat a exportovat otevřené projekty spritů.

- **Lokální a bezpečný**: Naslouchá výhradně na `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), ve výchozím nastavení vypnutý, podporuje volitelné ověření **Bearer tokenem**, zobrazuje živý protokol **Nedávná aktivita agentů**, nabízí tlačítko na 1 kliknutí **Kopírovat JSON konfigurace MCP**, běží s můstkem na pozadí (agenti pracují i bez zaměření okna) a každou úpravu obaluje plným **Undo/Redo**.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategorie | Počet | Implementované MCP nástroje |
|:---|:---:|:---|
| **Projekt, navigace a historie** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Vize a inspekce pixelů** | 3 | `render_frame_png` *(obrázek PNG v base64)*, `render_spritesheet_png` *(atlas PNG v base64)*, `get_frame_pixels` |
| **Kreslicí primitivy a pixelová mřížka** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII paletová grafika)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Operace se snímky a transformace** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Vrstvy a prolnutí** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(viditelnost, krytí, režim prolnutí, zámek)*, `move_layer`, `merge_layer_down` |
| **Palety** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtry, procedurální FX a mezisnímky** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Pivot, akční body a export** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Ovládání a klávesové zkratky

> [!NOTE]
> V systému macOS používejte **<kbd>Command (⌘)</kbd>** všude tam, kde je níže uvedeno **<kbd>Ctrl</kbd>**.

| Zkratka | Nástroj / Akce | Popis |
|:---|:---|:---|
| <kbd>B</kbd> | **Tužka** | Přesné kreslení 1px s volitelným režimem Pixel-Perfect |
| <kbd>E</kbd> | **Guma** | Smazání pixelů zpět na průhlednost |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Kapátko** | Nabrat barvu z pixelů plátna nebo referenční skici |
| <kbd>G</kbd> | **Plechovka barvy / Přechod** | Přepínání mezi výplní a přechodem s ditheringem |
| <kbd>L</kbd> | **Čára** | Kreslení rovných čar s živým náhledem a přichycením Shift |
| <kbd>C</kbd> | **Křivka** | 3kliková kvadratická Bézierova křivka |
| <kbd>U</kbd> | **Obdélník** | Geometrický obrys nebo výplň obdélníku a čtverce |
| <kbd>O</kbd> | **Elipsa** | Geometrický obrys nebo výplň elipsy a kružnice |
| <kbd>D</kbd> | **Štětec ditheringu** | Kreslení šachovnicových maticových vzorů ditheringu |
| <kbd>S</kbd> | **Nástroj stínování** | Přírůstkové zesvětlení / ztmavení podle palety |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Sprej / Rozmazání / Rozptyl** | Texturový sprej, premultiplied rozmazání a rozptyl razítek |
| <kbd>M</kbd> | **Obdélníkový výběr** | Obdélníkový výběr oblasti s pochodujícími mravenci |
| <kbd>Q</kbd> | **Laso** | Volný polygonální výběr od ruky |
| <kbd>W</kbd> | **Kouzelná hůlka** | Výběr souvislých barevných oblastí |
| <kbd>P</kbd> | **Bod počátku (Pivot)** | Umístění počátku spritu a akčních bodů |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Režim soustředění / Převrátit pohled** | Skrýt boční panely (<kbd>Tab</kbd>) nebo zrcadlit pohled plátna (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Prohodit barvy** | Prohození barvy Popředí a Pozadí |
| <kbd>[</kbd> / <kbd>]</kbd> | **Velikost štětce** | Zmenšit / Zvětšit velikost štětce (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopírovat** | Zkopírovat vybrané pixely do systémové schránky |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Vyjmout** | Vyjmout vybrané pixely do systémové schránky |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Vložit** | Vložit pixely ze schránky do aktivního snímku |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Smazat** | Vymazat pixely uvnitř aktivního výběru |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Vybrat vše** | Vybrat všechny pixely v aktivním snímku |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Zrušit výběr** | Vymazat aktivní masku výběru |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Invertovat výběr** | Invertovat aktivní masku výběru |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Duplikovat snímek** | Duplikovat aktivní snímek na časové ose |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Velikost plátna** | Otevřít okno změny velikosti 9-Grid s ukotvením |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Mezerník</kbd> | **Přehrát / Pozastavit** | Přepnout přehrávání animace na časové ose |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Nahradit barvu** | Otevřít dialog Nahradit barvu s živým náhledem |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Úprava barev** | Otevřít dialog Odstín / Sytost / Kontrast HSV |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Volné otočení** | Otevřít dialog otočení o libovolný úhel (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Zpět** | Vrátit poslední tah nebo akci nástroje |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Znovu** | Zopakovat dříve vrácenou akci |
| <kbd>Mezerník</kbd> + Tažení / Prostřední tlačítko | **Posun plátna** | Plynulý nekonečný posun po plátně |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Kolečko / <kbd>+</kbd> / <kbd>-</kbd> | **Přiblížení** | Pixelově ostré přiblížení na střed kurzoru myši |
| <kbd>1</kbd> / <kbd>2</kbd> | **Režim zobrazení** | Přepínání mezi Zobrazením snímku (<kbd>1</kbd>) a Zobrazením atlasu (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Přizpůsobit plátno** | Automaticky vycentrovat aktivní snímek do pracovní plochy |
| <kbd>F1</kbd> | **Nápověda** | Otevřít okno klávesových zkratek |

---

## Začínáme

### Samostatné binární balíčky

Stáhněte si předkompilované samostatné balíčky z **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** nebo instalujte přes **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Stáhněte `OniAnvil-1.5.0-windows-x86_64.zip`, rozbalte a dvakrát klikněte na `OniAnvil.exe`.
- **Linux**: Stáhněte `OniAnvil-1.5.0-linux-x86_64.tar.gz` (přenosná verze) nebo nainstalujte balíček Debian/Ubuntu `onianvil_1.5.0_amd64.deb`:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Stáhněte `OniAnvil-1.5.0-macos-universal.zip`, rozbalte a přetáhněte `OniAnvil.app` do složky Aplikace. Univerzální binární soubor běží nativně na Apple Silicon (M1/M2/M3/M4) i na Intel Macích.
- **Web**: Spusťte přímo v prohlížeči bez instalace: **[Spustit aplikaci WebAssembly](https://rbm13s.github.io/OniAnvil/app/?lang=cs)**.
  > [!WARNING]
  > Sestavení WebAssembly (prohlížeč) má status **Experimentální**. Vzhledem k omezením sandboxu prohlížeče, rozdílům mezi WebGL/WebGPU a omezením schránky se mohou objevit drobné grafické chyby nebo nižší výkon oproti nativní desktopové verzi. Pro produkční práci důrazně doporučujeme nativní sestavení.

---

### Sestavení ze zdrojového kódu

#### Prerekvizity
- **Rust Toolchain**: Nainstalujte Rust (doporučeno 1.88+) přes [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Závislosti pro sestavení na Linuxu** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Kompilace a spuštění nativní desktopové verze
```bash
# Klonování repozitáře
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Spuštění sady testů
cargo test

# Sestavení a spuštění optimalizované release verze
cargo run --release
```

#### 2. Kompilace verze WebAssembly (přes Trunk)
```bash
# Instalace cíle wasm32 a nástroje Trunk
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Spuštění lokálního vývojového serveru s živým přenačítáním
trunk serve

# Sestavení optimalizovaných souborů do docs/app/
./build_wasm.sh        # Na Linux/macOS
./build_wasm.ps1       # Ve Windows PowerShell
```

---

## Formát souborů a doprovodná architektura

OniAnvil se vyhýbá proprietárním binárním formátům. Každý projekt tvoří dva čisté soubory vhodné pro správu verzí:

```
moje_postava/
├── moje_postava.png            # Standardní PNG sprite sheet atlas (otevřitelný v každém enginu či prohlížeči)
└── moje_postava.onianvil.json  # Doprovodný soubor metadat
```

Soubor `.onianvil.json` ukládá:
- Konfiguraci mřížky plátna: rozměry snímku, počet sloupců, počet snímků.
- Hierarchii vrstev: skupiny, názvy stop, režimy prolnutí, ořezové masky, krytí, viditelnost, zámek.
- Animační značky: název, indexy počátečního/koncového snímku, směr přehrávání (Vpřed, Pozpátku, Ping-Pong), délky snímků.
- Definice palety: aktivní vzorky barev, pojmenované varianty vzhledu, index aktivního vzhledu.
- Stav referenční skici: cestu k obrázku, měřítko, posun, rotaci, krytí, režim vrstvy.
- Body počátku (Pivot): vlastní akční body, úchyty zbraní a středy kolizí.

---

## Přispívání a poděkování

Příspěvky, hlášení chyb i návrhy nových funkcí jsou srdečně vítány!
1. Udělejte fork repozitáře na GitHubu.
2. Vytvořte větev pro funkci: `git checkout -b feature/muj-novy-nastroj`.
3. Potvrďte změny: `git commit -am 'Přidat nový pixelový nástroj'`.
4. Odešlete větev: `git push origin feature/muj-novy-nastroj`.
5. Otevřete Pull Request.

### Poděkování
- Úvodní ukázkový sprite **"Cat 2D Pixel Art"** vytvořil **xzany** ([stránka na itch.io](https://xzany.itch.io/cat-2d-pixel-art)).
- Vytvořeno pomocí skvělé GUI knihovny **[egui](https://github.com/emilk/egui)** a grafického ekosystému **[wgpu](https://wgpu.rs/)**.
- Ikony rozhraní poskytuje **[Font Awesome Free](https://fontawesome.com)** od @fontawesome (Ikony: CC BY 4.0, Písma: SIL OFL 1.1, Kód: Licence MIT).
- Vestavěné retro palety zahrnují **DB8**, **DB16** a **DB32** od **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)) a klasickou paletu **Windows 95 (256)**.

---

## Licence a vyloučení odpovědnosti

Tento projekt je licencován pod **[Licencí MIT](../LICENSE)**. OniAnvil můžete svobodně používat, upravovat, šířit i začleňovat do komerčních a osobních herních projektů.

### Vyloučení záruky a omezení odpovědnosti
> [!IMPORTANT]
> **OniAnvil** je šířen **zdarma**, **„TAK JAK JE“** a **„JAK JE DOSTUPNÝ“**, bez jakýchkoli záruk či podmínek, výslovných nebo předpokládaných.
>
> Za žádných okolností nenesou autoři, držitelé autorských práv ani přispěvatelé odpovědnost za jakékoli přímé, nepřímé, náhodné, zvláštní, exemplární nebo následné škody (včetně mimo jiné ztráty dat, poškození souborů, selhání hardwaru, ušlého zisku nebo přerušení provozu) vzniklé jakýmkoli způsobem v důsledku používání nebo nemožnosti používat tento software, a to ani v případě, že byli na možnost takových škod upozorněni. Veškerou odpovědnost a riziko za používání tohoto programu přebíráte sami.
