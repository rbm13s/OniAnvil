<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil logotip" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Studio za piksel art i animaciju luka (Onion-Skin) za atlase spremne za igre**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klasična-ergonomija-35-tema-37-jezika-i-oporavak-od-pada)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#početak-rada)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=hr)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Isprobajte OniAnvil u pregledniku (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=hr)** *(⚠️ Eksperimentalna inačica: može sadržavati WebGL/WASM ograničenja i greške)* • **[🌐 Službena web-stranica dokumentacije](https://rbm13s.github.io/OniAnvil/hr.html)**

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
**Hrvatski** •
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

## Sadržaj

- [Uvod](#uvod)
- [Ključni stupovi na prvi pogled](#ključni-stupovi-na-prvi-pogled)
- [Snimke zaslona i vizualni pregled](#snimke-zaslona-i-vizualni-pregled)
- [Sveobuhvatna referenca alata (18 alata)](#sveobuhvatna-referenca-alata-18-alata)
- [Funkcionalna dokumentacija](#funkcionalna-dokumentacija)
  - [1. Arhitektura temeljena na atlasu i pohrana bez zaključavanja](#1-arhitektura-temeljena-na-atlasu-i-pohrana-bez-zaključavanja)
  - [2. Grupe slojeva, 16 načina stapanja, maske izrezivanja i vremenska crta](#2-grupe-slojeva-16-načina-stapanja-maske-izrezivanja-i-vremenska-crta)
  - [3. Pretpregled animacije uživo u stvarnom vremenu i cijeli zaslon](#3-pretpregled-animacije-uživo-u-stvarnom-vremenu-i-cijeli-zaslon)
  - [4. Lukova koža (Onion Skinning) i generiranje međukadrova](#4-lukova-koža-onion-skinning-i-generiranje-međukadrova)
  - [5. Referentni sloj i pretvaranje skice u sprite](#5-referentni-sloj-i-pretvaranje-skice-u-sprite)
  - [6. Proceduralni VFX i generatori animacija](#6-proceduralni-vfx-i-generatori-animacija)
  - [7. Precizan odabir, RotSprite i Scale2x](#7-precizan-odabir-rotsprite-i-scale2x)
  - [8. Piksel filteri, efekti uživo i eksperimentalni izbornik olovke](#8-piksel-filteri-efekti-uživo-i-eksperimentalni-izbornik-olovke)
  - [9. Upravljanje paletom, inačice likova i prijelazi boja](#9-upravljanje-paletom-inačice-likova-i-prijelazi-boja)
  - [10. Pametno pakiranje atlasa, .aseprite razmjena i izvoz za pokretače igara](#10-pametno-pakiranje-atlasa-aseprite-razmjena-i-izvoz-za-pokretače-igara)
  - [11. Klasična ergonomija, 35 tema, 37 jezika i oporavak od pada](#11-klasična-ergonomija-35-tema-37-jezika-i-oporavak-od-pada)
  - [12. Studio za mape pločica i skupove pločica (Tilemap & Tileset)](#12-studio-za-mape-pločica-i-skupove-pločica-tilemap--tileset)
  - [13. Ugrađeni desktop MCP poslužitelj (40 AI alata i PNG vizija)](#13-ugrađeni-desktop-mcp-poslužitelj-40-ai-alata-i-png-vizija)
- [Kontrole i tipkovnički prečaci](#kontrole-i-tipkovnički-prečaci)
- [Početak rada](#početak-rada)
  - [Samostalne izvršne datoteke](#samostalne-izvršne-datoteke)
  - [Prevođenje iz izvornog koda](#prevođenje-iz-izvornog-koda)
- [Format datoteka i arhitektura pratitelja](#format-datoteka-i-arhitektura-pratitelja)
- [Doprinosi i zahvale](#doprinosi-i-zahvale)
- [Licenca i odricanje od odgovornosti](#licenca-i-odricanje-od-odgovornosti)

---

## Uvod

**OniAnvil** (*od **Oni**on-Skinning + **Anvil** Sprite Forge*) brz je studio otvorenog koda za piksel art i animaciju spriteova napisan u Rustu. Izvodi se izvorno uz hardversko ubrzanje (`wgpu`) na sustavima Windows, Linux i macOS Universal, kao i bez instalacije izravno u suvremenim preglednicima putem WebAssemblyja (`glow`).

Većina uređivača spriteova tretira animaciju kao izolirane slojeve koje morate spojiti, izrezati i ponovno zapakirati prije nego što stignu do pokretača igre. **OniAnvil radi s atlasom na prvom mjestu:** tekstura lista spriteova (`atlas_rgba`) primarni je izvor istine. Okviri, grupe slojeva, načini stapanja, oznake animacija, 9-slice margine i točke radnje u igri ostaju sinkronizirani s atlasom u svakom trenutku.

## Ključni stupovi na prvi pogled

- **Klasično sučelje bez ometanja**: Poznat raspored radnog prostora (18 alata s ikonama s lijeve strane, platno u sredini, pretpregled uživo i paleta s desne strane, višestazna vremenska crta ispod), <kbd>Tab</kbd> način fokusa, pretraživa **Paleta naredbi** i potpuno prilagođavanje prečaca uz otkrivanje sukoba.
- **Brz, lagan i dostupan svugdje**: Trenutačno pokretanje izvornog Rust koda, inkrementalno piksel-precizno iscrtavanje, **Windows / Linux (`.tar.gz` i `.deb`) / macOS Universal / Preglednik (WASM)**, **37 izvornih jezika** i **35 tema provjerenih po WCAG AA standardu**.
- **Lukova koža (Onion Skinning) i međukadrovi**: Višeokvirno prikazivanje duhova (nijansiranje prethodnog/sljedećeg okvira, opadanje neprozirnosti, prelamanje petlje) uz **4 načina interpolacije okvira** (*Pixel Flow*, *Coherent Motion*, *Dither Morph*, *Cross Dissolve*).
- **Referentni sloj i fleksibilna rasterizacija skica**: Precrtavajte PNG/JPEG/WebP reference (`1:1 pikseli`, mjerilo, zakretanje, neprozirnost) ili pretvorite koncept/AI umjetnost izravno u oštre piksel spriteove pomoću **7 načina uzorkovanja**, **10 algoritama ditheringa** i Chroma Key uklanjanja pozadine.
- **Proceduralni VFX, 2.5D osvjetljenje i generatori fizike**: Bešavni ciklički **Generator vatre / VFX** (s praćenjem Action Pointa), **Fizika tkanine (Cloth Physics FX)**, **2.5D sustav osvjetljenja i tekstura** (crtive mape dubine/sjaja/nagiba i do 4 obojena svjetla prilagođena paleti), **Fizičke čestice sa sudarom o sprite**, **Stilizirani piksel tekst**, **Luk zamaha (Slash Arc)**, *Bljesak udarca*, *Trag pokreta*, *Automatsko disanje*, *Kruženje boja*, *Sjena na tlu* i **Pomak platna s omatanjem** uživo.
- **Studio za mape pločica i skupove pločica (Tilemap & Tileset)**: Pretvorite piksel slojeve u mape pločica i natrag, prebacujte načine `Pločice` / `Pikseli` (uređivanje piksela pločice trenutačno ažurira sve instance), zrcalite/zakrećite kistove pločica (`H`/`V`/`90°`), deduplicirajte pločice (`Spoji duplikate` s podudaranjem simetrija, `Ukloni nekorištene`) i izvezite listove skupa pločica ili JSON.
- **Profesionalni stog slojeva, `.aseprite` razmjena i WebM izvoz**: Ugniježđene **grupe slojeva**, **16 načina stapanja**, **maske izrezivanja**, **neprozirnost ćelije po sličici**, binarni `.aseprite` / `.ase` **uvoz i izvoz**, izvorni Rust **WebM video izvoz**, pametna deduplikacija atlasa, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` i skupni `.zip` izvoz.
- **Ugrađeni desktop MCP poslužitelj (40 AI alata)**: Lokalni `127.0.0.1:7842/mcp` Model Context Protocol poslužitelj s **40 alata**, **PNG vizijom**, pozadinskim mostom, opcijskom Bearer token autentifikacijom i potpunim Undo/Redo sustavom kako bi AI agenti (Claude, Cursor, Antigravity) mogli sigurno pregledavati, crtati, animirati i izvoziti spriteove.
- **Ugrađena sigurnost**: Neblokirajuće **automatsko spremanje u pozadini svakih 45 sekundi** s oporavkom od pada, atomično spremanje `.png` + `.onianvil.json`, rad s više kartica i **Vizualna povijest** za poništavanje/ponavljanje.

---

## Snimke zaslona i vizualni pregled

> 🎬 **Pogledajte video demonstracije na mreži:** Interaktivni HTML5 reproduktori za svih 8 demonstracija tijeka rada, alata i generatora dostupni su na **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (ili izravno u [`docs/video/`](video)):
> [Tijek rada i lukova koža](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Pretvaranje skice u sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Međukadrovi](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Vatra VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Luk zamaha](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Proceduralne animacije](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [Pločice 3×3 i simetrija](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézierova krivulja](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Glavno platno i studijski radni prostor
*Visokoučinkoviti piksel radni prostor s hardverski ubrzanim prikazom, višestaznom vremenskom crtom, pretpregledom uživo u stvarnom vremenu, uzorcima palete i preciznim alatnim trakama.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil glavni radni prostor - tamna tema" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil glavni radni prostor - svijetla tema" width="950" />
</p>

<br/><br/>

### 2. Višestazna vremenska crta animacije
*Nelinearna višestazna vremenska crta sa složenim redovima slojeva (`V1, V2...`), povezanim instancama ćelija okvira (`🔗`), množiteljima trajanja i imenovanim oznakama animacija u boji.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil višestazna vremenska crta" width="950" />
</p>

<br/><br/>

### 3. Precizni alati i traka radnji
*Potpun skup od 18 alata za crtanje s prikazom ikona u 1 ili 2 stupca (`34×28` gumbi s opisima), uparen s preglednom kontekstualnom trakom za veličinu kista, piksel-precizno, zaključavanje alfe, simetriju (vodoravno, okomito, kvadro, dijagonalno, 8×) i prekidače prikaza.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil traka radnji" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil alati u 2 stupca" />
</p>

<br/><br/>

### 4. Pretpregled animacije uživo i cijeli zaslon
*Namjenski panel za reprodukciju uživo s filtriranjem oznaka, načinima unatrag / ping-pong, promjenjivim FPS-om, kontrolama zuma/pomicanja i modalnim prozorom za prikaz na cijelom zaslonu (`Prilagodi` / zum).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil pretpregled uživo" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil zum pretpregleda uživo" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Prikaz spritea na cijelom zaslonu" />
</p>

<br/><br/>

### 5. Upravljanje paletom, inačice i prijelazi boja
*Sveobuhvatni sustav boja s poljima za prednju/pozadinsku boju, automatskim generiranjem prijelaza između dviju točaka i imenovanim inačicama palete (skinovima).*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil paleta i inačice" />
</p>

<br/><br/>

### 6. Precrtavanje referentne skice i napredno „Pretvori skicu u sprite“
*Učitajte koncept skice ili fotografije kao podlogu ili prekrivanje uz kontrole transformacije, pametno uzorkovanje boja s privlačenjem paleti i višeokvirno prikazivanje lukove kože.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil skica i lukova koža" />
</p>

<br/>

#### Pretvori skicu u sprite (rasterizator koncepta i AI umjetnosti)
*Pretvorite referentne skice i AI umjetnost izravno u oštre piksel spriteove pomoću 7 preciznih algoritama uzorkovanja (Dominantna, Medijan, Prioritet kontrasta, Maks. kroma, Gaussov, Prosjek područja, Središnja točka), 10 načina ditheringa (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Blue Noise, Scanlines) sa zaštitom rubova obruba i Chroma Key uklanjanjem pozadine (podržava uzorkovanje i s pikseliziranog spritea i s izvorne skice).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Prozor za pretvaranje skice u sprite" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Pretpregled pretvaranja skice uživo" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Načini uzorkovanja" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 načina ditheringa" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Uklanjanje pozadine i ugađanje boja" />
</p>

<br/><br/>

### 7. Točke sidra i točke radnje za koliziju
*Definirajte ishodište spritea i prilagođene imenovane točke za igru (sidra oružja, emiteri projektila, glava, koraci) pomoću interaktivnih gizmoa na platnu.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil sidro i točke radnje" />
</p>

<br/><br/>

### 8. Rezač lista spriteova, 9-Grid skaliranje i interaktivni 9-Slice pregled
*Automatsko prepoznavanje granica spriteova, podešavanje 9-slice margina za UI i interaktivni 9-Slice pregled promjene veličine s kopiranjem JSON-a jednim klikom.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil rezač lista" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Slice uređivač" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktivni 9-Slice pregled" />
</p>

<br/><br/>

### 9. Efekti slike u stvarnom vremenu i piksel filteri (s pretpregledom uživo)
*Svi dijalozi efekata imaju pretpregled platna uživo, interaktivne pipete, piksel filtere (Krivulje / Posterizacija / Desaturacija / Uklanjanje mrlja) i nedestruktivno odustajanje.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Piksel filteri" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Generator obruba" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Zamjena boje" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Nijansa Zasićenost Kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matrični filtar" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Preslikaj na paletu" />
</p>

<br/><br/>

### 10. Proceduralni VFX i generatori animacija
*Generirajte bešavnu cikličku vatru/dim/plazmu s praćenjem Action Pointa, Bljesak udarca / Trag pokreta / Automatsko disanje / Kruženje boja / Sjenu na tlu, Luk zamaha i Pomak platna s omatanjem uživo.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Generator vatre / VFX" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Proceduralni generatori animacija" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Generator luka zamaha" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Pomak platna s omatanjem" />
</p>

<br/><br/>

### 11. Mreža platna i načini pozadine
*Jednostavno mijenjajte između piksel mreže, mreže pločica, tamne šahovnice, svijetle šahovnice i prilagođenih punih boja pozadine.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Mreža i tamna šahovnica" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Svijetla šahovnica" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Prilagođena puna pozadina" />
</p>

<br/><br/>

### 12. Čarobnjak za novi projekt
*Podesite dimenzije platna, okvire, raspored stupaca mreže i odaberite neku od preko 20 autentičnih retro paleta pri pokretanju projekta.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Čarobnjak za novi projekt" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Palete za novi projekt" />
</p>

<br/><br/>

### 13. 35 autentičnih retro i modernih tema
*Uključuje vizualne točkice boja u DaisyUI stilu, kompaktni padajući izbornik, Studio Dark, Studio Light, CRT jantar/zeleni/cijan fosfor, retro konzole (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) i dizajnerske teme.*
<p align="center">
  <img src="screenshots/themes.png" alt="Izbornik tema" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT jantar tema" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX tema" />
</p>

<br/><br/>

### 14. Sustav izbornika, Paleta naredbi i prilagodba prečaca
*Kompaktni gornji izbornici s poravnatim ikonama (`Datoteka`, `Uređivanje`, `Odabir`, `Filteri`, `Olovka`, `Generiraj`, `Prikaz`, `Jezik`, `Pomoć`), pretraživa Paleta naredbi, potpuno prilagođavanje prečaca sa zaštitom od sukoba i grupirani pregled prečaca na jednom zaslonu.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Izbornik Datoteka" />
  <img src="screenshots/edit_menu.png" alt="Izbornik Uređivanje" />
  <img src="screenshots/select_menu.png" alt="Izbornik Odabir" />
  <img src="screenshots/filters_menu.png" alt="Izbornik Filteri" />
  <img src="screenshots/pen_menu.png" alt="Izbornik Olovka (Eksperimentalno)" />
  <img src="screenshots/generate_menu.png" alt="Izbornik Generiraj" />
  <img src="screenshots/view_menu.png" alt="Izbornik Prikaz" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Paleta naredbi" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Postavke prečaca" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Prozor tipkovničkih prečaca" />
</p>

<br/><br/>

### 15. Promjena veličine platna s 9 točaka poravnanja
*Interaktivna mreža od 9 točaka poravnanja (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) za proširivanje ili obrezivanje platna uz zadržavanje sadržaja u bilo kojem kvadrantu ili središtu.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="Prozor za promjenu veličine platna s 9 točaka" />
</p>

<br/><br/>

### 16. Generiranje međukadrova i sinteza pokreta
*Sintetizirajte međukadrove pomoću 4 specijalizirana algoritma pokreta (Pixel Flow vektorski pomak, Coherent Motion praćenje klastera, Dither Morphing, Cross Dissolve) uz pretpregled reprodukcije uživo.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Prozor generatora međukadrova" />
</p>

</div>

---

## Sveobuhvatna referenca alata (18 alata)

OniAnvil sadrži 18 preciznih alata za crtanje, kistove, oblike, odabir i metapodatke. Ikone koriste paket otvorenog koda **Font Awesome Free** *(Ikone: CC BY 4.0, Fontovi: SIL OFL 1.1)*.

| Alat | Ikona | Prečac | Veličina | Piksel-precizno | Opis |
|:---|:---:|:---:|:---:|:---:|:---|
| **Olovka** | ✏️ | <kbd>B</kbd> | 1..32 px | Da | Glavni alat za crtanje s inkrementalnim **Piksel-preciznim** čišćenjem kutova, prilagođenim žigovima iz odabira (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) i rotacijom žiga. |
| **Gumica** | 🧹 | <kbd>E</kbd> | 1..32 px | Da | Briše piksele do prozirnosti (`[0, 0, 0, 0]`), podržava Piksel-precizno na 1px i zamjenu boje desnim klikom. |
| **Pipeta** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Ne | Lijevi klik uzima prednju boju; desni klik uzima pozadinsku boju s platna, slojeva ili referentne skice. |
| **Kantica boje** | 🪣 | <kbd>G</kbd> | N/A | Ne | BFS ispuna s podesivom tolerancijom boje (`0..=255`) i granicama odabira. |
| **Gradijent** | 🌈 | <kbd>G</kbd> *(prebaci)* | N/A | Ne | Linearni, radijalni i kutni gradijenti između prednje i pozadinske boje s predlošcima i Bayer ditheringom. |
| **Linija** | 📏 | <kbd>L</kbd> | 1..16 px | Ne | Bresenhamova linija s pretpregledom uživo i <kbd>Shift</kbd> zaključavanjem pod kutom od 45°/90°. |
| **Krivulja** | 〰️ | <kbd>C</kbd> | 1..16 px | Da | Kvadratna Bézierova krivulja u 3 klika (Piksel-precizno podržano na 1px). |
| **Pravokutnik** | ⬜ | <kbd>U</kbd> | 1..16 px | Ne | Pravokutnici obrubom ili ispunom. Držite <kbd>Shift</kbd> za kvadrat 1:1. |
| **Elipsa** | ⭕ | <kbd>O</kbd> | 1..16 px | Ne | Elipse i krugovi algoritmom srednje točke. Držite <kbd>Shift</kbd> za savršen krug. |
| **Dither kist** | 🏁 | <kbd>D</kbd> | 1..32 px | Ne | Crta naizmjenične šahovničke dither uzorke između prednje i pozadinske boje. |
| **Sjenčanje** | 🌓 | <kbd>S</kbd> | 1..32 px | Ne | Inkrementalno posvjetljivanje (Dodge) i zatamnjivanje (Burn) duž aktivnih prijelaza palete. |
| **Sprej** | 💨 | <kbd>Y</kbd> | 1..32 px | Ne | Nasumično raspršivanje piksela s podesivom gustoćom/radijusom i podrškom za prelamanje pločica. |
| **Razmazivanje** | 👆 | <kbd>K</kbd> | 1..32 px | Ne | Premultiplicirano alfa-sigurno razmazivanje piksela bez tamnih rubova. |
| **Raspršenje** | ✨ | <kbd>J</kbd> | 1..32 px | Ne | Raspršuje poteze kista ili spremljene prilagođene žigove uz pomak i rotaciju. |
| **Pravokutni odabir** | ⬚ | <kbd>M</kbd> | N/A | Ne | Pravokutni okvir s animiranim rubovima, modifikatorima Dodaj/Oduzmi/Presjek i povlačenjem. |
| **Laso odabir** | ➰ | <kbd>Q</kbd> | N/A | Ne | Slobodni poligonalni laso s ispunom ne-nultim namotajem i preko samosijekućih petlji. |
| **Čarobni štapić** | 🪄 | <kbd>W</kbd> | N/A | Ne | Povezani ili globalni odabir sličnih boja s podesivom RGB tolerancijom. |
| **Sidro i točke radnje** | 🎯 | <kbd>P</kbd> | N/A | Ne | Interaktivno postavljanje ishodišta spritea (`0..=fw`, `0..=fh`) i imenovanih točaka za igru (`weapon`, `head`, `emitter` itd.). |

---

## Funkcionalna dokumentacija

### 1. Arhitektura temeljena na atlasu i pohrana bez zaključavanja

U OniAnvilu glavni teksturni atlas (`atlas_rgba`) predstavlja stvarnu teksturu lista spriteova onako kako je učitava vaš pokretač igre:
- **Način rada okvira (`1`)**: Fokusira se na jedan aktivan okvir animacije dok odmah ažurira njegovu ćeliju u atlasu.
- **Način rada atlasa (`2`)**: Prikazuje cijelu mrežu lista spriteova za makro provjere poravnanja i skupna uređivanja.
- **Dvostruka pohrana pratitelja**: Projekti se spremaju kao standardni `.png` list spriteova bez gubitaka i lagani `.onianvil.json` pratitelj koji sprema grupe slojeva, načine stapanja, oznake, množitelje trajanja, sidra, 9-slice margine i skinove palete.
- **Promjena veličine s 9 točaka, promjena mreže i automatsko obrezivanje**: Proširite ili obrežite dimenzije platna u odnosu na bilo koji od 9 kvadranata (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), promijenite raspored stupaca mreže ili automatski obrežite prazne rubove iz izbornika `Uređivanje`.

### 2. Grupe slojeva, 16 načina stapanja, maske izrezivanja i vremenska crta

Donja vremenska crta spaja NLE trake okvira s profesionalnim kontrolama kompozitinga:
- **Grupe slojeva i hijerarhija**: Organizirajte slojeve u sažimive mape uz kontrole uvlačenja/izvlačenja.
- **16 načina stapanja, maske izrezivanja i neprozirnost ćelije**: Kompozitirajte pomoću Običnog, Množenja, Zaslona, Prekrivanja, Zatamnjivanja, Posvjetljivanja, Izbjegavanja/Spaljivanja boje, Tvrdog/Mekog svjetla, Razlike, Isključenja, Nijanse, Zasićenja, Boje i Svjetline; izrežite slojeve prema donjem sloju; podesite neprozirnost po sličici bez dupliciranja traka.
- **Kontrole traka i okvira**: Vidljivost, zaključavanje uređivanja, spajanje prema dolje, množitelji trajanja (`2×`, `3×`), povezani okviri (`🔗`), oznake animacija u boji (`idle`, `walk`, `attack`) i reprodukcija Naprijed / Natrag / Ping-pong (`1..=120` FPS).

### 3. Pretpregled animacije uživo u stvarnom vremenu i cijeli zaslon

- **Panel pretpregleda uživo**: Reproducira animacije neovisno o zumu/pomicanju platna, s filtriranjem oznaka, promjenjivom brzinom, kontrolama zuma/pomicanja i sinkroniziranim pozadinama (tamna/svijetla šahovnica, prilagođena puna boja ili magenta `#FF00FF`).
- **Prikaz spritea na cijelom zaslonu**: Namjenski način bez ometanja za provjeru siluete i tajminga animacije na cijelom zaslonu uz `Prilagodi` / zum.

### 4. Lukova koža (Onion Skinning) i generiranje međukadrova

- **Napredna lukova koža**: Neovisno nijansiranje prethodnog/sljedećeg okvira, podesive krivulje opadanja neprozirnosti, prelamanje petlje između prvog i zadnjeg okvira i <kbd>Space</kbd> brzi pregled.
- **Generiranje međukadrova (Eksperimentalno)**: Sintetizirajte međukadrove između dviju ključnih poza pomoću **4 algoritma pokreta**:
  - **Pixel Flow** (vektorske putanje pomaka),
  - **Coherent Motion** (praćenje krutih klastera uz očuvanje silueta),
  - **Dither Morph** (uređeni Bayer prijelaz),
  - **Cross Dissolve** (glatko alfa stapanje),
  s dvosmjernim / naprijed / natrag načinima, opsegom aktivnog ili svih slojeva i interaktivnim pretpregledom.

### 5. Referentni sloj i pretvaranje skice u sprite

- **Referentni sloj**: Učitajte PNG, JPEG ili WebP reference kao podlogu ili prekrivanje sa zumom, pomakom, zakretanjem, neprozirnošću, prekidačem `1:1 pikseli` i uzorkovanjem pipetom uz privlačenje paleti.
- **Pretvori skicu u sprite**: Pretvorite koncept ili AI slike u oštre piksel spriteove pomoću **7 načina uzorkovanja** (*Dominantna*, *Medijan*, *Prioritet kontrasta*, *Maks. kroma*, *Gaussov*, *Prosjek područja*, *Središnja točka*), **10 algoritama ditheringa** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Blue Noise*, *Scanlines*) sa zaštitom rubova obruba, Chroma Key uklanjanjem pozadine (ispunom ili globalno na izvorniku ili pikseliziranom izvoru) i ugađanjem kontrasta/zasićenosti.

### 6. Proceduralni VFX i generatori animacija

- **Generator vatre / VFX**: Bešavna ciklička vatra, dim i plazma s predlošcima, ditheringom, klizačima vjetra/turbulencije, praćenjem `Action Point` emitera i pečenjem na novi sloj jednim klikom.
- **Fizika tkanine (Cloth Physics FX)**: Animirajte plašteve, zastave, stijegove, kosu i suknje uz 5 predložaka, interaktivno postavljanje pribadača izravno na pretpregledu, fiziku vjetra/valova/udara, dinamičko sjenčanje nabora, privlačenje paleti i bešavno pečenje petlje od `4/6/8/12/16` sličica.
- **2.5D sustav osvjetljenja i tekstura**: Automatski zakošene i crtive mape dubine/reljefa/nagiba (`Raised`, `Flat`, `Deep`, `Glow`, `Tilt`), do **4 povlačiva obojena svjetla** strogo kvantizirana na aktivnu paletu, 5 proceduralnih mikro-reljefnih tekstura (`Kamen`, `Metal`, `Drvo`, `Cigla`, `Ljuske`) i bešavno pečenje animiranih svjetlosnih petlji `Static / Orbit / Sweep / Pulse`.
- **Generator fizičkih čestica sa sudarom o sprite**: 6 predložaka (`Iskre`, `Kiša`, `Snijeg`, `Prašina`, `Sluz`, `Žar`), 4 emitera (`Točka`, `Linija`, `Krug`, `Rub spritea`), potkoračni sudar piksela i odbijanje od normale površine neprozirnih silueta spritea i tla, 3-bojni gradijenti životnog vijeka, privlačenje paleti i bešavno pečenje petlje.
- **Stilizirani piksel tekst**: 3 ugrađena izvorna Rust piksel-precizna bitmap fonta (`Classic 5×7` s punom latinicom i ćirilicom, `Compact 3×5`, `Bold 7×7`), 5 stilskih predložaka (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), gradijenti s Bayer 2×2 ditheringom, obrubi, bačene sjene i opcijska valna animacija.
- **Proceduralni generatori animacija**: Stvorite *Bljesak udarca*, *Trag pokreta*, *Automatsko disanje*, *Kruženje boja* i *Sjenu na tlu* izravno u atlas.
- **Generator luka zamaha**: Sintetizirajte zamahe bliskog oružja s podesivim lukom, debljinom i blijeđenjem.
- **Pomak platna s omatanjem**: Pomičite piksele platna vodoravno/okomito s omatanjem i pretpregledom uživo za bešavne pločice.

### 7. Precizan odabir, RotSprite i Scale2x

- **Skup alata za odabir**: Pravokutni odabir, poligonalni laso, čarobni štapić, Proširi / Skupi / Obrub (Krug, Kvadrat, Romb), Obrni, Obriši i međuspremnik za kopiranje/izrezivanje/lijepljenje između okvira.
- **Transformacije sigurne za piksele**: Zakretanje pod proizvoljnim kutom pomoću **RotSprite** ili Najbližeg susjeda (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) te **Scale2x** uvećanje bez zamućenja.
- **Ergonomija platna**: Zaključaj alfa kanal, privremeno vodoravno zrcaljenje prikaza (<kbd>Alt</kbd>+<kbd>F</kbd>), ravnala i vodilice (<kbd>Ctrl</kbd>+<kbd>R</kbd>), te **8-smjerna / dijagonalna simetrija** uz `3×3`, vodoravno i okomito prelamanje pločica.

### 8. Piksel filteri, efekti uživo i eksperimentalni izbornik olovke

- **Piksel filteri**: Krivulje (RGB + R/G/B kanali), Posterizacija, Desaturacija (Luminancija Rec.709) i Uklanjanje mrlja s pretpregledom platna u stvarnom vremenu.
- **Efekti uživo**: Zamjena boje (<kbd>Shift</kbd>+<kbd>R</kbd>) s pipetama platna/palete, HSV podešavanje boja (<kbd>Ctrl</kbd>+<kbd>U</kbd>), automatski generator obruba (Izvana/Iznutra, Krug/Kvadrat/Romb kutovi), 3×3 matrični filteri konvolucije (Zamućenje, Izoštravanje, Otkrivanje rubova, Reljef) i čišćenje zalutalih piksela u 1 klik.
- **Izbornik Olovka (Eksperimentalno)**: Jasno odvojen gornji izbornik za dinamiku pritiska grafičke ploče (Veličina / Neprozirnost), stabilizator kista i predloške kistova.

### 9. Upravljanje paletom, inačice likova i prijelazi boja

- **25+ ugrađenih paleta**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 i druge.
- **Uvoz i izvoz**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) i `.png` uzorci.
- **Inačice likova (Skinovi) i prijelazi**: Definirajte imenovane skinove (Zadano, Zlatni, Sjena itd.) s trenutačnim preslikavanjem cijelog atlasa, Preslikavanjem na paletu uz dithering i automatskim generiranjem prijelaza između 2 točke.

### 10. Pametno pakiranje atlasa, .aseprite razmjena i izvoz za pokretače igara

- **Pametni paker atlasa**: Obrezivanje prozirnih rubova, dimenzije potencije broja dva (POT), produženje rubova (uklanja curenje tekstura), **preskakanje praznih sličica** i **spremanje istih sličica samo jednom** uz točno preslikavanje oznaka i isječaka.
- **Binarni `.aseprite` / `.ase` uvoz i izvoz**: Potpuna razmjena slojeva, grupa, povezanih ćelija, načina stapanja, trajanja okvira, oznaka i 9-slice isječaka (8-bitni indeksirani i RGBA).
- **Izvoz za pokretače i resurse**: Izvorni Rust **WebM video izvoz** (`.webm` VP8 koder s predlošcima kvalitete/mjerila/FPS), Godot 4 `SpriteFrames` (`.tres`), standardni Sprite Sheet JSON, animirani `GIF` (s brisanjem pozadine), animirani `APNG`, Windows `.ico` / `.cur` (s točkom sidra), niz PNG okvira `.zip` i **Skupni izvoz (.zip)** po oznaci animacije, sloju ili 9-slice dijelovima.
- **Rezač lista i interaktivni 9-Slice**: Automatsko prepoznavanje granica okvira i testiranje skalabilnih 9-slice UI elemenata s kopiranjem JSON-a jednim klikom.

### 11. Klasična ergonomija, 35 tema, 37 jezika i oporavak od pada

- **Paleta naredbi i prilagođeni prečaci**: Pretražite bilo koju radnju putem Palete naredbi, promijenite prečace sa zaštitom od sukoba i pregledajte sve kombinacije na jednom zaslonu (<kbd>F1</kbd>).
- **Način fokusa i više kartica**: Sakrijte sve bočne trake pomoću <kbd>Tab</kbd>, radite s više otvorenih projekata u karticama i otvarajte nedavne datoteke s početnog zaslona ili iz `Datoteka → Otvori nedavno`.
- **35 tema i 37 jezika**: Studio Dark/Light, Sustavska (automatski sinkronizira svijetlu vremensku crtu), CRT terminali i retro teme konzola — sve provjerene po WCAG AA kontrastu — uz potpune izvorne prijevode sučelja na **37 jezika**.
- **Automatsko spremanje i vizualna povijest**: Neblokirajuće automatsko spremanje u pozadini svakih 45 sekundi s oporavkom od pada, atomičnim spremanjem i Vizualnom poviješću poništavanja/ponavljanja.

### 12. Studio za mape pločica i skupove pločica (Tilemap & Tileset)

- **Dvosmjerna pretvorba slojeva**: Pretvorite bilo koji piksel sloj u mapu pločica veličine `8×8`, `16×16`, `24×24` ili `32×32` i zapecite natrag u piksele (na aktivni ili novi sloj) uz potpunu Undo podršku.
- **Sinkronizirani načini `Pločice` i `Pikseli`**: Postavljajte, brišite i uzimajte pločice uz transformacije `Zrcali H`, `Zrcali V` i `Zakreni 90°` u načinu `Pločice`, ili crtajte pojedinačne piksele pločice u načinu `Pikseli` kako biste trenutačno ažurirali svaku instancu na cijeloj mapi.
- **Optimizacija i izvoz skupa pločica**: Deduplicirajte pločice pomoću **Spoji duplikate** (opcijski uz podudaranje zrcaljenih/zakrenutih simetrija), uklonite nekorištene pločice pomoću **Ukloni nekorištene**, kopirajte kompaktan **Tilemap JSON** ili zapecite optimizirani **List skupa pločica** na novi sloj.

### 13. Ugrađeni desktop MCP poslužitelj (40 AI alata i PNG vizija)

OniAnvil dolazi s ugrađenim lokalnim **Model Context Protocol (MCP)** poslužiteljem (`Pomoć → MCP poslužitelj (AI agenti)...`) u desktop izdanjima, omogućujući AI agentima za programiranje i umjetnost (Claude, Cursor, Antigravity i bilo kojem MCP klijentu) da sigurno pregledavaju, crtaju, animiraju, filtriraju i izvoze otvorene sprite projekte.

- **Lokalno i sigurno**: Veže se isključivo na `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), zadano je onemogućen, podržava opcijsku **Bearer token** autentifikaciju, prikazuje **Zapisnik nedavnih aktivnosti agenata** uživo, uključuje gumb **Kopiraj MCP konfiguraciju JSON** jednim klikom, pokreće pozadinski most kako bi agenti radili i kada prozor nije u fokusu, te omata svaki alat koji mijenja projekt potpunim **Undo/Redo** sustavom.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategorija | Broj | Implementirani MCP alati |
|:---|:---:|:---|
| **Projekt, navigacija i povijest** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Vizija i inspekcija piksela** | 3 | `render_frame_png` *(base64 PNG slika)*, `render_spritesheet_png` *(base64 PNG atlas)*, `get_frame_pixels` |
| **Primitivi crtanja i mreža piksela** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII paletna grafika)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Operacije sa sličicama i transformacije** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Slojevi i stapanje** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(vidljivost, neprozirnost, način stapanja, zaključavanje)*, `move_layer`, `merge_layer_down` |
| **Palete** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filteri, proceduralni FX i međukadrovi** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Sidro, utičnice i izvoz** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Kontrole i tipkovnički prečaci

> [!NOTE]
> Na sustavu macOS koristite **<kbd>Command (⌘)</kbd>** svugdje gdje je ispod navedeno **<kbd>Ctrl</kbd>**.

| Prečac | Alat / Radnja | Opis |
|:---|:---|:---|
| <kbd>B</kbd> | **Olovka** | Precizno crtanje od 1px s opcijskim Piksel-preciznim načinom |
| <kbd>E</kbd> | **Gumica** | Brisanje piksela do prozirnosti |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipeta** | Uzimanje boje s platna ili referentne skice |
| <kbd>G</kbd> | **Kantica / Gradijent** | Prebacivanje između kantice boje i dither gradijenta |
| <kbd>L</kbd> | **Linija** | Crtanje ravnih linija s pretpregledom uživo i Shift zaključavanjem |
| <kbd>C</kbd> | **Krivulja** | Kvadratna Bézierova krivulja u 3 klika |
| <kbd>U</kbd> | **Pravokutnik** | Geometrijski pravokutnik i kvadrat obrubom ili ispunom |
| <kbd>O</kbd> | **Elipsa** | Geometrijska elipsa i krug obrubom ili ispunom |
| <kbd>D</kbd> | **Dither kist** | Crtanje matričnih šahovničkih dither uzoraka |
| <kbd>S</kbd> | **Sjenčanje** | Inkrementalno posvjetljivanje / zatamnjivanje duž prijelaza palete |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Sprej / Razmazivanje / Raspršenje** | Raspršivanje piksela, alfa-sigurno razmazivanje i raspršenje žigova |
| <kbd>M</kbd> | **Pravokutni odabir** | Pravokutni odabir područja s animiranim rubovima |
| <kbd>Q</kbd> | **Laso odabir** | Slobodni poligonalni odabir |
| <kbd>W</kbd> | **Čarobni štapić** | Odabir povezanih područja iste boje |
| <kbd>P</kbd> | **Sidro i točke radnje** | Postavljanje ishodišta spritea i točaka radnje |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Način fokusa / Zrcali prikaz** | Sakrij bočne trake (<kbd>Tab</kbd>) ili zrcali prikaz platna (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Zamijeni boje** | Zamijeni prednju i pozadinsku boju |
| <kbd>[</kbd> / <kbd>]</kbd> | **Veličina kista** | Smanji / Povećaj veličinu kista (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopiraj** | Kopiraj odabrane piksele u međuspremnik |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Izreži** | Izreži odabrane piksele u međuspremnik |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Zalijepi** | Zalijepi piksele iz međuspremnika u aktivni okvir |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Obriši** | Obriši piksele unutar aktivnog odabira |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Odaberi sve** | Odaberi sve piksele u aktivnom okviru |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Poništi odabir** | Očisti aktivnu masku odabira |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Obrni odabir** | Obrni aktivnu masku odabira |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Dupliciraj okvir** | Dupliciraj aktivni okvir na vremenskoj crti |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Veličina platna** | Otvori prozor za promjenu veličine platna s 9 točaka |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Pokreni / Pauziraj** | Uključi/isključi reprodukciju animacije na vremenskoj crti |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Zamjena boje** | Otvori prozor za zamjenu boje s pretpregledom uživo |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Prilagodba boja** | Otvori prozor HSV Nijansa / Zasićenost / Kontrast |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Slobodno zakretanje** | Otvori prozor za zakretanje pod proizvoljnim kutom (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Poništi** | Poništi posljednji potez ili radnju |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Ponovi** | Ponovi prethodno poništenu radnju |
| <kbd>Space</kbd> + Povlačenje / Srednji klik | **Pomiči platno** | Glatko beskonačno pomicanje platna |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Kotačić / <kbd>+</kbd> / <kbd>-</kbd> | **Zumiraj** | Piksel-oštar zum centriran oko pokazivača miša |
| <kbd>1</kbd> / <kbd>2</kbd> | **Način prikaza** | Prebaci između prikaza okvira (<kbd>1</kbd>) i prikaza atlasa (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Prilagodi platno** | Automatski prilagodi aktivni okvir središtu radnog prostora |
| <kbd>F1</kbd> | **Pomoć** | Otvori prozor s tipkovničkim prečacima |

---

## Početak rada

### Samostalne izvršne datoteke

Preuzmite unaprijed prevedene, samostalne datoteke s **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** ili instalirajte putem **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Preuzmite `OniAnvil-1.5.0-windows-x86_64.zip`, raspakirajte i dvaput kliknite na `OniAnvil.exe`.
- **Linux**: Preuzmite `OniAnvil-1.5.0-linux-x86_64.tar.gz` (prijenosno) ili instalirajte Debian/Ubuntu paket `onianvil_1.5.0_amd64.deb`:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Preuzmite `OniAnvil-1.5.0-macos-universal.zip`, raspakirajte i povucite `OniAnvil.app` u mapu Applications. Univerzalna binarna datoteka radi izvorno na Apple Silicon (M1/M2/M3/M4) i Intel Mac računalima.
- **Web**: Pokrenite izravno u pregledniku bez ikakve instalacije: **[Pokreni WebAssembly aplikaciju](https://rbm13s.github.io/OniAnvil/app/?lang=hr)**.
  > [!WARNING]
  > WebAssembly inačica (za preglednik) ima status **Eksperimentalno**. Zbog ograničenja preglednika, razlika u WebGL/WebGPU i ograničenja međuspremnika, moguće su manje grafičke smetnje ili sporije performanse u usporedbi s desktop inačicom. Za produkcijski rad preporučuje se izvorna desktop inačica.

---

### Prevođenje iz izvornog koda

#### Preduvjeti
- **Rust Toolchain**: Instalirajte Rust (preporučeno 1.88+) putem [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Ovisnosti za prevođenje na Linuxu** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Prevedite i pokrenite desktop inačicu
```bash
# Klonirajte repozitorij
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Pokrenite testove
cargo test

# Prevedite i pokrenite optimizirano izdanje
cargo run --release
```

#### 2. Prevedite WebAssembly inačicu (putem Trunka)
```bash
# Instalirajte wasm32 cilj i Trunk alat
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Pokrenite lokalni poslužitelj za razvoj s automatskim osvježavanjem
trunk serve

# Izgradite optimizirano izdanje u docs/app/
./build_wasm.sh        # Na Linux/macOS
./build_wasm.ps1       # Na Windows PowerShell
```

---

## Format datoteka i arhitektura pratitelja

OniAnvil izbjegava zatvorene binarne formate. Svaki projekt sastoji se od dviju čistih datoteka prikladnih za kontrolu inačica:

```
my_character/
├── my_character.png            # Standardni PNG list spriteova (otvara se u svakom pokretaču ili pregledniku)
└── my_character.onianvil.json   # Popratna datoteka s metapodacima
```

Datoteka `.onianvil.json` sprema:
- Konfiguraciju mreže platna: dimenzije okvira, broj stupaca, broj okvira.
- Hijerarhiju slojeva: nazive traka, grupe slojeva, načine stapanja, maske izrezivanja, neprozirnost, vidljivost, zaključavanje.
- Oznake animacija: naziv, početni/završni indeks okvira, smjer reprodukcije (Naprijed, Natrag, Ping-pong), trajanje okvira.
- Definicije palete: aktivne boje, imenovane inačice skinova, indeks aktivnog skina.
- Stanje referentne skice: putanja slike, mjerilo, pomak, zakretanje, neprozirnost, način sloja.
- Točke sidra: prilagođene točke radnje, sidra oružja i središta kolizije.

---

## Doprinosi i zahvale

Doprinosi, prijave grešaka i prijedlozi novih značajki uvijek su dobrodošli!
1. Napravite fork repozitorija na GitHubu.
2. Napravite granu za značajku: `git checkout -b feature/my-new-feature`.
3. Potvrdite promjene: `git commit -am 'Add new pixel tool'`.
4. Pošaljite granu: `git push origin feature/my-new-feature`.
5. Otvorite Pull Request.

### Zahvale
- Početni demo sprite **„Cat 2D Pixel Art“** izradio je **xzany** ([stranica na itch.io](https://xzany.itch.io/cat-2d-pixel-art)).
- Izgrađeno uz sjajnu GUI biblioteku **[egui](https://github.com/emilk/egui)** i grafički ekosustav **[wgpu](https://wgpu.rs/)**.
- Ikone sučelja pruža **[Font Awesome Free](https://fontawesome.com)** autora @fontawesome (Ikone: CC BY 4.0, Fontovi: SIL OFL 1.1, Kod: MIT licenca).
- Ugrađene retro palete uključuju **DB8**, **DB16** i **DB32** autora **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)), kao i klasičnu paletu **Windows 95 (256)**.

---

## Licenca i odricanje od odgovornosti

Ovaj projekt licenciran je pod **[MIT licencom](../LICENSE)**. Slobodni ste koristiti, mijenjati, distribuirati i integrirati OniAnvil u komercijalne i osobne tijekove razvoja igara.

### Odricanje od jamstva i ograničenje odgovornosti
> [!IMPORTANT]
> **OniAnvil** se distribuira **besplatno** po načelu **„KAKAV JEST“** i **„KAKO JE DOSTUPAN“**, bez ikakvih izričitih ili prešutnih jamstava.
> 
> Ni pod kojim okolnostima autor(i), nositelji autorskih prava ili suradnici neće biti odgovorni za bilo kakvu izravnu, neizravnu, slučajnu, posebnu, posljedičnu ili drugu štetu (uključujući, ali ne ograničavajući se na gubitak podataka, oštećenje datoteka, kvar hardvera, gubitak dobiti ili prekid poslovanja) nastalu na bilo koji način uporabom ili nemogućnošću uporabe ovog softvera, čak i ako su obaviješteni o mogućnosti takve štete. Preuzimate svu odgovornost i rizik za korištenje ovog programa.
