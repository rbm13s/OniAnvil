<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Pikslikunsti ja sibulakoore animatsioonistuudio mänguvalmis sprite-lehtedele**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klassikaline-ergonoomia-35-teemat-37-keelt-ja-krahhitaastus)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#alustamine)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=et)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Proovi OniAnvili brauseris (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=et)** *(⚠️ Eksperimentaalne versioon: võib sisaldada WebGL/WASM piiranguid ja vigu)* • **[🌐 Ametlik dokumentatsiooni veebileht](https://rbm13s.github.io/OniAnvil/et.html)**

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
**Eesti** •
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

## Sisukord

- [Sissejuhatus](#sissejuhatus)
- [Põhisambad lühidalt](#p%C3%B5hisambad-l%C3%BChidalt)
- [Ekraanipildid ja visuaalne ringkäik](#ekraanipildid-ja-visuaalne-ringk%C3%A4ik)
- [Põhjalik tööriistade viide (18 tööriista)](#p%C3%B5hjalik-t%C3%B6%C3%B6riistade-viide-18-t%C3%B6%C3%B6riista)
- [Funktsionaalne dokumentatsioon](#funktsionaalne-dokumentatsioon)
  - [1. Atlas-keskne arhitektuur ja lukustusvaba salvestus](#1-atlas-keskne-arhitektuur-ja-lukustusvaba-salvestus)
  - [2. Kihirühmad, 16 segamisrežiimi, lõikemaskid ja ajajoon](#2-kihir%C3%BChmad-16-segamisre%C5%BEiimi-l%C3%B5ikemaskid-ja-ajajoon)
  - [3. Reaalajas eelvaade ja täisekraanirežiim](#3-reaaliajas-eelvaade-ja-t%C3%A4isekraanire%C5%BEiim)
  - [4. Sibulakoore kiht ja vahekaadrite genereerimine](#4-sibulakoore-kiht-ja-vahekaadrite-genereerimine)
  - [5. Eskiisi aluskiht ja eskiisi rasterdamine spraidiks](#5-eskiisi-aluskiht-ja-eskiisi-rasterdamine-spraidiks)
  - [6. Protseduurilised VFX- ja animatsioonigeneraatorid](#6-protseduurilised-vfx--ja-animatsioonigeneraatorid)
  - [7. Täpne valik, RotSprite ja Scale2x](#7-t%C3%A4pne-valik-rotsprite-ja-scale2x)
  - [8. Pikslifiltrid, reaalajas efektid ja Sule menüü](#8-pikslifiltrid-reaalajas-efektid-ja-sule-men%C3%BC%C3%BC)
  - [9. Paletihaldus, tegelaste nahad ja värvigradientid](#9-paletihaldus-tegelaste-nahad-ja-v%C3%A4rvigradientid)
  - [10. Nutikas atlaste pakkimine, .aseprite ühilduvus ja eksport mängumootoritesse](#10-nutikas-atlaste-pakkimine-aseprite-%C3%BChilduvus-ja-eksport-m%C3%A4ngumootoritesse)
  - [11. Klassikaline ergonoomia, 35 teemat, 37 keelt ja krahhitaastus](#11-klassikaline-ergonoomia-35-teemat-37-keelt-ja-krahhitaastus)
  - [12. Paanikaardi ja paanikomplekti stuudio (Tilemap & Tileset Studio)](#12-paanikaardi-ja-paanikomplekti-stuudio-tilemap--tileset-studio)
  - [13. Sisseehitatud töölaua MCP-server (40 AI-agendi tööriista ja PNG-nägemine)](#13-sisseehitatud-t%C3%B6%C3%B6laua-mcp-server-40-ai-agendi-t%C3%B6%C3%B6riista-ja-png-n%C3%A4gemine)
- [Juhtnupud ja kiirklahvid](#juhtnupud-ja-kiirklahvid)
- [Alustamine](#alustamine)
  - [Valmis binaarfailid](#valmis-binaarfailid)
  - [Lähtekoodist kompileerimine](#l%C3%A4htekoodist-kompileerimine)
- [Failivorming ja kaaslase arhitektuur](#failivorming-ja-kaaslase-arhitektuur)
- [Panustamine ja tänuavaldused](#panustamine-ja-t%C3%A4nuavaldused)
- [Litsents ja vastutuse välistamine](#litsents-ja-vastutuse-v%C3%A4listamine)

---

## Sissejuhatus

**OniAnvil** (*sõnadest **Oni**on-Skinning + **Anvil** Sprite Forge*) on kiire, avatud lähtekoodiga pikslikunsti ja spraidianimatsiooni stuudio, mis on kirjutatud Rustis. See töötab natiivselt riistvarakiirendusega (`wgpu`) Windowsis, Linuxis ja macOS Universal platvormil ning ilma paigalduseta kaasaegsetes brauserites WebAssembly (`glow`) kaudu.

Enamik spraidiredaktoreid käsitleb animatsioone eraldiseisvate kihtidena, mida tuleb enne mängumootorisse viimist ühendada, lõigata ja uuesti pakkida. **OniAnvil töötab atlas-keskselt:** sprite-lehe tekstuur (`atlas_rgba`) on peamine tõeallikas. Kaadrid, kihirühmad, segamisrežiimid, animatsioonisildid, 9-Slice veerised ja mängupunktid püsivad atlasega alati sünkroonis.

## Põhisambad lühidalt

- **Klassikaline, häiringuvaba liides**: Tuttav tööruum (18 ikoonipõhist tööriista vasakul, lõuend keskel, reaalajas eelvaade ja palett paremal, mitmerajaline ajajoon all), <kbd>Tab</kbd> fookusrežiim, otsitav **Käsipalett** ja täielik kiirklahvide ümbermääramine konfliktide tuvastamisega.
- **Kiire, kerge ja kõikjal kättesaadav**: Kohene natiivne Rusti käivitus, inkrementaalne pikslitäpne joonistamine, **Windows / Linux (`.tar.gz` & `.deb`) / macOS Universal / Brauser (WASM)**, **37 emakeelset tõlget** ja **35 WCAG AA kontrollitud teemat**.
- **Sibulakoore kiht ja vahekaadrid**: Mitmekaadriline kummituspilt (eelmise/järgmise kaadri toonimine, läbipaistmatuse hääbumine, tsükli ülekandumine) koos **4 kaadrite interpoleerimisrežiimiga** (*Pikslivool*, *Sidus liikumine*, *Puidersulatus*, *Ristlahustumine*).
- **Eskiisi aluskiht ja paindlik rasterdaja**: Joonista PNG/JPEG/WebP viitepiltide peale (`1:1 pikslid`, skaala, pööre, läbipaistmatus) või muuda kontseptsiooni-/AI-kunst teravateks pikslispraitideks, kasutades **7 valimirežiimi**, **10 puidri algoritmi** ja Chroma Key taustaeemaldust.
- **Protseduurilised VFX-, 2.5D-valgustuse ja füüsikageneraatorid**: Sujuvalt tsükeldav **Tule / VFX generaator** (tegevuspunktide jälgimisega), **Kangafüüsika FX**, **2.5D-valguse ja tekstuuri mootor** (maalitavad sügavus-/hõõgumis-/kaldekaardid ja kuni 4 paletile joondatud värvilist valgust), **Spraidiga põrkuvad füüsikaosakesed**, **Stiliseeritud pikslitekst**, **Löögi kaar**, *Tabamuse sähvatus*, *Järelkujutis*, *Automaatne jõudeolek*, *Värvitsükkel*, *Maapinna vari* ja reaalajas eelvaatega **Nihe mähkimisega**.
- **Paanikaardi ja paanikomplekti stuudio (Tilemap & Tileset Studio)**: Teisenda pikslikihid paanikaartideks ja tagasi, lülitu `Paanid` / `Pikslid` režiimide vahel (paani pikslite muutmine värskendab kõiki eksemplare reaalajas), peegelda ja pööra paanipintsleid (`H`/`V`/`90°`), eemalda duplikaadid (`Ühenda duplikaadid` sümmeetriatuvastusega, `Eemalda kasutamata`) ning ekspordi paanikomplekti lehtedena või JSON-vormingus.
- **Pro-tasemel kihipakk, `.aseprite` ühilduvus ja WebM-eksport**: Pesastatud **kihirühmad**, **16 segamisrežiimi**, **lõikemaskid**, kaadripõhine **lahtri läbipaistmatus**, binaarne `.aseprite` / `.ase` **import ja eksport**, puhtalt Rustis loodud **WebM-videoeksport**, nutikas atlaste dubleerimise eemaldamine, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` ja pakett-eksport `.zip`.
- **Sisseehitatud töölaua MCP-server (40 AI-tööriista)**: Kohalik `127.0.0.1:7842/mcp` Model Context Protocol server **40 tööriista**, **PNG-nägemise**, taustasilla, valikulise Bearer-tõendi autentimise ja täieliku Undo/Redo toega, et AI-agendid (Claude, Cursor, Antigravity) saaksid spraite turvaliselt vaadata, joonistada, animeerida ja eksportida.
- **Sisseehitatud turvalisus**: Mitteblokeeriv **45-sekundiline taustal automaatsalvestus** krahhitaastusega, atomaarsed `.png` + `.onianvil.json` salvestused, mitme vahekaardi dokumendid ja **Visuaalne ajalugu** tagasivõtmiseks/uuesti tegemiseks.

---

## Ekraanipildid ja visuaalne ringkäik

> 🎬 **Vaata videodemosid veebis:** Kõigi 8 töövoo, tööriista ja generaatori demo interaktiivsed HTML5-mängijad on saadaval aadressil **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (või otse kaustas [`docs/video/`](video)):
> [Töövoog ja sibulakoor](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Küpseta eskiis spraidiks](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Vahekaadrite loomine](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Tule VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Löögi kaar](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Protseduurilised animatsioonid](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 paanimine ja sümmeetria](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézier kõver](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Põhilõuend ja stuudio tööruum
*Kõrge jõudlusega pikslitööruum riistvarakiirendusega vaateava, mitmerajalise ajajoone, reaalajas eelvaate, paletivärvide ja täpsete tööriistaribadega.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil põhitööruum (tume)" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil põhitööruum (hele)" width="950" />
</p>

<br/><br/>

### 2. Mitmerajaline animatsiooni ajajoon
*Mittelineaarne mitmerajaline ajajoon virnastatud kihiradadega (`V1, V2...`), lingitud kaadrilahtritega (`🔗`), kestuskordajatega ja värvikoodiga animatsioonisiltidega.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil mitmerajaline ajajoon" width="950" />
</p>

<br/><br/>

### 3. Täppistööriistad ja toiminguriba
*Täielik 18 tööriistaga joonistuskomplekt 1- ja 2-veerulise ikoonipõhise dokiga (`34×28` ikooninupud vihjetega) ning selge kontekstiriba pintsli suuruse, pikslitäpsuse, alfa lukustamise, sümmeetria (horisontaalne, vertikaalne, neljakordne, diagonaalne, 8×) ja vaaterežiimide jaoks.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil toiminguriba" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil 2-veeruline tööriistapaneel" />
</p>

<br/><br/>

### 4. Reaalajas animatsiooni eelvaade ja täisekraanirežiim
*Spetsiaalne reaalajas taasesituse dokk siltide filtreerimise, tagurpidi/edasi-tagasi režiimide, muudetava FPS-i, suumi/kerimise ning piiratud täisekraani eelvaate aknaga (`Mahuta` / suum).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil reaalajas eelvaade" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil reaalajas eelvaate suum" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Täisekraani spraidi eelvaade" />
</p>

<br/><br/>

### 5. Paletihaldus, vahetused ja värvigradientid
*Põhjalik värvimootor esi-/taustavärvide kastide, automaatse kahepunktilise värvigradienti loomise ja nimetatud paletinahkade vahetusega.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil palett ja värvivahetused" />
</p>

<br/><br/>

### 6. Viiteeskiisi jälgimine ja täiustatud „Küpseta eskiis spraidiks”
*Laadi kontseptsioonieskiise või fotosid alus-/pealiskihina teisendusjuhtide, nutika paletile lukustuva värvivaliku ja mitmekaadrilise sibulakoore kihiga.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil eskiis ja sibulakoor" />
</p>

<br/>

#### Küpseta eskiis spraidiks (kontseptsiooni- ja AI-kunsti rasterdaja)
*Teisenda viiteeskiisid ja AI-kunst otse teravateks pikslispraitideks 7 täpse valimialgoritmi (Domineeriv, Mediaan, Kontrasti prioriteet, Maksimaalne kroma, Gaussi, Ala keskmine, Keskpunkt), 10 puidrirežiimi (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Sinine müra, Skaneerimisjooned) koos kontuurikaitsega ning Chroma Key taustaeemaldusega (toetab nii pikseldunud spraidi kui algse eskiisi proovivõttu).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Küpseta eskiis spraidiks dialoog" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Küpseta eskiis reaalajas eelvaade" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Valimirežiimid" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 puidrirežiimi" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Taustaeemaldus ja värviseaded" />
</p>

<br/><br/>

### 7. Pöörde- ja kokkupõrke tegevuspunktid
*Määra spraidi pöördepunkt ja kohandatud nimetatud mängupunktid (relvaankrud, mürsu lähtekohad, pea, sammud) interaktiivsete lõuendikäepidemete abil.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil pöörde- ja tegevuspunktid" />
</p>

<br/><br/>

### 8. Spraidilehe viilutaja, 9-Slice skaleerija ja interaktiivne 9-Slice eelvaade
*Automaatne spraidipiiride tuvastus, 9-Slice kasutajaliidese veeriste seadistamine ning interaktiivne 9-Slice suuruse muutmise eelvaade ühe klõpsuga JSON-kopeerimisega.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil lehe viilutaja" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Slice seadistaja" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktiivne 9-Slice eelvaade" />
</p>

<br/><br/>

### 9. Reaalajas pildiefektid ja pikslifiltrid (eelvaatega)
*Kõik efektidialoogid sisaldavad reaalajas lõuendi eelvaadet, interaktiivseid pipette, Kõverate/Posteriseerimise/Küllastuse eemaldamise/Täpieemalduse pikslifiltreid ja mittepurustavat tühistamist.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Pikslifiltrid" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Kontuurigeneraator" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Asenda värv" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Toon, küllastus ja kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Maatriksfilter" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Vastenda paletile" />
</p>

<br/><br/>

### 10. Protseduurilised VFX- ja animatsioonigeneraatorid
*Loo sujuvalt tsükeldavat tuld, suitsu ja plasmat tegevuspunktide jälgimisega, Tabamuse sähvatust / Järelkujutist / Automaatset jõudeolekut / Värvitsüklit / Maapinna varju, Löögi kaari ja reaalajas eelvaatega Nihet mähkimisega.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Tule / VFX generaator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Protseduurilised animatsioonigeneraatorid" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Löögi kaare generaator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Nihe mähkimisega" />
</p>

<br/><br/>

### 11. Lõuendi ruudustik ja taustarežiimid
*Lülitu sujuvalt piksliruudustiku, paaniruudustiku, tumeda malelaua, heleda malelaua ja kohandatud ühevärvilise tausta vahel.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Ruudustik ja tume malelaud" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Hele malelaud" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Kohandatud ühevärviline taust" />
</p>

<br/><br/>

### 12. Uue projekti loomise viisard
*Seadista projekti lõuendi mõõtmed, kaadrid ja veergude ruudustik ning vali käivitamisel enam kui 20 autentse retropaleti hulgast.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Uue projekti viisard" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Uue projekti paletid" />
</p>

<br/><br/>

### 13. 35 autentset retro- ja modernset teemat
*Sisaldab DaisyUI-stiilis värvitäppe, kompaktset keritavat rippmenüüd, tumedat/heledat stuudiot, CRT merevaigu-/rohe-/tsüaanfosforit, retrokonsole (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) ja disaineriteemasid.*
<p align="center">
  <img src="screenshots/themes.png" alt="Teemade menüü" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT merevaigu teema" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX teema" />
</p>

<br/><br/>

### 14. Menüüsüsteem, Käsipalett ja seadistatavad kiirklahvid
*Kompaktsed ikoonidega joondatud ülamenüüd (`Fail`, `Redigeeri`, `Valik`, `Filtrid`, `Sulg`, `Genereeri`, `Vaade`, `Keel`, `Abi`), otsitav Käsipalett, täielik kiirklahvide kohandamine konfliktikaitsega ja rühmitatud ühe ekraani kiirklahvide spikker.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Fail menüü" />
  <img src="screenshots/edit_menu.png" alt="Redigeeri menüü" />
  <img src="screenshots/select_menu.png" alt="Valik menüü" />
  <img src="screenshots/filters_menu.png" alt="Filtrid menüü" />
  <img src="screenshots/pen_menu.png" alt="Sulg menüü (Eksperimentaalne)" />
  <img src="screenshots/generate_menu.png" alt="Genereeri menüü" />
  <img src="screenshots/view_menu.png" alt="Vaade menüü" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Käsipalett" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Seadista kiirklahve" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Kiirklahvide spikri aken" />
</p>

<br/><br/>

### 15. 9-punktiline lõuendi suuruse muutmine (ankruga kinnitamine)
*Interaktiivne 9-punktiline ankruruudustik (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) lõuendi laiendamiseks või kärpimiseks, hoides pikslisisu kinnitatuna mis tahes nurga või keskosa külge.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9-punktiline lõuendi suuruse muutmine" />
</p>

<br/><br/>

### 16. Animatsiooni vahekaadrite loomine ja liikumissüntees
*Sünteesi vahekaadrid kahe võtmekaadri vahel 4 spetsiaalse liikumisalgoritmiga (Pikslivool, Sidus liikumine, Puidersulatus, Ristlahustumine) koos reaalajas eelvaatega.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Vahekaadrite generaatori dialoog" />
</p>

</div>

---

## Põhjalik tööriistade viide (18 tööriista)

OniAnvil sisaldab 18 täppistööriista joonistamiseks, pintslitööks, kujunditeks, valikuks ja metaandmeteks. Ikoonid on renderdatud avatud lähtekoodiga **Font Awesome Free** ikoonipaketiga *(Ikoonid: CC BY 4.0, Fondid: SIL OFL 1.1)*.

| Tööriist | Ikoon | Kiirklahv | Pintsli suurus | Pikslitäpne | Kirjeldus |
|:---|:---:|:---:|:---:|:---:|:---|
| **Pliiats** | ✏️ | <kbd>B</kbd> | 1..32 px | Jah | Peamine joonistustööriist inkrementaalse **Pikslitäpse** nurgapuhastusega, kohandatud valikupintslitega (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) ja templi pööramisega. |
| **Kustutuskumm** | 🧹 | <kbd>E</kbd> | 1..32 px | Jah | Kustutab pikslid läbipaistvaks (`[0, 0, 0, 0]`), toetab Pikslitäpsust 1 px juures ja paremklõpsuga värvi asendamist. |
| **Pipett** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Ei | Vasak klõps võtab esiplaani värvi; parem klõps võtab taustavärvi lõuendilt, kihtidelt või viiteeskiisilt. |
| **Täiteämber** | 🪣 | <kbd>G</kbd> | — | Ei | Järjekorrapõhine BFS-täitmine seadistatava värvitolerantsiga (`0..=255`) ja valikupiiridega. |
| **Värviüleminek** | 🌈 | <kbd>G</kbd> *(lüliti)* | — | Ei | Lineaarne, radiaalne ja nurgaüleminek esiplaani ja taustavärvi vahel eelseadete ja Bayeri puidri valikutega. |
| **Joon** | 📏 | <kbd>L</kbd> | 1..16 px | Ei | Bresenhami sirgjoone tööriist reaalajas eelvaate ja <kbd>Shift</kbd> 45°/90° teljelukuga. |
| **Kõver** | 〰️ | <kbd>C</kbd> | 1..16 px | Jah | 3-klõpsuline ruut-Bézier' kõver (Pikslitäpsus toetatud 1 px juures). |
| **Ristkülik** | ⬜ | <kbd>U</kbd> | 1..16 px | Ei | Kontuuriga või täidetud ristkülikud. Hoia all <kbd>Shift</kbd> 1:1 ruudu jaoks. |
| **Ellips** | ⭕ | <kbd>O</kbd> | 1..16 px | Ei | Keskpunkti ellipsid ja ringid. Hoia all <kbd>Shift</kbd> täiusliku ringi jaoks. |
| **Puiderpintsel** | 🏁 | <kbd>D</kbd> | 1..32 px | Ei | Maalib vahelduvaid malelauamustreid esiplaani ja taustavärvi vahel. |
| **Varjutustööriist** | 🌓 | <kbd>S</kbd> | 1..32 px | Ei | Inkrementaalne heledamaks (Dodge) ja tumedamaks (Burn) varjutamine aktiivse paleti värviüleminekutes. |
| **Pihusti** | 💨 | <kbd>Y</kbd> | 1..32 px | Ei | Juhuslikustatud pikslipihusti reguleeritava tiheduse/raadiuse ja paanitud mähkimise toega. |
| **Määrimine** | 👆 | <kbd>K</kbd> | 1..32 px | Ei | Eelmullitud alfadele ohutu pikslimäärimine ilma tumedate servarantideta. |
| **Hajutus** | ✨ | <kbd>J</kbd> | 1..32 px | Ei | Hajutab pintslitäppe või püütud kohandatud templeid juhusliku nihke ja pööramisega. |
| **Ristkülikukujuline valik** | ⬚ | <kbd>M</kbd> | — | Ei | Ristkülikukujuline valik animeeritud liikuvate sipelgatega, Lisa/Lahuta/Lõika muutjatega ja lohistamisega. |
| **Lassovalik** | ➰ | <kbd>Q</kbd> | — | Ei | Vabakäe hulknurkne lasso kaadriga piiratud non-zero winding täitega ka ristuvatel silmustel. |
| **Võlusau** | 🪄 | <kbd>W</kbd> | — | Ei | Külgnev või globaalne sama värvi valik reguleeritava RGB-tolerantsiga. |
| **Pöörde- ja tegevuspunktid** | 🎯 | <kbd>P</kbd> | — | Ei | Spraidi lähtepunkti (`0..=fw`, `0..=fh`) ja nimetatud mängupunktide (`relv`, `pea`, `kiirgur` jne) interaktiivne paigutus. |

---

## Funktsionaalne dokumentatsioon

### 1. Atlas-keskne arhitektuur ja lukustusvaba salvestus

OniAnvilis esindab peamine tekstuuratlas (`atlas_rgba`) tegelikku sprite-lehe tekstuuri nii, nagu mängumootor selle laadib:
- **Kaadrirežiim (`1`)**: Keskendub ühele aktiivsele animatsioonikaadrile, uuendades selle lahtrit atlases koheselt.
- **Atlaserežiim (`2`)**: Kuvab kogu sprite-lehe ruudustiku ülevaateks ja paketttöötluseks.
- **Kahe faili kaaslasarhitektuur**: Projektid salvestatakse tavalise kadudeta `.png` sprite-lehena ja kerge `.onianvil.json` kõrvalfailina, mis salvestab kihirühmad, segamisrežiimid, sildid, kestuskordajad, pöördepunktid, 9-Slice veerised ja paletinahad.
- **9-punktiline lõuendi suuruse muutmine, ruudustiku uuesti määramine ja automaatne kärpimine**: Laienda või kärbi lõuendit ankurdatuna mis tahes 9 punkti külge (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), määra ruudustik uuesti või kärbi tühjad ääred menüüst `Redigeeri`.

### 2. Kihirühmad, 16 segamisrežiimi, lõikemaskid ja ajajoon

Alumine ajajoon ühendab NLE-stiilis kaadrirajad profitaseme komposiitjuhtidega:
- **Kihirühmad ja hierarhia**: Korralda kihid kokkupandavatesse kaustadesse taande/väljaaste nuppudega.
- **16 segamisrežiimi, lõikemaskid ja lahtri läbipaistmatus**: Komponeeri režiimidega Tavaline, Korrutamine, Ekraan, Ülekate, Tumendamine, Helendamine, Värviheledus, Värvitumedus, Kõva valgus, Pehme valgus, Erinevus, Välistamine, Toon, Küllastus, Värv ja Heledus; lõika kihid alumise kihi järgi; ja reguleeri kaadripõhist lahtri läbipaistmatust radu dubleerimata.
- **Raja ja kaadri juhtnupud**: Nähtavus, muutmislukk, allapoole ühendamine, kestuskordajad (`2×`, `3×`), lingitud lahtrid (`🔗`), värvikoodiga animatsioonisildid (`idle`, `walk`, `attack`) ning Edasi / Tagasi / Edasi-tagasi taasesitus (`1..=120` FPS).

### 3. Reaalajas eelvaade ja täisekraanirežiim

- **Reaalajas eelvaate dokk**: Esitab animatsioone sõltumata lõuendi suumist/panoraamimisest siltide filtreerimise, kiiruse muutmise, suumi/kerimise ja sünkroonitud taustadega (tume/hele malelaud, kohandatud värv või magenta `#FF00FF`).
- **Täisekraani spraidi eelvaade**: Häiringuvaba modaalaken silueti ja animatsiooni ajastuse kontrollimiseks täisekraanil (`Mahuta` / suum).

### 4. Sibulakoore kiht ja vahekaadrite genereerimine

- **Täiustatud sibulakoore kiht**: Eelmise/järgmise kaadri sõltumatu toonimine, seadistatavad läbipaistmatuse hääbumiskõverad, tsükli ülekandumine esimese ja viimase kaadri vahel ning <kbd>Tühik</kbd>-kiirpilk.
- **Vahekaadrite genereerimine (Eksperimentaalne)**: Sünteesi vahekaadrid kahe võtmekaadri vahel **4 liikumisalgoritmiga**:
  - **Pikslivool** (vektornihke trajektoorid),
  - **Sidus liikumine** (jäikade klastrite jälgimine tahkete siluettide säilitamisega),
  - **Puidersulatus** (korrapärane Bayeri üleminek),
  - **Ristlahustumine** (sujuv alfa segamine),
  kahesuunalise / edasi / tagasi suunarežiimi, aktiivse või kõigi kihtide ulatuse ja interaktiivse eelvaatega.

### 5. Eskiisi aluskiht ja eskiisi rasterdamine spraidiks

- **Viitekiht**: Laadi PNG-, JPEG- või WebP-viiteid alus- või pealiskihina suumi, nihke, pööramise, läbipaistmatuse, `1:1 pikslid` lüliti ja paletile lukustuva pipetiga.
- **Küpseta eskiis spraidiks**: Teisenda kontseptsioonikunst või AI-pildid teravateks pikslispraitideks **7 valimirežiimi** (*Domineeriv*, *Mediaan*, *Kontrasti prioriteet*, *Maksimaalne kroma*, *Gaussi*, *Ala keskmine*, *Keskpunkt*), **10 puidri algoritmi** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Sinine müra*, *Skaneerimisjooned*) koos kontuurikaitsega, Chroma Key taustaeemaldusega ning kontrasti/küllastuse häälestamisega.

### 6. Protseduurilised VFX- ja animatsioonigeneraatorid

- **Tule / VFX generaator**: Sujuvalt tsükeldav tuli, suits ja plasma eelseadete, puidri, tuule/turbulentsi liugurite, `Tegevuspunkti` kiirguri jälgimise ja ühe klõpsuga uuele kihile küpsetamisega.
- **Kangafüüsika FX**: Animeeri keepid, lipud, vimplid, juuksed ja seelikud 5 eelseadega, interaktiivse kinnituspunktide paigutamisega otse eelvaates, tuule-/laine-/iilifüüsika, dünaamilise voldivarjutuse, paletile lukustamise ja sujuva `4/6/8/12/16`-kaadrilise tsükli küpsetamisega.
- **2.5D-valguse ja tekstuuri mootor**: Automaatselt faasitud ja maalitavad sügavus-/reljeef-/kaldekaardid (`Kõrgem`, `Tasane`, `Sügav`, `Hõõgumine`, `Kalle`), kuni **4 lohistatavat värvilist valgust** täpselt aktiivsesse paletti kvantiseerituna, 5 protseduurilist mikroreljeef-tekstuuri (`Kivi`, `Metall`, `Puit`, `Tellis`, `Soomused`) ja sujuv `Staatiline / Orbiit / Pühkimine / Pulss` valgustsüklite küpsetamine.
- **Spraidiga põrkuvate füüsikaosakeste generaator**: 6 eelseadet (`Sädemed`, `Vihm`, `Lumi`, `Tolm`, `Lima`, `Söed`), 4 kiirgurit (`Punkt`, `Joon`, `Ring`, `Spraidi serv`), alamsammudega pikslipõrge ja pinnanormaali järgi tagasipõrge läbipaistmatutelt spraidi siluettidelt ja põrandalt, 3-värvilised eluea gradientid, paletile lukustamine ja sujuva tsükli küpsetamine.
- **Stiliseeritud pikslitekst**: 3 sisseehitatud puhtalt Rusti pikslitäpset bittrasterfonti (`Classic 5×7` täieliku ladina ja kirillitsa toega, `Compact 3×5`, `Bold 7×7`), 5 stiilieelseadet (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), gradientid Bayer 2×2 puidriga, kontuurid, varjud ja valikuline laineanimatsioon.
- **Protseduurilised animatsioonigeneraatorid**: Loo *Tabamuse sähvatus*, *Järelkujutis*, *Automaatne jõudeolek*, *Värvitsükkel* ja *Maapinna vari* otse atlasesse.
- **Löögi kaare generaator**: Sünteesi lähivõitlusrelva kaari kohandatava ulatuse, paksuse ja hääbumisega.
- **Nihe mähkimisega**: Nihuta lõuendi piksleid horisontaalselt/vertikaalselt mähkimisega ja reaalajas eelvaatega sujuvate paanide ehitamiseks.

### 7. Täpne valik, RotSprite ja Scale2x

- **Valikukomplekt**: Ristkülikukujuline valik, scanline non-zero winding hulknurkne lasso, Võlusau, Laienda / Kitsenda / Ääris (ring, ruut, romb), Pööra valik ümber, Kustuta ja kaadritevaheline lõikepuhver Kopeeri/Lõika/Kleebi.
- **Pikslikindlad teisendused**: Vaba nurgaga pööramine **RotSprite** või Lähima naabri algoritmiga (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) ning **Scale2x** suurendamine hägustamata.
- **Lõuendi ergonoomia**: Lukusta alfa, ajutine horisontaalne vaate peegeldamine (<kbd>Alt</kbd>+<kbd>F</kbd>), joonlauad ja juhikud (<kbd>Ctrl</kbd>+<kbd>R</kbd>) ning **8-suunaline / diagonaalne sümmeetria** koos `3×3`, horisontaalse ja vertikaalse paanitud joonistamisega.

### 8. Pikslifiltrid, reaalajas efektid ja Sule menüü

- **Pikslifiltrid**: Kõverad (RGB + R/G/B kanalid), Posteriseerimine, Küllastuse eemaldamine (Rec.709 heledus) ja Täpieemaldus reaalajas eelvaatega.
- **Reaalajas efektid**: Asenda värv (<kbd>Shift</kbd>+<kbd>R</kbd>) lõuendi/paleti pipettidega, HSV värvikorrektsioon (<kbd>Ctrl</kbd>+<kbd>U</kbd>), automaatne kontuurigeneraator (väljapoole/sissepoole, ring/ruut/romb ühendused), 3×3 konvolutsioonimaatriksid (Hägustus, Teravustamine, Serva tuvastus, Reljeef) ja ühe klõpsuga üksikute pikslite puhastus.
- **Sulg menüü (Eksperimentaalne)**: Selgelt eraldatud ülamenüü graafikalaua surve dünaamikale (Suurus / Läbipaistmatus), pintsli stabilisaatorile ja pintsli eelseadetele.

### 9. Paletihaldus, tegelaste nahad ja värvigradientid

- **25+ sisseehitatud paletti**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 ja palju muud.
- **Import ja eksport**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) ja `.png` värvikaardid.
- **Tegelaste nahad (paletivahetused) ja gradientid**: Määra nimetatud nahad (Vaikimisi, Kuld, Vari jne) kohese kogu atlase ümbervärvimisega, Vastenda paletile koos puidriga ja automaatse 2-punktilise värvigradienti loomisega.

### 10. Nutikas atlaste pakkimine, .aseprite ühilduvus ja eksport mängumootoritesse

- **Nutikas atlaste pakkija**: Kärbi tühjad veerised, kahe astme (POT) suurused, servade ekstruusioon (välistab tekstuuri lekkimise), **jäta tühjad kaadrid vahele** ja **salvesta identsed kaadrid ühe korra**, säilitades täpsed sildid ja lõiked.
- **Binaarne `.aseprite` / `.ase` import ja eksport**: Säilitab kihid, rühmad, lingitud lahtrid, segamisrežiimid, kaadrite kestused, sildid ja lõiked (8-bitine indekseeritud ja RGBA).
- **Mootori- ja varade ekspordid**: Puhtalt Rustis loodud **WebM-videoeksport** (`.webm` VP8-kodeerija kvaliteedi/skaala/FPS-eelseadetega), Godot 4 `SpriteFrames` (`.tres`), standardne sprite-lehe JSON, animeeritud `GIF`, animeeritud `APNG`, Windowsi `.ico` / `.cur` (pöördepunktidega), PNG-jada `.zip` ja **Pakett-eksport (.zip)** animatsioonisildi, kihi või 9-Slice osade kaupa.
- **Lehe viilutaja ja interaktiivne 9-Slice**: Tuvasta kaadripiirid automaatselt toorlehtedelt ja testi skaleeritavaid 9-Slice kasutajaliidese kaste ühe klõpsuga JSON-ekspordiga.

### 11. Klassikaline ergonoomia, 35 teemat, 37 keelt ja krahhitaastus

- **Käsipalett ja kohandatud kiirklahvid**: Otsi mis tahes toimingut Käsipaletist, määra kiirklahvid ümber konfliktikaitsega ja vaata kõiki sidumisi rühmitatud ühe ekraani kiirklahvide aknas (<kbd>F1</kbd>).
- **Fookusrežiim ja mitu vahekaarti**: Peida kõik paneelid klahviga <kbd>Tab</kbd>, tööta mitme projektiga vahekaartidel ja ava hiljutised failid avakuvalt või menüüst `Fail → Ava hiljutised`.
- **35 teemat ja 37 keelt**: Stuudio Tume/Hele, Süsteem (automaatselt sünkroonitav hele ajajoon), CRT terminalid ja retrokonsoolide/PC teemad — kõik WCAG AA kontrastikontrolliga — ning täielikud emakeelsed tõlked **37 keeles**.
- **Automaatsalvestus ja visuaalne ajalugu**: 45-sekundiline mitteblokeeriv taustal automaatsalvestus krahhitaastusega, atomaarsed kaaslassalvestused ja Visuaalne ajalugu tagasivõtmiseks/uuesti tegemiseks.

### 12. Paanikaardi ja paanikomplekti stuudio (Tilemap & Tileset Studio)

- **Kahesuunaline kihiteisendus**: Teisenda mis tahes pikslikiht `8×8`, `16×16`, `24×24` või `32×32` paanikaardiks ja küpseta tagasi piksliteks (aktiivsele või uuele kihile) täieliku Undo toega.
- **`Paanid` ja `Pikslid` reaalajas sünkroonitud režiimid**: Paiguta, kustuta ja vali paane `Peegelda H`, `Peegelda V` ja `Pööra 90°` teisendustega `Paanid` režiimis või maali üksiku paani piksleid `Pikslid` režiimis, et uuendada kõiki eksemplare kogu kaardil silmapilkselt.
- **Paanikomplekti optimeerimine ja eksport**: Eemalda korduvad paanid funktsiooniga **Ühenda duplikaadid** (valikuliselt peegeldatud/pööratud sümmeetriate tuvastamisega), puhasta kasutamata paanid funktsiooniga **Eemalda kasutamata**, kopeeri kompaktne **Paanikaardi JSON** või küpseta optimeeritud **Paanikomplekti leht** uuele kihile.

### 13. Sisseehitatud töölaua MCP-server (40 AI-agendi tööriista ja PNG-nägemine)

OniAnvil sisaldab töölauaversioonides sisseehitatud kohalikku **Model Context Protocol (MCP)** serverit (`Abi → MCP-server (AI-agendid)...`), mis võimaldab AI-koodi- ja kunstiagentidel (Claude, Cursor, Antigravity ja muud MCP-kliendid) avatud spraidiprojekte turvaliselt vaadata, joonistada, animeerida, filtreerida ja eksportida.

- **Kohalik ja turvaline**: Seob end rangelt aadressiga `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), on vaikimisi keelatud, toetab valikulist **Bearer-tõendi** autentimist, kuvab reaalajas **Hiljutine agendi tegevus** auditilogi, sisaldab ühe klõpsuga nuppu **Kopeeri MCP seadistuse JSON**, käitab taustasilda nii et agendid töötavad ka siis kui aken pole fookuses, ning mähib iga muutva tööriista täielikku **Undo/Redo** ajalukku.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategooria | Arv | Realiseeritud MCP-tööriistad |
|:---|:---:|:---|
| **Projekt, navigeerimine ja ajalugu** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Nägemine ja pikslite kontroll** | 3 | `render_frame_png` *(base64 PNG pildisisu)*, `render_spritesheet_png` *(base64 PNG atlas)*, `get_frame_pixels` |
| **Joonistusprimitiivid ja pikslivõrk** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII paletikunst)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Kaadritoimingud ja teisendused** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Kihid ja segamine** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(nähtavus, läbipaistmatus, segamisrežiim, lukk)*, `move_layer`, `merge_layer_down` |
| **Paletid** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtrid, protseduurilised efektid ja vahekaadrid** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Pöördepunkt, pesad ja eksport** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Juhtnupud ja kiirklahvid

> [!NOTE]
> macOS-is kasuta **<kbd>Command (⌘)</kbd>** kõikjal, kus allpool on märgitud **<kbd>Ctrl</kbd>**.

| Kiirklahv | Tööriist / Toiming | Kirjeldus |
|:---|:---|:---|
| <kbd>B</kbd> | **Pliiats** | 1 px täppisjoonistamine valikulise Pikslitäpse režiimiga |
| <kbd>E</kbd> | **Kustutuskumm** | Kustuta pikslid läbipaistvaks |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipett** | Võta värv lõuendilt või viiteeskiisilt |
| <kbd>G</kbd> | **Täiteämber / Värviüleminek** | Lülitu täitmise ja puidri ülemineku vahel |
| <kbd>L</kbd> | **Joon** | Joonista sirgjooni eelvaate ja Shift-lukuga |
| <kbd>C</kbd> | **Kõver** | 3-klõpsuline ruut-Bézier' kõver |
| <kbd>U</kbd> | **Ristkülik** | Geomeetriline ristkülik ja ruut (kontuur/täide) |
| <kbd>O</kbd> | **Ellips** | Geomeetriline ellips ja ring (kontuur/täide) |
| <kbd>D</kbd> | **Puiderpintsel** | Maali malelauamustreid |
| <kbd>S</kbd> | **Varjutustööriist** | Inkrementaalne heledamaks / tumedamaks varjutamine paletil |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Pihusti / Määrimine / Hajutus** | Pikslipihusti, alfadele ohutu määrimine ja templihajutus |
| <kbd>M</kbd> | **Ristkülikukujuline valik** | Ristkülikukujuline alavalik liikuvate sipelgatega |
| <kbd>Q</kbd> | **Lassovalik** | Vabakäe hulknurkne valik |
| <kbd>W</kbd> | **Võlusau** | Vali külgnevad värvipiirkonnad |
| <kbd>P</kbd> | **Pöördepunktid** | Paiguta spraidi lähtepunkt ja tegevuspunktid |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Fookusrežiim / Peegelda vaade** | Peida külgpaneelid (<kbd>Tab</kbd>) või peegelda lõuendivaadet (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Vaheta värvid** | Vaheta esiplaani ja taustavärv |
| <kbd>[</kbd> / <kbd>]</kbd> | **Pintsli suurus** | Vähenda / Suurenda pintslit (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopeeri** | Kopeeri valitud pikslid lõikepuhvrisse |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Lõika** | Lõika valitud pikslid lõikepuhvrisse |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Kleebi** | Kleebi lõikepuhvri pikslid aktiivsesse kaadrisse |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Kustuta** | Tühjenda pikslid aktiivses valikus |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Vali kõik** | Vali kõik pikslid aktiivses kaadris |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Tühista valik** | Tühjenda aktiivne valikumask |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Pööra valik ümber** | Pööra aktiivne valikumask ümber |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Duplikeeri kaader** | Duplikeeri aktiivne kaader ajajoonel |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Lõuendi suurus** | Ava 9-punktiline ankruga lõuendi suuruse muutmise aken |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Esita / Peata** | Lülita animatsiooni taasesitus ajajoonel |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Asenda värv** | Ava värvi asendamise aken reaalajas eelvaatega |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Värvikorrektsioon** | Ava HSV tooni, küllastuse ja kontrasti aken |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Vaba pööramine** | Ava vaba nurgaga pööramise aken (RotSprite) |
| <kbd>Space</kbd> + Lohistamine / Keskmine nupp | **Panoraami** | Sujuv lõpmatu panoraamimine lõuendil |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Ratas / <kbd>+</kbd> / <kbd>-</kbd> | **Suumi** | Pikslitäpne suum hiirekursori ümber |
| <kbd>1</kbd> / <kbd>2</kbd> | **Vaaterežiim** | Lülitu kaadrirežiimi (<kbd>1</kbd>) ja atlaserežiimi (<kbd>2</kbd>) vahel |
| <kbd>F</kbd> | **Mahuta vaatesse** | Sobita aktiivne kaader tööruumi keskele |
| <kbd>F1</kbd> | **Abi** | Ava kiirklahvide spikri aken |

---

## Alustamine

### Valmis binaarfailid

Laadi alla eelkompileeritud iseseisvad binaarfailid **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** lehelt või paigalda **[itch.io](https://rbm13s.itch.io/onianvil)** kaudu:

- **Windows**: Laadi alla `OniAnvil-1.5.0-windows-x86_64.zip`, paki lahti ja topeltklõpsa `OniAnvil.exe`.
- **Linux**: Laadi alla `OniAnvil-1.5.0-linux-x86_64.tar.gz` (kaasaskantav) või paigalda `onianvil_1.5.0_amd64.deb` Debian/Ubuntu pakett:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Laadi alla `OniAnvil-1.5.0-macos-universal.zip`, paki lahti ja lohista `OniAnvil.app` kausta Rakendused (Applications). Universaalne binaarfail töötab natiivselt nii Apple Silicon (M1/M2/M3/M4) kui Intel Mac arvutites.
- **Veeb**: Kasuta otse brauseris ilma paigaldamata: **[Käivita WebAssembly rakendus](https://rbm13s.github.io/OniAnvil/app/?lang=et)**.
  > [!WARNING]
  > WebAssembly (brauseri) versioon on **Eksperimentaalne**. Brauseri liivakasti piirangute, WebGL/WebGPU erinevuste ja lõikepuhvri piirangute tõttu võib esineda väikeseid graafilisi tõrkeid või jõudluse kitsaskohti võrreldes natiivse töölauarakendusega. Tootmistööks on tungivalt soovitatav kasutada natiivset töölauaversiooni.

---

### Lähtekoodist kompileerimine

#### Eeltingimused
- **Rusti tööriistaahel**: Paigalda Rust (soovitatavalt 1.88+) aadressilt [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linuxi ehitussõltuvused** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Kompileeri ja käivita natiivne töölauaversiooon
```bash
# Klooni repositoorium
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Käivita testid
cargo test

# Kompileeri ja käivita optimeeritud väljalase
cargo run --release
```

#### 2. Kompileeri WebAssembly versioon (Trunki kaudu)
```bash
# Paigalda wasm32 sihtmärk ja Trunk
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Käivita kohalik arendusserver
trunk serve

# Ehita optimeeritud failid kausta docs/app/
./build_wasm.sh        # Linux/macOS
./build_wasm.ps1       # Windows PowerShell
```

---

## Failivorming ja kaaslase arhitektuur

OniAnvil väldib kinniseid binaarformaate. Iga projekt koosneb kahest puhtast, versioonihaldusesse sobivast failist:

```
my_character/
├── my_character.png            # Tavaline PNG sprite-lehe atlas (avatav igas mootoris)
└── my_character.onianvil.json  # Kaaslasfail metaandmetega
```

`.onianvil.json` salvestab:
- Lõuendi ruudustiku seaded: kaadri mõõtmed, veergude arv, kaadrite arv.
- Kihihierarhiad: radade nimed, läbipaistmatus, nähtavus, lukustatus, rühmad, segamisrežiimid ja lõikemaskid.
- Animatsioonisildid: nimi, algus-/lõppkaadrite indeksid, taasesituse suund (Edasi, Tagasi, Edasi-tagasi), kaadrite kestused.
- Paleti määratlused: aktiivsed värvid, nimetatud nahad, aktiivse naha indeks.
- Viiteeskiisi olek: pildi tee, skaala, nihe, pööre, läbipaistmatus, kihirežiim.
- Pöördepunktid: kohandatud tegevuspunktid, relvaankrud ja kokkupõrkekeskmed.

---

## Panustamine ja tänuavaldused

Kaastööd, veateated ja funktsiooniettepanekud on soojalt teretulnud!
1. Tee repositooriumist Fork GitHubis.
2. Loo funktsiooniharu: `git checkout -b feature/my-new-feature`.
3. Kinnita muudatused: `git commit -am 'Add new pixel tool'`.
4. Lükka haru üles: `git push origin feature/my-new-feature`.
5. Ava Pull Request.

### Tänuavaldused
- Algdemospraidi **"Cat 2D Pixel Art"** lõi **xzany** ([itch.io projektileht](https://xzany.itch.io/cat-2d-pixel-art)).
- Ehitatud suurepärase **[egui](https://github.com/emilk/egui)** GUI-teegi ja **[wgpu](https://wgpu.rs/)** graafikaökosüsteemiga.
- Kasutajaliidese ikoonid pärinevad paketist **[Font Awesome Free](https://fontawesome.com)** (@fontawesome: ikoonid CC BY 4.0, fondid SIL OFL 1.1, kood MIT-litsents).
- Sisseehitatud retropaletid sisaldavad **DawnBringeri** (Richard Fhager) palette **DB8**, **DB16** ja **DB32** ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)) ning klassikalist **Windows 95 (256)** paletti.

---

## Litsents ja vastutuse välistamine

See projekt on litsentsitud **[MIT litsentsi](../LICENSE)** alusel. Võid OniAnvili vabalt kasutada, muuta, levitada ja integreerida kommerts- ning isiklikesse mänguarendusprotsessidesse.

### Garantii ja vastutuse piirang
> [!IMPORTANT]
> **OniAnvil** levitatakse **tasuta** põhimõttel **"NAGU ON"** ("AS IS") ja **"NAGU SAADAVAL"** ("AS AVAILABLE") ilma igasuguste otseste või kaudsete garantiideta.
>
> Mitte mingil juhul ei vastuta autor(id), autoriõiguste omanikud ega kaastöötajad otseste, kaudsete, juhuslike, eriliste ega kaudsete kahjude eest (sealhulgas andmete kadu, failide rikkumine, riistvaratõrge, saamata jäänud tulu või äritegevuse katkemine), mis tulenevad selle tarkvara kasutamisest või suutmatusest seda kasutada, isegi kui sellise kahju võimalikkusest on teatatud. Kasutate seda programmi täielikult omal vastutusel.
