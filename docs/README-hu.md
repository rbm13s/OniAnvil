<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Pixel Sprite és Hagymahéj (Onion-Skin) Animációs Stúdió Játékra Kész Atlaszokhoz**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klasszikus-ergon%C3%B3mia-35-t%C3%A9ma-37-nyelv-%C3%A9s-%C3%B6sszeoml%C3%A1s-helyre%C3%A1ll%C3%ADt%C3%A1s)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#kezd%C3%A9s)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=hu)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Próbáld ki az OniAnvilt böngészőben (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=hu)** *(⚠️ Kísérleti build: WebGL/WASM korlátozásokat és hibákat tartalmazhat)* • **[🌐 Hivatalos dokumentációs weboldal](https://rbm13s.github.io/OniAnvil/hu.html)**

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
**Magyar** •
[Română](README-ro.md) •
[Türkçe](README-tr.md) •
[Ελληνικά](README-el.md) •
[简体中文](README-zh-cn.md) •
[繁體中文](README-zh-tw.md) •
[日本語](README-ja.md) •
[한국어](README-ko.md)

</div>

---

## Tartalomjegyzék

- [Bevezetés](#bevezet%C3%A9s)
- [Fő pillérek egy pillantásra](#f%C5%91-pill%C3%A9rek-egy-pillant%C3%A1sra)
- [Képernyőképek és vizuális bemutató](#k%C3%A9perny%C5%91k%C3%A9pek-%C3%A9s-vizu%C3%A1lis-bemutat%C3%B3)
- [Átfogó eszközreferencia (18 eszköz)](#%C3%A1tfog%C3%B3-eszk%C3%B6zreferencia-18-eszk%C3%B6z)
- [Funkcionális dokumentáció](#funkcion%C3%A1lis-dokument%C3%A1ci%C3%B3)
  - [1. Atlasz-központú architektúra és nyílt tárolás](#1-atlasz-k%C3%B6zpont%C3%BA-architekt%C3%BAra-%C3%A9s-ny%C3%ADlt-t%C3%A1rol%C3%A1s)
  - [2. Rétegcsoportok, 16 keverési mód, vágómaszkok és idővonal](#2-r%C3%A9tegcsoportok-16-kever%C3%A9si-m%C3%B3d-v%C3%A1g%C3%B3maszkok-%C3%A9s-id%C5%91vonal)
  - [3. Valós idejű élő előnézet és teljes képernyős mód](#3-val%C3%B3s-idej%C5%B1-%C3%A9l%C5%91-el%C5%91n%C3%A9zet-%C3%A9s-teljes-k%C3%A9perny%C5%91s-m%C3%B3d)
  - [4. Hagymahéj (Onion Skinning) és köztes képkockák generálása](#4-hagymah%C3%A9j-onion-skinning-%C3%A9s-k%C3%B6ztes-k%C3%A9pkock%C3%A1k-gener%C3%A1l%C3%A1sa)
  - [5. Referenciavázlat és a vázlat raszterizálása sprite-tá](#5-referenciav%C3%A1zlat-%C3%A9s-a-v%C3%A1zlat-raszteriz%C3%A1l%C3%A1sa-sprite-t%C3%A1)
  - [6. Procedurális VFX- és animációgenerátorok](#6-procedur%C3%A1lis-vfx--%C3%A9s-anim%C3%A1ci%C3%B3gener%C3%A1torok)
  - [7. Precíz kijelölés, RotSprite és Scale2x](#7-prec%C3%ADz-kijel%C3%B6l%C3%A9s-rotsprite-%C3%A9s-scale2x)
  - [8. Pixelszűrők, élő effektek és a Toll menü](#8-pixelsz%C5%B1r%C5%91k-%C3%A9l%C5%91-effektek-%C3%A9s-a-toll-men%C3%BC)
  - [9. Palettakezelés, karakterkinézetek és színátmenetek](#9-palettakezel%C3%A9s-karakterkin%C3%A9zetek-%C3%A9s-sz%C3%ADn%C3%A1tmenetek)
  - [10. Okos atlaszcsomagolás, .aseprite kompatibilitás és játékmotor-export](#10-okos-atlaszcsomagol%C3%A1s-aseprite-kompatibilit%C3%A1s-%C3%A9s-j%C3%A1t%C3%A9kmotor-export)
  - [11. Klasszikus ergonómia, 35 téma, 37 nyelv és összeomlás-helyreállítás](#11-klasszikus-ergon%C3%B3mia-35-t%C3%A9ma-37-nyelv-%C3%A9s-%C3%B6sszeoml%C3%A1s-helyre%C3%A1ll%C3%ADt%C3%A1s)
  - [12. Csempetérkép- és csempekészlet-stúdió (Tilemap & Tileset Studio)](#12-csempet%C3%A9rk%C3%A9p--%C3%A9s-csempek%C3%A9szlet-st%C3%BAdi%C3%B3-tilemap--tileset-studio)
  - [13. Beépített asztali MCP-szerver (40 MI-ügynök eszköz és PNG-látás)](#13-be%C3%A9p%C3%ADtett-asztali-mcp-szerver-40-mi-%C3%BCgyn%C3%B6k-eszk%C3%B6z-%C3%A9s-png-l%C3%A1t%C3%A1s)
- [Vezérlés és gyorsbillentyűk](#vez%C3%A9rl%C3%A9s-%C3%A9s-gyorsbillenty%C5%B1k)
- [Kezdés](#kezd%C3%A9s)
  - [Előre fordított binárisok](#el%C5%91re-ford%C3%ADtott-bin%C3%A1risok)
  - [Fordítás forráskódból](#ford%C3%ADt%C3%A1s-forr%C3%A1sk%C3%B3db%C3%B3l)
- [Fájlformátum és kísérő architektúra](#f%C3%A1jlform%C3%A1tum-%C3%A9s-k%C3%ADs%C3%A9r%C5%91-architekt%C3%BAra)
- [Közreműködés és köszönetnyilvánítás](#k%C3%B6zrem%C5%B1k%C3%B6d%C3%A9s-%C3%A9s-k%C3%B6sz%C3%B6netnyilv%C3%A1n%C3%ADt%C3%A1s)
- [Licenc és felelősségkizárás](#licenc-%C3%A9s-felel%C5%91ss%C3%A9gkiz%C3%A1r%C3%A1s)

---

## Bevezetés

Az **OniAnvil** (*az **Oni**on-Skinning + **Anvil** Sprite Forge szavakból*) egy gyors, nyílt forráskódú pixelgrafikai és sprite-animációs stúdió, amely Rust nyelven íródott. Natívan, hardveres gyorsítással (`wgpu`) fut Windows, Linux és macOS Universal rendszereken, valamint telepítés nélkül modern böngészőkben WebAssembly (`glow`) segítségével.

A legtöbb sprite-szerkesztő az animációkat elszigetelt rétegekként kezeli, amelyeket lapítani, szeletelni és újracsomagolni kell, mielőtt egy játékmotorba kerülnének. **Az OniAnvil atlasz-központú:** a sprite-lap textúrája (`atlas_rgba`) az elsődleges igazságforrás. A képkockák, rétegcsoportok, keverési módok, animációs címkék, 9-Slice margók és játékmeneti pontok mindig szinkronban maradnak az atlasszal.

## Fő pillérek egy pillantásra

- **Klasszikus, zavartalan felület**: Ismerős munkaterület-elrendezés (18 ikonos eszköz balra, vászon középen, élő előnézet és paletta jobbra, többsávos idővonal alul), <kbd>Tab</kbd> fókusz mód, kereshető **Parancspaletta** és teljes gyorsbillentyű-testreszabás ütközésfigyeléssel.
- **Gyors, könnyű és mindenhol elérhető**: Azonnali natív Rust indulás, inkrementális pixelpontos rajzolás, **Windows / Linux (`.tar.gz` és `.deb`) / macOS Universal / Böngésző (WASM)**, **37 anyanyelvi fordítás** és **35 WCAG AA-ellenőrzött téma**.
- **Hagymahéj (Onion Skinning) és köztes képkockák**: Többkockás szellemkép (előző/következő képkocka színezése, átlátszatlanság csökkenése, hurok átfordulás) **4 képkocka-interpolációs móddal** (*Pixeláramlás*, *Koherens mozgás*, *Dither morfolás*, *Keresztáttűnés*).
- **Referenciavázlat és rugalmas raszterizáló**: Rajzolj PNG/JPEG/WebP referenciákra (`1:1 pixelek`, méretezés, forgatás, átlátszatlanság), vagy alakíts koncepció-/MI-grafikát éles pixelsprite-okká **7 mintavételezési móddal**, **10 dithering algoritmussal** és Chroma Key háttér-eltávolítással.
- **Procedurális VFX-, 2.5D-világítás- és fizikagenerátorok**: Zökkenőmentesen ismétlődő **Tűz / VFX generátor** (akciópont-követéssel), **Szövetfizika FX**, **2.5D-fény- és textúramotor** (festhető mélység-/izzás-/dőléstérképek és akár 4 palettához igazított színes fény), **Sprite-tal ütköző fizikai részecskék**, **Stilizált pixelszöveg**, **Csapásív**, *Találati felvillanás*, *Utókép*, *Automatikus tétlenség*, *Színciklus*, *Talajárnyék* és élő előnézetű **Eltolás átfordítással**.
- **Csempetérkép- és csempekészlet-stúdió (Tilemap & Tileset Studio)**: Alakíts pixelrétegeket csempetérképpé és vissza, válts `Csempék` / `Pixelek` módok között (a csempe pixeleinek szerkesztése élőben frissíti az összes példányt), tükrözz és forgass csempeecseteket (`H`/`V`/`90°`), szűrd ki a duplikátumokat (`Duplikátumok egyesítése` szimmetria-egyezéssel, `Használatlanok eltávolítása`), és exportálj csempekészlet-lapokat vagy JSON-t.
- **Profi rétegkezelés, `.aseprite` kompatibilitás és WebM-export**: Egymásba ágyazott **rétegcsoportok**, **16 keverési mód**, **vágómaszkok**, képkockánkénti **cellaátlátszatlanság**, bináris `.aseprite` / `.ase` **importálás és exportálás**, tiszta Rust **WebM videóexport**, okos atlasz-duplikációszűrés, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` és kötegelt `.zip` export.
- **Beépített asztali MCP-szerver (40 MI-eszköz)**: Helyi `127.0.0.1:7842/mcp` Model Context Protocol szerver **40 eszközzel**, **PNG-látással**, háttérhíddal, opcionális Bearer-token hitelesítéssel és teljes Undo/Redo támogatással, hogy az MI-ügynökök (Claude, Cursor, Antigravity) biztonságosan vizsgálhassanak, rajzolhassanak, animálhassanak és exportálhassanak sprite-okat.
- **Beépített biztonság**: Nem blokkoló **45 másodperces háttérbeli automatikus mentés** összeomlás-helyreállítással, atomikus `.png` + `.onianvil.json` mentések, többlapos dokumentumok és **Vizuális előzmények** visszavonáshoz/újrahíváshoz.

---

## Képernyőképek és vizuális bemutató

> 🎬 **Nézd meg a videóbemutatókat online:** Mind a 8 munkafolyamat-, eszköz- és generátorbemutató interaktív HTML5 lejátszója elérhető a **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** címen (vagy közvetlenül a [`docs/video/`](video) mappában):
> [Munkafolyamat és hagymahéj](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Vázlat besütése sprite-tá](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Köztes képkockák](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Tűz VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Csapásív](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Procedurális animációk](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 csempézés és szimmetria](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézier-görbe](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Fő vászon és stúdió munkaterület
*Nagy teljesítményű pixelmunkaterület hardveresen gyorsított nézettel, többsávos idővonallal, valós idejű előnézettel, palettaszínekkel és precíz eszköztárakkal.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil fő munkaterület (sötét)" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil fő munkaterület (világos)" width="950" />
</p>

<br/><br/>

### 2. Többsávos animációs idővonal
*Nemlineáris többsávos idővonal rétegsávokkal (`V1, V2...`), összekapcsolt képkockacellákkal (`🔗`), időtartam-szorzókkal és színkódolt animációs címkékkel.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil többsávos idővonal" width="950" />
</p>

<br/><br/>

### 3. Precíziós eszközök és műveleti eszköztár
*Teljes 18 eszközös rajzkészlet 1 és 2 oszlopos ikonos dokkolási módokkal (`34×28` ikongombok lebegő tippekkel), valamint letisztult kontextus-eszköztár ecsetmérethez, pixelpontossághoz, alfa zárolásához, szimmetriához (vízszintes, függőleges, négyes, átlós, 8×) és nézetmódokhoz.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil műveleti eszköztár" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil 2 oszlopos eszközpanel" />
</p>

<br/><br/>

### 4. Valós idejű élő animáció és teljes képernyős előnézet
*Külön élő lejátszó panel címkeszűréssel, fordított/oda-vissza módokkal, állítható FPS-sel, nagyítás-/görgetésvezérlőkkel és vágott teljes képernyős előnézettel (`Illesztés` / nagyítás).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil élő előnézet" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil élő előnézet nagyítás" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Teljes képernyős sprite előnézet" />
</p>

<br/><br/>

### 5. Palettakezelés, színcserék és színátmenetek
*Átfogó színmotor előtér/háttér színmezőkkel, automatikus kétpontos színátmenet-generálással és elnevezett palettakinézet-cserékkel.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil paletta és színcserék" />
</p>

<br/><br/>

### 6. Referenciavázlat követése és fejlett „Vázlat besütése sprite-tá”
*Tölts be koncepcióvázlatokat vagy fotókat alátét-/fedőrétegként transzformációs vezérlőkkel, palettához igazított okos színmintavételezéssel és többkockás hagymahéjjal.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil vázlat és hagymahéj" />
</p>

<br/>

#### Vázlat besütése sprite-tá (koncepció- és MI-grafika raszterizáló)
*Alakíts át referenciavázlatokat és MI-grafikát közvetlenül éles pixelsprite-okká 7 precíz mintavételezési algoritmussal (Domináns, Medián, Kontraszt prioritás, Maximális kroma, Gauss, Területi átlag, Középpont), 10 dithering móddal (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Kék zaj, Pásztázó vonalak) körvonalvédelemmel és Chroma Key háttér-eltávolítással (támogatja mind a pixelesített sprite, mind az eredeti vázlat mintavételezését).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Vázlat besütése sprite-tá párbeszédablak" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Vázlat besütése élő előnézet" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Mintavételezési módok" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 dithering mód" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Háttér-eltávolítás és színhangolás" />
</p>

<br/><br/>

### 7. Forgáspontok és ütközési akciópontok
*Határozd meg a sprite origóját és egyedi elnevezett játékpontokat (fegyverhorgonyok, lövedékkibocsátók, fej, lépés) interaktív vászonfogantyúkkal.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil forgáspontok és akciópontok" />
</p>

<br/><br/>

### 8. Sprite-lap szeletelő, 9-Slice méretező és interaktív 9-Slice előnézet
*Automatikus sprite-határ felismerés, 9-Slice felületi margókonfiguráció és interaktív 9-Slice átméretezési előnézet egykattintásos JSON-másolással.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil lap szeletelő" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Slice méretező" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktív 9-Slice előnézet" />
</p>

<br/><br/>

### 9. Valós idejű képeffektek és pixelszűrők (élő előnézettel)
*Minden effekt ablak valós idejű vászon-előnézettel, interaktív pipettákkal, Görbék/Poszterizálás/Színtelenítés/Folteltávolítás pixelszűrőkkel és roncsolásmentes visszavonással rendelkezik.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Pixelszűrők" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Körvonal-generátor" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Színcsere" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Árnyalat, telítettség és kontraszt" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Mátrixszűrő" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Leképezés a palettára" />
</p>

<br/><br/>

### 10. Procedurális VFX- és animációgenerátorok
*Generálj zökkenőmentesen ismétlődő tüzet/füstöt/plazmát akciópont-követéssel, Találati felvillanást / Utóképet / Automatikus tétlenséget / Színciklust / Talajárnyékot, Csapásíveket és élő előnézetű Eltolást átfordítással.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Tűz / VFX generátor" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Procedurális animációgenerátorok" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Csapásív-generátor" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Eltolás átfordítással" />
</p>

<br/><br/>

### 11. Vászonrács és háttérmódok
*Válts zökkenőmentesen a pixelrács, csemperács, sötét sakktábla, világos sakktábla és egyéni egyszínű háttér között.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Rács és sötét sakktábla" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Világos sakktábla" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Egyéni egyszínű háttér" />
</p>

<br/><br/>

### 12. Új projekt létrehozó varázsló
*Állítsd be a vászon méreteit, a képkockákat és az oszloprácsot, majd válassz több mint 20 autentikus retró paletta közül indításkor.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Új projekt varázsló" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Új projekt paletták" />
</p>

<br/><br/>

### 13. 35 autentikus retró és modern téma
*Tartalmaz DaisyUI stílusú színpontokat, kompakt görgethető listát, Sötét/Világos stúdiót, CRT borostyán/zöld/cián foszfort, retró konzolokat (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) és dizájner témákat.*
<p align="center">
  <img src="screenshots/themes.png" alt="Témák menü" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT borostyán téma" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX téma" />
</p>

<br/><br/>

### 14. Menürendszer, Parancspaletta és konfigurálható gyorsbillentyűk
*Kompakt, ikonhoz igazított felső menük (`Fájl`, `Szerkesztés`, `Kijelölés`, `Szűrők`, `Toll`, `Generálás`, `Nézet`, `Nyelv`, `Súgó`), kereshető Parancspaletta, teljes gyorsbillentyű-testreszabás ütközésvédelemmel és csoportosított egyképernyős gyorsbillentyű-puska.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Fájl menü" />
  <img src="screenshots/edit_menu.png" alt="Szerkesztés menü" />
  <img src="screenshots/select_menu.png" alt="Kijelölés menü" />
  <img src="screenshots/filters_menu.png" alt="Szűrők menü" />
  <img src="screenshots/pen_menu.png" alt="Toll menü (Kísérleti)" />
  <img src="screenshots/generate_menu.png" alt="Generálás menü" />
  <img src="screenshots/view_menu.png" alt="Nézet menü" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Parancspaletta" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Gyorsbillentyűk beállítása" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Gyorsbillentyűk súgóablak" />
</p>

<br/><br/>

### 15. 9 pontos vászonátméretezés (horgonyrögzítés)
*Interaktív 9 pontos irányított horgonyrács (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) a vászon bővítéséhez vagy vágásához úgy, hogy a pixeltartalom bármelyik sarokhoz vagy középre rögzítve maradjon.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9 pontos vászonátméretezés" />
</p>

<br/><br/>

### 16. Animációs köztes képkockák generálása és mozgásszintézis
*Szintetizálj köztes képkockákat két kulcspóz között 4 speciális mozgásalgoritmussal (Pixeláramlás, Koherens mozgás, Dither morfolás, Keresztáttűnés) élő lejátszási előnézettel.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Köztes képkockák generátora" />
</p>

</div>

---

## Átfogó eszközreferencia (18 eszköz)

Az OniAnvil 18 precíz rajzoló-, ecset-, alakzat-, kijelölő- és metaadat-eszközt tartalmaz. Az ikonokat a nyílt forráskódú **Font Awesome Free** ikonkészlet jeleníti meg *(Ikonok: CC BY 4.0, Betűtípusok: SIL OFL 1.1)*.

| Eszköz | Ikon | Gyorsbillentyű | Ecsetméret | Pixelpontos | Leírás |
|:---|:---:|:---:|:---:|:---:|:---|
| **Ceruza** | ✏️ | <kbd>B</kbd> | 1..32 px | Igen | Elsődleges rajzeszköz inkrementális **Pixelpontos** saroktisztítással, egyéni kijelölés-bélyegekkel (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) és bélyegforgatással. |
| **Radír** | 🧹 | <kbd>E</kbd> | 1..32 px | Igen | Törli a pixeleket átlátszóra (`[0, 0, 0, 0]`), támogatja a Pixelpontos módot 1 px-nél és a jobb klikkes színcserét. |
| **Pipetta** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Nem | Bal kattintás az elsődleges színt, jobb kattintás a háttérszínt veszi fel a vászonról, rétegekről vagy vázlatról. |
| **Festékes vödör** | 🪣 | <kbd>G</kbd> | — | Nem | Sor alapú BFS kitöltés állítható színtoleranciával (`0..=255`) és kijelölési határokkal. |
| **Színátmenet** | 🌈 | <kbd>G</kbd> *(váltás)* | — | Nem | Lineáris, sugaras és szögletes színátmenet az előtér- és háttérszín között előbeállításokkal és Bayer/dither opciókkal. |
| **Vonal** | 📏 | <kbd>L</kbd> | 1..16 px | Nem | Bresenham vonaleszköz élő előnézettel és <kbd>Shift</kbd> 45°/90° szögrögzítéssel. |
| **Görbe** | 〰️ | <kbd>C</kbd> | 1..16 px | Igen | 3 kattintásos kvadratikus Bézier-görbe (Pixelpontosság támogatott 1 px-nél). |
| **Téglalap** | ⬜ | <kbd>U</kbd> | 1..16 px | Nem | Körvonalas vagy kitöltött téglalapok. Tartsd nyomva a <kbd>Shift</kbd>-et 1:1 négyzethez. |
| **Ellipszis** | ⭕ | <kbd>O</kbd> | 1..16 px | Nem | Középpontos ellipszisek és körök. Tartsd nyomva a <kbd>Shift</kbd>-et szabályos körhöz. |
| **Dither ecset** | 🏁 | <kbd>D</kbd> | 1..32 px | Nem | Váltakozó sakktábla rasztermintákat fest az előtér- és háttérszín között. |
| **Árnyékoló eszköz** | 🌓 | <kbd>S</kbd> | 1..32 px | Nem | Inkrementális világosítás (Dodge) és sötétítés (Burn) az aktív paletta színskálája mentén. |
| **Szórópisztoly** | 💨 | <kbd>Y</kbd> | 1..32 px | Nem | Véletlenszerű pixelszóró állítható sűrűséggel/sugárral és csempézett átfordítási támogatással. |
| **Maszatolás** | 👆 | <kbd>K</kbd> | 1..32 px | Nem | Előszorzott alfára biztonságos pixelmaszatolás sötét szegélyudvarok nélkül. |
| **Szórás** | ✨ | <kbd>J</kbd> | 1..32 px | Nem | Ecsetnyomokat vagy rögzített egyéni bélyegeket szór el véletlenszerű eltolással és forgatással. |
| **Téglalap alakú kijelölés** | ⬚ | <kbd>M</kbd> | — | Nem | Téglalap kijelölés animált menetelő hangyákkal, Hozzáadás/Kivonás/Metszet módokkal és mozgatással. |
| **Lasszó kijelölés** | ➰ | <kbd>Q</kbd> | — | Nem | Szabadkézi sokszög-lasszó képkockára vágott non-zero winding kitöltéssel önmagát metsző hurkoknál is. |
| **Varázspálca** | 🪄 | <kbd>W</kbd> | — | Nem | Összefüggő vagy globális azonos színű kijelölés állítható RGB-toleranciával. |
| **Forgáspont és akciópontok** | 🎯 | <kbd>P</kbd> | — | Nem | A sprite origójának (`0..=fw`, `0..=fh`) és elnevezett játékpontok (`fegyver`, `fej`, `forrás` stb.) interaktív elhelyezése. |

---

## Funkcionális dokumentáció

### 1. Atlasz-központú architektúra és nyílt tárolás

Az OniAnvilban a fő textúraatlasz (`atlas_rgba`) pontosan azt a sprite-lap textúrát jelenti, ahogyan a játékmotor betölti:
- **Képkocka mód (`1`)**: Egyetlen aktív animációs képkockára fókuszál, miközben azonnal frissíti annak celláját az atlaszban.
- **Atlasz mód (`2`)**: Megjeleníti a teljes sprite-lap rácsot a makro igazításhoz és kötegelt szerkesztéshez.
- **Kettős kísérő tárolás**: A projektek szabványos veszteségmentes `.png` sprite-lapként és egy könnyű `.onianvil.json` kísérőfájlként mentődnek, amely tárolja a rétegcsoportokat, keverési módokat, címkéket, időtartam-szorzókat, forgáspontokat, 9-Slice margókat és palettakinézeteket.
- **9 pontos vászonátméretezés, újrarendezés és automatikus körülvágás**: Bővítsd vagy vágd körül a vásznat bármelyik 9 ponthoz rögzítve (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), rendezd újra a rácsot vagy vágd le az üres széleket a `Szerkesztés` menüből.

### 2. Rétegcsoportok, 16 keverési mód, vágómaszkok és idővonal

Az alsó idővonal ötvözi az NLE-stílusú sávokat a profi kompozitáló vezérlőkkel:
- **Rétegcsoportok és hierarchia**: Rendezd a rétegeket összecsukható mappákba behúzás/kihúzás gombokkal.
- **16 keverési mód, vágómaszkok és cellaátlátszatlanság**: Komponálj Normál, Szorzás, Képernyő, Átfedés, Sötétítés, Világosítás, Színfakítás, Színégetés, Kemény fény, Lágy fény, Különbség, Kizárás, Árnyalat, Telítettség, Szín és Fényesség módokkal; vágj rétegeket az alatta lévőhöz; és állíts képkockánkénti cellaátlátszatlanságot sávok duplikálása nélkül.
- **Sáv- és képkockavezérlők**: Láthatóság, szerkesztési zárolás, lefelé fésülés, időtartam-szorzók (`2×`, `3×`), összekapcsolt cellák (`🔗`), színkódolt címkék (`idle`, `walk`, `attack`) és Előre / Vissza / Oda-vissza lejátszás (`1..=120` FPS).

### 3. Valós idejű élő előnézet és teljes képernyős mód

- **Élő előnézet panel**: A vászon nagyításától/görgetésétől függetlenül játssza le az animációkat címkeszűréssel, sebességállítással, nagyítással/görgetéssel és szinkronizált hátterekkel (sötét/világos sakktábla, egyéni szín vagy bíbor `#FF00FF`).
- **Teljes képernyős sprite előnézet**: Zavartalan modális ablak a sziluett és az animáció időzítésének teljes képernyős ellenőrzéséhez (`Illesztés` / nagyítás).

### 4. Hagymahéj (Onion Skinning) és köztes képkockák generálása

- **Fejlett hagymahéj**: Független előző/következő képkocka-színezés, állítható átlátszatlanság-csökkenési görbék, hurok átfordulás az első és az utolsó képkocka között, valamint <kbd>Szóköz</kbd> gyorspillantás.
- **Köztes képkockák generálása (Kísérleti)**: Szintetizálj köztes képkockákat két kulcspóz között **4 mozgásalgoritmussal**:
  - **Pixeláramlás** (vektoros elmozdulási pályák),
  - **Koherens mozgás** (merev klaszterkövetés az egybefüggő sziluettek megőrzésével),
  - **Dither morfolás** (rendezett Bayer átmenet),
  - **Keresztáttűnés** (lágy alfa keverés),
  kétirányú / előre / vissza áramlási módokkal, aktív vagy összes réteg hatókörrel és interaktív előnézettel.

### 5. Referenciavázlat és a vázlat raszterizálása sprite-tá

- **Referenciaréteg**: Tölts be PNG, JPEG vagy WebP referenciákat alátét- vagy fedőrétegként nagyítással, eltolással, forgatással, átlátszatlansággal, `1:1 pixelek` kapcsolóval és palettához igazított pipettával.
- **Vázlat besütése sprite-tá**: Alakíts koncepciógrafikát vagy MI-képeket éles pixelsprite-okká **7 mintavételezési móddal** (*Domináns*, *Medián*, *Kontraszt prioritás*, *Maximális kroma*, *Gauss*, *Területi átlag*, *Középpont*), **10 dithering algoritmussal** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Kék zaj*, *Pásztázó vonalak*) körvonalvédelemmel, Chroma Key háttér-eltávolítással és kontraszt/telítettség hangolással.

### 6. Procedurális VFX- és animációgenerátorok

- **Tűz / VFX generátor**: Zökkenőmentesen ismétlődő tűz, füst és plazma előbeállításokkal, ditheringgel, szél/turbulencia csúszkákkal, `Akciópont` követéssel és egykattintásos új rétegre sütéssel.
- **Szövetfizika FX**: Animálj köpenyeket, zászlókat, lobogókat, hajat és szoknyákat 5 előbeállítással, közvetlenül az előnézeten elhelyezhető rögzítési pontokkal, szél-/hullám-/széllökés-fizikával, dinamikus redőárnyékolással, palettához igazítással és zökkenőmentes `4/6/8/12/16` képkockás huroksütéssel.
- **2.5D-fény- és textúramotor**: Automatikusan letört és festhető mélység-/domborzat-/dőléstérképek (`Kiemelt`, `Lapos`, `Mély`, `Izzás`, `Dőlés`), akár **4 húzható színes fényforrás** szigorúan az aktív palettára kvantálva, 5 procedurális mikrodomborzati textúra (`Kő`, `Fém`, `Fa`, `Tégla`, `Pikkelyek`), valamint zökkenőmentes `Statikus / Keringés / Pásztázás / Pulzálás` fényhurok-sütés.
- **Sprite-tal ütköző fizikai részecskegenerátor**: 6 előbeállítás (`Szikrák`, `Eső`, `Hó`, `Por`, `Nyálka`, `Parázs`), 4 kibocsátó (`Pont`, `Vonal`, `Kör`, `Sprite széle`), allépéses pixelütközés és felületi normális szerinti visszapattanás az átlátszatlan sprite-sziluettekről és a padlóról, 3 színű élettartam-átmenetek, palettához igazítás és zökkenőmentes huroksütés.
- **Stilizált pixelszöveg**: 3 beépített tiszta Rust pixelpontos bittérképes betűtípus (`Classic 5×7` teljes latin és cirill támogatással, `Compact 3×5`, `Bold 7×7`), 5 stíluskészlet (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), színátmenetek Bayer 2×2 ditheringgel, körvonalak, vetett árnyékok és opcionális hullámanimáció.
- **Procedurális animációgenerátorok**: Hozz létre *Találati felvillanást*, *Utóképet*, *Automatikus tétlenséget*, *Színciklust* és *Talajárnyékot* közvetlenül az atlaszba.
- **Csapásív-generátor**: Szintetizálj közelharci fegyveríveket állítható ívvel, vastagsággal és elhalványulással.
- **Eltolás átfordítással**: Told el a vászon pixeleit vízszintesen/függőlegesen átfordítással és élő előnézettel varratmentes csempék készítéséhez.

### 7. Precíz kijelölés, RotSprite és Scale2x

- **Kijelölő készlet**: Téglalap alakú kijelölés, scanline non-zero winding sokszög-lasszó, Varázspálca, Bővítés / Szűkítés / Keret (kör, négyzet, rombusz), Megfordítás, Törlés és képkockák közötti vágólap Másolás/Kivágás/Beillesztés.
- **Pixelbiztos transzformációk**: Tetszőleges szögű forgatás **RotSprite** vagy Legközelebbi szomszéd algoritmussal (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>), valamint **Scale2x** felnagyítás elmosódás nélkül.
- **Vászon ergonómia**: Alfa zárolása, ideiglenes vízszintes nézettükrözés (<kbd>Alt</kbd>+<kbd>F</kbd>), vonalzók és segédvonalak (<kbd>Ctrl</kbd>+<kbd>R</kbd>), valamint **8 irányú / átlós szimmetria** `3×3`, vízszintes és függőleges csempézett rajzolással.

### 8. Pixelszűrők, élő effektek és a Toll menü

- **Pixelszűrők**: Görbék (RGB + R/G/B csatornák), Poszterizálás, Színtelenítés (Rec.709 fényerő) és Folteltávolítás valós idejű előnézettel.
- **Élő effektek**: Színcsere (<kbd>Shift</kbd>+<kbd>R</kbd>) vászon-/palettapipettákkal, HSV színbeállítás (<kbd>Ctrl</kbd>+<kbd>U</kbd>), automatikus körvonal-generátor (külső/belső, kör/négyzet/rombusz illesztés), 3×3 konvolúciós mátrixok (Elmosás, Élesítés, Éldetektálás, Domborítás) és egykattintásos kósza képpontok törlése.
- **Toll menü (Kísérleti)**: Különválasztott felső menü a rajztábla nyomásérzékenységéhez (Méret / Átlátszatlanság), ecsetstabilizátorhoz és ecset-előbeállításokhoz.

### 9. Palettakezelés, karakterkinézetek és színátmenetek

- **25+ beépített paletta**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 és továbbiak.
- **Importálás és exportálás**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) és `.png` színminták.
- **Karakterkinézetek (palettacserék) és színátmenetek**: Adj meg elnevezett kinézeteket (Alapértelmezett, Arany, Árnyék stb.) azonnali teljes atlasz-átszínezéssel, palettára leképezéssel (ditheringgel) és automatikus 2 pontos színátmenet-generálással.

### 10. Okos atlaszcsomagolás, .aseprite kompatibilitás és játékmotor-export

- **Okos atlaszcsomagoló**: Üres margók levágása, kettő hatványai (POT) méretezés, szegélykiterjesztés (megszünteti a textúra-átszivárgást), **üres képkockák kihagyása** és **azonos képkockák egyszeri tárolása** a címkék és szeletek pontos megőrzésével.
- **Bináris `.aseprite` / `.ase` import és export**: Rétegek, csoportok, összekapcsolt cellák, keverési módok, képkockaidőtartamok, címkék és szeletek megőrzése (8 bites indexelt és RGBA).
- **Motor- és erőforrás-exportok**: Tiszta Rust **WebM videóexport** (`.webm` VP8 kódoló minőség/méret/FPS előbeállításokkal), Godot 4 `SpriteFrames` (`.tres`), szabványos sprite-lap JSON, animált `GIF`, animált `APNG`, Windows `.ico` / `.cur` (forgáspontokkal), PNG-sorozat `.zip` és **Kötegelt exportálás (.zip)** animációs címke, réteg vagy 9-Slice részek szerint.
- **Lap szeletelő és interaktív 9-Slice**: Automatikus képkockahatár-felismerés nyers lapokból és méretezhető 9-Slice felületi elemek tesztelése egykattintásos JSON-exporttal.

### 11. Klasszikus ergonómia, 35 téma, 37 nyelv és összeomlás-helyreállítás

- **Parancspaletta és egyéni gyorsbillentyűk**: Keress bármilyen műveletet a Parancspalettán, állítsd át a gyorsbillentyűket ütközésvédelemmel, és tekintsd meg az összes hozzárendelést a csoportosított egyképernyős Gyorsbillentyűk ablakban (<kbd>F1</kbd>).
- **Fókusz mód és több lap**: Rejtsd el az összes panelt a <kbd>Tab</kbd> billentyűvel, dolgozz egyszerre több projekten lapokon, és nyisd meg a legutóbbi fájlokat a kezdőképernyőről vagy a `Fájl → Legutóbbiak megnyitása` menüből.
- **35 téma és 37 nyelv**: Stúdió Sötét/Világos, Rendszer (automatikusan szinkronizáló világos idővonal), CRT terminálok és retró konzol/PC témák — mind WCAG AA kontraszt-ellenőrzött — valamint teljes anyanyelvi fordítás **37 nyelven**.
- **Automatikus mentés és vizuális előzmények**: 45 másodperces nem blokkoló háttérbeli automatikus mentés összeomlás-helyreállítással, atomikus kísérőmentések és Vizuális előzmények visszavonáshoz/újrahíváshoz.

### 12. Csempetérkép- és csempekészlet-stúdió (Tilemap & Tileset Studio)

- **Kétirányú rétegkonverzió**: Alakíts bármely pixelréteget `8×8`, `16×16`, `24×24` vagy `32×32` csempetérképpé, és süsd vissza pixelekké (az aktív vagy új rétegre) teljes Undo támogatással.
- **Élőben szinkronizált `Csempék` és `Pixelek` módok**: Helyezz el, törölj és vegyél fel csempéket `Tükrözés H`, `Tükrözés V` és `Forgatás 90°` transzformációkkal `Csempék` módban, vagy fess egyedi csempepixeleket `Pixelek` módban, hogy a teljes térkép összes példánya azonnal frissüljön.
- **Csempekészlet-optimalizálás és export**: Szűrd ki az ismétlődő csempéket a **Duplikátumok egyesítése** funkcióval (opcionálisan tükrözött/forgatott szimmetriák felismerésével), távolítsd el a nem használtakat a **Használatlanok eltávolítása** művelettel, másold ki a kompakt **Csempetérkép JSON**-t, vagy süsd az optimalizált **Csempekészlet-lapot** új rétegre.

### 13. Beépített asztali MCP-szerver (40 MI-ügynök eszköz és PNG-látás)

Az OniAnvil asztali verziói beépített helyi **Model Context Protocol (MCP)** szerverrel érkeznek (`Súgó → MCP-szerver (MI-ügynökök)...`), amellyel az MI kódoló- és grafikai ügynökök (Claude, Cursor, Antigravity és bármely MCP-kliens) biztonságosan megvizsgálhatják, rajzolhatják, animálhatják, szűrhetik és exportálhatják a nyitott sprite-projekteket.

- **Helyi és biztonságos**: Szigorúan a `127.0.0.1:7842/mcp` címhez kötődik (Streamable HTTP + JSON-RPC 2.0, `GET /health`), alapértelmezés szerint kikapcsolva, támogatja az opcionális **Bearer-token** hitelesítést, élő **Legutóbbi ügynöktevékenység** naplót jelenít meg, egykattintásos **MCP konfigurációs JSON másolása** gombot tartalmaz, háttérhidat futtat az ablak fókuszán kívüli működéshez, és minden módosító eszközt teljes **Undo/Redo** előzménybe csomagol.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategória | Darab | Megvalósított MCP-eszközök |
|:---|:---:|:---|
| **Projekt, navigáció és előzmények** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Látás és pixelvizsgálat** | 3 | `render_frame_png` *(base64 PNG képtartalom)*, `render_spritesheet_png` *(base64 PNG atlasz)*, `get_frame_pixels` |
| **Rajzprimitívek és pixelrács** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII palettaművészet)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Képkocka-műveletek és transzformációk** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Rétegek és keverés** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(láthatóság, átlátszatlanság, keverési mód, zárolás)*, `move_layer`, `merge_layer_down` |
| **Paletták** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Szűrők, procedurális FX és köztes képkockák** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Forgáspont, csatlakozók és export** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Vezérlés és gyorsbillentyűk

> [!NOTE]
> macOS rendszeren használd a **<kbd>Command (⌘)</kbd>** billentyűt mindenhol, ahol alább **<kbd>Ctrl</kbd>** szerepel.

| Gyorsbillentyű | Eszköz / Művelet | Leírás |
|:---|:---|:---|
| <kbd>B</kbd> | **Ceruza** | 1 px pontos rajzolás opcionális Pixelpontos móddal |
| <kbd>E</kbd> | **Radír** | Pixelek törlése átlátszóra |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipetta** | Szín mintavételezése a vászonról vagy referenciavázlatról |
| <kbd>G</kbd> | **Festékes vödör / Színátmenet** | Váltás a kitöltés és a raszteres színátmenet között |
| <kbd>L</kbd> | **Vonal** | Egyenes vonalak élő előnézettel és Shift rögzítéssel |
| <kbd>C</kbd> | **Görbe** | 3 kattintásos kvadratikus Bézier-görbe eszköz |
| <kbd>U</kbd> | **Téglalap** | Geometrikus téglalap és négyzet (körvonal/kitöltés) |
| <kbd>O</kbd> | **Ellipszis** | Geometrikus ellipszis és kör (körvonal/kitöltés) |
| <kbd>D</kbd> | **Dither ecset** | Sakktábla raszterminták festése |
| <kbd>S</kbd> | **Árnyékoló eszköz** | Inkrementális világosítás / sötétítés a palettán |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Szórópisztoly / Maszatolás / Szórás** | Pixelszóró, alfára biztonságos maszatolás és bélyegszórás |
| <kbd>M</kbd> | **Téglalap alakú kijelölés** | Téglalap terület kijelölése menetelő hangyákkal |
| <kbd>Q</kbd> | **Lasszó kijelölés** | Szabadkézi sokszög-kijelölés |
| <kbd>W</kbd> | **Varázspálca** | Összefüggő színterületek kijelölése |
| <kbd>P</kbd> | **Forgáspontok** | Sprite origó és akciópontok elhelyezése |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Fókusz mód / Nézet tükrözése** | Oldalsó panelek elrejtése (<kbd>Tab</kbd>) vagy vászon tükrözése (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Színek felcserélése** | Előtér- és háttérszín felcserélése |
| <kbd>[</kbd> / <kbd>]</kbd> | **Ecsetméret** | Ecsetméret csökkentése / növelése (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Másolás** | Kijelölt pixelek másolása a vágólapra |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Kivágás** | Kijelölt pixelek kivágása a vágólapra |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Beillesztés** | Vágólap pixeleinek beillesztése az aktív képkockába |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Törlés** | Aktív kijelölés pixeleinek törlése |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Összes kijelölése** | Összes pixel kijelölése az aktív képkockán |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Kijelölés megszüntetése** | Aktív kijelölési maszk törlése |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Kijelölés megfordítása** | Aktív kijelölési maszk megfordítása |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Képkocka megkettőzése** | Aktív képkocka duplikálása az idővonalon |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Vászonméret** | 9 pontos horgonyos vászonátméretezés megnyitása |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Lejátszás / Szünet** | Animáció lejátszásának kapcsolása az idővonalon |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Színcsere** | Színcsere ablak megnyitása élő előnézettel |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Színbeállítás** | HSV árnyalat, telítettség és kontraszt ablak |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Tetszőleges forgatás** | Szabad szögű forgatás ablak (RotSprite) |
| <kbd>Space</kbd> + Húzás / Középső gomb | **Vászon mozgatása** | Sima végtelen görgetés a vásznon |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Görgő / <kbd>+</kbd> / <kbd>-</kbd> | **Nagyítás** | Pixelpontos nagyítás az egérkurzor körül |
| <kbd>1</kbd> / <kbd>2</kbd> | **Nézetmód** | Váltás Képkocka mód (<kbd>1</kbd>) és Atlasz mód (<kbd>2</kbd>) között |
| <kbd>F</kbd> | **Képernyőhöz igazítás** | Aktív képkocka középre igazítása |
| <kbd>F1</kbd> | **Súgó** | Gyorsbillentyűk ablak megnyitása |

---

## Kezdés

### Előre fordított binárisok

Töltsd le az előre fordított, önálló binárisokat a **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** oldalról, vagy telepítsd az **[itch.io](https://rbm13s.itch.io/onianvil)** segítségével:

- **Windows**: Töltsd le az `OniAnvil-1.5.0-windows-x86_64.zip` fájlt, csomagold ki, és kattints duplán az `OniAnvil.exe` fájlra.
- **Linux**: Töltsd le az `OniAnvil-1.5.0-linux-x86_64.tar.gz` (hordozható) csomagot, vagy telepítsd az `onianvil_1.5.0_amd64.deb` Debian/Ubuntu csomagot:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Töltsd le az `OniAnvil-1.5.0-macos-universal.zip` fájlt, csomagold ki, és húzd az `OniAnvil.app` alkalmazást az Alkalmazások (Applications) mappába. Az univerzális bináris natívan fut Apple Silicon (M1/M2/M3/M4) és Intel Mac gépeken is.
- **Web**: Futtasd közvetlenül a böngészőben telepítés nélkül: **[WebAssembly alkalmazás indítása](https://rbm13s.github.io/OniAnvil/app/?lang=hu)**.
  > [!WARNING]
  > A WebAssembly (böngészős) verzió **Kísérleti** státuszú. A böngésző homokozó-korlátozásai, a WebGL/WebGPU eltérések és a vágólap-korlátozások miatt apróbb grafikai hibák vagy teljesítménybeli szűk keresztmetszetek fordulhatnak elő a natív asztali verzióhoz képest. Éles munkához erősen ajánlott a natív asztali verzió használata.

---

### Fordítás forráskódból

#### Előfeltételek
- **Rust eszközkészlet**: Telepítsd a Rustot (ajánlott 1.88+) a [rustup.rs](https://rustup.rs/) oldalról:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux fordítási függőségek** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Natív asztali verzió fordítása és futtatása
```bash
# Tároló klónozása
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Tesztek futtatása
cargo test

# Optimalizált kiadás fordítása és futtatása
cargo run --release
```

#### 2. WebAssembly verzió fordítása (Trunk segítségével)
```bash
# wasm32 cél és Trunk telepítése
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Helyi fejlesztői szerver indítása
trunk serve

# Optimalizált fájlok építése a docs/app/ mappába
./build_wasm.sh        # Linux/macOS
./build_wasm.ps1       # Windows PowerShell
```

---

## Fájlformátum és kísérő architektúra

Az OniAnvil kerüli a zárt bináris formátumokat. Minden projekt két tiszta, verziókezelhető fájlból áll:

```
my_character/
├── my_character.png            # Szabványos PNG sprite-lap atlasz (bármely motorban megnyitható)
└── my_character.onianvil.json  # Kísérő metaadat-fájl
```

Az `.onianvil.json` tárolja:
- A vászonrács beállításait: képkocka méretei, oszlopszám, képkockaszám.
- A réteghierarchiát: sávnevek, átlátszatlanság, láthatóság, zárolás, csoportok, keverési módok és vágómaszkok.
- Az animációs címkéket: név, kezdő/záró képkocka indexek, lejátszási irány (Előre, Vissza, Oda-vissza), képkocka-időtartamok.
- A palettadefiníciókat: aktív színek, elnevezett kinézetek, aktív kinézet indexe.
- A referenciavázlat állapotát: kép elérési útja, méretarány, eltolás, forgatás, átlátszatlanság, rétegmód.
- A forgáspontokat: egyéni akciópontok, fegyverhorgonyok és ütközési középpontok.

---

## Közreműködés és köszönetnyilvánítás

A közreműködéseket, hibajelentéseket és funkciójavaslatokat szívesen fogadjuk!
1. Készíts Forkot a GitHubon.
2. Hozz létre egy funkcióágat: `git checkout -b feature/my-new-feature`.
3. Véglegesítsd a változtatásokat: `git commit -am 'Add new pixel tool'`.
4. Töltsd fel az ágat: `git push origin feature/my-new-feature`.
5. Nyiss egy Pull Requestet.

### Köszönetnyilvánítás
- A kezdő demó sprite-ot (**"Cat 2D Pixel Art"**) **xzany** készítette ([itch.io projektoldal](https://xzany.itch.io/cat-2d-pixel-art)).
- A nagyszerű **[egui](https://github.com/emilk/egui)** GUI-könyvtárral és a **[wgpu](https://wgpu.rs/)** grafikai ökoszisztémával készült.
- A felületi ikonokat a **[Font Awesome Free](https://fontawesome.com)** biztosítja (@fontawesome: ikonok CC BY 4.0, betűtípusok SIL OFL 1.1, kód MIT licenc).
- A beépített retró paletták között szerepelnek **DawnBringer** (Richard Fhager) **DB8**, **DB16** és **DB32** palettái ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)), valamint a klasszikus **Windows 95 (256)** paletta.

---

## Licenc és felelősségkizárás

Ez a projekt az **[MIT licenc](../LICENSE)** alatt érhető el. Szabadon használhatod, módosíthatod, terjesztheted és integrálhatod az OniAnvilt kereskedelmi és személyes játékfejlesztési munkafolyamatokba.

### Szavatosság és felelősség korlátozása
> [!IMPORTANT]
> Az **OniAnvil** **ingyenesen**, **„AHOGY VAN”** („AS IS”) és **„AHOGY ELÉRHETŐ”** („AS AVAILABLE”) alapon kerül terjesztésre, bármilyen kifejezett vagy hallgatólagos szavatosság nélkül.
>
> A szerző(k), szerzői jogtulajdonosok vagy közreműködők semmilyen körülmények között nem vonhatók felelősségre semmilyen közvetlen, közvetett, véletlenszerű, különleges vagy következményes kárért (beleértve az adatvesztést, fájlsérülést, hardverhibát, elmaradt hasznot vagy üzletmenet-megszakadást), amely a szoftver használatából vagy használhatatlanságából ered, még akkor sem, ha az ilyen károk lehetőségére előzetesen figyelmeztették őket. A programot kizárólag saját felelősségedre használod.
