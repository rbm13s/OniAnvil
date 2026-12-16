<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Studio za slikovno umetnost in animacijo s prosojnim slojem (Onion-Skin), zgrajen okoli atlasov za igre**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klasična-ergonomija-35-tem-37-jezikov-in-obnovitev-po-sesutju)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#začetek-dela)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=sl)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Preizkusite OniAnvil v brskalniku (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=sl)** *(⚠️ Eksperimentalna različica: lahko vsebuje omejitve in napake WebGL/WASM)* • **[🌐 Uradna spletna stran dokumentacije](https://rbm13s.github.io/OniAnvil/sl.html)**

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
**Slovenščina** •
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

## Kazalo vsebine

- [Uvod](#uvod)
- [Glavni stebri na hitro](#glavni-stebri-na-hitro)
- [Posnetki zaslona in vizualni ogled](#posnetki-zaslona-in-vizualni-ogled)
- [Celovit pregled orodij (18 orodij)](#celovit-pregled-orodij-18-orodij)
- [Funkcionalna dokumentacija](#funkcionalna-dokumentacija)
  - [1. Arhitektura s poudarkom na atlasu in odprtem shranjevanju](#1-arhitektura-s-poudarkom-na-atlasu-in-odprtem-shranjevanju)
  - [2. Skupine plasti, 16 načinov mešanja, izrezne maske in časovnica](#2-skupine-plasti-16-načinov-mešanja-izrezne-maske-in-časovnica)
  - [3. Sprotno predvajanje animacije v živo in celozaslonski način](#3-sprotno-predvajanje-animacije-v-živo-in-celozaslonski-način)
  - [4. Prosojni sloji (Onion Skinning) in vmesne sličice](#4-prosojni-sloji-onion-skinning-in-vmesne-sličice)
  - [5. Referenčna plast in pretvorba skice v sprite](#5-referenčna-plast-in-pretvorba-skice-v-sprite)
  - [6. Postopkovni generatorji VFX in animacij](#6-postopkovni-generatorji-vfx-in-animacij)
  - [7. Natančna izbira, RotSprite in Scale2x](#7-natančna-izbira-rotsprite-in-scale2x)
  - [8. Slikovni filtri, učinki v živo in eksperimentalni meni Pero](#8-slikovni-filtri-učinki-v-živo-in-eksperimentalni-meni-pero)
  - [9. Upravljanje palet, različice likov in barvni prehodi](#9-upravljanje-palet-različice-likov-in-barvni-prehodi)
  - [10. Pametno pakiranje atlasa, podpora .aseprite in izvoz za igralne pogone](#10-pametno-pakiranje-atlasa-podpora-aseprite-in-izvoz-za-igralne-pogone)
  - [11. Klasična ergonomija, 35 tem, 37 jezikov in obnovitev po sesutju](#11-klasična-ergonomija-35-tem-37-jezikov-in-obnovitev-po-sesutju)
  - [12. Studio Tilemap in Tileset](#12-studio-tilemap-in-tileset)
  - [13. Vgrajeni namizni strežnik MCP (40 orodij za AI agente in PNG vid)](#13-vgrajeni-namizni-strežnik-mcp-40-orodij-za-ai-agente-in-png-vid)
- [Upravljanje in tipkovne bližnjice](#upravljanje-in-tipkovne-bližnjice)
- [Začetek dela](#začetek-dela)
  - [Samostojne binarne datoteke](#samostojne-binarne-datoteke)
  - [Prevajanje iz izvorne kode](#prevajanje-iz-izvorne-kode)
- [Format datotek in spremljevalna arhitektura](#format-datotek-in-spremljevalna-arhitektura)
- [Prispevanje in zahvale](#prispevanje-in-zahvale)
- [Licenca in omejitev odgovornosti](#licenca-in-omejitev-odgovornosti)

---

## Uvod

**OniAnvil** (*iz **Oni**on-Skinning + **Anvil** Sprite Forge*) je hiter, odprtokodni studio za slikovno umetnost (pixel art) in animacijo spritov, napisan v jeziku Rust. Deluje domorodno s strojnim pospeševanjem (`wgpu`) na sistemih Windows, Linux in macOS Universal ter brez namestitve v sodobnih brskalnikih prek WebAssembly (`glow`).

Večina urejevalnikov spritov obravnava animacijo kot ločene plasti, ki jih morate pred uvozom v igralni pogon združiti, razrezati in znova zapakirati. **OniAnvil deluje po načelu atlas-first:** tekstura lista spritov (`atlas_rgba`) je glavni vir resnice. Sličice, skupine plasti, načini mešanja, oznake animacij, robovi 9-slice in akcijske točke ostanejo ves čas sinhronizirani z atlasom.

## Glavni stebri na hitro

- **Klasičen vmesnik brez motenj**: Poznana razporeditev delovnega prostora (18 ikonskih orodij levo, platno v sredini, predogled v živo in paleta desno, večstezna časovnica spodaj), način fokusa <kbd>Tab</kbd>, iskalna **Paleta ukazov** ter popolno prilagajanje bližnjic z zaznavanjem sporov.
- **Hiter, lahek in povsod dostopen**: Takojšen domorodni zagon v Rustu, postopno izrisovanje Pixel-Perfect, **Windows / Linux (`.tar.gz` in `.deb`) / macOS Universal / Brskalnik (WASM)**, **37 domorodnih jezikov** in **35 tem, preverjenih po WCAG AA**.
- **Prosojni sloji (Onion Skinning) in vmesne sličice**: Večsličični duhovi (toniranje prejšnje/naslednje sličice, upad prosojnosti, zanka) v kombinaciji s **4 načini interpolacije sličic** (*Pretok pikslov*, *Skladno gibanje*, *Dither morfing*, *Navzkrižno prelivanje*).
- **Referenčna plast in rasterizator skic**: Prerisujte predloge PNG/JPEG/WebP (`Piksli 1:1`, merilo, vrtenje, prosojnost) ali pretvorite konceptualno in AI umetnost neposredno v ostre sprite s **7 načini vzorčenja**, **10 algoritmi ditheringa** in odstranjevanjem ozadja Chroma Key.
- **Postopkovni generatorji VFX, 2.5D osvetlitve in fizike**: Brezšivni **Generator ognja / VFX** (s sledenjem akcijske točke), **Fizika tkanin FX**, **Pogon 2.5D svetlobe in tekstur** (risalne mape globine/sija/nagiba in do 4 barvne luči, pripete na paleto), **Fizikalni delci s trki s spriti**, **Stilizirano slikovno besedilo**, **Lok zamaha**, *Blisk zadetka*, *Paslika*, *Samodejno mirovanje*, *Kroženje barv*, *Senca na tleh* in **Zamik platna z ovijanjem** s predogledom v živo.
- **Studio Tilemap in Tileset**: Pretvorite slikovne plasti v tilemape in nazaj, preklapljajte med načinoma `Ploščice` / `Piksli` (urejanje pikslov ploščice v živo posodobi vse njene primerke), zrcalite/vrtite čopiče ploščic (`H`/`V`/`90°`), odstranjujte dvojnike (`Združi dvojnike` s simetrijskim ujemanjem, `Odstrani neuporabljene`) ter izvozite liste ploščic ali JSON.
- **Profesionalni sklad plasti, `.aseprite` izmenjava in izvoz WebM**: Gnezdene **skupine plasti**, **16 načinov mešanja**, **izrezne maske**, **prosojnost posamezne celice**, binarni **uvoz in izvoz** `.aseprite` / `.ase`, **video izvoz WebM** v čistem Rustu, pametna deduplikacija atlasa, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` in paketni izvoz `.zip`.
- **Vgrajeni namizni strežnik MCP (40 AI orodij)**: Lokalni strežnik Model Context Protocol na `127.0.0.1:7842/mcp` s **40 orodji**, **PNG vidom**, mostom v ozadju, izbirnim preverjanjem z žetonom Bearer in polnim Razveljavi/Uveljavi, da lahko AI agenti (Claude, Cursor, Antigravity) varno pregledujejo, rišejo, animirajo in izvažajo sprite.
- **Vgrajena varnost**: Neblokirajoče **samodejno shranjevanje v ozadju na 45 sekund** z obnovitvijo po sesutju, atomska shranjevanja `.png` + `.onianvil.json`, zavihki več dokumentov in **Vizualna zgodovina** Razveljavi/Uveljavi.

---

## Posnetki zaslona in vizualni ogled

> 🎬 **Oglejte si video predstavitve na spletu:** Interaktivni predvajalniki HTML5 za vseh 8 predstavitev poteka dela, orodij in generatorjev so na voljo na **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (ali neposredno v [`docs/video/`](video)):
> [Potek dela in Onion Skin](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Pretvorba skice v sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Vmesne sličice](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Ogenj / VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Lok zamaha](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Postopkovne animacije](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [Ploščice 3×3 in simetrija](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézierova krivulja](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Glavno platno in delovni prostor
*Zmogljivo delovno okolje za slikovno umetnost s strojno pospešenim pogledom, večstezno časovnico, predogledom v živo, vzorci palete in natančnimi orodnimi vrsticami.*

<p align="center">
  <img src="screenshots/main.png" alt="Glavni delovni prostor OniAnvil Temni" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="Glavni delovni prostor OniAnvil Svetli" width="950" />
</p>

<br/><br/>

### 2. Večstezna časovnica animacije
*Nelinearna večstezna časovnica z zloženimi stezami plasti (`V1, V2...`), povezanimi celicami (`🔗`), množitelji trajanja in barvno označenimi animacijskimi oznakami.*

<p align="center">
  <img src="screenshots/timeline.png" alt="Večstezna časovnica OniAnvil" width="950" />
</p>

<br/><br/>

### 3. Natančna orodja in orodna vrstica dejanj
*Celoten nabor 18 orodij za risanje z 1- in 2-stolpčnim sidriščem z ikonami (`34×28` gumbi z namigi) ter čisto kontekstno vrstico za velikost čopiča, Pixel-Perfect, zaklep alfe, simetrijo (Vodor., Navp., Štirikratna, Diagonalna, 8×) in načine pogleda.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="Orodna vrstica OniAnvil" /><br/><br/>
  <img src="screenshots/tools.png" alt="Orodja OniAnvil v 2 stolpcih" />
</p>

<br/><br/>

### 4. Sprotno predvajanje v živo in celozaslonski način
*Namensko sidrišče za predvajanje v živo s filtriranjem oznak, načinoma Vzvratno/Ping-Pong, nastavljivim FPS, nadzorom povečave/drsenja in celozaslonskim predogledom (`Prilagodi` / povečava).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="Predogled v živo OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="Povečava v predogledu v živo" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Celozaslonski predogled" />
</p>

<br/><br/>

### 5. Upravljanje palet, zamenjave in barvni prelivi
*Celovit barvni pogon z vzorci Ospedja/Ozadja, samodejnim ustvarjanjem dvotočkovnih barvnih prelivov in poimenovanimi različicami palete.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="Paleta in zamenjave OniAnvil" />
</p>

<br/><br/>

### 6. Prerisovanje referenčne skice in napredna pretvorba »Skica v sprite«
*Naložite konceptualne skice ali fotografije kot podlago/prekrivni sloj z nadzorom preoblikovanja, pametnim vzorčenjem s pripenjanjem na paleto in večsličičnim Onion Skinningom.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="Skica in Onion Skin OniAnvil" />
</p>

<br/>

#### Pretvorba skice v sprite (Rasterizator konceptualne in AI umetnosti)
*Pretvorite referenčne skice in AI slike neposredno v ostre sprite s 7 algoritmi vzorčenja (Prevladujoča, Mediana, Prednost kontrasta, Največja nasičenost, Gaussovo, Povprečje območja, Sredinska točka), 10 načini ditheringa (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Modri šum, Vrstice) z zaščito robov obrisa ter odstranjevanjem ozadja Chroma Key (na pikseliziranem spritu ali izvirni skici).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Pogovorno okno Pretvori skico v sprite" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Predogled pretvorbe skice v živo" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Načini vzorčenja" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 načinov ditheringa" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Odstranjevanje ozadja in barvno uglaševanje" />
</p>

<br/><br/>

### 7. Točke vrtišča (Pivot) in akcijske točke trkov
*Določite izhodišče vrtenja sprita in poimenovane igralne točke (sidra orožja, oddajniki izstrelkov, glava, koraki) z interaktivnimi pripomočki na platnu.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="Točke vrtišča in akcijske točke OniAnvil" />
</p>

<br/><br/>

### 8. Rezalnik listov, 9-Grid in interaktivni predogled 9-Slice
*Samodejno rezanje meja spritov z avtokorelacijo, nastavitev robov 9-slice za uporabniški vmesnik ter interaktivni predogled spreminjanja velikosti 9-Slice s kopiranjem JSON z enim klikom.*
<p align="center">
  <img src="screenshots/slicer.png" alt="Rezalnik listov OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="Urejevalnik 9-Slice OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktivni predogled 9-Slice" />
</p>

<br/><br/>

### 9. Slikovni učinki v realnem času in slikovni filtri (s predogledom v živo)
*Vsa pogovorna okna učinkov nudijo predogled na platnu v živo, interaktivne kapalke, slikovne filtre Krivulje/Posterizacija/Razbarvanje/Odstranjevanje pik in nedestruktivni preklic.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Slikovni filtri" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Generator obrisa" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Zamenjaj barvo" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Odtenek, nasičenost in kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matrični filter" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Preslikaj v paleto" />
</p>

<br/><br/>

### 10. Postopkovni generatorji VFX in animacij
*Ustvarite brezšivno zanko ognja/dima/plazme s sledenjem akcijske točke, Blisk zadetka / Pasliko / Samodejno mirovanje / Kroženje barv / Senco na tleh, Loke zamaha ter Zamik platna z ovijanjem.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Generator ognja / VFX" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Generatorji postopkovnih animacij" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Generator loka zamaha" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Zamik platna z ovijanjem" />
</p>

<br/><br/>

### 11. Mreža platna in načini ozadja
*Preprosto preklapljajte med mrežo pikslov, mrežo ploščic, temno šahovnico, svetlo šahovnico in lastnimi enobarvnimi ozadji.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Mreža in temna šahovnica" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Svetla šahovnica" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Lastno enobarvno ozadje" />
</p>

<br/><br/>

### 12. Čarovnik za nov projekt
*Nastavite dimenzije platna, število sličic, razporeditev stolpcev mreže in izberite med več kot 20 avtentičnimi retro paletami ob začetku projekta.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Čarovnik za nov projekt" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Palete novega projekta" />
</p>

<br/><br/>

### 13. 35 avtentičnih retro in sodobnih tem
*Vključuje barvne pike v slogu DaisyUI, kompakten drsni meni, Studio Dark, Studio Light, CRT Jantarni/Zeleni/Cian fosfor, retro konzole (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) in oblikovalske teme.*
<p align="center">
  <img src="screenshots/themes.png" alt="Meni tem" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="Tema CRT Jantar" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="Tema PSX" />
</p>

<br/><br/>

### 14. Sistem menijev, Paleta ukazov in nastavljive bližnjice
*Kompaktni zgornji meniji z poravnanimi ikonami (`Datoteka`, `Uredi`, `Izbira`, `Filtri`, `Pero`, `Ustvari`, `Pogled`, `Jezik`, `Pomoč`), iskalna Paleta ukazov, popolno prilagajanje bližnjic z zaščito pred spori in združen seznam bližnjic na enem zaslonu.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Meni Datoteka" />
  <img src="screenshots/edit_menu.png" alt="Meni Uredi" />
  <img src="screenshots/select_menu.png" alt="Meni Izbira" />
  <img src="screenshots/filters_menu.png" alt="Meni Filtri" />
  <img src="screenshots/pen_menu.png" alt="Meni Pero (Eksperimentalno)" />
  <img src="screenshots/generate_menu.png" alt="Meni Ustvari" />
  <img src="screenshots/view_menu.png" alt="Meni Pogled" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Paleta ukazov" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Nastavi bližnjice" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Okno pomoči in bližnjic" />
</p>

<br/><br/>

### 15. Sprememba velikosti platna 9-Grid in vmesne sličice
*Interaktivna 9-točkovna sidrna mreža (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) za širjenje ali obrezovanje platna s pripenjanjem vsebine na katerikoli kot ali sredino ter sinteza vmesnih sličic s 4 algoritmi gibanja.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="Sprememba velikosti 9-Grid" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Generator vmesnih sličic" />
</p>

</div>

---

## Celovit pregled orodij (18 orodij)

OniAnvil vključuje 18 natančnih orodij za risanje, čopiče, oblike, izbiro in metapodatke. Ikone so iz odprtokodnega nabora **Font Awesome Free** *(Ikone: CC BY 4.0, Pisave: SIL OFL 1.1)*.

| Orodje | Ikona | Bližnjica | Velikost čopiča | Pixel Perfect | Opis |
|:---|:---:|:---:|:---:|:---:|:---|
| **Svinčnik** | ✏️ | <kbd>B</kbd> | 1..32 px | Da | Osnovno risalno orodje s postopnim čiščenjem vogalov **Pixel-Perfect**, lastnimi žigi iz izbire (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) in vrtenjem žiga. |
| **Radirka** | 🧹 | <kbd>E</kbd> | 1..32 px | Da | Briše piksle nazaj v prosojnost (`[0, 0, 0, 0]`), podpira Pixel-Perfect pri 1px in zamenjavo barve z desnim klikom. |
| **Kapalka** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Ne | Levi klik zajame barvo Ospedja; desni klik zajame barvo Ozadja s platna, plasti ali referenčne skice. |
| **Vedro z barvo** | 🪣 | <kbd>G</kbd> | Ni | Ne | Čakalno BFS zapolnjevanje z nastavljivo toleranco barve (`0..=255`) in upoštevanjem meja izbire. |
| **Barvni prehod** | 🌈 | <kbd>G</kbd> *(preklop)* | Ni | Ne | Linearni, radialni in kotni prehodi med barvo Ospedja in Ozadja s prednastavitvami ter možnostmi Bayer/dither. |
| **Črta** | 📏 | <kbd>L</kbd> | 1..16 px | Ne | Bresenhamova črta s predogledom med vlečenjem in zaklepom kotov 45°/90° s tipko <kbd>Shift</kbd>. |
| **Krivulja** | 〰️ | <kbd>C</kbd> | 1..16 px | Da | 3-klikna kvadratna Bézierova krivulja (podpira Pixel-Perfect pri 1px). |
| **Pravokotnik** | ⬜ | <kbd>U</kbd> | 1..16 px | Ne | Obrisani ali zapolnjeni pravokotniki. Držite <kbd>Shift</kbd> za kvadrat 1:1. |
| **Elipsa** | ⭕ | <kbd>O</kbd> | 1..16 px | Ne | Sredinske elipse in krogi. Držite <kbd>Shift</kbd> za popoln krog. |
| **Čopič za dither** | 🏁 | <kbd>D</kbd> | 1..32 px | Ne | Riše izmenične šahovničaste vzorce ditheringa med barvo Ospedja in Ozadja. |
| **Orodje za senčenje** | 🌓 | <kbd>S</kbd> | 1..32 px | Ne | Postopno posvetljevanje (Dodge) in temnenje (Burn) vzdolž barvnih prelivov aktivne palete. |
| **Pršilo** | 💨 | <kbd>Y</kbd> | 1..32 px | Ne | Naključno pršenje pikslov z nastavljivo gostoto/polmerom in podporo za ovijanje ploščic. |
| **Razmazovanje** | 👆 | <kbd>K</kbd> | 1..32 px | Ne | Za alfa kanal varno (premultiplied) razmazovanje pikslov brez temnih obrob na robovih. |
| **Razpršitev** | ✨ | <kbd>J</kbd> | 1..32 px | Ne | Razprši poteze čopiča ali zajete žige z naključnim odmikom in vrtenjem. |
| **Pravokotna izbira** | ⬚ | <kbd>M</kbd> | Ni | Ne | Pravokotna izbira z animiranim robom, modifikatorji Dodaj/Odštej/Presečišče in premikom z vlečenjem. |
| **Lasasta izbira** | ➰ | <kbd>Q</kbd> | Ni | Ne | Prostoročni poligonalni laso z vrstičnim zapolnjevanjem, obrezanim na sličico tudi čez sekajoče se zanke. |
| **Čarobna paličica** | 🪄 | <kbd>W</kbd> | Ni | Ne | Strnjena ali globalna izbira ujemajoče se barve z nastavljivo RGB toleranco. |
| **Točka vrtišča** | 🎯 | <kbd>P</kbd> | Ni | Ne | Interaktivna postavitev izhodišča sprita (`0..=fw`, `0..=fh`) in poimenovanih igralnih akcijskih točk (`weapon`, `head`, `emitter` itd.). |

---

## Funkcionalna dokumentacija

### 1. Arhitektura s poudarkom na atlasu in odprtem shranjevanju

V OniAnvil glavni teksturni atlas (`atlas_rgba`) predstavlja dejansko teksturo lista spritov, kot jo naloži vaš igralni pogon:
- **Način sličice (`1`)**: Osredotoči se na eno aktivno animacijsko sličico in hkrati takoj posodobi njeno celico v atlasu.
- **Način atlasa (`2`)**: Prikaže celotno mrežo lista spritov za preverjanje poravnave in paketno urejanje.
- **Dvojno spremljevalno shranjevanje**: Projekti se shranjujejo kot standardni brezizgubni `.png` in lahka stranska datoteka `.onianvil.json`, ki hrani skupine plasti, načine mešanja, oznake, množitelje trajanja, vrtišča, robove 9-slice in različice palete.
- **Sprememba velikosti 9-Grid, Re-Grid in Samodejno obrezovanje**: Razširite ali obrežite platno, zasidrano na katerikoli od 9 kvadrantov (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), znova razdelite mrežo ali samodejno obrežite prazne robove iz menija `Uredi`.

### 2. Skupine plasti, 16 načinov mešanja, izrezne maske in časovnica

Spodnja časovnica združuje steze sličic v slogu NLE s profesionalnim sestavljanjem slike:
- **Skupine plasti in hierarhija**: Organizirajte plasti v zložljive mape z nadzorom zamika.
- **16 načinov mešanja, izrezne maske in prosojnost celice**: Sestavljajte z Normalno, Množenje, Zaslon, Prekrivanje, Temnenje, Svetlenje, Barvno osvetljevanje, Barvno žganje, Trda svetloba, Mehka svetloba, Razlika, Izključitev, Odtenek, Nasičenost, Barva in Svetlost; obrežite plasti glede na spodnjo plast; ter nastavljajte prosojnost posamezne sličice brez podvajanja stez.
- **Nadzor stez in sličic**: Vidnost, zaklep urejanja, združitev navzdol, množitelji trajanja (`2×`, `3×`), povezane celice (`🔗`), barvne oznake animacij (`idle`, `walk`, `attack`) in predvajanje Naprej / Vzvratno / Ping-Pong (`1..=120` FPS).

### 3. Sprotno predvajanje animacije v živo in celozaslonski način

- **Sidrišče predogleda v živo**: Predvaja animacije neodvisno od povečave/premika platna, s filtriranjem oznak, spremenljivo hitrostjo, nadzorom povečave/drsenja in usklajenimi ozadji (Temna/Svetla šahovnica, Lastna enobarvna ali Magenta `#FF00FF`).
- **Celozaslonski predogled sprita**: Namensko okno brez motenj za pregled silhuete in časovnega poteka animacije na celotnem zaslonu s prilagajanjem `Prilagodi` / povečava.

### 4. Prosojni sloji (Onion Skinning) in vmesne sličice

- **Napredni Onion Skinning**: Neodvisno toniranje prejšnjih/naslednjih sličic, nastavljive krivulje upada prosojnosti, zanka med prvo in zadnjo sličico ter hiter pogled s tipko <kbd>Preslednica</kbd>.
- **Vmesne sličice (Eksperimentalno)**: Ustvarite vmesne sličice med dvema ključnima pozama s **4 algoritmi gibanja**:
  - **Pretok pikslov** (vektorske poti premika),
  - **Skladno gibanje** (sledenje togim skupinam, ki ohranja čiste silhuete),
  - **Dither morfing** (urejen Bayerjev prehod),
  - **Navzkrižno prelivanje** (gladko alfa prelivanje),
  z dvosmernim / naprej / nazaj načinom smeri, obsegom aktivne ali vseh plasti ter interaktivnim predogledom.

### 5. Referenčna plast in pretvorba skice v sprite

- **Referenčna plast**: Naložite predloge PNG, JPEG ali WebP kot Podlago ali Prekrivanje s povečavo, zamikom, vrtenjem, prosojnostjo, stikalom `Piksli 1:1` in kapalko s pripenjanjem na paleto.
- **Pretvori skico v sprite**: Pretvorite konceptualne skice ali AI slike v ostre sprite s **7 načini vzorčenja** (*Prevladujoča*, *Mediana*, *Prednost kontrasta*, *Največja nasičenost*, *Gaussovo*, *Povprečje območja*, *Sredinska točka*), **10 algoritmi ditheringa** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Modri šum*, *Vrstice*) z zaščito robov obrisa, odstranjevanjem ozadja Chroma Key (zapolnitev ali globalno na izvirni ali pikselizirani sliki) ter nastavitvijo Kontrasta/Nasičenosti.

### 6. Postopkovni generatorji VFX in animacij

- **Generator ognja / VFX**: Brezšivno zankan ogenj, dim in plazma s prednastavitvami, ditheringom, drsniki vetra/turbulence, sledenjem `Akcijske točke` oddajnika in zapisom v novo plast z enim klikom.
- **Fizika tkanin FX**: Animirajte ogrinjala, zastave, prapore, lase in krila s 5 prednastavitvami, interaktivnim pripenjanjem žebljičkov neposredno v predogledu, fiziko vetra/valov/sunkov, dinamičnim senčenjem gub, pripenjanjem na paleto ter zapisom brezšivnih zank `4/6/8/12/16` sličic.
- **Pogon 2.5D svetlobe in tekstur**: Samodejno posnete in risalne mape globine/reliefa/nagiba (`Dvignjeno`, `Ravno`, `Globoko`, `Sij`, `Nagib`), do **4 premakljive barvne luči**, strogo kvantizirane na aktivno paleto, 5 postopkovnih tekstur mikroreliefa (`Kamen`, `Kovina`, `Les`, `Opeka`, `Luske`) ter brezšivno pečenje animiranih svetlobnih zank `Statično / Orbita / Prelet / Utrip`.
- **Generator fizikalnih delcev s trki s spriti**: 6 prednastavitev (`Iskre`, `Dež`, `Sneg`, `Prah`, `Sluz`, `Žerjavica`), 4 oddajniki (`Točka`, `Črta`, `Krog`, `Rob sprita`), podkoračno trčenje pikslov in odboj po normali površine ob neprosojnih silhuetah spritov in tleh, 3-barvni prehodi življenjske dobe, pripenjanje na paleto ter brezšivne zanke.
- **Stilizirano slikovno besedilo**: 3 vgrajene pixel-perfect bitne pisave v čistem Rustu (`Klasična 5×7` s popolno latinico in cirilico, `Kompaktna 3×5`, `Krepka 7×7`), 5 slogovnih prednastavitev (`Arkadno zlato`, `RPG dialog`, `Kiber neon`, `Škoda`, `Vklesano v kamen`), prehodi z ditheringom Bayer 2×2, obrobe, vržene sence in izbirna valovna animacija.
- **Generatorji postopkovnih animacij**: Ustvarjajte animacije *Blisk zadetka*, *Paslika*, *Samodejno mirovanje*, *Kroženje barv* in *Senca na tleh* neposredno v atlas.
- **Generator loka zamaha**: Ustvarjajte sledi zamaha orožja z nastavljivim razponom, debelino in pojemanje.
- **Zamik platna z ovijanjem**: Premikajte piksle platna vodoravno in navpično z ovijanjem in predogledom v živo za izdelavo brezšivnih ploščic.

### 7. Natančna izbira, RotSprite in Scale2x

- **Nabor za izbiro**: Pravokotna izbira, poligonalni Laso, Čarobna paličica, Razširi / Zoži / Rob (Krog, Kvadrat, Diamant), Obrni, Izbriši in Kopiraj/Izreži/Prilepi med sličicami.
- **Pikslom varne pretvorbe**: Vrtenje pod poljubnim kotom z algoritmom **RotSprite** ali Najbližji sosed (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) ter povečava **Scale2x** brez zameglitve.
- **Ergonomija platna**: Zakleni alfo, začasno vodoravno zrcaljenje pogleda (<kbd>Alt</kbd>+<kbd>F</kbd>), ravnila in vodila (<kbd>Ctrl</kbd>+<kbd>R</kbd>) ter **8-smerna / diagonalna simetrija** skupaj s ploščičnim risanjem `3×3`, Vodoravno in Navpično.

### 8. Slikovni filtri, učinki v živo in eksperimentalni meni Pero

- **Slikovni filtri**: Krivulje (RGB + kanali R/G/B), Posterizacija, Razbarvanje (Svetlost Rec.709) in Odstranjevanje pik s sprotnim predogledom na platnu.
- **Učinki v živo**: Zamenjava barve (<kbd>Shift</kbd>+<kbd>R</kbd>) s kapalko na platnu/paleti, Prilagoditev barv HSV (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Samodejni generator obrisa (Zunaj/Znotraj, stiki Krog/Kvadrat/Diamant), 3×3 konvolucijska jedra (Zameglitev, Ostrenje, Zaznava robov, Relief) in Čiščenje osamljenih pikslov z enim klikom.
- **Meni Pero (Eksperimentalno)**: Ločen zgornji meni za dinamiko pritiska tablice (Velikost / Prosojnost), stabilizator čopiča in prednastavitve čopičev.

### 9. Upravljanje palet, različice likov in barvni prelivi

- **Več kot 25 vgrajenih palet**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 in druge.
- **Uvoz in izvoz**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) in vzorci `.png`.
- **Različice likov in prelivi**: Določite poimenovane preobleke (Privzeta, Zlata, Senca itd.) s takojšnjim preslikovanjem celotnega atlasa, Preslikaj v paleto z ditheringom in samodejno ustvarjanje 2-točkovnih barvnih prelivov.

### 10. Pametno pakiranje atlasa, podpora .aseprite in izvoz za igralne pogone

- **Pametni pakirnik atlasa**: Obrezovanje praznih robov, dimenzije Potence števila dve (POT), iztiskanje robov (odpravlja prelivanje tekstur), **preskakovanje praznih sličic** in **enkratno shranjevanje enakih sličic** z natančnim preslikovanjem oznak in izrezov.
- **Binarni uvoz in izvoz `.aseprite` / `.ase`**: Popolna izmenjava plasti, skupin, povezanih celic, načinov mešanja, trajanja sličic, oznak in izrezov (8-bit indeksirani in RGBA).
- **Izvoz za pogone in vire**: **Video izvoz WebM** v čistem Rustu (kodirnik `.webm` VP8 s prednastavitvami kakovosti/merila/FPS), Godot 4 `SpriteFrames` (`.tres`), standardni JSON lista spritov, animirani `GIF` (čiščenje ozadja), animirani `APNG`, Windows `.ico` / `.cur` (z žariščnimi točkami iz vrtišča), zaporedje PNG `.zip` in **Paketni izvoz (.zip)** po oznaki animacije, plasti ali delih 9-slice.
- **Rezalnik listov in interaktivni 9-Slice**: Samodejno zaznavanje meja spritov iz surovih listov ter preizkušanje raztegljivih elementov UI 9-slice z izvozom JSON z enim klikom.

### 11. Klasična ergonomija, 35 tem, 37 jezikov in obnovitev po sesutju

- **Paleta ukazov in lastne bližnjice**: Poiščite katerokoli dejanje v Paleti ukazov, spremenite bližnjice z zaščito pred spori in preglejte vse vezave na enem zaslonu (<kbd>F1</kbd>).
- **Način fokusa in več zavihkov**: Skrijte vsa sidrišča s tipko <kbd>Tab</kbd>, delajte na več odprtih projektih v zavihkih in dostopajte do nedavnih datotek z začetnega zaslona ali iz `Datoteka → Odpri nedavno`.
- **35 tem in 37 jezikov**: Studio Dark/Light, Sistemska (samodejno usklajuje svetlo časovnico), CRT terminali in retro teme konzol/PC — vse preverjene za kontrast WCAG AA — ter celoviti domorodni prevodi vmesnika v **37 jezikov**.
- **Samodejno shranjevanje in vizualna zgodovina**: Neblokirajoče samodejno shranjevanje v ozadju na 45 sekund z obnovitvijo po sesutju, atomski zapisi in Vizualna zgodovina Razveljavi/Uveljavi.

### 12. Studio Tilemap in Tileset

- **Dvosmerna pretvorba plasti**: Pretvorite katerokoli slikovno plast v tilemap velikosti `8×8`, `16×16`, `24×24` ali `32×32` in jo zapecite nazaj v piksle (na aktivno ali novo plast) s polnim Razveljavi.
- **V živo usklajena načina `Ploščice` in `Piksli`**: Postavljajte, brišite in zajemajte ploščice s pretvorbami `Zrcali H`, `Zrcali V` in `Zavrti za 90°` v načinu `Ploščice`, ali rišite posamezne piksle ploščice v načinu `Piksli`, kar takoj posodobi vse primerke na celotnem zemljevidu.
- **Optimizacija in izvoz Tileseta**: Odstranite podvojene ploščice z **Združi dvojnike** (po želji z ujemanjem zrcaljenih/zasukanih simetrij), odstranite neuporabljene ploščice z **Odstrani neuporabljene**, kopirajte kompakten **JSON Tilemap** ali zapecite optimiziran **List ploščic** na novo plast.

### 13. Vgrajeni namizni strežnik MCP (40 orodij za AI agente in PNG vid)

OniAnvil v namiznih različicah vključuje vgrajeni lokalni strežnik **Model Context Protocol (MCP)** (`Pomoč → Strežnik MCP (AI agenti)...`), ki omogoča AI agentom za programiranje in grafiko (Claude, Cursor, Antigravity ter kateremukoli odjemalcu MCP), da varno pregledujejo, rišejo, animirajo, filtrirajo in izvažajo odprte projekte spritov.

- **Lokalno in varno**: Povezuje se izključno na `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), privzeto onemogočen, podpira izbirno overjanje z **žetonom Bearer**, prikazuje sprotni dnevnik **Nedavna dejavnost agentov**, vključuje gumb z 1 klikom **Kopiraj JSON konfiguracije MCP**, poganja most v ozadju (agenti delujejo tudi, ko okno ni v fokusu) in vsako spreminjajoče orodje ovije v polni **Undo/Redo**.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategorija | Št. | Implementirana orodja MCP |
|:---|:---:|:---|
| **Projekt, navigacija in zgodovina** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Vid in pregled pikslov** | 3 | `render_frame_png` *(slika PNG v base64)*, `render_spritesheet_png` *(atlas PNG v base64)*, `get_frame_pixels` |
| **Risalni primitivi in mreža pikslov** | 6 | `set_pixels`, `draw_pixel_grid` *(paletna grafika ASCII)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Operacije s sličicami in pretvorbe** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Plasti in mešanje** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(vidnost, prosojnost, način mešanja, zaklep)*, `move_layer`, `merge_layer_down` |
| **Palete** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtri, postopkovni FX in vmesne sličice** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Vrtišče, akcijske točke in izvoz** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Upravljanje in tipkovne bližnjice

> [!NOTE]
> Na sistemu macOS uporabite **<kbd>Command (⌘)</kbd>** povsod, kjer je spodaj navedeno **<kbd>Ctrl</kbd>**.

| Bližnjica | Orodje / Dejanje | Opis |
|:---|:---|:---|
| <kbd>B</kbd> | **Svinčnik** | Natančno risanje 1px z izbirnim načinom Pixel-Perfect |
| <kbd>E</kbd> | **Radirka** | Brisanje pikslov nazaj v prosojnost |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Kapalka** | Zajem barve s pikslov platna ali referenčne skice |
| <kbd>G</kbd> | **Vedro z barvo / Barvni prehod** | Preklapljanje med zapolnitvijo in prehodom z ditheringom |
| <kbd>L</kbd> | **Črta** | Risanje ravnih črt s predogledom v živo in pripenjanjem Shift |
| <kbd>C</kbd> | **Krivulja** | 3-klikna kvadratna Bézierova krivulja |
| <kbd>U</kbd> | **Pravokotnik** | Geometrijski obris ali zapolnitev pravokotnika in kvadrata |
| <kbd>O</kbd> | **Elipsa** | Geometrijski obris ali zapolnitev elipse in kroga |
| <kbd>D</kbd> | **Čopič za dither** | Risanje šahovničastih vzorcev matrike ditheringa |
| <kbd>S</kbd> | **Orodje za senčenje** | Postopno posvetljevanje / temnenje po paleti |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Pršilo / Razmazovanje / Razpršitev** | Pršenje teksture, premultiplied razmazovanje in razpršitev žigov |
| <kbd>M</kbd> | **Pravokotna izbira** | Pravokotna izbira območja z animiranim robom |
| <kbd>Q</kbd> | **Lasasta izbira** | Prostoročna poligonalna izbira |
| <kbd>W</kbd> | **Čarobna paličica** | Izbira strnjenih barvnih območij |
| <kbd>P</kbd> | **Točka vrtišča** | Postavitev izhodišča sprita in akcijskih točk |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Način fokusa / Obrni pogled** | Skrij stranske plošče (<kbd>Tab</kbd>) ali zrcali pogled platna (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Zamenjaj barvi** | Zamenjava barve Ospedja in Ozadja |
| <kbd>[</kbd> / <kbd>]</kbd> | **Velikost čopiča** | Zmanjšaj / Povečaj velikost čopiča (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopiraj** | Kopiranje izbranih pikslov v sistemsko odložišče |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Izreži** | Izrez izbranih pikslov v sistemsko odložišče |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Prilepi** | Lepljenje pikslov iz odložišča v aktivno sličico |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Izbriši** | Brisanje pikslov znotraj aktivne izbire |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Izberi vse** | Izbira vseh pikslov v aktivni sličici |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Prekliči izbiro** | Počisti aktivno masko izbire |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Obrni izbiro** | Obrne aktivno masko izbire |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Podvoji sličico** | Podvoji aktivno sličico na časovnici |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Velikost platna** | Odpre pogovorno okno 9-Grid za spremembo velikosti in sidranje |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Preslednica</kbd> | **Predvajaj / Premor** | Preklop predvajanja animacije na časovnici |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Zamenjaj barvo** | Odpre okno za zamenjavo barve s predogledom v živo |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Prilagodi barve** | Odpre okno Odtenek / Nasičenost / Kontrast HSV |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Prosto vrtenje** | Odpre okno za vrtenje pod poljubnim kotom (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Razveljavi** | Razveljavi zadnjo potezo ali dejanje orodja |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Uveljavi** | Uveljavi prej razveljavljeno dejanje |
| <kbd>Preslednica</kbd> + Vlečenje / Srednji klik | **Premik platna** | Gladko neskončno premikanje po platnu |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Kolešček / <kbd>+</kbd> / <kbd>-</kbd> | **Povečava** | Povečava z ostrimi piksli okoli kazalca miške |
| <kbd>1</kbd> / <kbd>2</kbd> | **Način pogleda** | Preklop med Pogledom sličice (<kbd>1</kbd>) in Pogledom atlasa (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Prilagodi platno** | Samodejno središči aktivno sličico v delovni prostor |
| <kbd>F1</kbd> | **Pomoč** | Odpre okno tipkovnih bližnjic |

---

## Začetek dela

### Samostojne binarne datoteke

Prenesite predhodno prevedene samostojne pakete z **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** ali namestite prek **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Prenesite `OniAnvil-1.5.0-windows-x86_64.zip`, razpakirajte in dvokliknite `OniAnvil.exe`.
- **Linux**: Prenesite `OniAnvil-1.5.0-linux-x86_64.tar.gz` (prenosna različica) ali namestite paket Debian/Ubuntu `onianvil_1.5.0_amd64.deb`:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Prenesite `OniAnvil-1.5.0-macos-universal.zip`, razpakirajte in povlecite `OniAnvil.app` v mapo Aplikacije. Univerzalna binarna datoteka deluje domorodno tako na Apple Silicon (M1/M2/M3/M4) kot na Intel Macih.
- **Splet**: Zaženite neposredno v brskalniku brez namestitve: **[Zaženi aplikacijo WebAssembly](https://rbm13s.github.io/OniAnvil/app/?lang=sl)**.
  > [!WARNING]
  > Različica WebAssembly (brskalnik) ima status **Eksperimentalno**. Zaradi omejitev peskovnika brskalnika, razlik med WebGL/WebGPU in omejitev odložišča se lahko pojavijo manjše grafične napake ali nižja zmogljivost v primerjavi z domorodno namizno različico. Za produkcijsko delo močno priporočamo domorodne različice.

---

### Prevajanje iz izvorne kode

#### Predpogoji
- **Orodjarna Rust**: Namestite Rust (priporočeno 1.88+) prek [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Odvisnosti za prevajanje na Linuxu** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Prevajanje in zagon domorodne namizne različice
```bash
# Kloniranje repozitorija
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Zagon nabora testov
cargo test

# Prevajanje in zagon optimizirane različice release
cargo run --release
```

#### 2. Prevajanje različice WebAssembly (prek Trunk)
```bash
# Namestitev cilja wasm32 in orodja Trunk
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Zagon lokalnega razvojnega strežnika s sprotnim osveževanjem
trunk serve

# Prevajanje optimiziranih datotek v docs/app/
./build_wasm.sh        # Na Linux/macOS
./build_wasm.ps1       # V Windows PowerShell
```

---

## Format datotek in spremljevalna arhitektura

OniAnvil se izogiba zaprtim binarnim formatom. Vsak projekt sestavljata dve čisti datoteki, primerni za nadzor različic:

```
moj_lik/
├── moj_lik.png            # Standardni PNG list spritov (odprete ga v vsakem pogonu ali pregledovalniku)
└── moj_lik.onianvil.json  # Spremljevalna datoteka z metapodatki
```

Datoteka `.onianvil.json` shranjuje:
- Nastavitev mreže platna: mere sličice, število stolpcev, število sličic.
- Hierarhijo plasti: skupine, imena stez, načine mešanja, izrezne maske, prosojnost, vidnost, zaklep.
- Oznake animacij: ime, začetni/končni indeks sličice, smer predvajanja (Naprej, Vzvratno, Ping-Pong), trajanja sličic.
- Definicije palete: aktivne barvne vzorce, poimenovane različice preobleke, indeks aktivne preobleke.
- Stanje referenčne skice: pot do slike, merilo, zamik, vrtenje, prosojnost, način plasti.
- Točke vrtišča: akcijske točke po meri, sidra orožja in središča trkov.

---

## Prispevanje in zahvale

Prispevki, poročila o napakah in predlogi za nove funkcije so prisrčno dobrodošli!
1. Razvejite (Fork) repozitorij na GitHubu.
2. Ustvarite vejo za funkcijo: `git checkout -b feature/moje-novo-orodje`.
3. Potrdite spremembe: `git commit -am 'Dodaj novo piksel orodje'`.
4. Potisnite vejo: `git push origin feature/moje-novo-orodje`.
5. Odprite Pull Request.

### Zahvale
- Začetni predstavitveni sprite **"Cat 2D Pixel Art"** je ustvaril **xzany** ([stran na itch.io](https://xzany.itch.io/cat-2d-pixel-art)).
- Zgrajeno z odlično knjižnico GUI **[egui](https://github.com/emilk/egui)** in grafičnim ekosistemom **[wgpu](https://wgpu.rs/)**.
- Ikone vmesnika zagotavlja **[Font Awesome Free](https://fontawesome.com)** avtorja @fontawesome (Ikone: CC BY 4.0, Pisave: SIL OFL 1.1, Koda: Licenca MIT).
- Vgrajene retro palete vključujejo **DB8**, **DB16** in **DB32** avtorja **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)) ter klasično paleto **Windows 95 (256)**.

---

## Licenca in omejitev odgovornosti

Ta projekt je licenciran pod **[Licenco MIT](../LICENSE)**. OniAnvil lahko prosto uporabljate, spreminjate, razširjate in vključujete v komercialne ter osebne igralne projekte.

### Zavrnitev jamstva in omejitev odgovornosti
> [!IMPORTANT]
> **OniAnvil** je na voljo **brezplačno**, **»TAKŠEN, KOT JE«** in **»KOT JE NA VOLJO«**, brez kakršnihkoli jamstev ali pogojev, izrecnih ali naznačenih.
>
> V nobenem primeru avtorji, imetniki avtorskih pravic ali sodelavci ne odgovarjajo za kakršnokoli neposredno, posredno, naključno, posebno, vzorčno ali posledično škodo (vključno z, vendar ne omejeno na izgubo podatkov, poškodbo datotek, okvaro strojne opreme, izgubo dobička ali prekinitev poslovanja), ki bi nastala na kakršenkoli način zaradi uporabe ali nezmožnosti uporabe te programske opreme, tudi če so bili opozorjeni na možnost takšne škode. Vso odgovornost in tveganje za uporabo tega programa prevzemate sami.
