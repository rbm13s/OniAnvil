<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Štúdio pre pixel art a onion-skin animáciu postavené okolo atlasov pripravených pre hry**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klasická-ergonómia-35-motívov-37-jazykov-a-obnova-po-páde)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#začíname)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=sk)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Vyskúšať OniAnvil v prehliadači (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=sk)** *(⚠️ Experimentálne zostavenie: môže obsahovať obmedzenia a chyby WebGL/WASM)* • **[🌐 Oficiálna stránka dokumentácie](https://rbm13s.github.io/OniAnvil/sk.html)**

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
**Slovenčina** •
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
- [Hlavné piliere v skratke](#hlavné-piliere-v-skratke)
- [Snímky obrazovky a vizuálna prehliadka](#snímky-obrazovky-a-vizuálna-prehliadka)
- [Kompletný prehľad nástrojov (18 nástrojov)](#kompletný-prehľad-nástrojov-18-nástrojov)
- [Funkčná dokumentácia](#funkčná-dokumentácia)
  - [1. Architektúra zameraná na atlas a otvorené ukladanie](#1-architektúra-zameraná-na-atlas-a-otvorené-ukladanie)
  - [2. Skupiny vrstiev, 16 režimov prelínania, orezové masky a časová os](#2-skupiny-vrstiev-16-režimov-prelínania-orezové-masky-a-časová-os)
  - [3. Živý náhľad animácie v reálnom čase a celoobrazovkový režim](#3-živý-náhľad-animácie-v-reálnom-čase-a-celoobrazovkový-režim)
  - [4. Onion Skinning a interpolácia medzisnímok](#4-onion-skinning-a-interpolácia-medzisnímok)
  - [5. Referenčná vrstva a prevod skice na sprite](#5-referenčná-vrstva-a-prevod-skice-na-sprite)
  - [6. Procedurálne generátory VFX a animácií](#6-procedurálne-generátory-vfx-a-animácií)
  - [7. Presný výber, RotSprite a Scale2x](#7-presný-výber-rotsprite-a-scale2x)
  - [8. Pixelové filtre, živé efekty a experimentálne menu Pero](#8-pixelové-filtry-živé-efekty-a-experimentálne-menu-pero)
  - [9. Správa paliet, varianty postáv a farebné prechody](#9-správa-paliet-varianty-postáv-a-farebné-prechody)
  - [10. Inteligentné balenie atlasu, podpora .aseprite a export do herných enginov](#10-inteligentné-balenie-atlasu-podpora-aseprite-a-export-do-herných-enginov)
  - [11. Klasická ergonómia, 35 motívov, 37 jazykov a obnova po páde](#11-klasická-ergonómia-35-motívov-37-jazykov-a-obnova-po-páde)
  - [12. Štúdio Tilemap a Tilesetov](#12-štúdio-tilemap-a-tilesetov)
  - [13. Vstavaný desktopový MCP server (40 nástrojov pre AI agentov a PNG vízia)](#13-vstavaný-desktopový-mcp-server-40-nástrojov-pre-ai-agentov-a-png-vízia)
- [Ovládanie a klávesové skratky](#ovládanie-a-klávesové-skratky)
- [Začíname](#začíname)
  - [Samostatné binárne balíky](#samostatné-binárne-balíky)
  - [Zostavenie zo zdrojového kódu](#zostavenie-zo-zdrojového-kódu)
- [Formát súborov a sprievodná architektúra](#formát-súborov-a-sprievodná-architektúra)
- [Prispievanie a poďakovanie](#prispievanie-a-poďakovanie)
- [Licencia a vylúčenie zodpovednosti](#licencia-a-vylúčenie-zodpovednosti)

---

## Úvod

**OniAnvil** (*z **Oni**on-Skinning + **Anvil** Sprite Forge*) je rýchle, open-source štúdio pre pixel art a animáciu spritov napísané v jazyku Rust. Beží natívne s hardvérovou akceleráciou (`wgpu`) na systémoch Windows, Linux a macOS Universal, ako aj bez inštalácie priamo v moderných prehliadačoch cez WebAssembly (`glow`).

Väčšina editorov spritov zaobchádza s animáciou ako s izolovanými vrstvami, ktoré musíte pred použitím v hernom engine zlúčiť, rozrezať a znova zabaliť. **OniAnvil pracuje s dôrazom na atlas:** textúra sprite sheetu (`atlas_rgba`) je hlavným zdrojom pravdy. Snímky, skupiny vrstiev, režimy prelínania, animačné značky, okraje 9-slice a akčné body zostávajú neustále synchronizované s atlasom.

## Hlavné piliere v skratke

- **Klasické rozhranie bez rušivých prvkov**: Známe rozloženie pracovnej plochy (18 ikonových nástrojov vľavo, plátno v strede, živý náhľad a paleta vpravo, viacstopová časová os dole), režim sústredenia <kbd>Tab</kbd>, vyhľadávacia **Paleta príkazov** a plné premapovanie klávesových skratiek s detekciou konfliktov.
- **Rýchly, ľahký a dostupný všade**: Okamžité natívne spustenie v Ruste, prírastkové vykresľovanie Pixel-Perfect, **Windows / Linux (`.tar.gz` a `.deb`) / macOS Universal / Prehliadač (WASM)**, **37 natívnych jazykov** a **35 motívov overených podľa WCAG AA**.
- **Onion Skinning a medzisnímky**: Viacsnímkové presvitanie (tónovanie predchádzajúcej/nasledujúcej snímky, pokles krytia, zacyklenie) v kombinácii so **4 režimami interpolácie snímok** (*Tok pixelov*, *Koherentný pohyb*, *Ditherový morfing*, *Prelínanie*).
- **Referenčná vrstva a rasterizátor skíc**: Obkresľujte predlohy PNG/JPEG/WebP (`Pixely 1:1`, mierka, otočenie, krytie) alebo prevádzajte koncepty a AI grafiku priamo na ostré pixelové sprity pomocou **7 režimov vzorkovania**, **10 algoritmov rozptylu (dithering)** a odstránenia pozadia Chroma Key.
- **Procedurálne generátory VFX, 2.5D osvetlenia a fyziky**: Plynulo zacyklený **Generátor ohňa / VFX** (so sledovaním akčného bodu), **Fyzika látok FX**, **Engine 2.5D svetla a textúr** (maľovateľné mapy hĺbky/žiare/náklonu a až 4 farebné svetlá prichytené k palete), **Fyzikálne častice s kolíziou so spritmi**, **Štylizovaný pixelový text**, **Oblúk seku**, *Záblesk zásahu*, *Paobraz*, *Automatická nečinnosť*, *Cyklus farieb*, *Tieň na zemi* a **Posun plátna so zavinutím** so živým náhľadom.
- **Štúdio Tilemap a Tilesetov**: Prevádzajte pixelové vrstvy na tilemapy a späť, prepínajte režimy `Dlaždice` / `Pixely` (úprava pixelov dlaždice okamžite aktualizuje všetky jej výskyty), prevracajte a otáčajte štetce dlaždíc (`H`/`V`/`90°`), deduplikujte dlaždice (`Zlúčiť duplicity` s detekciou symetrie, `Odstrániť nepoužité`) a exportujte hárky tilesetov alebo JSON.
- **Profesionálny zásobník vrstiev, `.aseprite` roundtrip a export WebM**: Vnorené **skupiny vrstiev**, **16 režimov prelínania**, **orezové masky**, **krytie bunky (cel opacity)**, binárny **import a export** `.aseprite` / `.ase`, **export videa WebM** v čistom Ruste, inteligentná deduplikácia atlasu, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` a dávkový export `.zip`.
- **Vstavaný desktopový MCP server (40 AI nástrojov)**: Lokálny server Model Context Protocol na `127.0.0.1:7842/mcp` so **40 nástrojmi**, **PNG víziou**, mostom na pozadí, voliteľným overením Bearer tokenom a plným Späť/Znova, aby AI agenti (Claude, Cursor, Antigravity) mohli bezpečne prezerať, kresliť, animovať a exportovať sprity.
- **Vstavaná bezpečnosť**: Neblokujúce **automatické ukladanie na pozadí každých 45 sekúnd** s obnovou po páde, atomické zápisy `.png` + `.onianvil.json`, karty viacerých dokumentov a **Vizuálna história** Späť/Znova.

---

## Snímky obrazovky a vizuálna prehliadka

> 🎬 **Sledujte video ukážky online:** Interaktívne HTML5 prehrávače všetkých 8 ukážok pracovných postupov, nástrojov a generátorov sú dostupné na **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (alebo priamo v [`docs/video/`](video)):
> [Pracovný postup a Onion Skin](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Prevod skice na sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Medzisnímky](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Oheň / VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Oblúk seku](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Procedurálne animácie](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [Dlaždice 3×3 a symetria](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézierova krivka](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Hlavné plátno a pracovná plocha
*Výkonné prostredie pre pixel art s hardvérovo akcelerovaným náhľadom, viacstopovou časovou osou, živým náhľadom, vzorkami palety a presnými panelmi nástrojov.*

<p align="center">
  <img src="screenshots/main.png" alt="Hlavná pracovná plocha OniAnvil Tmavá" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="Hlavná pracovná plocha OniAnvil Svetlá" width="950" />
</p>

<br/><br/>

### 2. Viacstopová časová os animácie
*Nelineárna viacstopová časová os s vrstvenými stopami (`V1, V2...`), prepojenými inštanciami buniek (`🔗`), násobiteľmi trvania a farebne odlíšenými animačnými značkami.*

<p align="center">
  <img src="screenshots/timeline.png" alt="Viacstopová časová os OniAnvil" width="950" />
</p>

<br/><br/>

### 3. Presné nástroje a lišta akcií
*Kompletná sada 18 kresliacich nástrojov s 1- a 2-stĺpcovým dokom založeným na ikonách (`34×28` tlačidlá s popismi) a čistou kontextovou lištou pre veľkosť štetca, Pixel-Perfect, zamknutie alfa kanála, symetriu (Vodor., Zvis., Štvornásobná, Diagonálna, 8×) a režimy zobrazenia.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="Lišta akcií OniAnvil" /><br/><br/>
  <img src="screenshots/tools.png" alt="Nástroje OniAnvil v 2 stĺpcoch" />
</p>

<br/><br/>

### 4. Živý náhľad animácie a celoobrazovkový režim
*Samostatný dok živého prehrávania s filtrovaním značiek, režimami Dozadu/Ping-Pong, nastaviteľným FPS, ovládaním priblíženia/posunu a orezaným celoobrazovkovým náhľadom (`Prispôsobiť` / zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="Živý náhľad OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="Zoom v živom náhľade" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Celoobrazovkový náhľad" />
</p>

<br/><br/>

### 5. Správa palety, zámena farieb a farebné prechody
*Komplexný farebný engine so vzorkami Popredia/Pozadia, automatickým generovaním dvojbodových farebných prechodov a pomenovanými variantmi palety.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="Paleta a zámeny OniAnvil" />
</p>

<br/><br/>

### 6. Obkresľovanie referenčnej skice a pokročilý prevod „Skica na sprite“
*Načítajte konceptové skice alebo fotografie ako podklad či prekrytie s ovládaním transformácie, inteligentným vzorkovaním s prichytením k palete a viacsnímkovým Onion Skinningom.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="Skica a Onion Skin OniAnvil" />
</p>

<br/>

#### Prevod skice na sprite (Rasterizátor konceptov a AI grafiky)
*Preveďte referenčné skice a AI obrázky priamo na ostré pixelové sprity pomocou 7 vzorkovacích algoritmov (Dominantný, Medián, Priorita kontrastu, Max. sýtosť, Gaussovský, Priemer oblasti, Stredový bod), 10 režimov rozptylu (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Modrý šum, Riadkovanie) s ochranou obrysov a odstránením pozadia Chroma Key (na pixelizovanom sprite alebo pôvodnej skici).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Dialóg Previesť skicu na sprite" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Živý náhľad prevodu skice" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Režimy vzorkovania" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 režimov rozptylu" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Odstránenie pozadia a ladenie farieb" />
</p>

<br/><br/>

### 7. Kotviace body (Pivot) a kolízne akčné body
*Definujte stred otáčania spritu a pomenované herné body (úchyty zbraní, emitory projektilov, hlava, kroky) pomocou interaktívnych prvkov priamo na plátne.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="Kotviaci bod a akčné body OniAnvil" />
</p>

<br/><br/>

### 8. Rezačka hárku, 9-Grid a interaktívny náhľad 9-Slice
*Automatické delenie hraníc spritov pomocou autokorelácie, nastavenie okrajov 9-slice pre UI a interaktívny náhľad zmeny veľkosti 9-Slice s kopírovaním JSON jedným kliknutím.*
<p align="center">
  <img src="screenshots/slicer.png" alt="Rezačka hárku OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="Editor 9-Slice OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktívny náhľad 9-Slice" />
</p>

<br/><br/>

### 9. Efekty obrazu v reálnom čase a pixelové filtre (so živým náhľadom)
*Všetky dialógy efektov ponúkajú živý náhľad na plátne, interaktívne kvapkadlá, pixelové filtre Krivky/Posterizácia/Odfarbenie/Odstránenie šumu a nedeštruktívne zrušenie.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Pixelové filtre" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Generátor obrysu" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Nahradiť farbu" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Odtieň, sýtosť a kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Maticový filter" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Premapovať na paletu" />
</p>

<br/><br/>

### 10. Procedurálne generátory VFX a animácií
*Generujte plynulo zacyklený oheň/dym/plazmu so sledovaním akčného bodu, Záblesk zásahu / Paobraz / Auto-nečinnosť / Cyklus farieb / Tieň na zemi, Oblúky seku a Posun plátna so zavinutím.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Generátor ohňa / VFX" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Generátory procedurálnych animácií" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Generátor oblúku seku" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Posun plátna so zavinutím" />
</p>

<br/><br/>

### 11. Mriežka plátna a režimy pozadia
*Plynule prepínajte medzi pixelovou mriežkou, mriežkou dlaždíc, tmavou šachovnicou, svetlou šachovnicou a vlastnými jednoliatymi farbami pozadia.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Mriežka a tmavá šachovnica" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Svetlá šachovnica" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Vlastné jednoliaté pozadie" />
</p>

<br/><br/>

### 12. Sprievodca novým projektom
*Nastavte rozmery plátna, počet snímok, rozloženie stĺpcov mriežky a vyberte si z viac ako 20 autentických retro paliet pri založení projektu.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Sprievodca novým projektom" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Palety nového projektu" />
</p>

<br/><br/>

### 13. 35 autentických retro a moderných motívov
*Zahŕňa vizuálne farebné bodky v štýle DaisyUI, kompaktnú posuvnú ponuku, Studio Dark, Studio Light, CRT Jantárový/Zelený/Azúrový fosfor, retro konzoly (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) a dizajnové motívy.*
<p align="center">
  <img src="screenshots/themes.png" alt="Ponuka motívov" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="Motív CRT Jantár" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="Motív PSX" />
</p>

<br/><br/>

### 14. Systém ponúk, Paleta príkazov a nastaviteľné skratky
*Kompaktné horné ponuky zarovnané podľa ikon (`Súbor`, `Upraviť`, `Výber`, `Filtre`, `Pero`, `Generovať`, `Zobraziť`, `Jazyk`, `Pomocník`), vyhľadávacia Paleta príkazov, plné nastavenie skratiek s ochranou proti konfliktom a prehľadná obrazovka klávesových skratiek.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Ponuka Súbor" />
  <img src="screenshots/edit_menu.png" alt="Ponuka Upraviť" />
  <img src="screenshots/select_menu.png" alt="Ponuka Výber" />
  <img src="screenshots/filters_menu.png" alt="Ponuka Filtre" />
  <img src="screenshots/pen_menu.png" alt="Ponuka Pero (Experimentálne)" />
  <img src="screenshots/generate_menu.png" alt="Ponuka Generovať" />
  <img src="screenshots/view_menu.png" alt="Ponuka Zobraziť" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Paleta príkazov" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Nastaviť klávesové skratky" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Okno pomocníka a skratiek" />
</p>

<br/><br/>

### 15. Zmena veľkosti plátna 9-Grid a interpolácia snímok
*Interaktívna 9-bodová kotviaca mriežka (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) na rozšírenie alebo orezanie plátna s ukotvením obsahu do ľubovoľného rohu či stredu a syntéza medzisnímok pomocou 4 pohybových algoritmov.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="Zmena veľkosti 9-Grid" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Generátor medzisnímok" />
</p>

</div>

---

## Kompletný prehľad nástrojov (18 nástrojov)

OniAnvil obsahuje 18 presných nástrojov na kreslenie, štetce, tvary, výber a metadáta. Ikony pochádzajú z open-source sady **Font Awesome Free** *(Ikony: CC BY 4.0, Písma: SIL OFL 1.1)*.

| Nástroj | Ikona | Skratka | Veľkosť štetca | Pixel Perfect | Popis |
|:---|:---:|:---:|:---:|:---:|:---|
| **Ceruzka** | ✏️ | <kbd>B</kbd> | 1..32 px | Áno | Hlavný kresliaci nástroj s prírastkovým čistením rohov **Pixel-Perfect**, vlastnými pečiatkami z výberu (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) a rotáciou pečiatky. |
| **Guma** | 🧹 | <kbd>E</kbd> | 1..32 px | Áno | Maže pixely späť na priehľadnosť (`[0, 0, 0, 0]`), podporuje Pixel-Perfect pri 1px a náhradu farby pravým tlačidlom. |
| **Kvapkadlo** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Nie | Ľavé tlačidlo naberie farbu Popredia; pravé tlačidlo naberie farbu Pozadia z plátna, vrstiev alebo referenčnej skice. |
| **Plechovka farby** | 🪣 | <kbd>G</kbd> | Nie je | Nie | Frontové BFS vypĺňanie s nastaviteľnou toleranciou farby (`0..=255`) a rešpektovaním hraníc výberu. |
| **Prechod** | 🌈 | <kbd>G</kbd> *(prepnúť)* | Nie je | Nie | Lineárne, radiálne a uhlové prechody medzi farbou Popredia a Pozadia s predvoľbami a rozptylom Bayer. |
| **Čiara** | 📏 | <kbd>L</kbd> | 1..16 px | Nie | Bresenhamova priamka so živým náhľadom ťahania a uzamknutím uhlov 45°/90° klávesom <kbd>Shift</kbd>. |
| **Krivka** | 〰️ | <kbd>C</kbd> | 1..16 px | Áno | 3-kliková kvadratická Bézierova krivka (podporuje Pixel-Perfect pri 1px). |
| **Obdĺžnik** | ⬜ | <kbd>U</kbd> | 1..16 px | Nie | Obrysové alebo vyplnené obdĺžniky. Podržte <kbd>Shift</kbd> pre štvorec 1:1. |
| **Elipsa** | ⭕ | <kbd>O</kbd> | 1..16 px | Nie | Stredové elipsy a kružnice. Podržte <kbd>Shift</kbd> pre dokonalú kružnicu. |
| **Štetec rozptylu** | 🏁 | <kbd>D</kbd> | 1..32 px | Nie | Kreslí striedavé šachovnicové vzory rozptylu medzi farbou Popredia a Pozadia. |
| **Nástroj tieňovania** | 🌓 | <kbd>S</kbd> | 1..32 px | Nie | Prírastkové zosvetľovanie (Dodge) a stmavovanie (Burn) pozdĺž farebných prechodov aktívnej palety. |
| **Sprej** | 💨 | <kbd>Y</kbd> | 1..32 px | Nie | Náhodný rozprach pixelov s nastaviteľnou hustotou/polomerom a podporou dlaždicového zavinutia. |
| **Rozmazanie** | 👆 | <kbd>K</kbd> | 1..32 px | Nie | Rozmazanie pixelov bezpečné pre alfa kanál (premultiplied) bez tmavých okrajov. |
| **Rozptyl** | ✨ | <kbd>J</kbd> | 1..32 px | Nie | Rozptyľuje stopy štetca alebo zachytené vlastné pečiatky s odchýlkou polohy a rotáciou. |
| **Obdĺžnikový výber** | ⬚ | <kbd>M</kbd> | Nie je | Nie | Obdĺžnikový výber s animovaným okrajom, modifikátormi Pridať/Odčítať/Prienik a presunom ťahaním. |
| **Laso výber** | ➰ | <kbd>Q</kbd> | Nie je | Nie | Voľné polygonálne laso s riadkovým vyplnením orezaným na snímku aj cez krížiace sa slučky. |
| **Kúzelná palička** | 🪄 | <kbd>W</kbd> | Nie je | Nie | Súvislý alebo globálny výber rovnakej farby s nastaviteľnou RGB toleranciou. |
| **Kotviaci bod** | 🎯 | <kbd>P</kbd> | Nie je | Nie | Interaktívne umiestnenie počiatku spritu (`0..=fw`, `0..=fh`) a pomenovaných herných akčných bodov (`weapon`, `head`, `emitter` atď.). |

---

## Funkčná dokumentácia

### 1. Architektúra zameraná na atlas a otvorené ukladanie

V OniAnvil predstavuje hlavný textúrový atlas (`atlas_rgba`) skutočný sprite sheet načítavaný herným enginom:
- **Režim snímky (`1`)**: Zameria sa na jednu aktívnu animačnú snímku a okamžite aktualizuje jej bunku v atlase.
- **Režim atlasu (`2`)**: Zobrazí celú mriežku sprite sheetu na kontrolu zarovnania a hromadné úpravy.
- **Duálne sprievodné ukladanie**: Projekty sa ukladajú ako štandardný bezstratový `.png` spolu s ľahkým sprievodným súborom `.onianvil.json` obsahujúcim skupiny vrstiev, režimy prelínania, značky, násobitele trvania, kotviace body, okraje 9-slice a varianty palety.
- **Zmena veľkosti 9-Grid, Re-Grid a Auto-orez**: Rozšírte alebo orežte plátno ukotvené k jednému z 9 kvadrantov (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), preusporiadajte mriežku alebo automaticky orežte prázdne okraje z ponuky `Upraviť`.

### 2. Skupiny vrstiev, 16 režimov prelínania, orezové masky a časová os

Spodná časová os spája stopy snímok v štýle NLE s profesionálnym skladaním obrazu:
- **Skupiny vrstiev a hierarchia**: Usporiadajte vrstvy do zbaliteľných priečinkov s ovládaním odsadenia.
- **16 režimov prelínania, orezové masky a krytie bunky**: Skladajte pomocou Normálne, Násobiť, Závoj, Prekrytie, Stmaviť, Zosvetliť, Zosvetliť farby, Stmaviť farby, Tvrdé svetlo, Mäkké svetlo, Rozdiel, Vylúčenie, Odtieň, Sýtosť, Farba a Svetlosť; orezávajte vrstvy podľa vrstvy nižšie; a nastavujte krytie jednotlivých snímok bez duplikovania stôp.
- **Ovládanie stôp a snímok**: Viditeľnosť, zámok úprav, zlúčenie nadol, násobitele trvania (`2×`, `3×`), prepojené snímky (`🔗`), farebné animačné značky (`idle`, `walk`, `attack`) a prehrávanie Dopredu / Dozadu / Ping-Pong (`1..=120` FPS).

### 3. Živý náhľad animácie v reálnom čase a celoobrazovkový režim

- **Dok živého náhľadu**: Prehráva animácie nezávisle od priblíženia/posunu plátna, s filtrovaním značiek, premenlivou rýchlosťou, priblížením/posúvaním a synchronizovaným pozadím (Tmavá/Svetlá šachovnica, Vlastná jednoliatá farba alebo Purpurová `#FF00FF`).
- **Celoobrazovkový náhľad**: Samostatné okno bez rušivých prvkov na kontrolu siluety a načasovania animácie na celej obrazovke s možnosťou `Prispôsobiť` / zoom.

### 4. Onion Skinning a interpolácia medzisnímok

- **Pokročilý Onion Skinning**: Nezávislé tónovanie predchádzajúcich/nasledujúcich snímok, nastaviteľné krivky poklesu krytia, zacyklenie medzi prvou a poslednou snímkou a rýchly náhľad klávesom <kbd>Medzerník</kbd>.
- **Interpolácia medzisnímok (Experimentálne)**: Vytvárajte medzisnímky medzi dvoma kľúčovými pózami pomocou **4 pohybových algoritmov**:
  - **Tok pixelov** (vektorové trajektórie posunu),
  - **Koherentný pohyb** (sledovanie pevných zhlukov zachovávajúce čisté siluety),
  - **Ditherový morfing** (usporiadaný Bayerov prechod),
  - **Prelínanie** (plynulé alfa prelínanie),
  s režimami smeru Obojsmerný / Dopredu / Dozadu, rozsahom aktívnej alebo všetkých vrstiev a interaktívnym náhľadom.

### 5. Referenčná vrstva a prevod skice na sprite

- **Referenčná vrstva**: Načítajte predlohy PNG, JPEG alebo WebP ako Podklad či Prekrytie so zoomom, posunom, rotáciou, krytím, prepínačom `Pixely 1:1` a kvapkadlom prichyteným k palete.
- **Previesť skicu na sprite**: Preveďte koncepty alebo AI obrázky na ostré sprity pomocou **7 režimov vzorkovania** (*Dominantný*, *Medián*, *Priorita kontrastu*, *Max. sýtosť*, *Gaussovský*, *Priemer oblasti*, *Stredový bod*), **10 algoritmov rozptylu** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Modrý šum*, *Riadkovanie*) s ochranou okrajov obrysu, odstránením pozadia Chroma Key (záplavovo alebo globálne na origináli či pixelizovanom obrázku) a ladením Kontrastu/Sýtosti.

### 6. Procedurálne generátory VFX a animácií

- **Generátor ohňa / VFX**: Plynulo zacyklený oheň, dym a plazma s predvoľbami, rozptylom, posuvníkmi vetra/turbulencie, sledovaním `Akčného bodu` emitora a zapečením do novej vrstvy jedným kliknutím.
- **Fyzika látok FX**: Animujte plášte, vlajky, zástavy, vlasy a sukne s 5 predvoľbami, interaktívnym umiestňovaním špendlíkov priamo v náhľade, fyzikou vetra/vĺn/poryvov, dynamickým tieňovaním záhybov, prichytením k palete a zapečením bezšvových slučiek o `4/6/8/12/16` snímkach.
- **Engine 2.5D svetla a textúr**: Automaticky skosené a maľovateľné mapy hĺbky/reliéfu/náklonu (`Vyvýšené`, `Ploché`, `Hlboké`, `Žiara`, `Náklon`), až **4 presúvateľné farebné svetlá** kvantizované presne do aktívnej palety, 5 procedurálnych textúr mikroreliéfu (`Kameň`, `Kov`, `Drevo`, `Tehla`, `Šupiny`) a bezšvové zapečenie animovaných svetelných slučiek `Statické / Obeh / Priechod / Pulz`.
- **Generátor fyzikálnych častíc s kolíziou so spritmi**: 6 predvolieb (`Iskry`, `Dážď`, `Sneh`, `Prach`, `Sliz`, `Uhlíky`), 4 emitory (`Bod`, `Čiara`, `Kruh`, `Okraj spritu`), subkroková kolízia pixelov a odraz podľa normály povrchu od nepriehľadných siluet spritu a podlahy, 3-farebné prechody životnosti, prichytenie k palete a bezšvové slučky.
- **Štylizovaný pixelový text**: 3 vstavané pixel-perfect bitmapové písma v čistom Ruste (`Klasické 5×7` s plnou latinkou a cyrilikou, `Kompaktné 3×5`, `Tučné 7×7`), 5 štýlových predvolieb (`Arkádové zlato`, `RPG dialóg`, `Kyber neón`, `Zásah`, `Tesáno do kameňa`), prechody s rozptylom Bayer 2×2, obrysy, vrhané tiene a voliteľná vlnová animácia.
- **Generátory procedurálnych animácií**: Vytvárajte animácie *Záblesk zásahu*, *Paobraz*, *Auto-nečinnosť*, *Cyklus farieb* a *Tieň na zemi* priamo do atlasu.
- **Generátor oblúku seku**: Syntetizujte švihové stopy zbraní s nastaviteľným rozsahom, hrúbkou a doznievaním.
- **Posun plátna so zavinutím**: Posúvajte pixely plátna vodorovne a zvisle so zavinutím a živým náhľadom na tvorbu bezšvových dlaždíc.

### 7. Presný výber, RotSprite a Scale2x

- **Sada pre výber**: Obdĺžnikový výber, polygonálne Laso, Kúzelná palička, Rozšíriť / Zúžiť / Okraj (Kruh, Štvorec, Kosoštvorec), Invertovať, Zmazať a Kopírovať/Vystrihnúť/Vložiť naprieč snímkami.
- **Pixelovo bezpečné transformácie**: Otáčanie o ľubovoľný uhol pomocou **RotSprite** alebo Najbližšieho suseda (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) a zväčšenie **Scale2x** bez rozmazania.
- **Ergonómia plátna**: Zamknúť alfa kanál, dočasné vodorovné prevrátenie pohľadu (<kbd>Alt</kbd>+<kbd>F</kbd>), pravítka a vodidlá (<kbd>Ctrl</kbd>+<kbd>R</kbd>) a **8-smerná / diagonálna symetria** spoločne s dlaždicovým kreslením `3×3`, Vodorovným a Zvislým.

### 8. Pixelové filtre, živé efekty a experimentálne menu Pero

- **Pixelové filtre**: Krivky (RGB + kanály R/G/B), Posterizácia, Odfarbenie (Jas Rec.709) a Odstránenie šumu so živým náhľadom na plátne.
- **Živé efekty**: Nahradiť farbu (<kbd>Shift</kbd>+<kbd>R</kbd>) s kvapkadlom plátna/palety, Úprava farieb HSV (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Automatický generátor obrysu (Vonkajší/Vnútorný, spoje Kruh/Štvorec/Kosoštvorec), 3×3 konvolučné jadrá (Rozmazanie, Doostrenie, Detekcia hrán, Reliéf) a Čistenie zablúdených pixelov jedným kliknutím.
- **Menu Pero (Experimentálne)**: Prehľadne oddelená horná ponuka pre dynamiku prítlaku tabletu (Veľkosť / Krytie), stabilizátor štetca a predvoľby štetcov.

### 9. Správa paliet, varianty postáv a farebné prechody

- **Viac ako 25 vstavaných paliet**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 a ďalšie.
- **Import a export**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) a vzorky `.png`.
- **Variácie postáv a prechody**: Definujte pomenované vzhľady (Predvolená, Zlatá, Tieň atď.) s okamžitým premapovaním celého atlasu, Premapovať na paletu s rozptylom a automatickú tvorbu 2-bodových farebných prechodov.

### 10. Inteligentné balenie atlasu, podpora .aseprite a export do herných enginov

- **Inteligentný balič atlasu**: Orez prázdnych okrajov, rozmery Mocniny dvoch (POT), extrúzia okrajov (odstraňujúca prelínanie textúr), **preskakovanie prázdnych snímok** a **uloženie zhodných snímok iba raz** s presným premapovaním značiek a rezov.
- **Binárny import a export `.aseprite` / `.ase`**: Plná výmena vrstiev, skupín, prepojených buniek, režimov prelínania, dĺžok snímok, značiek a rezov (8-bit indexované aj RGBA).
- **Exporty pre enginy a zdroje**: **Export videa WebM** v čistom Ruste (kodér `.webm` VP8 s predvoľbami kvality/mierky/FPS), Godot 4 `SpriteFrames` (`.tres`), štandardný JSON sprite sheetu, animovaný `GIF` (čistenie pozadia), animovaný `APNG`, Windows `.ico` / `.cur` (s aktívnymi bodmi z Kotviaceho bodu), sekvencia PNG `.zip` a **Dávkový export (.zip)** podľa animačnej značky, vrstvy alebo častí 9-slice.
- **Rezačka hárku a interaktívny 9-Slice**: Automatická detekcia hraníc spritov zo surových hárkov a testovanie škálovateľných UI prvkov 9-slice s exportom JSON jedným kliknutím.

### 11. Klasická ergonómia, 35 motívov, 37 jazykov a obnova po páde

- **Paleta príkazov a vlastné skratky**: Vyhľadajte ľubovoľnú akciu v Palete príkazov, prenastavte skratky s ochranou proti konfliktom a prezrite si všetky priradenia v prehľadnom okne Skratky (<kbd>F1</kbd>).
- **Režim sústredenia a viac kariet**: Skryte všetky doky klávesom <kbd>Tab</kbd>, pracujte s viacerými otvorenými projektmi na kartách a otvárajte nedávne súbory z úvodnej obrazovky alebo z `Súbor → Otvoriť nedávne`.
- **35 motívov a 37 jazykov**: Studio Dark/Light, Systémový (automaticky synchronizujúci svetlú časovú os), CRT terminály a retro motívy konzol/PC — všetko overené pre kontrast WCAG AA — plus kompletné natívne preklady rozhrania do **37 jazykov**.
- **Automatické ukladanie a vizuálna história**: Neblokujúce automatické ukladanie na pozadí každých 45 sekúnd s obnovou po páde, atomické zápisy a Vizuálna história Späť/Znova.

### 12. Štúdio Tilemap a Tilesetov

- **Obojsmerný prevod vrstiev**: Preveďte ľubovoľnú pixelovú vrstvu na tilemapu `8×8`, `16×16`, `24×24` alebo `32×32` a zapečte ju späť na pixely (do aktívnej alebo novej vrstvy) s plným Späť.
- **Živo synchronizované režimy `Dlaždice` a `Pixely`**: Ukladajte, mažte a naberajte dlaždice s transformáciami `Prevrátiť H`, `Prevrátiť V` a `Otočiť o 90°` v režime `Dlaždice`, alebo maľujte jednotlivé pixely dlaždice v režime `Pixely` a okamžite aktualizujte všetky výskyty v celej mape.
- **Optimalizácia a export Tilesetu**: Deduplikujte dlaždice funkciou **Zlúčiť duplicity** (voliteľne so zhodou prevrátených/otočených symetrií), odstráňte nepoužité dlaždice pomocou **Odstrániť nepoužité**, skopírujte kompaktný **JSON Tilemapy** alebo zapečte optimalizovaný **Hárok Tilesetu** do novej vrstvy.

### 13. Vstavaný desktopový MCP server (40 nástrojov pre AI agentov a PNG vízia)

OniAnvil v desktopových zostaveniach obsahuje vstavaný lokálny server **Model Context Protocol (MCP)** (`Pomocník → MCP server (AI agenti)...`), ktorý umožňuje AI agentom na kódovanie a grafiku (Claude, Cursor, Antigravity a akémukoľvek MCP klientovi) bezpečne prezerať, kresliť, animovať, filtrovať a exportovať otvorené projekty spritov.

- **Lokálny a bezpečný**: Načúva výhradne na `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), v predvolenom nastavení vypnutý, podporuje voliteľné overenie **Bearer tokenom**, zobrazuje živý protokol **Nedávna aktivita agentov**, ponúka tlačidlo na 1 kliknutie **Kopírovať JSON konfigurácie MCP**, beží s mostom na pozadí (agenti pracujú aj bez zamerania okna) a každú úpravu obaľuje plným **Undo/Redo**.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategória | Počet | Implementované MCP nástroje |
|:---|:---:|:---|
| **Projekt, navigácia a história** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Vízia a inšpekcia pixelov** | 3 | `render_frame_png` *(obrázok PNG v base64)*, `render_spritesheet_png` *(atlas PNG v base64)*, `get_frame_pixels` |
| **Kresliace primitíva a pixelová mriežka** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII paletová grafika)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Operácie so snímkami a transformácie** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Vrstvy a prelínanie** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(viditeľnosť, krytie, režim prelínania, zámok)*, `move_layer`, `merge_layer_down` |
| **Palety** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtre, procedurálne FX a medzisnímky** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Kotviaci bod, akčné body a export** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Ovládanie a klávesové skratky

> [!NOTE]
> V systéme macOS používajte **<kbd>Command (⌘)</kbd>** všade tam, kde je nižšie uvedené **<kbd>Ctrl</kbd>**.

| Skratka | Nástroj / Akcia | Popis |
|:---|:---|:---|
| <kbd>B</kbd> | **Ceruzka** | Presné kreslenie 1px s voliteľným režimom Pixel-Perfect |
| <kbd>E</kbd> | **Guma** | Zmazanie pixelov späť na priehľadnosť |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Kvapkadlo** | Nabrať farbu z pixelov plátna alebo referenčnej skice |
| <kbd>G</kbd> | **Plechovka farby / Prechod** | Prepínanie medzi výplňou a prechodom s rozptylom |
| <kbd>L</kbd> | **Čiara** | Kreslenie rovných čiar so živým náhľadom a prichytením Shift |
| <kbd>C</kbd> | **Krivka** | 3-kliková kvadratická Bézierova krivka |
| <kbd>U</kbd> | **Obdĺžnik** | Geometrický obrys alebo výplň obdĺžnika a štvorca |
| <kbd>O</kbd> | **Elipsa** | Geometrický obrys alebo výplň elipsy a kružnice |
| <kbd>D</kbd> | **Štetec rozptylu** | Kreslenie šachovnicových maticových vzorov rozptylu |
| <kbd>S</kbd> | **Nástroj tieňovania** | Prírastkové zosvetlenie / stmavenie podľa palety |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Sprej / Rozmazanie / Rozptyl** | Textúrový sprej, premultiplied rozmazanie a rozptyl pečiatok |
| <kbd>M</kbd> | **Obdĺžnikový výber** | Obdĺžnikový výber oblasti s pochodujúcimi mravcami |
| <kbd>Q</kbd> | **Laso výber** | Voľný polygonálny výber od ruky |
| <kbd>W</kbd> | **Kúzelná palička** | Výber súvislých farebných oblastí |
| <kbd>P</kbd> | **Kotviaci bod** | Umiestnenie počiatku spritu a akčných bodov |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Režim sústredenia / Prevrátiť pohľad** | Skryť bočné panely (<kbd>Tab</kbd>) alebo zrkadliť pohľad plátna (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Vymeniť farby** | Výmena farby Popredia a Pozadia |
| <kbd>[</kbd> / <kbd>]</kbd> | **Veľkosť štetca** | Zmenšiť / Zväčšiť veľkosť štetca (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopírovať** | Skopírovať vybrané pixely do systémovej schránky |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Vystrihnúť** | Vystrihnúť vybrané pixely do systémovej schránky |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Vložiť** | Vložiť pixely zo schránky do aktívnej snímky |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Zmazať** | Vymazať pixely vnútri aktívneho výberu |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Vybrať všetko** | Vybrať všetky pixely v aktívnej snímke |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Zrušiť výber** | Vymazať aktívnu masku výberu |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Invertovať výber** | Invertovať aktívnu masku výberu |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Duplikovať snímku** | Duplikovať aktívnu snímku na časovej osi |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Veľkosť plátna** | Otvoriť okno zmeny veľkosti 9-Grid s ukotvením |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Medzerník</kbd> | **Prehrať / Pozastaviť** | Prepnúť prehrávanie animácie na časovej osi |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Nahradiť farbu** | Otvoriť dialóg Nahradiť farbu so živým náhľadom |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Úprava farieb** | Otvoriť dialóg Odtieň / Sýtosť / Kontrast HSV |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Voľné otočenie** | Otvoriť dialóg otočenia o ľubovoľný uhol (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Späť** | Vrátiť posledný ťah alebo akciu nástroja |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Znova** | Zopakovať predtým vrátenú akciu |
| <kbd>Medzerník</kbd> + Ťahanie / Stredné tlačidlo | **Posun plátna** | Plynulý nekonečný posun po plátne |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Koliesko / <kbd>+</kbd> / <kbd>-</kbd> | **Priblíženie** | Pixelovo ostré priblíženie na stred kurzora myši |
| <kbd>1</kbd> / <kbd>2</kbd> | **Režim zobrazenia** | Prepínanie medzi Zobrazením snímky (<kbd>1</kbd>) a Zobrazením atlasu (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Prispôsobiť plátno** | Automaticky vycentrovať aktívnu snímku do pracovnej plochy |
| <kbd>F1</kbd> | **Pomocník** | Otvoriť okno klávesových skratiek |

---

## Začíname

### Samostatné binárne balíky

Stiahnite si predkompilované samostatné balíky z **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** alebo inštalujte cez **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Stiahnite `OniAnvil-1.5.0-windows-x86_64.zip`, rozbaľte a dvakrát kliknite na `OniAnvil.exe`.
- **Linux**: Stiahnite `OniAnvil-1.5.0-linux-x86_64.tar.gz` (prenosná verzia) alebo nainštalujte balík Debian/Ubuntu `onianvil_1.5.0_amd64.deb`:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Stiahnite `OniAnvil-1.5.0-macos-universal.zip`, rozbaľte a pretiahnite `OniAnvil.app` do priečinka Aplikácie. Univerzálny binárny súbor beží natívne na Apple Silicon (M1/M2/M3/M4) aj na Intel Macoch.
- **Web**: Spustite priamo v prehliadači bez inštalácie: **[Spustiť aplikáciu WebAssembly](https://rbm13s.github.io/OniAnvil/app/?lang=sk)**.
  > [!WARNING]
  > Zostavenie WebAssembly (prehliadač) má status **Experimentálne**. Vzhľadom na obmedzenia sandboxu prehliadača, rozdiely medzi WebGL/WebGPU a obmedzenia schránky sa môžu vyskytnúť drobné grafické chyby alebo nižší výkon oproti natívnej desktopovej verzii. Pre produkčnú prácu dôrazne odporúčame natívne zostavenia.

---

### Zostavenie zo zdrojového kódu

#### Prerekvizity
- **Rust Toolchain**: Nainštalujte Rust (odporúča sa 1.88+) cez [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Závislosti pre zostavenie na Linuxe** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Kompilácia a spustenie natívnej desktopovej verzie
```bash
# Klonovanie repozitára
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Spustenie sady testov
cargo test

# Zostavenie a spustenie optimalizovanej release verzie
cargo run --release
```

#### 2. Kompilácia verzie WebAssembly (cez Trunk)
```bash
# Inštalácia cieľa wasm32 a nástroja Trunk
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Spustenie lokálneho vývojového servera so živým opätovným načítaním
trunk serve

# Zostavenie optimalizovaných súborov do docs/app/
./build_wasm.sh        # Na Linux/macOS
./build_wasm.ps1       # Vo Windows PowerShell
```

---

## Formát súborov a sprievodná architektúra

OniAnvil sa vyhýba proprietárnym binárnym formátom. Každý projekt tvoria dva čisté súbory vhodné na správu verzií:

```
moja_postava/
├── moja_postava.png            # Štandardný PNG sprite sheet atlas (otvoriteľný v každom engine či prehliadači)
└── moja_postava.onianvil.json  # Sprievodný súbor metadát
```

Súbor `.onianvil.json` ukladá:
- Konfiguráciu mriežky plátna: rozmery snímky, počet stĺpcov, počet snímok.
- Hierarchiu vrstiev: skupiny, názvy stôp, režimy prelínania, orezové masky, krytie, viditeľnosť, zámok.
- Animačné značky: názov, indexy počiatočnej/koncovej snímky, smer prehrávania (Dopredu, Dozadu, Ping-Pong), dĺžky snímok.
- Definície palety: aktívne vzorky farieb, pomenované varianty vzhľadu, index aktívneho vzhľadu.
- Stav referenčnej skice: cestu k obrázku, mierku, posun, rotáciu, krytie, režim vrstvy.
- Kotviace body: vlastné akčné body, úchyty zbraní a stredy kolízií.

---

## Prispievanie a poďakovanie

Príspevky, hlásenia chýb aj návrhy nových funkcií sú srdečne vítané!
1. Urobte fork repozitára na GitHube.
2. Vytvorte vetvu pre funkciu: `git checkout -b feature/moj-novy-nastroj`.
3. Potvrďte zmeny: `git commit -am 'Pridať nový pixelový nástroj'`.
4. Odošlite vetvu: `git push origin feature/moj-novy-nastroj`.
5. Otvorte Pull Request.

### Poďakovanie
- Úvodný ukážkový sprite **"Cat 2D Pixel Art"** vytvoril **xzany** ([stránka na itch.io](https://xzany.itch.io/cat-2d-pixel-art)).
- Vytvorené pomocou skvelej GUI knižnice **[egui](https://github.com/emilk/egui)** a grafického ekosystému **[wgpu](https://wgpu.rs/)**.
- Ikony rozhrania poskytuje **[Font Awesome Free](https://fontawesome.com)** od @fontawesome (Ikony: CC BY 4.0, Písma: SIL OFL 1.1, Kód: Licencia MIT).
- Vstavané retro palety zahŕňajú **DB8**, **DB16** a **DB32** od **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)) a klasickú paletu **Windows 95 (256)**.

---

## Licencia a vylúčenie zodpovednosti

Tento projekt je licencovaný pod **[Licenciou MIT](../LICENSE)**. OniAnvil môžete slobodne používať, upravovať, šíriť aj začleňovať do komerčných a osobných herných projektov.

### Vylúčenie záruky a obmedzenie zodpovednosti
> [!IMPORTANT]
> **OniAnvil** je šírený **zdarma**, **„TAK AKO JE“** a **„AKO JE DOSTUPNÝ“**, bez akýchkoľvek záruk či podmienok, výslovných alebo predpokladaných.
>
> Za žiadnych okolností nenesú autori, držitelia autorských práv ani prispievatelia zodpovednosť za akékoľvek priame, nepriame, náhodné, osobitné, exemplárne alebo následné škody (vrátane okrem iného straty dát, poškodenia súborov, zlyhania hardvéru, ušlého zisku alebo prerušenia prevádzky) vzniknuté akýmkoľvek spôsobom v dôsledku používania alebo nemožnosti používať tento softvér, a to ani v prípade, že boli na možnosť takýchto škôd upozornení. Všetku zodpovednosť a riziko za používanie tohto programu preberáte sami.
