<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Studio de Pixel Art și Animație Onion-Skin construit pentru Atlase gata de Joc**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-ergonomie-clasic%C4%83-35-teme-37-limbi-%C8%99i-recuperare-dup%C4%83-blocaj)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#primii-pa%C8%99i)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=ro)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Încearcă OniAnvil în browser (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=ro)** *(⚠️ Versiune experimentală: poate conține limitări și erori WebGL/WASM)* • **[🌐 Site oficial de documentație](https://rbm13s.github.io/OniAnvil/ro.html)**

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
[Svenska](README-sv.md) •
[Suomi](README-fi.md) •
[Eesti](README-et.md) •
[Latviešu](README-lv.md) •
[Lietuvių](README-lt.md) •
[Magyar](README-hu.md) •
**Română** •
[Türkçe](README-tr.md) •
[Ελληνικά](README-el.md) •
[简体中文](README-zh-cn.md) •
[繁體中文](README-zh-tw.md) •
[日本語](README-ja.md) •
[한국어](README-ko.md)

</div>

---

## Cuprins

- [Introducere](#introducere)
- [Pilonii principali pe scurt](#pilonii-principali-pe-scurt)
- [Capturi de ecran și tur vizual](#capturi-de-ecran-%C8%99i-tur-vizual)
- [Referință completă a instrumentelor (18 instrumente)](#referin%C8%9B%C4%83-complet%C4%83-a-instrumentelor-18-instrumente)
- [Documentație funcțională](#documenta%C8%9Bie-func%C8%9Bional%C4%83)
  - [1. Arhitectură centrată pe atlas și stocare deschisă](#1-arhitectur%C4%83-centrat%C4%83-pe-atlas-%C8%99i-stocare-deschis%C4%83)
  - [2. Grupuri de straturi, 16 moduri de amestecare, măști de decupare și cronologie](#2-grupuri-de-straturi-16-moduri-de-amestecare-m%C4%83%C8%99ti-de-decupare-%C8%99i-cronologie)
  - [3. Previzualizare live în timp real și mod ecran complet](#3-previzualizare-live-%C3%AEn-timp-real-%C8%99i-mod-ecran-complet)
  - [4. Onion Skinning și generare cadre intermediare](#4-onion-skinning-%C8%99i-generare-cadre-intermediare)
  - [5. Strat de referință și rasterizare schiță în sprite](#5-strat-de-referin%C8%9B%C4%83-%C8%99i-rasterizare-schi%C8%9B%C4%83-%C3%AEn-sprite)
  - [6. Generatoare procedurale VFX și de animație](#6-generatoare-procedurale-vfx-%C8%99i-de-anima%C8%9Bie)
  - [7. Selecție de precizie, RotSprite și Scale2x](#7-selec%C8%9Bie-de-precizie-rotsprite-%C8%99i-scale2x)
  - [8. Filtre pixel, efecte live și meniul Stilou](#8-filtre-pixel-efecte-live-%C8%99i-meniul-stilou)
  - [9. Gestionarea paletelor, skin-uri și degradeuri de culoare](#9-gestionarea-paletelor-skin-uri-%C8%99i-degradeuri-de-culoare)
  - [10. Împachetare inteligentă a atlasului, compatibilitate .aseprite și export pentru motoare](#10-%C3%AEmpachetare-inteligent%C4%83-a-atlasului-compatibilitate-aseprite-%C8%99i-export-pentru-motoare)
  - [11. Ergonomie clasică, 35 teme, 37 limbi și recuperare după blocaj](#11-ergonomie-clasic%C4%83-35-teme-37-limbi-%C8%99i-recuperare-dup%C4%83-blocaj)
  - [12. Studio Tilemap și Tileset](#12-studio-tilemap-%C8%99i-tileset)
  - [13. Server MCP desktop integrat (40 de instrumente pentru agenți AI și viziune PNG)](#13-server-mcp-desktop-integrat-40-de-instrumente-pentru-agen%C8%9Bi-ai-%C8%99i-viziune-png)
- [Controale și scurtături de tastatură](#controale-%C8%99i-scurt%C4%83turi-de-tastatur%C4%83)
- [Primii pași](#primii-pa%C8%99i)
  - [Binare precompilate](#binare-precompilate)
  - [Compilare din sursă](#compilare-din-surs%C4%83)
- [Format de fișier și arhitectură companion](#format-de-fi%C8%99ier-%C8%99i-arhitectur%C4%83-companion)
- [Contribuții și mulțumiri](#contribu%C8%9Bii-%C8%99i-mul%C8%9Bumiri)
- [Licență și declinare a responsabilității](#licen%C8%9B%C4%83-%C8%99i-declinare-a-responsabilit%C4%83%C8%9Bii)

---

## Introducere

**OniAnvil** (*de la **Oni**on-Skinning + **Anvil** Sprite Forge*) este un studio rapid și open-source de pixel art și animație de sprite-uri, scris în Rust. Rulează nativ cu accelerare hardware (`wgpu`) pe Windows, Linux și macOS Universal, precum și fără instalare în browserele moderne prin WebAssembly (`glow`).

Majoritatea editoarelor de sprite-uri tratează animația ca pe straturi izolate pe care trebuie să le aplatizezi, să le decupezi și să le reîmpachetezi înainte să ajungă într-un motor de joc. **OniAnvil lucrează cu atlasul pe primul loc:** textura foii de sprite-uri (`atlas_rgba`) este sursa principală de adevăr. Cadrele, grupurile de straturi, modurile de amestecare, etichetele de animație, marginile 9-Slice și punctele de acțiune rămân sincronizate cu atlasul în permanență.

## Pilonii principali pe scurt

- **Interfață clasică, fără distrageri**: Aspect familiar al spațiului de lucru (18 instrumente cu pictograme în stânga, pânza în centru, previzualizare live și paletă în dreapta, cronologie multipistă jos), mod focalizare <kbd>Tab</kbd>, **Paletă de comenzi** cu căutare și reconfigurare completă a tastelor rapide cu detectarea conflictelor.
- **Rapid, ușor și disponibil oriunde**: Pornire instantanee în Rust nativ, randare incrementală Pixel-Perfect, **Windows / Linux (`.tar.gz` și `.deb`) / macOS Universal / Browser (WASM)**, **37 de limbi native** și **35 de teme verificate WCAG AA**.
- **Onion Skinning și cadre intermediare**: Fantome multi-cadru (nuanțare cadru anterior/următor, atenuare a opacității, buclă continuă) împreună cu **4 moduri de interpolare a cadrelor** (*Flux de pixeli*, *Mișcare coerentă*, *Morfing cu tramare*, *Dizolvare încrucișată*).
- **Strat de referință și rasterizator flexibil de schițe**: Desenați peste referințe PNG/JPEG/WebP (`Pixeli 1:1`, scalare, rotire, opacitate) sau convertiți arta conceptuală/AI direct în sprite-uri clare cu **7 moduri de eșantionare**, **10 algoritmi de dithering** și eliminare fundal Chroma Key.
- **Generatoare procedurale VFX, iluminare 2.5D și fizică**: **Generator Foc / VFX** în buclă continuă (cu urmărirea punctelor de acțiune), **Fizica textilelor FX**, **Motor de lumină și textură 2.5D** (hărți pictabile de adâncime/strălucire/înclinare și până la 4 lumini colorate aliniate la paletă), **Particule fizice cu coliziune pe sprite**, **Text pixel stilizat**, **Arc de lovitură**, *Flash de impact*, *Imagine remanentă*, *Inactivitate automată*, *Ciclu de culori*, *Umbră la sol* și **Decalare cu împachetare** cu previzualizare live.
- **Studio Tilemap și Tileset**: Convertiți straturile de pixeli în hărți de dale (tilemaps) și înapoi, comutați între modurile `Dale` / `Pixeli` (editarea pixelilor unei dale actualizează live toate instanțele), oglindiți și rotiți pensulele de dale (`H`/`V`/`90°`), deduplicați dalele (`Îmbinare duplicate` cu recunoașterea simetriilor, `Eliminare neutilizate`) și exportați foi de tileset sau JSON.
- **Stivă de straturi pro, compatibilitate `.aseprite` și export WebM**: **Grupuri de straturi** imbricate, **16 moduri de amestecare**, **măști de decupare**, **opacitate per celulă**, **import și export** binar `.aseprite` / `.ase`, **export video WebM** scris pur în Rust, deduplicare inteligentă a atlasului, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` și export în lot `.zip`.
- **Server MCP desktop integrat (40 de instrumente AI)**: Server local Model Context Protocol la `127.0.0.1:7842/mcp` cu **40 de instrumente**, **viziune PNG**, punte de fundal, autentificare opțională cu token Bearer și Undo/Redo complet, astfel încât agenții AI (Claude, Cursor, Antigravity) să poată inspecta, desena, anima și exporta sprite-uri în siguranță.
- **Siguranță integrată**: **Salvare automată în fundal la fiecare 45 de secunde** fără blocare, cu recuperare după blocaj, salvări atomice `.png` + `.onianvil.json`, documente cu file multiple și **Istoric vizual** pentru Anulare/Refacere.

---

## Capturi de ecran și tur vizual

> 🎬 **Urmăriți demonstrațiile video online:** Playerele HTML5 interactive pentru toate cele 8 demonstrații de flux de lucru, instrumente și generatoare sunt disponibile la **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (sau direct în [`docs/video/`](video)):
> [Flux de lucru și Onion Skin](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Coace schița în sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Cadre intermediare](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Foc VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Arc de lovitură](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Animații procedurale](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [Mozaic 3×3 și simetrie](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Curbă Bézier](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Pânza principală și spațiul de lucru
*Spațiu de lucru de înaltă performanță cu zonă de vizualizare accelerată hardware, cronologie multipistă, previzualizare live în timp real, paletă de culori și bare de instrumente de precizie.*

<p align="center">
  <img src="screenshots/main.png" alt="Spațiu de lucru OniAnvil (Întunecat)" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="Spațiu de lucru OniAnvil (Luminos)" width="950" />
</p>

<br/><br/>

### 2. Cronologie de animație multipistă
*Cronologie multipistă neliniară cu piste de straturi suprapuse (`V1, V2...`), celule de cadre legate (`🔗`), multiplicatori de durată și etichete de animație codificate pe culori.*

<p align="center">
  <img src="screenshots/timeline.png" alt="Cronologie multipistă OniAnvil" width="950" />
</p>

<br/><br/>

### 3. Instrumente de precizie și bara de acțiuni
*Suită completă de 18 instrumente cu moduri de andocare pe 1 și 2 coloane (`34×28` butoane cu pictograme și indicii) și o bară contextuală curată pentru dimensiunea pensulei, pixel-perfect, blocare alfa, simetrie (Orizontală, Verticală, Cvadrant, Diagonală, 8×) și moduri de vizualizare.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="Bara de acțiuni OniAnvil" /><br/><br/>
  <img src="screenshots/tools.png" alt="Panou de instrumente pe 2 coloane" />
</p>

<br/><br/>

### 4. Previzualizare live a animației și mod ecran complet
*Panou dedicat de redare live cu filtrare după etichete, moduri Înapoi/Ping-Pong, FPS variabil, controale de zoom/derulare și fereastră de previzualizare pe ecran complet (`Potrivire` / zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="Previzualizare live OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="Zoom previzualizare live OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Previzualizare sprite ecran complet" />
</p>

<br/><br/>

### 5. Gestionarea paletelor, schimburi și degradeuri
*Motor complet de culoare cu casete Prim-plan/Fundal, generare automată de degradeuri în două puncte și schimburi de skin-uri de paletă cu nume.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="Paletă și schimburi OniAnvil" />
</p>

<br/><br/>

### 6. Trasare schiță de referință și „Coace schița în sprite”
*Încărcați schițe conceptuale sau fotografii ca strat de bază/suprapus cu controale de transformare, eșantionare inteligentă cu aliniere la paletă și onion skinning multi-cadru.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="Schiță și Onion Skin OniAnvil" />
</p>

<br/>

#### Coace schița în sprite (rasterizator pentru schițe și artă AI)
*Convertiți schițele de referință și arta AI direct în sprite-uri clare cu 7 algoritmi de eșantionare de precizie (Dominant, Median, Prioritate contrast, Cromă maximă, Gaussian, Medie zonă, Punct central), 10 moduri de dithering (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Zgomot albastru, Linii de scanare) cu protecție pentru contur și eliminare fundal Chroma Key (suportând atât eșantionarea sprite-ului pixelat, cât și a schiței originale).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Dialog Coace schița în sprite" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Previzualizare live Coace schița" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Moduri de eșantionare" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 moduri de dithering" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Eliminare fundal și ajustare culori" />
</p>

<br/><br/>

### 7. Puncte de pivot și puncte de acțiune
*Definiți originea sprite-ului și puncte de joc personalizate cu nume (ancore de armă, emițătoare de proiectile, cap, pași) cu ghidaje interactive pe pânză.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="Puncte de pivot și acțiune OniAnvil" />
</p>

<br/><br/>

### 8. Decupator foaie, Scalare 9-Slice și Previzualizare interactivă 9-Slice
*Detectare automată a limitelor sprite-urilor, configurare margini UI 9-Slice și previzualizare interactivă de redimensionare 9-Slice cu copiere JSON într-un singur clic.*
<p align="center">
  <img src="screenshots/slicer.png" alt="Decupator foaie OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="Editor 9-Slice OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Previzualizare interactivă 9-Slice" />
</p>

<br/><br/>

### 9. Efecte de imagine în timp real și Filtre pixel (cu previzualizare live)
*Toate dialogurile de efecte dispun de previzualizare live pe pânză, pipete interactive, Filtre pixel (Curbe/Posterizare/Desaturare/Eliminare pete) și anulare nedistructivă.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Filtre pixel" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Generator de contur" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Înlocuire culoare" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Nuanță, saturație și contrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Filtru matrice" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Reasociază la paletă" />
</p>

<br/><br/>

### 10. Generatoare procedurale VFX și de animație
*Generați foc/fum/plasmă în buclă continuă cu urmărirea punctelor de acțiune, Flash de impact / Imagine remanentă / Inactivitate automată / Ciclu de culori / Umbră la sol, Arcuri de lovitură și Decalare cu împachetare cu previzualizare live.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Generator Foc / VFX" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Generatoare de animații procedurale" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Generator arc de lovitură" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Decalare cu împachetare" />
</p>

<br/><br/>

### 11. Grilă pânză și moduri de fundal
*Comutați fără efort între grila de pixeli, grila de dale, tabla de șah întunecată, tabla de șah deschisă și culori de fundal personalizate.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Grilă și tablă de șah întunecată" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Tablă de șah deschisă" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Fundal personalizat opac" />
</p>

<br/><br/>

### 12. Expert de creare proiect nou
*Configurați dimensiunile pânzei, cadrele și grila de coloane și alegeți din peste 20 de palete retro autentice la pornire.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Expert proiect nou" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Palete proiect nou" />
</p>

<br/><br/>

### 13. 35 de teme retro și moderne autentice
*Include puncte de culoare în stil DaisyUI, meniu derulant compact, Studio Întunecat/Luminos, fosfor CRT chihlimbar/verde/cyan, console retro (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) și teme de designer.*
<p align="center">
  <img src="screenshots/themes.png" alt="Meniu teme" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="Temă CRT Chihlimbar" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="Temă PSX" />
</p>

<br/><br/>

### 14. Sistem de meniuri, Paletă de comenzi și Taste rapide configurabile
*Meniuri superioare compacte aliniate cu pictograme (`Fișier`, `Editare`, `Selecție`, `Filtre`, `Stilou`, `Generează`, `Vizualizare`, `Limbă`, `Ajutor`), Paletă de comenzi cu căutare, personalizare completă a tastelor rapide cu protecție la conflicte și ghid de scurtături pe un singur ecran.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Meniu Fișier" />
  <img src="screenshots/edit_menu.png" alt="Meniu Editare" />
  <img src="screenshots/select_menu.png" alt="Meniu Selecție" />
  <img src="screenshots/filters_menu.png" alt="Meniu Filtre" />
  <img src="screenshots/pen_menu.png" alt="Meniu Stilou (Experimental)" />
  <img src="screenshots/generate_menu.png" alt="Meniu Generează" />
  <img src="screenshots/view_menu.png" alt="Meniu Vizualizare" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Paletă de comenzi" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Configurare taste rapide" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Fereastră ajutor scurtături" />
</p>

<br/><br/>

### 15. Redimensionare pânză în 9 puncte (Ancorare direcțională)
*Grilă interactivă de ancorare în 9 puncte (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) pentru a extinde sau decupa dimensiunile pânzei, păstrând pixelii ancorați în orice colț sau în centru.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="Redimensionare pânză în 9 puncte" />
</p>

<br/><br/>

### 16. Generare cadre intermediare și sinteză de mișcare
*Sintetizați cadre intermediare între două poziții cheie folosind 4 algoritmi specializați de mișcare (Flux de pixeli, Mișcare coerentă, Morfing cu tramare, Dizolvare încrucișată) cu previzualizare live.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Dialog generare cadre intermediare" />
</p>

</div>

---

## Referință completă a instrumentelor (18 instrumente)

OniAnvil include 18 instrumente de precizie pentru desen, pensule, forme, selecție și metadate. Pictogramele sunt randate cu suita open-source **Font Awesome Free** *(Pictograme: CC BY 4.0, Fonturi: SIL OFL 1.1)*.

| Instrument | Pictogramă | Scurtătură | Dimensiune pensulă | Pixel Perfect | Descriere |
|:---|:---:|:---:|:---:|:---:|:---|
| **Creion** | ✏️ | <kbd>B</kbd> | 1..32 px | Da | Instrument principal de desen cu curățare incrementală **Pixel-Perfect** a colțurilor, ștampile din selecție (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) și rotirea ștampilei. |
| **Radieră** | 🧹 | <kbd>E</kbd> | 1..32 px | Da | Șterge pixelii până la transparență (`[0, 0, 0, 0]`), suportă Pixel-Perfect la 1 px și înlocuire culoare cu click dreapta. |
| **Pipetă** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Nu | Click stânga preia culoarea de prim-plan; click dreapta preia culoarea de fundal de pe pânză, straturi sau schiță. |
| **Umplere cu vopsea** | 🪣 | <kbd>G</kbd> | — | Nu | Umplere BFS bazată pe coadă cu toleranță configurabilă a culorii (`0..=255`) și limite de selecție. |
| **Gradient** | 🌈 | <kbd>G</kbd> *(comută)* | — | Nu | Degradeuri liniare, radiale și unghiulare între culorile de prim-plan și fundal cu presetări și opțiuni Bayer/dither. |
| **Linie** | 📏 | <kbd>L</kbd> | 1..16 px | Nu | Instrument de linie Bresenham cu previzualizare live și blocare pe axe 45°/90° cu <kbd>Shift</kbd>. |
| **Curbă** | 〰️ | <kbd>C</kbd> | 1..16 px | Da | Curbă Bézier pătratică în 3 clicuri (Pixel-Perfect suportat la 1 px). |
| **Dreptunghi** | ⬜ | <kbd>U</kbd> | 1..16 px | Nu | Dreptunghiuri conturate sau pline. Țineți apăsat <kbd>Shift</kbd> pentru pătrat 1:1. |
| **Elipsă** | ⭕ | <kbd>O</kbd> | 1..16 px | Nu | Elipse și cercuri de punct mediu. Țineți apăsat <kbd>Shift</kbd> pentru un cerc perfect. |
| **Pensulă dither** | 🏁 | <kbd>D</kbd> | 1..32 px | Nu | Pictează modele alternante de tip tablă de șah între culorile de prim-plan și fundal. |
| **Instrument de umbrire** | 🌓 | <kbd>S</kbd> | 1..32 px | Nu | Deschidere (Dodge) și închidere (Burn) incrementală de-a lungul rampelor de culoare ale paletei active. |
| **Spray** | 💨 | <kbd>Y</kbd> | 1..32 px | Nu | Pulverizator aleatoriu de pixeli cu densitate/rază reglabilă și suport pentru împachetare în mozaic. |
| **Întindere** | 👆 | <kbd>K</kbd> | 1..32 px | Nu | Întindere a pixelilor sigură pentru alfa premultiplicat, fără halouri întunecate pe margini. |
| **Împrăștiere** | ✨ | <kbd>J</kbd> | 1..32 px | Nu | Împrăștie urme de pensulă sau ștampile capturate din selecție cu variație și rotire. |
| **Selecție dreptunghiulară** | ⬚ | <kbd>M</kbd> | — | Nu | Selecție dreptunghiulară cu contur animat, moduri Adaugă/Scade/Intersectează și mutare prin tragere. |
| **Selecție laț** | ➰ | <kbd>Q</kbd> | — | Nu | Laț poligonal liber cu umplere non-zero winding limitată la cadru chiar și pe bucle auto-intersectate. |
| **Baghetă magică** | 🪄 | <kbd>W</kbd> | — | Nu | Selecție contiguă sau globală a culorilor potrivite cu toleranță RGB reglabilă. |
| **Punct de pivot și acțiune** | 🎯 | <kbd>P</kbd> | — | Nu | Plasare interactivă a originii sprite-ului (`0..=fw`, `0..=fh`) și a punctelor de acțiune cu nume (`armă`, `cap`, `emițător` etc.). |

---

## Documentație funcțională

### 1. Arhitectură centrată pe atlas și stocare deschisă

În OniAnvil, atlasul principal de textură (`atlas_rgba`) reprezintă adevărata textură a foii de sprite-uri așa cum este încărcată de motorul de joc:
- **Mod cadru (`1`)**: Se concentrează pe un singur cadru activ de animație, actualizându-i imediat celula în atlas.
- **Mod atlas (`2`)**: Afișează întreaga grilă a foii de sprite-uri pentru aliniere globală și editări în lot.
- **Stocare duală deschisă**: Proiectele se salvează ca un fișier `.png` standard fără pierderi plus un fișier ușor `.onianvil.json` care stochează grupurile de straturi, modurile de amestecare, etichetele, multiplicatorii de durată, pivoții, marginile 9-Slice și skin-urile de paletă.
- **Redimensionare pânză în 9 puncte, re-grilare și decupare automată**: Extindeți sau decupați pânza ancorată la oricare dintre cele 9 cadrane (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), reconfigurați grila sau eliminați marginile goale din meniul `Editare`.

### 2. Grupuri de straturi, 16 moduri de amestecare, măști de decupare și cronologie

Cronologia de jos combină pistele de cadre în stil NLE cu controale profesionale de compoziție:
- **Grupuri de straturi și ierarhie**: Organizați straturile în dosare pliabile cu controale de indentare.
- **16 moduri de amestecare, măști de decupare și opacitate per celulă**: Compuneți cu Normal, Înmulțire, Ecran, Suprapunere, Întunecare, Luminare, Dodge culoare, Burn culoare, Lumină dură, Lumină moale, Diferență, Excludere, Nuanță, Saturație, Culoare și Luminozitate; decupați straturile la stratul de dedesubt; și reglați opacitatea per cadru fără a duplica pistele.
- **Controale de pistă și cadru**: Vizibilitate, blocare editare, combinare în jos, multiplicatori de durată (`2×`, `3×`), celule legate (`🔗`), etichete colorate (`idle`, `walk`, `attack`) și redare Înainte / Înapoi / Ping-Pong (`1..=120` FPS).

### 3. Previzualizare live în timp real și mod ecran complet

- **Panou Previzualizare live**: Redă animațiile independent de zoom-ul/panoramarea pânzei, cu filtrare după etichete, viteză variabilă, controale de zoom/derulare și fundaluri sincronizate (tablă de șah întunecată/deschisă, culoare solidă personalizată sau magenta `#FF00FF`).
- **Previzualizare sprite ecran complet**: Fereastră modală fără distrageri pentru verificarea siluetei și a sincronizării pe tot ecranul (`Potrivire` / zoom).

### 4. Onion Skinning și generare cadre intermediare

- **Onion Skinning avansat**: Nuanțare independentă pentru cadrele anterioare/următoare, curbe configurabile de atenuare a opacității, buclă continuă între primul și ultimul cadru și previzualizare rapidă cu <kbd>Space</kbd>.
- **Generare cadre intermediare (Experimental)**: Sintetizați cadre intermediare între două poziții cheie folosind **4 algoritmi de mișcare**:
  - **Flux de pixeli** (traiectorii vectoriale de deplasare),
  - **Mișcare coerentă** (urmărirea grupurilor rigide păstrând siluetele solide),
  - **Morfing cu tramare** (tranziție ordonată Bayer),
  - **Dizolvare încrucișată** (amestecare lină alfa),
  cu moduri de direcție Bidirecțional / Înainte / Înapoi, domeniu strat activ sau toate straturile și previzualizare interactivă.

### 5. Strat de referință și rasterizare schiță în sprite

- **Strat de referință**: Încărcați referințe PNG, JPEG sau WebP ca strat de bază sau suprapus cu zoom, decalaj, rotire, opacitate, comutator `Pixeli 1:1` și pipetă cu aliniere la paletă.
- **Coace schița în sprite**: Convertiți arta conceptuală sau imaginile AI în sprite-uri clare folosind **7 moduri de eșantionare** (*Dominant*, *Median*, *Prioritate contrast*, *Cromă maximă*, *Gaussian*, *Medie zonă*, *Punct central*), **10 algoritmi de dithering** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Zgomot albastru*, *Linii de scanare*) cu protecție pentru contur, eliminare fundal Chroma Key și reglare Contrast/Saturație.

### 6. Generatoare procedurale VFX și de animație

- **Generator Foc / VFX**: Foc, fum și plasmă în buclă continuă cu presetări, dithering, glisoare de vânt/turbulență, urmărire `Punct de acțiune` și coacere într-un strat nou cu un singur clic.
- **Fizica textilelor FX**: Animați pelerine, steaguri, flamuri, păr și fuste cu 5 presetări, plasare interactivă a punctelor de fixare direct pe previzualizare, fizică de vânt/val/rafale, umbrire dinamică a pliurilor, aliniere la paletă și coacere în buclă continuă de `4/6/8/12/16` cadre.
- **Motor de lumină și textură 2.5D**: Hărți de adâncime/relief/înclinare cu teșire automată și pictabile (`Ridicat`, `Plat`, `Adânc`, `Strălucire`, `Înclinare`), până la **4 lumini colorate deplasabile** cuantizate strict la paleta activă, 5 texturi procedurale de micro-relief (`Piatră`, `Metal`, `Lemn`, `Cărămidă`, `Solzi`) și coacere în buclă animată `Static / Orbită / Baleiaj / Puls`.
- **Generator de particule fizice cu coliziune pe sprite**: 6 presetări (`Scântei`, `Ploaie`, `Zăpadă`, `Praf`, `Slime`, `Jar`), 4 emițătoare (`Punct`, `Linie`, `Cerc`, `Margine sprite`), coliziune pixel cu sub-pași și ricoșeu după normala suprafeței față de siluetele opace ale sprite-ului și podea, degradeuri de viață în 3 culori, aliniere la paletă și coacere în buclă continuă.
- **Text pixel stilizat**: 3 fonturi bitmap pixel-perfect integrate în Rust pur (`Classic 5×7` cu alfabet latin și chirilic complet, `Compact 3×5`, `Bold 7×7`), 5 presetări de stil (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), degradeuri cu dithering Bayer 2×2, contururi, umbre și animație opțională în valuri.
- **Generatoare de animații procedurale**: Creați *Flash de impact*, *Imagine remanentă*, *Inactivitate automată*, *Ciclu de culori* și *Umbră la sol* direct în atlas.
- **Generator arc de lovitură**: Sintetizați arcuri de arme albe cu deschidere, grosime și estompare personalizabile.
- **Decalare cu împachetare**: Deplasați pixelii pânzei orizontal/vertical cu împachetare și previzualizare live pentru a construi dale fără îmbinări.

### 7. Selecție de precizie, RotSprite și Scale2x

- **Suită de selecție**: Selecție dreptunghiulară, Laț poligonal cu umplere non-zero winding, Baghetă magică, Extindere / Restrângere / Bordură (Cerc, Pătrat, Romb), Inversare, Ștergere și Clipboard Copiere/Tăiere/Lipire între cadre.
- **Transformări sigure pentru pixeli**: Rotire la unghi arbitrar prin **RotSprite** sau Cel mai apropiat vecin (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) plus mărire **Scale2x** fără estompare.
- **Ergonomie pânză**: Blocare alfa, oglindire orizontală temporară a vederii (<kbd>Alt</kbd>+<kbd>F</kbd>), rigle și ghidaje (<kbd>Ctrl</kbd>+<kbd>R</kbd>) și **simetrie în 8 direcții / diagonală** alături de desenare repetată `3×3`, orizontală și verticală.

### 8. Filtre pixel, efecte live și meniul Stilou

- **Filtre pixel**: Curbe (RGB + canale R/G/B), Posterizare, Desaturare (Luminanță Rec.709) și Eliminare pete cu previzualizare în timp real.
- **Efecte live**: Înlocuire culoare (<kbd>Shift</kbd>+<kbd>R</kbd>) cu pipete pentru pânză/paletă, Ajustare HSV (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Generator automat de contur (Exterior/Interior, îmbinări Cerc/Pătrat/Romb), Matrice de convoluție 3×3 (Estompare, Ascuțire, Detectare margini, Relief) și curățare cu un clic a pixelilor izolați.
- **Meniul Stilou (Experimental)**: Meniu superior separat pentru dinamica presiunii tabletei grafice (Dimensiune / Opacitate), stabilizator de pensulă și presetări de pensulă.

### 9. Gestionarea paletelor, skin-uri și degradeuri de culoare

- **25+ palete integrate**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 și altele.
- **Import și export**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) și mostre `.png`.
- **Skin-uri de personaje și degradeuri**: Definiți skin-uri cu nume (Implicit, Aur, Umbră etc.) cu recolorare instantanee a întregului atlas, Reasociere la paletă cu dithering și generare automată de degradeuri în 2 puncte.

### 10. Împachetare inteligentă a atlasului, compatibilitate .aseprite și export pentru motoare

- **Împachetator inteligent de atlas**: Decupează marginile goale, dimensionare la puteri ale lui 2 (POT), extrudare a marginilor (elimină sângerarea texturii), **omite cadrele goale** și **stochează cadrele identice o singură dată**, păstrând etichetele și decupările exacte.
- **Import și export binar `.aseprite` / `.ase`**: Păstrează straturile, grupurile, celulele legate, modurile de amestecare, duratele cadrelor, etichetele și decupările (indexat pe 8 biți și RGBA).
- **Exporturi pentru motoare și resurse**: **Export video WebM** în Rust pur (codor `.webm` VP8 cu presetări de calitate/scală/FPS), Godot 4 `SpriteFrames` (`.tres`), JSON standard foaie de sprite-uri, `GIF` animat, `APNG` animat, Windows `.ico` / `.cur` (cu puncte de pivot), secvență PNG `.zip` și **Export în lot (.zip)** per etichetă de animație, strat sau părți 9-Slice.
- **Decupator foaie și 9-Slice interactiv**: Detectați automat limitele cadrelor din foi brute și testați casete UI 9-Slice scalabile cu export JSON într-un singur clic.

### 11. Ergonomie clasică, 35 teme, 37 limbi și recuperare după blocaj

- **Paletă de comenzi și taste rapide personalizate**: Căutați orice acțiune din Paleta de comenzi, reconfigurați scurtăturile cu protecție la conflicte și consultați toate tastele în fereastra grupată de Scurtături (<kbd>F1</kbd>).
- **Mod focalizare și file multiple**: Ascundeți toate panourile cu <kbd>Tab</kbd>, lucrați în mai multe proiecte deschise în file și accesați fișierele recente din ecranul de start sau `Fișier → Deschide recente`.
- **35 teme și 37 limbi**: Studio Întunecat/Luminos, Sistem (sincronizare automată cu cronologia luminoasă), terminale CRT și teme de console/PC retro — toate verificate pentru contrast WCAG AA — plus traduceri native complete în **37 de limbi**.
- **Salvare automată și istoric vizual**: Salvare automată în fundal la 45 de secunde fără blocare, cu recuperare după blocaj, scrieri atomice și Istoric vizual pentru Anulare/Refacere.

### 12. Studio Tilemap și Tileset

- **Conversie bidirecțională a straturilor**: Convertiți orice strat de pixeli într-o hartă de dale de `8×8`, `16×16`, `24×24` sau `32×32` și coaceți înapoi în pixeli (pe stratul activ sau pe un strat nou) cu Undo complet.
- **Moduri sincronizate live `Dale` și `Pixeli`**: Plasați, ștergeți și selectați dale cu transformări `Oglindire H`, `Oglindire V` și `Rotire 90°` în modul `Dale` sau pictați pixelii individuali ai unei dale în modul `Pixeli` pentru a actualiza instantaneu toate instanțele de pe întreaga hartă.
- **Optimizare și export Tileset**: Deduplicați dalele prin **Îmbinare duplicate** (recunoscând opțional simetriile oglindite/rotite), eliminați dalele nefolosite prin **Eliminare neutilizate**, copiați **JSON Tilemap** compact sau coaceți **Foaia Tileset** optimizată pe un strat nou.

### 13. Server MCP desktop integrat (40 de instrumente pentru agenți AI și viziune PNG)

OniAnvil include un server local **Model Context Protocol (MCP)** integrat (`Ajutor → Server MCP (Agenți AI)...`) în versiunile desktop, permițând agenților AI de programare și artă (Claude, Cursor, Antigravity și orice client MCP) să inspecteze, deseneze, animeze, filtreze și exporte proiectele de sprite-uri deschise în siguranță.

- **Local și sigur**: Se leagă strict la `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), dezactivat implicit, suportă autentificare opțională cu **token Bearer**, afișează un jurnal de audit live **Activitate recentă a agenților**, include un buton cu 1 clic **Copiere JSON configurare MCP**, rulează o punte în fundal astfel încât agenții să funcționeze chiar și când fereastra nu este în prim-plan și încadrează fiecare instrument de modificare în **Undo/Redo** complet.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Categorie | Număr | Instrumente MCP implementate |
|:---|:---:|:---|
| **Proiect, navigare și istoric** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Viziune și inspecție pixeli** | 3 | `render_frame_png` *(conținut imagine PNG base64)*, `render_spritesheet_png` *(atlas PNG base64)*, `get_frame_pixels` |
| **Primitive de desen și grilă pixeli** | 6 | `set_pixels`, `draw_pixel_grid` *(artă paletă ASCII)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Operații cadre și transformări** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Straturi și amestecare** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(vizibilitate, opacitate, mod amestecare, blocare)*, `move_layer`, `merge_layer_down` |
| **Palete** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtre, FX procedural și cadre intermediare** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Pivot, puncte de atașare și export** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Controale și scurtături de tastatură

> [!NOTE]
> Pe macOS, folosiți **<kbd>Command (⌘)</kbd>** oriunde este indicat **<kbd>Ctrl</kbd>** mai jos.

| Scurtătură | Instrument / Acțiune | Descriere |
|:---|:---|:---|
| <kbd>B</kbd> | **Creion** | Desen de precizie 1 px cu mod opțional Pixel-Perfect |
| <kbd>E</kbd> | **Radieră** | Șterge pixelii până la transparență |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipetă** | Preia culoarea de pe pânză sau schița de referință |
| <kbd>G</kbd> | **Umplere / Gradient** | Comută între Umplere cu vopsea și Gradient cu tramare |
| <kbd>L</kbd> | **Linie** | Trasează linii drepte cu previzualizare live și fixare Shift |
| <kbd>C</kbd> | **Curbă** | Instrument curbă Bézier pătratică în 3 clicuri |
| <kbd>U</kbd> | **Dreptunghi** | Dreptunghi și pătrat geometric (contur/plin) |
| <kbd>O</kbd> | **Elipsă** | Elipsă și cerc geometric (contur/plin) |
| <kbd>D</kbd> | **Pensulă dither** | Pictează modele matriceale de dithering |
| <kbd>S</kbd> | **Instrument de umbrire** | Umbrire incrementală Dodge / Burn pe rampa paletei |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Spray / Întindere / Împrăștiere** | Pulverizator de textură, întindere sigură pentru alfa și împrăștiere ștampile |
| <kbd>M</kbd> | **Selecție dreptunghiulară** | Selecție de zonă dreptunghiulară cu contur animat |
| <kbd>Q</kbd> | **Selecție laț** | Selecție poligonală liberă |
| <kbd>W</kbd> | **Baghetă magică** | Selectează regiuni de culoare contigui |
| <kbd>P</kbd> | **Puncte de pivot** | Poziționează originea sprite-ului și punctele de acțiune |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Mod focalizare / Oglindire vedere** | Ascunde panourile laterale (<kbd>Tab</kbd>) sau oglindește pânza (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Inversare culori** | Inversează culorile de prim-plan și fundal |
| <kbd>[</kbd> / <kbd>]</kbd> | **Dimensiune pensulă** | Micșorează / Mărește pensula (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Copiere** | Copiază pixelii selectați în clipboard |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Tăiere** | Taie pixelii selectați în clipboard |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Lipire** | Lipește pixelii din clipboard în cadrul activ |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Șterge** | Șterge pixelii din selecția activă |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Selectează tot** | Selectează toți pixelii din cadrul activ |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Deselectează** | Șterge masca de selecție activă |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Inversează selecția** | Inversează masca de selecție activă |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Duplică cadrul** | Duplică cadrul activ în cronologie |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Dimensiune pânză** | Deschide dialogul de redimensionare în 9 puncte |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Redare / Pauză** | Comută redarea animației în cronologie |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Înlocuire culoare** | Deschide dialogul de înlocuire culoare cu previzualizare live |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Ajustare culori** | Deschide dialogul HSV de nuanță, saturație și contrast |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Rotire liberă** | Deschide dialogul de rotire la unghi arbitrar (RotSprite) |
| <kbd>Space</kbd> + Tragere / Buton mijloc | **Panoramare pânză** | Panoramare infinită lină pe pânză |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Rotiță / <kbd>+</kbd> / <kbd>-</kbd> | **Zoom** | Zoom precis centrat pe cursorul mouse-ului |
| <kbd>1</kbd> / <kbd>2</kbd> | **Mod vizualizare** | Comută între Mod cadru (<kbd>1</kbd>) și Mod atlas (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Potrivire la fereastră** | Centrează automat cadrul activ în spațiul de lucru |
| <kbd>F1</kbd> | **Ajutor** | Deschide fereastra de scurtături de tastatură |

---

## Primii pași

### Binare precompilate

Descărcați binarele precompilate și autonome de pe **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** sau instalați prin **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Descărcați `OniAnvil-1.5.0-windows-x86_64.zip`, extrageți și faceți dublu clic pe `OniAnvil.exe`.
- **Linux**: Descărcați `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portabil) sau instalați pachetul Debian/Ubuntu `onianvil_1.5.0_amd64.deb`:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Descărcați `OniAnvil-1.5.0-macos-universal.zip`, extrageți și trageți `OniAnvil.app` în dosarul Applications. Binarul universal rulează nativ atât pe Apple Silicon (M1/M2/M3/M4), cât și pe Mac-urile Intel.
- **Web**: Rulați direct în browser fără instalare: **[Lansați aplicația WebAssembly](https://rbm13s.github.io/OniAnvil/app/?lang=ro)**.
  > [!WARNING]
  > Versiunea WebAssembly (de browser) are statut **Experimental**. Din cauza limitărilor sandbox ale browserului, diferențelor WebGL/WebGPU și restricțiilor de clipboard, pot apărea mici erori grafice sau limitări de performanță față de versiunea nativă pentru desktop. Pentru producție, se recomandă cu tărie versiunile native pentru desktop.

---

### Compilare din sursă

#### Cerințe preliminare
- **Lanțul de instrumente Rust**: Instalați Rust (recomandat 1.88+) de pe [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Dependențe de compilare pe Linux** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Compilare și rulare versiune nativă desktop
```bash
# Clonați depozitul
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Rulați suita de teste
cargo test

# Compilați și rulați versiunea optimizată
cargo run --release
```

#### 2. Compilare versiune WebAssembly (prin Trunk)
```bash
# Instalați ținta wasm32 și Trunk
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Porniți serverul local de dezvoltare
trunk serve

# Construiți fișierele optimizate în docs/app/
./build_wasm.sh        # Linux/macOS
./build_wasm.ps1       # Windows PowerShell
```

---

## Format de fișier și arhitectură companion

OniAnvil evită formatele binare proprietare. Fiecare proiect constă din două fișiere curate, ușor de gestionat cu controlul versiunilor:

```
my_character/
├── my_character.png            # Atlas foaie de sprite-uri PNG standard (deschis în orice motor)
└── my_character.onianvil.json  # Fișier companion cu metadate
```

`.onianvil.json` stochează:
- Configurația grilei pânzei: dimensiuni cadru, număr de coloane, număr de cadre.
- Ierarhiile de straturi: nume piste, opacitate, vizibilitate, blocare, grupuri, moduri de amestecare și măști de decupare.
- Etichetele de animație: nume, indici de început/sfârșit, direcție de redare (Înainte, Înapoi, Ping-Pong), durate cadre.
- Definițiile paletei: culori active, variații de skin cu nume, index skin activ.
- Starea schiței de referință: cale imagine, scară, decalaj, rotire, opacitate, mod strat.
- Punctele de pivot: puncte de acțiune personalizate, ancore de armă și centre de coliziune.

---

## Contribuții și mulțumiri

Contribuțiile, rapoartele de erori și propunerile de funcționalități sunt binevenite!
1. Faceți Fork depozitului pe GitHub.
2. Creați o ramură pentru funcționalitate: `git checkout -b feature/my-new-feature`.
3. Confirmați modificările: `git commit -am 'Add new pixel tool'`.
4. Împingeți ramura: `git push origin feature/my-new-feature`.
5. Deschideți un Pull Request.

### Mulțumiri
- Sprite-ul demo de pornire **"Cat 2D Pixel Art"** a fost creat de **xzany** ([pagina proiectului itch.io](https://xzany.itch.io/cat-2d-pixel-art)).
- Construit cu minunata bibliotecă GUI **[egui](https://github.com/emilk/egui)** și ecosistemul grafic **[wgpu](https://wgpu.rs/)**.
- Iconografia UI este oferită de **[Font Awesome Free](https://fontawesome.com)** (@fontawesome: Pictograme CC BY 4.0, Fonturi SIL OFL 1.1, Cod Licență MIT).
- Paletele retro incluse cuprind **DB8**, **DB16** și **DB32** create de **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)), precum și paleta clasică **Windows 95 (256)**.

---

## Licență și declinare a responsabilității

Acest proiect este licențiat sub **[Licența MIT](../LICENSE)**. Sunteți liber să utilizați, modificați, distribuiți și integrați OniAnvil în fluxuri de lucru comerciale și personale de dezvoltare a jocurilor.

### Declinarea garanției și limitarea răspunderii
> [!IMPORTANT]
> **OniAnvil** este distribuit **gratuit** pe baza **"CA ATARE"** ("AS IS") și **"AȘA CUM ESTE DISPONIBIL"** ("AS AVAILABLE"), fără garanții sau condiții de niciun fel, exprese sau implicite.
>
> În nicio circumstanță autorul (autorii), deținătorii drepturilor de autor sau contribuitorii nu vor fi răspunzători pentru niciun fel de daune directe, indirecte, incidentale, speciale, exemplare sau consecutive (inclusiv, dar fără a se limita la, pierderea datelor, coruperea fișierelor, defecțiuni hardware, pierderi de profit sau întreruperea activității) care decurg în orice mod din utilizarea sau imposibilitatea de a utiliza acest software, chiar dacă au fost informați cu privire la posibilitatea unor astfel de daune. Vă asumați întreaga responsabilitate și risc pentru utilizarea acestui program.
