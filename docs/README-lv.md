<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Pikseļu mākslas un sīpola mizas animācijas studija spēlēm gataviem atlasiem**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klasisk%C4%81-ergonomika-35-mot%C4%ABvi-37-valodas-un-av%C4%81rijas-atkop%C5%A1ana)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#darba-s%C4%81k%C5%A1ana)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=lv)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Izmēģināt OniAnvil pārlūkprogrammā (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=lv)** *(⚠️ Eksperimentāla versija: var saturēt WebGL/WASM ierobežojumus un kļūdas)* • **[🌐 Oficiālā dokumentācijas vietne](https://rbm13s.github.io/OniAnvil/lv.html)**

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
**Latviešu** •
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

## Satura rādītājs

- [Ievads](#ievads)
- [Galvenie pīlāri īsumā](#galvenie-p%C4%ABl%C4%81ri-%C4%ABsum%C4%81)
- [Ekrānuzņēmumi un vizuālā tūre](#ekr%C4%81nuz%C5%86%C4%93mumi-un-vizu%C4%81l%C4%81-t%C5%ABre)
- [Visaptverošs rīku ceļvedis (18 rīki)](#visaptvero%C5%A1s-r%C4%ABku-ce%C4%BCvedis-18-r%C4%ABki)
- [Funkcionālā dokumentācija](#funkcion%C4%81l%C4%81-dokument%C4%81cija)
  - [1. Atlas-pirmā arhitektūra un brīva glabāšana](#1-atlas-pirm%C4%81-arhitekt%C5%ABra-un-br%C4%ABva-glab%C4%81%C5%A1ana)
  - [2. Slāņu grupas, 16 jaukšanas režīmi, izgriešanas maskas un laika josla](#2-sl%C4%81%C5%86u-grupas-16-jauk%C5%A1anas-re%C5%BE%C4%ABmi-izgrie%C5%A1anas-maskas-un-laika-josla)
  - [3. Reāllaika tiešskats un pilnekrāna režīms](#3-re%C4%81llaika-tie%C5%A1skats-un-pilnekr%C4%81na-re%C5%BE%C4%ABms)
  - [4. Sīpola miza (Onion Skinning) un starpkadru ģenerēšana](#4-s%C4%ABpola-miza-onion-skinning-un-starpkadru-%C4%A3ener%C4%93%C5%A1ana)
  - [5. Atsauces skice un skices rasterizēšana par spraitu](#5-atsauces-skice-un-skices-rasteriz%C4%93%C5%A1ana-par-spraitu)
  - [6. Procedurālie VFX un animāciju ģeneratori](#6-procedur%C4%81lie-vfx-un-anim%C4%81ciju-%C4%A3eneratori)
  - [7. Precīza atlase, RotSprite un Scale2x](#7-prec%C4%ABza-atlase-rotsprite-un-scale2x)
  - [8. Pikseļu filtri, reāllaika efekti un Irbuļa izvēlne](#8-pikse%C4%BCu-filtri-re%C4%81llaika-efekti-un-irbu%C4%BCa-izv%C4%93lne)
  - [9. Palešu pārvaldība, tēlu apvalki un krāsu pārejas](#9-pale%C5%A1u-p%C4%81rvald%C4%ABba-t%C4%93lu-apvalki-un-kr%C4%81su-p%C4%81rejas)
  - [10. Viedā atlass pakošana, .aseprite savietojamība un eksports dzinējiem](#10-vied%C4%81-atlass-pako%C5%A1ana-aseprite-savietojam%C4%ABba-un-eksports-dzin%C4%93jiem)
  - [11. Klasiskā ergonomika, 35 motīvi, 37 valodas un avārijas atkopšana](#11-klasisk%C4%81-ergonomika-35-mot%C4%ABvi-37-valodas-un-av%C4%81rijas-atkop%C5%A1ana)
  - [12. Flīžu kartes un flīžu kopas studija (Tilemap & Tileset Studio)](#12-fl%C4%AB%C5%BEu-kartes-un-fl%C4%AB%C5%BEu-kopas-studija-tilemap--tileset-studio)
  - [13. Iebūvēts darbvirsmas MCP serveris (40 MI aģentu rīki un PNG redze)](#13-ieb%C5%ABv%C4%93ts-darbvirsmas-mcp-serveris-40-mi-a%C4%A3entu-r%C4%ABki-un-png-redze)
- [Vadība un tastatūras saīsnes](#vad%C4%ABba-un-tastat%C5%ABras-sa%C4%ABsnes)
- [Darba sākšana](#darba-s%C4%81k%C5%A1ana)
  - [Gatavās binārās pakotnes](#gatav%C4%81s-bin%C4%81r%C4%81s-pakotnes)
  - [Kompilēšana no pirmkoda](#kompil%C4%93%C5%A1ana-no-pirmkoda)
- [Failu formāts un pavadošā arhitektūra](#failu-form%C4%81ts-un-pavado%C5%A1%C4%81-arhitekt%C5%ABra)
- [Līdzdalība un pateicības](#l%C4%ABdzdal%C4%ABba-un-pateic%C4%ABbas)
- [Licence un atruna](#licence-un-atruna)

---

## Ievads

**OniAnvil** (*no **Oni**on-Skinning + **Anvil** Sprite Forge*) ir ātra, atvērtā koda pikseļu mākslas un spraitu animācijas studija, kas rakstīta Rust valodā. Tā darbojas natīvi ar aparatūras paātrinājumu (`wgpu`) uz Windows, Linux un macOS Universal, kā arī bez instalēšanas mūsdienu pārlūkprogrammās caur WebAssembly (`glow`).

Lielākā daļa spraitu redaktoru apstrādā animācijas kā atsevišķus slāņus, kas pirms nodošanas spēļu dzinējam ir jāapvieno, jāsagriež un jāpārpako. **OniAnvil strādā ar atlasu kā primāro avotu:** spraitu loksnes tekstūra (`atlas_rgba`) ir vienīgais patiesības avots. Kadri, slāņu grupas, jaukšanas režīmi, animācijas birkas, 9-Slice piemales un spēles punkti vienmēr paliek sinhronizēti ar atlasu.

## Galvenie pīlāri īsumā

- **Klasiska, netraucējoša saskarne**: Pazīstams darba virsmas izkārtojums (18 ikonu rīki kreisajā pusē, audekls centrā, tiešskats un palete labajā pusē, vairākceliņu laika josla apakšā), <kbd>Tab</kbd> fokusa režīms, meklējama **Komandu palete** un pilna karsto taustiņu pielāgošana ar konfliktu noteikšanu.
- **Ātrs, viegls un pieejams visur**: Tūlītēja natīvā Rust palaišana, inkrementāla pikseļprecīza zīmēšana, **Windows / Linux (`.tar.gz` & `.deb`) / macOS Universal / Pārlūks (WASM)**, **37 dzimtās valodas** un **35 WCAG AA pārbaudīti motīvi**.
- **Sīpola miza (Onion Skinning) un starpkadri**: Vairākkadru ēnojums (iepriekšējā/nākamā kadra tonēšana, necaurredzamības krišana, cikla pārnešana) kopā ar **4 kadru interpolācijas režīmiem** (*Pikseļu plūsma*, *Saskaņota kustība*, *Pustoņu morfings*, *Pakāpeniska pāreja*).
- **Atsauces skice un elastīgs rasterizētājs**: Pārzīmējiet PNG/JPEG/WebP atsauces (`1:1 pikseļi`, mērogs, pagriešana, necaurredzamība) vai pārveidojiet konceptmākslu/MI attēlus asajos pikseļu spraitos, izmantojot **7 iztveršanas režīmus**, **10 pustoņu algoritmus** un Chroma Key fona noņemšanu.
- **Procedurālie VFX, 2.5D apgaismojuma un fizikas ģeneratori**: Nevainojami ciklisks **Uguns / VFX ģenerators** (ar darbības punktu izsekošanu), **Auduma fizika FX**, **2.5D apgaismojuma un tekstūru dzinējs** (zīmējamas dziļuma/mirdzuma/slīpuma kartes un līdz 4 paletei piesaistītām krāsainām gaismām), **Ar spraitu sadurošās fizikas daļiņas**, **Stilizēts pikseļu teksts**, **Cirtiena loks**, *Trieciena uzplaiksnījums*, *Pēctēls*, *Automātiskā dīkstāve*, *Krāsu cikls*, *Zemes ēna* un tiešskata **Nobīde ar apliekšanu**.
- **Flīžu kartes un flīžu kopas studija (Tilemap & Tileset Studio)**: Pārveidojiet pikseļu slāņus par flīžu kartēm un atpakaļ, pārslēdzieties starp `Flīzes` / `Pikseļi` režīmiem (flīzes pikseļu rediģēšana reāllaikā atjaunina visus eksemplārus), apmetiet un pagrieziet flīžu otas (`H`/`V`/`90°`), apvienojiet dublikātus (`Apvienot dublikātus` ar simetrijas atpazīšanu, `Noņemt neizmantotās`) un eksportējiet flīžu kopas loksnes vai JSON.
- **Pro līmeņa slāņu steks, `.aseprite` savietojamība un WebM eksports**: Ligzdotas **slāņu grupas**, **16 jaukšanas režīmi**, **izgriešanas maskas**, kadra **šūnas necaurredzamība**, binārais `.aseprite` / `.ase` **imports un eksports**, tīrā Rust rakstīts **WebM video eksports**, viedā atlasa dublikātu dzēšana, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` un pakešu eksports `.zip`.
- **Iebūvēts darbvirsmas MCP serveris (40 MI rīki)**: Lokāls `127.0.0.1:7842/mcp` Model Context Protocol serveris ar **40 rīkiem**, **PNG redzi**, fona tiltu, izvēles Bearer pilnvaras autentifikāciju un pilnu Undo/Redo, lai MI aģenti (Claude, Cursor, Antigravity) varētu droši pārbaudīt, zīmēt, animēt un eksportēt spraitus.
- **Iebūvēta drošība**: Nebloķējoša **45 sekunžu fona automātiskā saglabāšana** ar avārijas atkopšanu, atomiski `.png` + `.onianvil.json` saglabājumi, vairāku ciļņu dokumenti un **Vizuālā vēsture** atsaukšanai/atkārtošanai.

---

## Ekrānuzņēmumi un vizuālā tūre

> 🎬 **Skatieties video demonstrācijas tiešsaistē:** Interaktīvie HTML5 atskaņotāji visām 8 darba plūsmas, rīku un ģeneratoru demonstrācijām ir pieejami vietnē **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (vai tieši mapē [`docs/video/`](video)):
> [Darba plūsma un sīpola miza](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Iecepināt skici spraitā](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Starpkadru ģenerēšana](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Uguns VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Cirtiena loks](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Procedurālās animācijas](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 mozaīka un simetrija](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bezjē līkne](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Galvenais audekls un studijas darba vieta
*Augstas veiktspējas pikseļu darba vide ar aparatūras paātrinātu skatu, vairākceliņu laika joslu, reāllaika tiešskatu, paletes paraugiem un precīzām rīkjoslām.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil galvenā darba vieta (tumšā)" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil galvenā darba vieta (gaišā)" width="950" />
</p>

<br/><br/>

### 2. Vairākceliņu animācijas laika josla
*Nelineāra vairākceliņu laika josla ar sakrautām slāņu joslām (`V1, V2...`), saistītām kadru šūnām (`🔗`), ilguma reizinātājiem un krāsu kodētām animācijas birkām.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil vairākceliņu laika josla" width="950" />
</p>

<br/><br/>

### 3. Precīzie rīki un darbību rīkjosla
*Pilns 18 rīku zīmēšanas komplekts ar 1 un 2 kolonnu ikonu dokošanas režīmiem (`34×28` ikonu pogas ar rīka padomiem) un tīru konteksta joslu otiņas izmēram, pikseļprecizitātei, alfas bloķēšanai, simetrijai (horizontālā, vertikālā, četrkāršā, diagonālā, 8×) un skata režīmiem.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil darbību rīkjosla" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil 2 kolonnu rīku panelis" />
</p>

<br/><br/>

### 4. Reāllaika animācijas priekšskatījums un pilnekrāna režīms
*Atsevišķs tiešskata atskaņošanas panelis ar birku filtrēšanu, pretējās/turp-atpakaļ gaitas režīmiem, maināmu FPS, mēroga/ritināšanas vadību un apgrieztu pilnekrāna spraita priekšskatījumu (`Ietilpināt` / mērogs).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil tiešskats" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil tiešskata mērogošana" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Pilnekrāna spraita priekšskatījums" />
</p>

<br/><br/>

### 5. Palešu pārvaldība, apmaiņa un krāsu pārejas
*Visaptverošs krāsu dzinējs ar priekšplāna/fona krāsu laukumiem, automātisku divpunktu krāsu pāreju ģenerēšanu un nosauktām palešu ādu maiņām.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil palete un krāsu maiņa" />
</p>

<br/><br/>

### 6. Atsauces skices pārzīmēšana un uzlabotais "Iecepināt skici spraitā"
*Ielādējiet konceptskices vai fotogrāfijas kā apakšslāni/virsslāni ar transformācijas vadību, viedo paletei piesaistīto krāsu paraugu un vairākkadru sīpola mizu.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil skice un sīpola miza" />
</p>

<br/>

#### Iecepināt skici spraitā (konceptmākslas un MI attēlu rasterizētājs)
*Pārveidojiet atsauces skices un MI mākslu asajos pikseļu spraitos ar 7 precīziem iztveršanas algoritmiem (Dominējošais, Mediāna, Kontrasta prioritāte, Maksimālā hroma, Gausa, Apgabala vidējais, Centra punkts), 10 pustoņu režīmiem (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Zilais troksnis, Skenēšanas līnijas) ar kontūru aizsardzību un Chroma Key fona noņemšanu (atbalsta gan pikseļota spraita, gan sākotnējās skices iztveršanu).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Iecepināt skici spraitā logs" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Iecepināt skici tiešskats" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Iztveršanas režīmi" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 pustoņu režīmi" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Fona noņemšana un krāsu regulēšana" />
</p>

<br/><br/>

### 7. Enkura un sadursmju darbības punkti
*Nosakiet spraita rotācijas centru un pielāgotus spēles punktus (ieroču enkuri, šāviņu izmetēji, galva, soļi) ar interaktīviem audekla marķieriem.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil enkura un darbības punkti" />
</p>

<br/><br/>

### 8. Loksnes sadalītājs, 9-Slice mērogotājs un interaktīvais 9-Slice priekšskatījums
*Automātiska spraitu robežu noteikšana, 9-Slice saskarnes piemaļu konfigurācija un interaktīvais 9-Slice izmēra maiņas priekšskatījums ar viena klikšķa JSON kopēšanu.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil loksnes sadalītājs" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Slice iestatītājs" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktīvais 9-Slice priekšskatījums" />
</p>

<br/><br/>

### 9. Reāllaika attēla efekti un pikseļu filtri (ar tiešskatu)
*Visos efektu logos ir reāllaika audekla priekšskatījums, interaktīvas pipetes, Līkņu/Posterizācijas/Atkrāsošanas/Traipu tīrīšanas pikseļu filtri un nesagraujoša atcelšana.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Pikseļu filtri" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Kontūru ģenerators" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Aizstāt krāsu" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Tonis, piesātinājums un kontrasts" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matricas filtrs" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Piesaistīt paletei" />
</p>

<br/><br/>

### 10. Procedurālie VFX un animāciju ģeneratori
*Ģenerējiet vienlaidus ciklisku uguni/dūmus/plazmu ar darbības punktu izsekošanu, Trieciena uzplaiksnījumu / Pēctēlu / Automātisko dīkstāvi / Krāsu ciklu / Zemes ēnu, Cirtiena lokus un tiešskata Nobīdi ar apliekšanu.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Uguns / VFX ģenerators" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Procedurālo animāciju ģeneratori" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Cirtiena loka ģenerators" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Nobīde ar apliekšanu" />
</p>

<br/><br/>

### 11. Audekla režģis un fona režīmi
*Brīvi pārslēdzieties starp pikseļu režģi, flīžu režģi, tumšo šaha galdiņu, gaišo šaha galdiņu un pielāgotu vienkrāsainu fonu.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Režģis un tumšs šaha galdiņš" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Gaišs šaha galdiņš" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Pielāgots vienkrāsains fons" />
</p>

<br/><br/>

### 12. Jauna projekta izveides vednis
*Iestatiet projekta audekla izmērus, kadrus un kolonnu režģi, kā arī izvēlieties no vairāk nekā 20 autentiskām retro paletēm.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Jauna projekta vednis" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Jauna projekta paletes" />
</p>

<br/><br/>

### 13. 35 autentiski retro un moderni motīvi
*Ietver DaisyUI stila krāsu punktus, kompaktu ritināmu izvēlni, tumšo/gaišo studiju, CRT dzintara/zaļo/ciāna fosforu, retro konsoles (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) un dizaineru motīvus.*
<p align="center">
  <img src="screenshots/themes.png" alt="Motīvu izvēlne" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT dzintara motīvs" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX motīvs" />
</p>

<br/><br/>

### 14. Izvēļņu sistēma, Komandu palete un konfigurējamie karstie taustiņi
*Kompaktas ar ikonām izlīdzinātas augšējās izvēlnes (`Fails`, `Rediģēt`, `Atlase`, `Filtri`, `Irbulis`, `Ģenerēt`, `Skats`, `Valoda`, `Palīdzība`), meklējama Komandu palete, pilna karsto taustiņu pielāgošana ar konfliktu aizsardzību un grupēta viena ekrāna saīšņu lapa.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Fails izvēlne" />
  <img src="screenshots/edit_menu.png" alt="Rediģēt izvēlne" />
  <img src="screenshots/select_menu.png" alt="Atlase izvēlne" />
  <img src="screenshots/filters_menu.png" alt="Filtri izvēlne" />
  <img src="screenshots/pen_menu.png" alt="Irbulis izvēlne (Eksperimentāls)" />
  <img src="screenshots/generate_menu.png" alt="Ģenerēt izvēlne" />
  <img src="screenshots/view_menu.png" alt="Skats izvēlne" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Komandu palete" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Konfigurēt karstās taustiņu kombinācijas" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Tastatūras saīšņu palīdzības logs" />
</p>

<br/><br/>

### 15. 9 punktu audekla izmēru maiņa (enkura piesaiste)
*Interaktīvs 9 punktu virziena enkuru režģis (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) audekla paplašināšanai vai apgriešanai, saglabājot pikseļu saturu piesaistītu jebkuram stūrim vai centram.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9 punktu audekla izmēru maiņa" />
</p>

<br/><br/>

### 16. Animācijas starpkadru ģenerēšana un kustību sintēze
*Sintezējiet starpkadrus starp divām atslēgas pozām ar 4 specializētiem kustību algoritmiem (Pikseļu plūsma, Saskaņota kustība, Pustoņu morfings, Pakāpeniska pāreja) un tiešskata atskaņošanu.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Starpkadru ģeneratora logs" />
</p>

</div>

---

## Visaptverošs rīku ceļvedis (18 rīki)

OniAnvil ietver 18 precīzus zīmēšanas, otiņu, formu, atlases un metadatu rīkus. Ikonas tiek renderētas ar atvērtā koda **Font Awesome Free** ikonu komplektu *(Ikonas: CC BY 4.0, Fonti: SIL OFL 1.1)*.

| Rīks | Ikona | Saīsne | Otiņas izmērs | Pikseļprecīzs | Apraksts |
|:---|:---:|:---:|:---:|:---:|:---|
| **Zīmulis** | ✏️ | <kbd>B</kbd> | 1..32 px | Jā | Galvenais zīmēšanas rīks ar inkrementālu **Pikseļprecīzu** stūru tīrīšanu, pielāgotiem atlases zīmogiem (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) un zīmoga pagriešanu. |
| **Dzēšgumija** | 🧹 | <kbd>E</kbd> | 1..32 px | Jā | Dzēš pikseļus līdz caurspīdīgumam (`[0, 0, 0, 0]`), atbalsta Pikseļprecīzo režīmu pie 1 px un labā klikšķa krāsas aizstāšanu. |
| **Pipete** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Nē | Kreisais klikšķis paņem priekšplāna krāsu; labais klikšķis paņem fona krāsu no audekla, slāņiem vai skices. |
| **Aizpildījums** | 🪣 | <kbd>G</kbd> | — | Nē | Rindas BFS aizpildījums ar pielāgojamu krāsu toleranci (`0..=255`) un atlases robežām. |
| **Gradients** | 🌈 | <kbd>G</kbd> *(pārslēgt)* | — | Nē | Lineārs, radiāls un leņķa gradients starp priekšplāna un fona krāsām ar sagatavēm un Bayer pustoņiem. |
| **Līnija** | 📏 | <kbd>L</kbd> | 1..16 px | Nē | Bresenhama līnijas rīks ar tiešskata priekšskatījumu un <kbd>Shift</kbd> 45°/90° leņķu fiksēšanu. |
| **Līkne** | 〰️ | <kbd>C</kbd> | 1..16 px | Jā | 3 klikšķu kvadrātiskā Bezjē līkne (Pikseļprecizitāte atbalstīta pie 1 px). |
| **Taisnstūris** | ⬜ | <kbd>U</kbd> | 1..16 px | Nē | Kontūras vai aizpildīti taisnstūri. Turiet <kbd>Shift</kbd> 1:1 kvadrātam. |
| **Elipse** | ⭕ | <kbd>O</kbd> | 1..16 px | Nē | Viduspunkta elipses un apļi. Turiet <kbd>Shift</kbd> precīzam aplim. |
| **Pustoņu otiņa** | 🏁 | <kbd>D</kbd> | 1..32 px | Nē | Krāso mainīgus šaha galdiņa rastra rakstus starp priekšplāna un fona krāsām. |
| **Ēnošanas rīks** | 🌓 | <kbd>S</kbd> | 1..32 px | Nē | Inkrementāla izgaismošana (Dodge) un tumšināšana (Burn) aktīvās paletes krāsu pārejās. |
| **Izsmidzinātājs** | 💨 | <kbd>Y</kbd> | 1..32 px | Nē | Nejaušināts pikseļu izsmidzinātājs ar regulējamu blīvumu/rādiusu un mozaīkas apliekšanu. |
| **Izsmērēšana** | 👆 | <kbd>K</kbd> | 1..32 px | Nē | Iepriekš reizinātai alfai droša pikseļu izsmērēšana bez tumšiem malu oreoliem. |
| **Izkliede** | ✨ | <kbd>J</kbd> | 1..32 px | Nē | Izkaisa otas triepienus vai pielāgotus zīmogus ar nejaušu nobīdi un pagriešanu. |
| **Taisnstūra atlase** | ⬚ | <kbd>M</kbd> | — | Nē | Taisnstūra atlase ar maršējošām skudrām, Pievienot/Atņemt/Šķērsot režīmiem un pārvietošanu. |
| **Lazo atlase** | ➰ | <kbd>Q</kbd> | — | Nē | Brīvroku daudzstūra lazo ar kadram ierobežotu non-zero winding aizpildījumu arī krustojošās cilpās. |
| **Burvju nūjiņa** | 🪄 | <kbd>W</kbd> | — | Nē | Blakus esošo vai visu vienas krāsas pikseļu atlase ar regulējamu RGB toleranci. |
| **Enkura un darbības punkti** | 🎯 | <kbd>P</kbd> | — | Nē | Interaktīva spraita centra (`0..=fw`, `0..=fh`) un nosaukto spēles punktu (`ierocis`, `galva`, `izstarotājs` u.c.) izvietošana. |

---

## Funkcionālā dokumentācija

### 1. Atlas-pirmā arhitektūra un brīva glabāšana

OniAnvil galvenais tekstūras atlss (`atlas_rgba`) atspoguļo īsto spraitu loksnes tekstūru tieši tā, kā to ielādē spēļu dzinējs:
- **Kadra režīms (`1`)**: Fokusējas uz vienu aktīvu animācijas kadru, nekavējoties atjauninot tā šūnu atlasā.
- **Atlasa režīms (`2`)**: Parāda visu spraitu loksnes režģi makro izlīdzināšanai un pakešu labojumiem.
- **Dubultā pavadošā glabāšana**: Projekti tiek saglabāti kā standarta bezzudumu `.png` spraitu loksne un viegls `.onianvil.json` blakusfails, kurā glabājas slāņu grupas, jaukšanas režīmi, birkas, ilguma reizinātāji, enkura punkti, 9-Slice piemales un palešu apvalki.
- **9 punktu audekla izmēru maiņa, režģa pārkārtošana un automātiskā apgriešana**: Paplašiniet vai apgrieziet audeklu, piesaistot jebkuram no 9 kvadrantiem (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), pārkārtojiet režģi vai automātiski nogrieziet tukšās malas no izvēlnes `Rediģēt`.

### 2. Slāņu grupas, 16 jaukšanas režīmi, izgriešanas maskas un laika josla

Apakšējā laika josla apvieno NLE stila kadru celiņus ar profesionālu kompozīcijas vadību:
- **Slāņu grupas un hierarhija**: Sakārtojiet slāņus sakļaujamās mapēs ar atkāpes pogām.
- **16 jaukšanas režīmi, izgriešanas maskas un šūnas necaurredzamība**: Komponējiet ar Normāls, Reizināšana, Ekrāns, Pārklājums, Tumšināšana, Izgaismošana, Krāsu izgaismošana, Krāsu tumšināšana, Cieta gaisma, Mīksta gaisma, Atšķirība, Izslēgšana, Tonis, Piesātinājums, Krāsa un Spilgtums; izgrieziet slāņus pēc apakšējā slāņa; un regulējiet kadra šūnas necaurredzamību bez celiņu dublēšanas.
- **Celiņu un kadru vadība**: Redzamība, rediģēšanas bloķēšana, sapludināšana uz leju, ilguma reizinātāji (`2×`, `3×`), saistītās šūnas (`🔗`), krāsu kodētas birkas (`idle`, `walk`, `attack`) un Uz priekšu / Atpakaļ / Turp-atpakaļ atskaņošana (`1..=120` FPS).

### 3. Reāllaika tiešskats un pilnekrāna režīms

- **Tiešskata dokstacija**: Atskaņo animācijas neatkarīgi no audekla mēroga/panoramēšanas ar birku filtrēšanu, ātruma maiņu, mērogošanu/ritināšanu un sinhronizētu fonu (tumšs/gaišs šaha galdiņš, pielāgota krāsa vai purpura `#FF00FF`).
- **Pilnekrāna spraita priekšskatījums**: Netraucēts logs silueta un animācijas laika pārbaudei pilnekrānā (`Ietilpināt` / mērogs).

### 4. Sīpola miza (Onion Skinning) un starpkadru ģenerēšana

- **Uzlabota sīpola miza**: Neatkarīga iepriekšējā/nākamā kadra tonēšana, pielāgojamas necaurredzamības līknes, cikla pārnešana starp pirmo un pēdējo kadru un <kbd>Space</kbd> ātrā ieskatīšanās.
- **Starpkadru ģenerēšana (Eksperimentāls)**: Sintezējiet starpkadrus starp divām atslēgas pozām ar **4 kustību algoritmiem**:
  - **Pikseļu plūsma** (vektoru pārvietojuma trajektorijas),
  - **Saskaņota kustība** (cietu klasteru izsekošana, saglabājot blīvus siluetus),
  - **Pustoņu morfings** (sakārtota Bayer pāreja),
  - **Pakāpeniska pāreja** (gluda alfas sajaukšana),
  ar divvirzienu / uz priekšu / atpakaļ plūsmu, aktīvā vai visu slāņu tvērumu un interaktīvu priekšskatījumu.

### 5. Atsauces skice un skices rasterizēšana par spraitu

- **Atsauces slānis**: Ielādējiet PNG, JPEG vai WebP atsauces kā apakšslāni vai virsslāni ar mērogu, nobīdi, pagriešanu, necaurredzamību, `1:1 pikseļi` slēdzi un paletei piesaistītu pipeti.
- **Iecepināt skici spraitā**: Pārveidojiet konceptmākslu vai MI attēlus asajos pikseļu spraitos ar **7 iztveršanas režīmiem** (*Dominējošais*, *Mediāna*, *Kontrasta prioritāte*, *Maksimālā hroma*, *Gausa*, *Apgabala vidējais*, *Centra punkts*), **10 pustoņu algoritmiem** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Zilais troksnis*, *Skenēšanas līnijas*) ar kontūru aizsardzību, Chroma Key fona noņemšanu un kontrasta/piesātinājuma regulēšanu.

### 6. Procedurālie VFX un animāciju ģeneratori

- **Uguns / VFX ģenerators**: Vienlaidus cikliska uguns, dūmi un plazma ar sagatavēm, pustoņiem, vēja/turbulences slīdņiem, `Darbības punkta` izsekošanu un viena klikšķa ierakstīšanu jaunā slānī.
- **Auduma fizika FX**: Animējiet apmetņus, karogus, vimpeļus, matus un svārkus ar 5 sagatavēm, interaktīvu stiprinājuma punktu izvietošanu tieši priekšskatījumā, vēja/viļņu/brāzmu fiziku, dinamisku kroku ēnojumu, piesaisti paletei un vienlaidus `4/6/8/12/16` kadru cikla ierakstīšanu.
- **2.5D apgaismojuma un tekstūru dzinējs**: Automātiski noapaļotas un zīmējamas dziļuma/reljefa/slīpuma kartes (`Pacelts`, `Plakans`, `Dziļš`, `Mirdzums`, `Slīpums`), līdz **4 velkamām krāsainām gaismām**, kas kvantizētas tieši aktīvajā paletē, 5 procedurālām mikroreljefa tekstūrām (`Akmens`, `Metāls`, `Koks`, `Ķieģelis`, `Zvīņas`) un vienlaidus `Statisks / Orbīta / Vēziens / Pulss` animēto gaismas ciklu ierakstīšanu.
- **Ar spraitu sadurošo fizikas daļiņu ģenerators**: 6 sagataves (`Dzirksteles`, `Lietus`, `Sniegs`, `Putekļi`, `Gļotas`, `Ogles`), 4 izstarotāji (`Punkts`, `Līnija`, `Aplis`, `Spraita mala`), apakšsoļu pikseļu sadursmes un atlekšana pēc virsmas normāles no necaurspīdīgiem spraitu siluetiem un grīdas, 3 krāsu dzīves cikla gradienti, piesaiste paletei un vienlaidus cikla ierakstīšana.
- **Stilizēts pikseļu teksts**: 3 iebūvēti tīrā Rust veidoti pikseļprecīzi rastra fonti (`Classic 5×7` ar pilnu latīņu un kirilicas atbalstu, `Compact 3×5`, `Bold 7×7`), 5 stila sagataves (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), gradienti ar Bayer 2×2 pustoņiem, kontūras, krītošās ēnas un izvēles viļņu animācija.
- **Procedurālo animāciju ģeneratori**: Izveidojiet *Trieciena uzplaiksnījumu*, *Pēctēlu*, *Automātisko dīkstāvi*, *Krāsu ciklu* un *Zemes ēnu* tieši atlasā.
- **Cirtiena loka ģenerators**: Sintezējiet tuvcīņas ieroču cirtiena lokus ar pielāgojamu vēzienu, biezumu un izbalēšanu.
- **Nobīde ar apliekšanu**: Pārvietojiet audekla pikseļus horizontāli/vertikāli ar apliekšanu un tiešskata priekšskatījumu vienlaidus flīžu veidošanai.

### 7. Precīza atlase, RotSprite un Scale2x

- **Atlases komplekts**: Taisnstūra atlase, scanline non-zero winding daudzstūra lazo, Burvju nūjiņa, Paplašināt / Sašaurināt / Apmale (aplis, kvadrāts, rombs), Invertēt, Dzēst un starpkadru starpliktuve Kopēt/Izgriezt/Ielīmēt.
- **Pikseļdrošas transformācijas**: Brīva leņķa pagriešana ar **RotSprite** vai Tuvākā kaimiņa algoritmu (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) un **Scale2x** palielināšana bez izplūšanas.
- **Audekla ergonomika**: Bloķēt alfu, pagaidu horizontāla skata apmešana (<kbd>Alt</kbd>+<kbd>F</kbd>), lineāli un vadlīnijas (<kbd>Ctrl</kbd>+<kbd>R</kbd>) un **8 virzienu / diagonālā simetrija** kopā ar `3×3`, horizontālu un vertikālu mozaīkas zīmēšanu.

### 8. Pikseļu filtri, reāllaika efekti un Irbuļa izvēlne

- **Pikseļu filtri**: Līknes (RGB + R/G/B kanāli), Posterizācija, Atkrāsošana (Rec.709 spilgtums) un Traipu tīrīšana ar reāllaika priekšskatījumu.
- **Reāllaika efekti**: Aizstāt krāsu (<kbd>Shift</kbd>+<kbd>R</kbd>) ar audekla/paletes pipetēm, HSV krāsu pielāgošana (<kbd>Ctrl</kbd>+<kbd>U</kbd>), automātiskais kontūru ģenerators (ārējs/iekšējs, apļa/kvadrāta/romba savienojumi), 3×3 konvolūcijas matricas (Izpludināt, Asināt, Malu noteikšana, Reljefs) un viena klikšķa atsevišķo pikseļu tīrīšana.
- **Irbulis izvēlne (Eksperimentāls)**: Atdalīta augšējā izvēlne grafikas planšetes spiediena dinamikai (Izmērs / Necaurredzamība), otas stabilizatoram un otas sagatavēm.

### 9. Palešu pārvaldība, tēlu apvalki un krāsu pārejas

- **25+ iebūvētās paletes**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 un citas.
- **Imports un eksports**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) un `.png` paraugi.
- **Tēlu apvalki (palešu maiņa) un pārejas**: Definējiet nosauktus apvalkus (Noklusējums, Zelts, Ēna u.c.) ar tūlītēju visa atlasa pārkrāsošanu, Piesaistīt paletei ar pustoņiem un automātisku 2 punktu krāsu pāreju ģenerēšanu.

### 10. Viedā atlass pakošana, .aseprite savietojamība un eksports dzinējiem

- **Viedais atlasa pakotājs**: Apgriež tukšās malas, divnieka pakāpes (POT) izmēri, malu ekstruzija (novērš tekstūru noplūdi), **izlaiž tukšos kadrus** un **saglabā identiskos kadrus vienu reizi**, precīzi pārkārtojot birkas un griezumus.
- **Binārais `.aseprite` / `.ase` imports un eksports**: Saglabā slāņus, grupas, saistītās šūnas, jaukšanas režīmus, kadru ilgumus, birkas un griezumus (8-bitu indeksēts un RGBA).
- **Dzinēju un resursu eksports**: Tīrā Rust rakstīts **WebM video eksports** (`.webm` VP8 kodētājs ar kvalitātes/mēroga/FPS sagatavēm), Godot 4 `SpriteFrames` (`.tres`), standarta spraitu loksnes JSON, animēts `GIF`, animēts `APNG`, Windows `.ico` / `.cur` (ar enkura punktiem), PNG virkne `.zip` un **Pakešu eksports (.zip)** pēc animācijas birkas, slāņa vai 9-Slice daļām.
- **Loksnes sadalītājs un interaktīvais 9-Slice**: Automātiski nosakiet kadru robežas no neapstrādātām loksnēm un pārbaudiet mērogojamus 9-Slice elementus ar viena klikšķa JSON eksportu.

### 11. Klasiskā ergonomika, 35 motīvi, 37 valodas un avārijas atkopšana

- **Komandu palete un pielāgoti karstie taustiņi**: Meklējiet jebkuru darbību Komandu paletē, mainiet saīsnes ar konfliktu aizsardzību un pārskatiet visas saites grupētā viena ekrāna saīšņu logā (<kbd>F1</kbd>).
- **Fokusa režīms un vairākas cilnes**: Paslēpiet visus paneļus ar <kbd>Tab</kbd>, strādājiet vairākos projektos cilnēs un atveriet nesenos failus sākuma ekrānā vai izvēlnē `Fails → Atvērt nesenos`.
- **35 motīvi un 37 valodas**: Studijas Tumšais/Gaišais, Sistēma (automātiski sinhronizēta gaišā laika josla), CRT termināļi un retro konsoļu/PC motīvi — visi pārbaudīti pēc WCAG AA kontrasta — un pilni dzimtie tulkojumi **37 valodās**.
- **Automātiskā saglabāšana un vizuālā vēsture**: 45 sekunžu nebloķējoša fona automātiskā saglabāšana ar avārijas atkopšanu, atomiski blakusieraksti un Vizuālā vēsture atsaukšanai/atkārtošanai.

### 12. Flīžu kartes un flīžu kopas studija (Tilemap & Tileset Studio)

- **Divvirzienu slāņu konvertēšana**: Pārveidojiet jebkuru pikseļu slāni par `8×8`, `16×16`, `24×24` vai `32×32` flīžu karti un ierakstiet atpakaļ pikseļos (aktīvajā vai jaunā slānī) ar pilnu Undo atbalstu.
- **Reāllaikā sinhronizētie `Flīzes` un `Pikseļi` režīmi**: Novietojiet, dzēsiet un izvēlieties flīzes ar `Apmest H`, `Apmest V` un `Pagriezt 90°` transformācijām režīmā `Flīzes` vai krāsojiet atsevišķas flīzes pikseļus režīmā `Pikseļi`, lai acumirklī atjauninātu visus eksemplārus visā kartē.
- **Flīžu kopas optimizācija un eksports**: Apvienojiet identiskas flīzes ar **Apvienot dublikātus** (pēc izvēles atpazīstot apmestas/pagrieztas simetrijas), izdzēsiet neizmantotās ar **Noņemt neizmantotās**, nokopējiet kompaktu **Flīžu kartes JSON** vai ierakstiet optimizētu **Flīžu kopas loksni** jaunā slānī.

### 13. Iebūvēts darbvirsmas MCP serveris (40 MI aģentu rīki un PNG redze)

OniAnvil darbvirsmas versijās ir iebūvēts lokāls **Model Context Protocol (MCP)** serveris (`Palīdzība → MCP serveris (MI aģenti)...`), kas ļauj MI programmēšanas un mākslas aģentiem (Claude, Cursor, Antigravity un citiem MCP klientiem) droši pārbaudīt, zīmēt, animēt, filtrēt un eksportēt atvērtos spraitu projektus.

- **Lokāls un drošs**: Stingri piesaistīts adresei `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), pēc noklusējuma atspējots, atbalsta izvēles **Bearer pilnvaras** autentifikāciju, rāda tiešsaistes **Nesenās aģenta darbības** audita žurnālu, ietver 1 klikšķa pogu **Kopēt MCP konfigurācijas JSON**, darbina fona tiltu, lai aģenti strādātu arī tad, kad logs nav fokusā, un ietver katru mainošo rīku pilnā **Undo/Redo** vēsturē.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategorija | Skaits | Realizētie MCP rīki |
|:---|:---:|:---|
| **Projekts, navigācija un vēsture** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Redze un pikseļu pārbaude** | 3 | `render_frame_png` *(base64 PNG attēla saturs)*, `render_spritesheet_png` *(base64 PNG atlass)*, `get_frame_pixels` |
| **Zīmēšanas primitīvi un pikseļu režģis** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII paletes māksla)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Kadru operācijas un transformācijas** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Slāņi un jaukšana** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(redzamība, necaurredzamība, jaukšanas režīms, bloķēšana)*, `move_layer`, `merge_layer_down` |
| **Paletes** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtri, procedurālie efekti un starpkadri** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Enkura punkts, ligzdas un eksports** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Vadība un tastatūras saīsnes

> [!NOTE]
> Operētājsistēmā macOS izmantojiet **<kbd>Command (⌘)</kbd>** visur, kur tālāk norādīts **<kbd>Ctrl</kbd>**.

| Saīsne | Rīks / Darbība | Apraksts |
|:---|:---|:---|
| <kbd>B</kbd> | **Zīmulis** | 1 px precīza zīmēšana ar izvēles Pikseļprecīzo režīmu |
| <kbd>E</kbd> | **Dzēšgumija** | Dzēst pikseļus līdz caurspīdīgumam |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipete** | Paņemt krāsu no audekla vai skices |
| <kbd>G</kbd> | **Aizpildījums / Gradients** | Pārslēgties starp aizpildījumu un rastra gradientu |
| <kbd>L</kbd> | **Līnija** | Zīmēt taisnas līnijas ar tiešskatu un Shift fiksēšanu |
| <kbd>C</kbd> | **Līkne** | 3 klikšķu kvadrātiskā Bezjē līkne |
| <kbd>U</kbd> | **Taisnstūris** | Ģeometrisks taisnstūris un kvadrāts (kontūra/aizpildījums) |
| <kbd>O</kbd> | **Elipse** | Ģeometriska elipse un aplis (kontūra/aizpildījums) |
| <kbd>D</kbd> | **Pustoņu otiņa** | Krāsot šaha galdiņa rastra rakstus |
| <kbd>S</kbd> | **Ēnošanas rīks** | Inkrementāla izgaismošana / tumšināšana paletē |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Izsmidzinātājs / Izsmērēšana / Izkliede** | Pikseļu izsmidzinātājs, alfas droša izsmērēšana un zīmogu izkliede |
| <kbd>M</kbd> | **Taisnstūra atlase** | Taisnstūra apgabala atlase ar maršējošām skudrām |
| <kbd>Q</kbd> | **Lazo atlase** | Brīvroku daudzstūra atlase |
| <kbd>W</kbd> | **Burvju nūjiņa** | Atlasīt blakus esošos krāsas apgabalus |
| <kbd>P</kbd> | **Enkura punkti** | Izvietot spraita centru un darbības punktus |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Fokusa režīms / Apmest skatu** | Paslēpt sānu paneļus (<kbd>Tab</kbd>) vai apmest audekla skatu (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Apmainīt krāsas** | Apmainīt priekšplāna un fona krāsas |
| <kbd>[</kbd> / <kbd>]</kbd> | **Otiņas izmērs** | Samazināt / Palielināt otiņu (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopēt** | Kopēt atlasītos pikseļus starpliktuvē |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Izgriezt** | Izgriezt atlasītos pikseļus starpliktuvē |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Ielīmēt** | Ielīmēt pikseļus no starpliktuves aktīvajā kadrā |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Dzēst** | Notīrīt pikseļus aktīvajā atlasē |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Atlasīt visu** | Atlasīt visus pikseļus aktīvajā kadrā |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Noņemt atlasi** | Notīrīt aktīvo atlases masku |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Invertēt atlasi** | Invertēt aktīvo atlases masku |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Dublēt kadru** | Dublēt aktīvo kadru laika joslā |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Audekla izmērs** | Atvērt 9 punktu enkura izmēru maiņas logu |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Atskaņot / Pauze** | Pārslēgt animācijas atskaņošanu laika joslā |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Aizstāt krāsu** | Atvērt krāsas aizstāšanas logu ar tiešskatu |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Krāsu pielāgošana** | Atvērt HSV toņa, piesātinājuma un kontrasta logu |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Brīva pagriešana** | Atvērt brīva leņķa pagriešanas logu (RotSprite) |
| <kbd>Space</kbd> + Vilkšana / Vidējā poga | **Panoramēt** | Gluda bezgalīga panoramēšana pa audeklu |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Ritenītis / <kbd>+</kbd> / <kbd>-</kbd> | **Mērogs** | Pikseļprecīzs mērogs ap peles kursoru |
| <kbd>1</kbd> / <kbd>2</kbd> | **Skata režīms** | Pārslēgties starp Kadra režīmu (<kbd>1</kbd>) un Atlasa režīmu (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Ietilpināt skatā** | Automātiski centrēt aktīvo kadru darba vietā |
| <kbd>F1</kbd> | **Palīdzība** | Atvērt tastatūras saīšņu logu |

---

## Darba sākšana

### Gatavās binārās pakotnes

Lejupielādējiet iepriekš kompilētās, patstāvīgās pakotnes no **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** vai instalējiet caur **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Lejupielādējiet `OniAnvil-1.5.0-windows-x86_64.zip`, atpakojiet un veiciet dubultklikšķi uz `OniAnvil.exe`.
- **Linux**: Lejupielādējiet `OniAnvil-1.5.0-linux-x86_64.tar.gz` (pārnēsājams) vai instalējiet `onianvil_1.5.0_amd64.deb` Debian/Ubuntu pakotni:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Lejupielādējiet `OniAnvil-1.5.0-macos-universal.zip`, atpakojiet un ievelciet `OniAnvil.app` mapē Applications. Universālā binārā pakotne darbojas natīvi gan uz Apple Silicon (M1/M2/M3/M4), gan Intel Mac datoriem.
- **Tīmeklis**: Palaidiet tieši pārlūkprogrammā bez instalēšanas: **[Atvērt WebAssembly lietotni](https://rbm13s.github.io/OniAnvil/app/?lang=lv)**.
  > [!WARNING]
  > WebAssembly (pārlūka) versijai ir **Eksperimentāls** statuss. Pārlūka smilškastes ierobežojumu, WebGL/WebGPU atšķirību un starpliktuves ierobežojumu dēļ var rasties nelielas grafiskas kļūdas vai veiktspējas ierobežojumi salīdzinājumā ar natīvo darbvirsmas versiju. Produkcijas darbam stingri ieteicamas natīvās darbvirsmas versijas.

---

### Kompilēšana no pirmkoda

#### Priekšnosacījumi
- **Rust rīku ķēde**: Instalējiet Rust (ieteicams 1.88+) no [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux būvēšanas atkarības** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Kompilēt un palaist natīvo darbvirsmas versiju
```bash
# Klonēt repozitoriju
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Palaist testus
cargo test

# Būvēt un palaist optimizēto versiju
cargo run --release
```

#### 2. Kompilēt WebAssembly versiju (ar Trunk)
```bash
# Instalēt wasm32 mērķi un Trunk
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Palaist lokālo izstrādes serveri
trunk serve

# Būvēt optimizētos failus mapē docs/app/
./build_wasm.sh        # Linux/macOS
./build_wasm.ps1       # Windows PowerShell
```

---

## Failu formāts un pavadošā arhitektūra

OniAnvil izvairās no slēgtiem binārajiem formātiem. Katrs projekts sastāv no diviem tīriem, versiju kontrolei draudzīgiem failiem:

```
my_character/
├── my_character.png            # Standarta PNG spraitu loksnes atlss (atverams jebkurā dzinējā)
└── my_character.onianvil.json  # Pavadošais metadatu fails
```

`.onianvil.json` saglabā:
- Audekla režģa konfigurāciju: kadra izmēri, kolonnu skaits, kadru skaits.
- Slāņu hierarhijas: celiņu nosaukumi, necaurredzamība, redzamība, bloķēšana, grupas, jaukšanas režīmi un izgriešanas maskas.
- Animācijas birkas: nosaukums, sākuma/beigu kadru indeksi, atskaņošanas virziens (Uz priekšu, Atpakaļ, Turp-atpakaļ), kadru ilgumi.
- Paletes definīcijas: aktīvās krāsas, nosauktie apvalki, aktīvā apvalka indekss.
- Atsauces skices stāvokli: attēla ceļš, mērogs, nobīde, pagriešana, necaurredzamība, slāņa režīms.
- Enkura punktus: pielāgotie darbības punkti, ieroču enkuri un sadursmju centri.

---

## Līdzdalība un pateicības

Līdzdalība, kļūdu ziņojumi un funkciju priekšlikumi ir sirsnīgi gaidīti!
1. Izveidojiet repozitorija Fork vietnē GitHub.
2. Izveidojiet funkcijas zaru: `git checkout -b feature/my-new-feature`.
3. Apstipriniet izmaiņas: `git commit -am 'Add new pixel tool'`.
4. Nosūtiet zaru: `git push origin feature/my-new-feature`.
5. Atveriet Pull Request.

### Pateicības
- Sākuma demo spraitu **"Cat 2D Pixel Art"** izveidoja **xzany** ([itch.io projekta lapa](https://xzany.itch.io/cat-2d-pixel-art)).
- Būvēts ar lielisko **[egui](https://github.com/emilk/egui)** GUI bibliotēku un **[wgpu](https://wgpu.rs/)** grafikas ekosistēmu.
- Saskarnes ikonas nodrošina **[Font Awesome Free](https://fontawesome.com)** (@fontawesome: ikonas CC BY 4.0, fonti SIL OFL 1.1, kods MIT licence).
- Iekļautās retro paletes ietver **DawnBringer** (Richard Fhager) paletes **DB8**, **DB16** un **DB32** ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)), kā arī klasisko **Windows 95 (256)** paleti.

---

## Licence un atruna

Šis projekts ir licencēts saskaņā ar **[MIT licenci](../LICENSE)**. Jūs varat brīvi izmantot, modificēt, izplatīt un integrēt OniAnvil komerciālos un personīgos spēļu izstrādes procesos.

### Garantijas un atbildības ierobežojums
> [!IMPORTANT]
> **OniAnvil** tiek izplatīts **bez maksas** pēc principa **"TĀDS, KĀDS IR"** ("AS IS") un **"KĀ PIEEJAMS"** ("AS AVAILABLE") bez jebkādām tiešām vai netiešām garantijām.
>
> Nekādā gadījumā autors(-i), autortiesību īpašnieki vai līdzstrādnieki nav atbildīgi par jebkādiem tiešiem, netiešiem, nejaušiem, īpašiem vai izrietošiem zaudējumiem (tostarp datu zudumu, failu bojājumiem, aparatūras kļūmēm, zaudētu peļņu vai darbības pārtraukumiem), kas radušies šīs programmatūras lietošanas vai nespējas to lietot rezultātā, pat ja ir brīdināts par šādu zaudējumu iespējamību. Jūs uzņematies pilnu atbildību un risku par šīs programmas lietošanu.
