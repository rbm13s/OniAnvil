<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Pikselių meno ir svogūno lukšto animacijos studija žaidimams paruoštiems atlasams**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klasikin%C4%97-ergonomika-35-temos-37-kalbos-ir-atk%C5%ABrimas-po-strigties)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#prad%C5%BEia)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=lt)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Išbandyti OniAnvil naršyklėje (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=lt)** *(⚠️ Eksperimentinė versija: gali būti WebGL/WASM apribojimų ir klaidų)* • **[🌐 Oficiali dokumentacijos svetainė](https://rbm13s.github.io/OniAnvil/lt.html)**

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
**Lietuvių** •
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

## Turinys

- [Įvadas](#%C4%AFvadas)
- [Pagrindiniai ramsčiai trumpai](#pagrindiniai-rams%C4%8Diai-trumpai)
- [Ekrano nuotraukos ir vizualinė apžvalga](#ekrano-nuotraukos-ir-vizualin%C4%97-ap%C5%BEvalga)
- [Išsamus įrankių žinynas (18 įrankių)](#i%C5%A1samus-%C4%AFranki%C5%B3-%C5%BEinynas-18-%C4%AFranki%C5%B3)
- [Funkcinė dokumentacija](#funkcin%C4%97-dokumentacija)
  - [1. Atlaso architektūra ir atviras saugojimas](#1-atlaso-architekt%C5%ABra-ir-atviras-saugojimas)
  - [2. Sluoksnių grupės, 16 maišymo veiksenų, apkirpimo kaukės ir laiko juosta](#2-sluoksni%C5%B3-grup%C4%97s-16-mai%C5%A1ymo-veiksen%C5%B3-apkirpimo-kauk%C4%97s-ir-laiko-juosta)
  - [3. Tiesioginė peržiūra realiuoju laiku ir viso ekrano režimas](#3-tiesiogin%C4%97-per%C5%BEi%C5%ABra-realiuoju-laiku-ir-viso-ekrano-re%C5%BEimas)
  - [4. Svogūno lukštas (Onion Skinning) ir tarpinių kadrų kūrimas](#4-svog%C5%ABno-luk%C5%A1tas-onion-skinning-ir-tarpini%C5%B3-kadr%C5%B3-k%C5%ABrimas)
  - [5. Pavyzdinis eskizas ir eskizo rastravimas į spraitą](#5-pavyzdinis-eskizas-ir-eskizo-rastravimas-%C4%AF-sprait%C4%85)
  - [6. Procedūriniai VFX ir animacijos generatoriai](#6-proced%C5%ABriniai-vfx-ir-animacijos-generatoriai)
  - [7. Tiksli atranka, RotSprite ir Scale2x](#7-tiksli-atranka-rotsprite-ir-scale2x)
  - [8. Pikselių filtrai, tiesioginiai efektai ir Plunksnos meniu](#8-pikseli%C5%B3-filtrai-tiesioginiai-efektai-ir-plunksnos-meniu)
  - [9. Palečių valdymas, veikėjų išvaizdos ir spalvų perėjimai](#9-pale%C4%8Di%C5%B3-valdymas-veik%C4%97j%C5%B3-i%C5%A1vaizdos-ir-spalv%C5%B3-per%C4%97jimai)
  - [10. Išmanusis atlaso pakavimas, .aseprite suderinamumas ir eksportas varikliams](#10-i%C5%A1manusis-atlaso-pakavimas-aseprite-suderinamumas-ir-eksportas-varikliams)
  - [11. Klasikinė ergonomika, 35 temos, 37 kalbos ir atkūrimas po strigties](#11-klasikin%C4%97-ergonomika-35-temos-37-kalbos-ir-atk%C5%ABrimas-po-strigties)
  - [12. Plytelių žemėlapio ir rinkinio studija (Tilemap & Tileset Studio)](#12-plyteli%C5%B3-%C5%BEem%C4%97lapio-ir-rinkinio-studija-tilemap--tileset-studio)
  - [13. Integruotas darbalaukio MCP serveris (40 DI agentų įrankių ir PNG rega)](#13-integruotas-darbalaukio-mcp-serveris-40-di-agent%C5%B3-%C4%AFranki%C5%B3-ir-png-rega)
- [Valdymas ir spartieji klavišai](#valdymas-ir-spartieji-klavi%C5%A1ai)
- [Pradžia](#prad%C5%BEia)
  - [Paruošti dvejetainiai failai](#paruo%C5%A1ti-dvejetainiai-failai)
  - [Kompiliavimas iš išeities kodo](#kompiliavimas-i%C5%A1-i%C5%A1eities-kodo)
- [Failo formatas ir papildinio architektūra](#failo-formatas-ir-papildinio-architekt%C5%ABra)
- [Prisidėjimas ir padėkos](#prisid%C4%97jimas-ir-pad%C4%97kos)
- [Licencija ir atsakomybės ribojimas](#licencija-ir-atsakomyb%C4%97s-ribojimas)

---

## Įvadas

**OniAnvil** (*iš **Oni**on-Skinning + **Anvil** Sprite Forge*) yra greita, atvirojo kodo pikselių meno ir spraitų animacijos studija, parašyta Rust kalba. Ji veikia natyviai su aparatūriniu spartinimu (`wgpu`) Windows, Linux ir macOS Universal sistemose, taip pat be diegimo šiuolaikinėse naršyklėse per WebAssembly (`glow`).

Dauguma spraitų redaktorių animacijas traktuoja kaip atskirus sluoksnius, kuriuos prieš perkeliant į žaidimų variklį reikia sujungti, supjaustyti ir perpakuoti. **OniAnvil dirba atlaso principu:** spraitų lakšto tekstūra (`atlas_rgba`) yra pagrindinis tiesos šaltinis. Kadrai, sluoksnių grupės, maišymo veiksenos, animacijos žymos, 9-Slice paraštės ir žaidimo taškai visada išlieka sinchronizuoti su atlasu.

## Pagrindiniai ramsčiai trumpai

- **Klasikinė, dėmesio neblaškanti sąsaja**: Pažįstama darbo sritis (18 piktogramų įrankių kairėje, drobė centre, tiesioginė peržiūra ir paletė dešinėje, kelių takelių laiko juosta apačioje), <kbd>Tab</kbd> fokusavimo režimas, ieškoma **Komandų paletė** ir visiškas sparčiųjų klavišų pritaikymas su konfliktų aptikimu.
- **Greitas, lengvas ir prieinamas visur**: Momentinis natyvus Rust paleidimas, pikseliškai tikslus piešimas, **Windows / Linux (`.tar.gz` ir `.deb`) / macOS Universal / Naršyklė (WASM)**, **37 gimtosios kalbos** ir **35 WCAG AA patikrintos temos**.
- **Svogūno lukštas (Onion Skinning) ir tarpiniai kadrai**: Kelių kadrų šešėliavimas (ankstesnio/kito kadro tonavimas, nepermatomumo slopimas, ciklo apvyniojimas) kartu su **4 kadrų interpoliacijos režimais** (*Pikselių srautas*, *Darnus judėjimas*, *Rastrinis morfas*, *Kryžminis tirpdymas*).
- **Pavyzdinis eskizas ir lankstus rastruotojas**: Pieškite ant PNG/JPEG/WebP pavyzdžių (`1:1 pikseliai`, mastelis, pasukimas, nepermatomumas) arba paverskite koncepcinį/DI meną ryškiais pikselių spraitais naudodami **7 atrankos režimus**, **10 rastravimo algoritmų** ir Chroma Key fono šalinimą.
- **Procedūriniai VFX, 2.5D apšvietimo ir fizikos generatoriai**: Sklandžiai besisukantis **Ugnies / VFX generatorius** (su veiksmo taškų sekimu), **Audinio fizika FX**, **2.5D apšvietimo ir tekstūrų variklis** (piešiami gylio/švytėjimo/posvyrio žemėlapiai ir iki 4 prie paletės pririštų spalvotų šviesų), **Su spraitu susiduriančios fizikos dalelės**, **Stilizuotas pikselių tekstas**, **Kirčio lankas**, *Smūgio blyksnis*, *Povaizdis*, *Automatinis stovėjimas*, *Spalvų ciklas*, *Žemės šešėlis* ir tiesioginės peržiūros **Postūmis su apvyniojimu**.
- **Plytelių žemėlapio ir rinkinio studija (Tilemap & Tileset Studio)**: Konvertuokite pikselių sluoksnius į plytelių žemėlapius ir atgal, perjunkite `Plytelės` / `Pikseliai` režimus (plytelės pikselių redagavimas realiuoju laiku atnaujina visas kopijas), apverskite ir pasukite plytelių teptukus (`H`/`V`/`90°`), pašalinkite dublikatus (`Sujungti dublikatus` su simetrijos atpažinimu, `Pašalinti nenaudojamas`) ir eksportuokite plytelių lakštus arba JSON.
- **Profesionalus sluoksnių valdymas, `.aseprite` suderinamumas ir WebM eksportas**: Įdėtosios **sluoksnių grupės**, **16 maišymo veiksenų**, **apkirpimo kaukės**, kadro **langelio nepermatomumas**, dvejetainis `.aseprite` / `.ase` **importas ir eksportas**, grynu Rust parašytas **WebM vaizdo eksportas**, išmanusis atlaso dublikatų šalinimas, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` ir paketinis eksportas `.zip`.
- **Integruotas darbalaukio MCP serveris (40 DI įrankių)**: Vietinis `127.0.0.1:7842/mcp` Model Context Protocol serveris su **40 įrankių**, **PNG rega**, foniniu tiltu, pasirenkamu Bearer rakto autentifikavimu ir pilna Undo/Redo istorija, kad DI agentai (Claude, Cursor, Antigravity) galėtų saugiai tikrinti, piešti, animuoti ir eksportuoti spraitus.
- **Integruotas saugumas**: Neblokuojantis **45 sekundžių foninis automatinis saugojimas** su atkūrimu po strigties, atominiai `.png` + `.onianvil.json` įrašai, kelių kortelių dokumentai ir **Vaizdinė istorija** atšaukimui/pakartojimui.

---

## Ekrano nuotraukos ir vizualinė apžvalga

> 🎬 **Žiūrėkite vaizdo demonstracijas internete:** Interaktyvūs HTML5 grotuvai visoms 8 darbo eigos, įrankių ir generatorių demonstracijoms pasiekiami adresu **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (arba tiesiogiai aplanke [`docs/video/`](video)):
> [Darbo eiga ir svogūno lukštas](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Iškepti eskizą į spraitą](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Tarpinių kadrų kūrimas](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Ugnies VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Kirčio lankas](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Procedūrinės animacijos](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 mozaika ir simetrija](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bezjė kreivė](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Pagrindinė drobė ir studijos darbo sritis
*Didelio našumo pikselių darbo aplinka su aparatūriniu spartinimu, kelių takelių laiko juosta, tiesiogine peržiūra, paletės spalvomis ir tiksliomis įrankių juostomis.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil pagrindinė darbo sritis (tamsi)" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil pagrindinė darbo sritis (šviesi)" width="950" />
</p>

<br/><br/>

### 2. Kelių takelių animacijos laiko juosta
*Netiesinė kelių takelių laiko juosta su sukrautais sluoksnių takeliais (`V1, V2...`), susietais kadrų langeliais (`🔗`), trukmės daugikliais ir spalvomis pažymėtomis animacijos žymomis.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil kelių takelių laiko juosta" width="950" />
</p>

<br/><br/>

### 3. Tikslieji įrankiai ir veiksmų juosta
*Visas 18 įrankių piešimo rinkinys su 1 ir 2 stulpelių piktogramų skydeliu (`34×28` piktogramų mygtukai su paaiškinimais) bei švaria kontekstine juosta teptuko dydžiui, pikselių tikslumui, alfos užrakinimui, simetrijai (horizontali, vertikali, keturguba, įstrižinė, 8×) ir rodymo režimams.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil veiksmų juosta" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil 2 stulpelių įrankių skydelis" />
</p>

<br/><br/>

### 4. Tiesioginė animacijos peržiūra ir viso ekrano režimas
*Specialus tiesioginės peržiūros skydelis su žymų filtravimu, atbuliniu/pirmyn-atgal atkūrimu, reguliuojamu FPS, mastelio/slinkties valdikliais ir apkarpytu viso ekrano peržiūros langu (`Talpinti` / mastelis).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil tiesioginė peržiūra" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil tiesioginės peržiūros mastelis" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Spraito peržiūra per visą ekraną" />
</p>

<br/><br/>

### 5. Palečių valdymas, keitimas ir spalvų perėjimai
*Išsamus spalvų variklis su priekinės/fono spalvos langeliais, automatiniu dviejų taškų spalvų perėjimo generavimu ir įvardytų palečių išvaizdų keitimu.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil paletė ir spalvų keitimas" />
</p>

<br/><br/>

### 6. Pavyzdinio eskizo piešimas ir pažangus „Iškepti eskizą į spraitą“
*Įkelkite koncepcinius eskizus ar nuotraukas kaip pagrindo arba viršutinį sluoksnį su transformacijos valdikliais, išmaniuoju spalvų parinkimu pagal paletę ir kelių kadrų svogūno lukštu.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil eskizas ir svogūno lukštas" />
</p>

<br/>

#### Iškepti eskizą į spraitą (koncepcinio ir DI meno rastruotojas)
*Paverskite pavyzdinius eskizus ir DI meną ryškiais pikselių spraitais naudodami 7 tikslius atrankos algoritmus (Vyraujantis, Mediana, Kontrasto prioritetas, Maksimali chroma, Gauso, Srities vidurkis, Centro taškas), 10 rastravimo režimų (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Mėlynasis triukšmas, Skenavimo linijos) su kontūro apsauga ir Chroma Key fono šalinimu (palaikančiu tiek pikselizuoto spraito, tiek pradinio eskizo atranką).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Iškepti eskizą į spraitą dialogas" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Iškepti eskizą tiesioginė peržiūra" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Atrankos režimai" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 rastravimo režimų" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Fono šalinimas ir spalvų derinimas" />
</p>

<br/><br/>

### 7. Atramos ir susidūrimo veiksmo taškai
*Nustatykite spraito sukimosi centrą ir pasirinktinius žaidimo taškus (ginklo inkarai, sviedinių šaltiniai, galva, žingsniai) su interaktyviais drobės žymekliais.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil atramos ir veiksmo taškai" />
</p>

<br/><br/>

### 8. Lakšto pjaustyklė, 9-Slice mastelio keitiklis ir interaktyvi 9-Slice peržiūra
*Automatinis spraitų ribų aptikimas, 9-Slice sąsajos paraščių konfigūravimas ir interaktyvi 9-Slice dydžio keitimo peržiūra su vieno paspaudimo JSON kopijavimu.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil lakšto pjaustyklė" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Slice nustatymas" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktyvi 9-Slice peržiūra" />
</p>

<br/><br/>

### 9. Realaus laiko vaizdo efektai ir pikselių filtrai (su peržiūra)
*Visi efektų dialogai turi tiesioginę drobės peržiūrą, interaktyvias pipetes, Kreivių/Posterizavimo/Nuspalvinimo/Dėmių šalinimo pikselių filtrus ir negriaunantį atšaukimą.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Pikselių filtrai" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Kontūrų generatorius" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Pakeisti spalvą" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Atspalvis, sodrumas ir kontrastas" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matricos filtras" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Susieti su palete" />
</p>

<br/><br/>

### 10. Procedūriniai VFX ir animacijos generatoriai
*Kurkite besiūlę ciklinę ugnį/dūmus/plazmą su veiksmo taškų sekimu, Smūgio blyksnį / Povaizdį / Automatinį stovėjimą / Spalvų ciklą / Žemės šešėlį, Kirčio lankus ir tiesioginės peržiūros Postūmį su apvyniojimu.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Ugnies / VFX generatorius" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Procedūrinių animacijų generatoriai" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Kirčio lanko generatorius" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Postūmis su apvyniojimu" />
</p>

<br/><br/>

### 11. Drobės tinklelis ir fono režimai
*Sklandžiai perjunkite tarp pikselių tinklelio, plytelių tinklelio, tamsaus šachmatinio fono, šviesaus šachmatinio fono ir pasirinktinės vientisos spalvos.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Tinklelis ir tamsus šachmatinis fonas" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Šviesus šachmatinis fonas" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Vientisa pasirinkta fono spalva" />
</p>

<br/><br/>

### 12. Naujo projekto kūrimo vedlys
*Nustatykite projekto drobės matmenis, kadrus, stulpelių tinklelį ir paleidžiant pasirinkite iš daugiau nei 20 autentiškų retro palečių.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Naujo projekto vedlys" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Naujo projekto paletės" />
</p>

<br/><br/>

### 13. 35 autentiškos retro ir modernios temos
*Apima DaisyUI stiliaus spalvų taškus, kompaktišką slankųjį sąrašą, tamsią/šviesią studiją, CRT gintaro/žalio/žydro fosforo ekranus, retro konsoles (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) ir dizainerių temas.*
<p align="center">
  <img src="screenshots/themes.png" alt="Temų meniu" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT gintarinė tema" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX tema" />
</p>

<br/><br/>

### 14. Meniu sistema, Komandų paletė ir konfigūruojami spartieji klavišai
*Kompaktiški su piktogramomis sulygiuoti viršutiniai meniu (`Failas`, `Taisa`, `Atranka`, `Filtrai`, `Plunksna`, `Generuoti`, `Rodymas`, `Kalba`, `Žinynas`), ieškoma Komandų paletė, visiškas sparčiųjų klavišų pritaikymas su konfliktų apsauga ir sugrupuotas vieno ekrano sparčiųjų klavišų sąrašas.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Failas meniu" />
  <img src="screenshots/edit_menu.png" alt="Taisa meniu" />
  <img src="screenshots/select_menu.png" alt="Atranka meniu" />
  <img src="screenshots/filters_menu.png" alt="Filtrai meniu" />
  <img src="screenshots/pen_menu.png" alt="Plunksna meniu (Eksperimentinis)" />
  <img src="screenshots/generate_menu.png" alt="Generuoti meniu" />
  <img src="screenshots/view_menu.png" alt="Rodymas meniu" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Komandų paletė" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Konfigūruoti sparčiuosius klavišus" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Sparčiųjų klavišų žinyno langas" />
</p>

<br/><br/>

### 15. 9 taškų drobės dydžio keitimas (inkaro pririšimas)
*Interaktyvus 9 taškų kryptinio inkaro tinklelis (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) drobės išplėtimui arba apkarpymui, išlaikant pikselių turinį pririštą prie bet kurio kampo ar centro.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9 taškų drobės dydžio keitimas" />
</p>

<br/><br/>

### 16. Animacijos tarpinių kadrų kūrimas ir judesio sintezė
*Sintezuokite tarpinius kadrus tarp dviejų pagrindinių pozų naudodami 4 specializuotus judesio algoritmus (Pikselių srautas, Darnus judėjimas, Rastrinis morfas, Kryžminis tirpdymas) su tiesiogine atkūrimo peržiūra.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Tarpinių kadrų generatoriaus dialogas" />
</p>

</div>

---

## Išsamus įrankių žinynas (18 įrankių)

OniAnvil turi 18 tikslių piešimo, teptukų, figūrų, atrankos ir metaduomenų įrankių. Piktogramos atvaizduojamos naudojant atvirojo kodo **Font Awesome Free** piktogramų rinkinį *(Piktogramos: CC BY 4.0, Šriftai: SIL OFL 1.1)*.

| Įrankis | Piktograma | Spartusis klavišas | Teptuko dydis | Pikselinis tikslumas | Aprašymas |
|:---|:---:|:---:|:---:|:---:|:---|
| **Pieštukas** | ✏️ | <kbd>B</kbd> | 1..32 px | Taip | Pagrindinis piešimo įrankis su **Pikselinio tikslumo** kampų valymu, pasirinktiniais antspaudais (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) ir antspaudo sukimu. |
| **Trintukas** | 🧹 | <kbd>E</kbd> | 1..32 px | Taip | Ištrina pikselius iki skaidrumo (`[0, 0, 0, 0]`), palaiko Pikselinį tikslumą ties 1 px ir spalvos keitimą dešiniuoju mygtuku. |
| **Pipetė** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Ne | Kairysis paspaudimas paima priekinę spalvą; dešinysis paima fono spalvą iš drobės, sluoksnių ar eskizo. |
| **Užpildas** | 🪣 | <kbd>G</kbd> | — | Ne | Eilės BFS užpildymas su reguliuojamu spalvos tolerancijos lygiu (`0..=255`) ir atrankos ribomis. |
| **Gradientas** | 🌈 | <kbd>G</kbd> *(perjungti)* | — | Ne | Tiesinis, radialinis ir kampinis gradientas tarp priekinės ir fono spalvų su šablonais ir Bayer rastravimu. |
| **Linija** | 📏 | <kbd>L</kbd> | 1..16 px | Ne | Bresenhamo linijos įrankis su tiesiogine peržiūra ir <kbd>Shift</kbd> 45°/90° ašių fiksavimu. |
| **Kreivė** | 〰️ | <kbd>C</kbd> | 1..16 px | Taip | 3 paspaudimų kvadratinė Bezjė kreivė (Pikselinis tikslumas palaikomas ties 1 px). |
| **Stačiakampis** | ⬜ | <kbd>U</kbd> | 1..16 px | Ne | Kontūriniai arba užpildyti stačiakampiai. Laikykite <kbd>Shift</kbd> 1:1 kvadratui. |
| **Elipsė** | ⭕ | <kbd>O</kbd> | 1..16 px | Ne | Vidurio taško elipsės ir apskritimai. Laikykite <kbd>Shift</kbd> tiksliam apskritimui. |
| **Rastravimo teptukas** | 🏁 | <kbd>D</kbd> | 1..32 px | Ne | Piešia kintančius šachmatinius rastravimo raštus tarp priekinės ir fono spalvų. |
| **Šešėliavimo įrankis** | 🌓 | <kbd>S</kbd> | 1..32 px | Ne | Laipsniškas šviesinimas (Dodge) ir tamsinimas (Burn) pagal aktyvios paletės spalvų perėjimus. |
| **Purkštuvas** | 💨 | <kbd>Y</kbd> | 1..32 px | Ne | Atsitiktinis pikselių purkštuvas su reguliuojamu tankiu/spinduliu ir mozaikos apvyniojimu. |
| **Tepimas** | 👆 | <kbd>K</kbd> | 1..32 px | Ne | Iš anksto padaugintai alfai saugus pikselių tepimas be tamsių kraštų aureolių. |
| **Sklaida** | ✨ | <kbd>J</kbd> | 1..32 px | Ne | Sklaido teptuko potėpius ar užfiksuotus antspaudus su atsitiktiniu poslinkiu ir pasukimu. |
| **Stačiakampė atranka** | ⬚ | <kbd>M</kbd> | — | Ne | Stačiakampis pažymėjimas su bėgančiomis skruzdėlėmis, Pridėti/Atimti/Sukirsti režimais ir vilkimu. |
| **Laso atranka** | ➰ | <kbd>Q</kbd> | — | Ne | Laisvas daugiakampis lasas su kadrui pritaikytu non-zero winding užpildu net ir susikertančiose kilpose. |
| **Burtų lazdelė** | 🪄 | <kbd>W</kbd> | — | Ne | Gretimų arba visų tos pačios spalvos pikselių atranka su reguliuojama RGB tolerancija. |
| **Atramos ir veiksmo taškai** | 🎯 | <kbd>P</kbd> | — | Ne | Interaktyvus spraito centro (`0..=fw`, `0..=fh`) ir įvardytų žaidimo taškų (`ginklas`, `galva`, `šaltinis` ir kt.) išdėstymas. |

---

## Funkcinė dokumentacija

### 1. Atlaso architektūra ir atviras saugojimas

OniAnvil pagrindinė tekstūros atlaso matrica (`atlas_rgba`) atitinka tikrąją spraitų lakšto tekstūrą taip, kaip ją įkelia žaidimų variklis:
- **Kadro režimas (`1`)**: Sutelkia dėmesį į vieną aktyvų animacijos kadrą ir iš karto atnaujina jo langelį atlase.
- **Atlaso režimas (`2`)**: Rodo visą spraitų lakšto tinklelį bendram lygiavimui ir paketiniam redagavimui.
- **Dvigubas papildinio saugojimas**: Projektai saugomi kaip standartinis nenuostolingas `.png` spraitų lakštas ir lengvas `.onianvil.json` aprašo failas, kuriame laikomos sluoksnių grupės, maišymo veiksenos, žymos, trukmės daugikliai, atramos taškai, 9-Slice paraštės ir palečių išvaizdos.
- **9 taškų drobės dydžio keitimas, tinklelio pertvarkymas ir automatinis apkarpymas**: Išplėskite arba apkarpykite drobę pririšdami prie bet kurio iš 9 taškų (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), pertvarkykite tinklelį arba automatiškai pašalinkite tuščius kraštus iš meniu `Taisa`.

### 2. Sluoksnių grupės, 16 maišymo veiksenų, apkirpimo kaukės ir laiko juosta

Apatinė laiko juosta sujungia NLE stiliaus kadrų takelius su profesionaliu komponavimo valdymu:
- **Sluoksnių grupės ir hierarchija**: Tvarkykite sluoksnius sutraukiamuose aplankuose su įtraukos valdikliais.
- **16 maišymo veiksenų, apkirpimo kaukės ir langelio nepermatomumas**: Komponuokite su Normalus, Daugyba, Ekranas, Perdanga, Tamsinimas, Šviesinimas, Spalvos pašviesinimas, Spalvos patamsinimas, Kietoji šviesa, Minkštoji šviesa, Skirtumas, Išskyrimas, Atspalvis, Sodrumas, Spalva ir Šviesumas; apkirpkite sluoksnius pagal žemesnį sluoksnį; ir reguliuokite kadro langelio nepermatomumą nedubliuodami takelių.
- **Takelio ir kadro valdymas**: Matomumas, redagavimo užraktas, suliejimas žemyn, trukmės daugikliai (`2×`, `3×`), susieti kadrai (`🔗`), spalvomis pažymėtos žymos (`idle`, `walk`, `attack`) ir Pirmyn / Atgal / Pirmyn-atgal atkūrimas (`1..=120` FPS).

### 3. Tiesioginė peržiūra realiuoju laiku ir viso ekrano režimas

- **Tiesioginės peržiūros skydelis**: Atkuria animacijas nepriklausomai nuo drobės mastelio/stumdymo su žymų filtravimu, greičio keitimu, mastelio/slinkties valdikliais ir sinchronizuotais fonais (tamsus/šviesus šachmatinis, vientisa spalva arba purpurinė `#FF00FF`).
- **Spraito peržiūra per visą ekraną**: Neblaškantis modalinis langas silueto ir animacijos laiko tikrinimui visame ekrane (`Talpinti` / mastelis).

### 4. Svogūno lukštas (Onion Skinning) ir tarpinių kadrų kūrimas

- **Pažangus svogūno lukštas**: Nepriklausomas ankstesnio/kito kadro tonavimas, reguliuojamos nepermatomumo slopimo kreivės, ciklo apvyniojimas tarp pirmo ir paskutinio kadro bei <kbd>Space</kbd> greitas žvilgsnis.
- **Tarpinių kadrų kūrimas (Eksperimentinis)**: Sintezuokite tarpinius kadrus tarp dviejų pagrindinių pozų naudodami **4 judesio algoritmus**:
  - **Pikselių srautas** (vektorinio poslinkio trajektorijos),
  - **Darnus judėjimas** (standžių klasterių sekimas išsaugant vientisus siluetus),
  - **Rastrinis morfas** (tvarkingas Bayer perėjimas),
  - **Kryžminis tirpdymas** (sklandus alfos maišymas),
  su dvikrypčiu / pirmyn / atgal srautu, aktyvaus arba visų sluoksnių apimtimi ir interaktyvia peržiūra.

### 5. Pavyzdinis eskizas ir eskizo rastravimas į spraitą

- **Pavyzdinis sluoksnis**: Įkelkite PNG, JPEG arba WebP pavyzdžius kaip apatinį arba viršutinį sluoksnį su masteliu, poslinkiu, pasukimu, nepermatomumu, `1:1 pikseliai` jungikliu ir prie paletės pririšta pipete.
- **Iškepti eskizą į spraitą**: Paverskite koncepcinį meną ar DI vaizdus ryškiais pikselių spraitais naudodami **7 atrankos režimus** (*Vyraujantis*, *Mediana*, *Kontrasto prioritetas*, *Maksimali chroma*, *Gauso*, *Srities vidurkis*, *Centro taškas*), **10 rastravimo algoritmų** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Mėlynasis triukšmas*, *Skenavimo linijos*) su kontūro apsauga, Chroma Key fono šalinimu ir kontrasto/sodrumo derinimu.

### 6. Procedūriniai VFX ir animacijos generatoriai

- **Ugnies / VFX generatorius**: Besiūlė ciklinė ugnis, dūmai ir plazma su šablonais, rastravimu, vėjo/turbulencijos slankikliais, `Veiksmo taško` sekimu ir įkepimu į naują sluoksnį vienu paspaudimu.
- **Audinio fizika FX**: Animuokite apsiaustus, vėliavas, vėliavėles, plaukus ir sijonus su 5 šablonais, interaktyviu prisegimo taškų išdėstymu tiesiogiai peržiūroje, vėjo/bangų/gūsių fizika, dinaminiu klosčių šešėliavimu, pririšimu prie paletės ir besiūliu `4/6/8/12/16` kadrų ciklo įkepimu.
- **2.5D apšvietimo ir tekstūrų variklis**: Automatiškai nuožulnūs ir piešiami gylio/reljefo/posvyrio žemėlapiai (`Iškilus`, `Plokščias`, `Gilus`, `Švytėjimas`, `Posvyris`), iki **4 tempiamų spalvotų šviesų**, tiksliai kvantuotų į aktyvią paletę, 5 procedūrinės mikroreljefo tekstūros (`Akmuo`, `Metalas`, `Medis`, `Plyta`, `Žvynai`) ir besiūlis `Statinis / Orbita / Mostas / Pulsas` animuotų šviesos ciklų įkepimas.
- **Su spraitu susiduriančių fizikos dalelių generatorius**: 6 šablonai (`Kibirkštys`, `Lietus`, `Sniegas`, `Dulkės`, `Gleivės`, `Žarijos`), 4 skleidikliai (`Taškas`, `Linija`, `Apskritimas`, `Spraito kraštas`), smulkintų žingsnių pikselių susidūrimai ir atšokimas pagal paviršiaus normalę nuo nepermatomų spraito siluetų bei grindų, 3 spalvų gyvavimo gradientai, pririšimas prie paletės ir besiūlio ciklo įkepimas.
- **Stilizuotas pikselių tekstas**: 3 integruoti grynu Rust sukurti pikseliškai tikslūs taškiniai šriftai (`Classic 5×7` su pilnu lotyniškų ir kirilicos raidžių rinkiniu, `Compact 3×5`, `Bold 7×7`), 5 stiliaus šablonai (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), gradientai su Bayer 2×2 rastravimu, kontūrai, krintantys šešėliai ir pasirenkama bangų animacija.
- **Procedūrinių animacijų generatoriai**: Kurkite *Smūgio blyksnį*, *Povaizdį*, *Automatinį stovėjimą*, *Spalvų ciklą* ir *Žemės šešėlį* tiesiai į atlasą.
- **Kirčio lanko generatorius**: Sintezuokite artimos kovos ginklų kirčio lankus su reguliuojamu mostu, storiu ir išblukimu.
- **Postūmis su apvyniojimu**: Stumkite drobės pikselius horizontaliai/vertikaliai su apvyniojimu ir tiesiogine peržiūra besiūlių plytelių kūrimui.

### 7. Tiksli atranka, RotSprite ir Scale2x

- **Atrankos rinkinys**: Stačiakampė atranka, scanline non-zero winding daugiakampis lasas, Burtų lazdelė, Išplėsti / Susiaurinti / Rėmelis (apskritimas, kvadratas, rombas), Invertuoti, Ištrinti ir tarpkadrinė iškarpinė Kopijuoti/Iškirpti/Įklijuoti.
- **Pikseliams saugios transformacijos**: Laisvo kampo pasukimas su **RotSprite** arba Artimiausio kaimyno algoritmu (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) bei **Scale2x** didinimas be suliejimo.
- **Drobės ergonomika**: Užrakinti alfą, laikinas horizontalus vaizdo apvertimas (<kbd>Alt</kbd>+<kbd>F</kbd>), liniuotės ir kreipiamosios (<kbd>Ctrl</kbd>+<kbd>R</kbd>) bei **8 krypčių / įstrižinė simetrija** kartu su `3×3`, horizontaliu ir vertikaliu mozaikiniu piešimu.

### 8. Pikselių filtrai, tiesioginiai efektai ir Plunksnos meniu

- **Pikselių filtrai**: Kreivės (RGB + R/G/B kanalai), Posterizavimas, Nuspalvinimas (Rec.709 skaistis) ir Dėmių šalinimas su tiesiogine peržiūra.
- **Tiesioginiai efektai**: Pakeisti spalvą (<kbd>Shift</kbd>+<kbd>R</kbd>) su drobės/paletės pipetėmis, HSV spalvų reguliavimas (<kbd>Ctrl</kbd>+<kbd>U</kbd>), automatinis kontūrų generatorius (išorinis/vidinis, apskritimo/kvadrato/rombo jungtys), 3×3 konvoliucinės matricos (Suliejimas, Paryškinimas, Kraštų aptikimas, Reljefas) ir pavienių pikselių valymas vienu paspaudimu.
- **Plunksna meniu (Eksperimentinis)**: Aiškiai atskirtas viršutinis meniu grafinės planšetės spaudimo dinamikai (Dydis / Nepermatomumas), teptuko stabilizatoriui ir teptuko šablonams.

### 9. Palečių valdymas, veikėjų išvaizdos ir spalvų perėjimai

- **25+ integruotos paletės**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 ir kt.
- **Importas ir eksportas**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) ir `.png` spalvų pavyzdžiai.
- **Veikėjų išvaizdos (palečių keitimas) ir perėjimai**: Apibrėžkite įvardytas išvaizdas (Numatytoji, Auksas, Šešėlis ir t.t.) su momentiniu viso atlaso perdažymu, Susiejimu su palete (su rastravimu) ir automatiniu 2 taškų spalvų perėjimo generavimu.

### 10. Išmanusis atlaso pakavimas, .aseprite suderinamumas ir eksportas varikliams

- **Išmanusis atlaso pakuotojas**: Apkarpo tuščias paraštes, dvejeto laipsnių (POT) dydžiai, kraštų ekstruzija (panaikina tekstūros prasisunkimą), **praleidžia tuščius kadrus** ir **vienodus kadrus išsaugo vieną kartą**, tiksliai perkeldamas žymas ir pjūvius.
- **Dvejetainis `.aseprite` / `.ase` importas ir eksportas**: Išsaugo sluoksnius, grupes, susietus langelius, maišymo veiksenas, kadrų trukmes, žymas ir pjūvius (8 bitų indeksuotas ir RGBA).
- **Variklių ir išteklių eksportas**: Grynu Rust parašytas **WebM vaizdo eksportas** (`.webm` VP8 koduotuvas su kokybės/mastelio/FPS nustatymais), Godot 4 `SpriteFrames` (`.tres`), standartinis spraitų lakšto JSON, animuotas `GIF`, animuotas `APNG`, Windows `.ico` / `.cur` (su atramos taškais), PNG seka `.zip` ir **Paketinis eksportas (.zip)** pagal animacijos žymą, sluoksnį arba 9-Slice dalis.
- **Lakšto pjaustyklė ir interaktyvi 9-Slice peržiūra**: Automatiškai aptikite kadrų ribas iš neapdorotų lakštų ir išbandykite keičiamo dydžio 9-Slice sąsajos elementus su vieno paspaudimo JSON eksportu.

### 11. Klasikinė ergonomika, 35 temos, 37 kalbos ir atkūrimas po strigties

- **Komandų paletė ir pasirinktiniai spartieji klavišai**: Ieškokite bet kokio veiksmo Komandų paletėje, keiskite sparčiuosius klavišus su konfliktų apsauga ir peržiūrėkite visus klavišus sugrupuotame vieno ekrano lange (<kbd>F1</kbd>).
- **Fokusavimo režimas ir kelios kortelės**: Paslėpkite visus skydelius su <kbd>Tab</kbd>, dirbkite keliuose projektuose kortelėse ir atverkite paskutinius failus pradžios ekrane arba `Failas → Atverti paskutinius`.
- **35 temos ir 37 kalbos**: Studijos Tamsi/Šviesi, Sistema (automatiškai sinchronizuojama šviesi laiko juosta), CRT terminalai ir retro konsolių/PC temos — visos patikrintos pagal WCAG AA kontrastą — bei pilni gimtieji vertimai **37 kalbomis**.
- **Automatinis saugojimas ir vaizdinė istorija**: 45 sekundžių neblokuojantis foninis automatinis saugojimas su atkūrimu po strigties, atominiai įrašai ir Vaizdinė istorija atšaukimui/pakartojimui.

### 12. Plytelių žemėlapio ir rinkinio studija (Tilemap & Tileset Studio)

- **Dvikryptis sluoksnių konvertavimas**: Konvertuokite bet kurį pikselių sluoksnį į `8×8`, `16×16`, `24×24` arba `32×32` plytelių žemėlapį ir įkepkite atgal į pikselius (aktyviame arba naujame sluoksnyje) su pilnu Undo palaikymu.
- **Realiuoju laiku sinchronizuoti `Plytelės` ir `Pikseliai` režimai**: Dėkite, trinkite ir rinkitės plyteles su `Apversti H`, `Apversti V` ir `Pasukti 90°` transformacijomis režime `Plytelės` arba pieškite atskirus plytelės pikselius režime `Pikseliai`, akimirksniu atnaujindami visas kopijas visame žemėlapyje.
- **Plytelių rinkinio optimizavimas ir eksportas**: Sujunkite pasikartojančias plyteles su **Sujungti dublikatus** (pasirinktinai atpažįstant apverstas/pasuktas simetrijas), išvalykite nenaudojamas su **Pašalinti nenaudojamas**, kopijuokite kompaktišką **Plytelių žemėlapio JSON** arba įkepkite optimizuotą **Plytelių rinkinio lakštą** į naują sluoksnį.

### 13. Integruotas darbalaukio MCP serveris (40 DI agentų įrankių ir PNG rega)

OniAnvil darbalaukio versijose yra integruotas vietinis **Model Context Protocol (MCP)** serveris (`Žinynas → MCP serveris (DI agentai)...`), leidžiantis DI programavimo ir meno agentams (Claude, Cursor, Antigravity ir bet kuriam MCP klientui) saugiai tikrinti, piešti, animuoti, filtruoti ir eksportuoti atidarytus spraitų projektus.

- **Vietinis ir saugus**: Griežtai susietas su `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), pagal numatytuosius nustatymus išjungtas, palaiko pasirenkamą **Bearer rakto** autentifikavimą, rodo tiesioginį **Naujausios agento veiklos** audito žurnalą, turi 1 paspaudimo mygtuką **Kopijuoti MCP konfigūracijos JSON**, vykdo foninį tiltą, kad agentai dirbtų net langui nesant fokuse, ir apgaubia kiekvieną keičiantį įrankį pilna **Undo/Redo** istorija.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategorija | Kiekis | Įgyvendinti MCP įrankiai |
|:---|:---:|:---|
| **Projektas, navigacija ir istorija** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Rega ir pikselių patikra** | 3 | `render_frame_png` *(base64 PNG vaizdo turinys)*, `render_spritesheet_png` *(base64 PNG atlasas)*, `get_frame_pixels` |
| **Piešimo primityvai ir pikselių tinklelis** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII paletės menas)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Kadrų operacijos ir transformacijos** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Sluoksniai ir maišymas** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(matomumas, nepermatomumas, maišymo veiksena, užraktas)*, `move_layer`, `merge_layer_down` |
| **Paletės** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtrai, procedūriniai efektai ir tarpiniai kadrai** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Atramos taškas, lizdai ir eksportas** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Valdymas ir spartieji klavišai

> [!NOTE]
> macOS sistemoje naudokite **<kbd>Command (⌘)</kbd>** visur, kur žemiau nurodyta **<kbd>Ctrl</kbd>**.

| Spartusis klavišas | Įrankis / Veiksmas | Aprašymas |
|:---|:---|:---|
| <kbd>B</kbd> | **Pieštukas** | 1 px tikslus piešimas su pasirenkamu Pikselinio tikslumo režimu |
| <kbd>E</kbd> | **Trintukas** | Ištrinti pikselius iki skaidrumo |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipetė** | Paimti spalvą iš drobės ar pavyzdinio eskizo |
| <kbd>G</kbd> | **Užpildas / Gradientas** | Perjungti tarp užpildo ir rastrinio gradiento |
| <kbd>L</kbd> | **Linija** | Brėžti tiesias linijas su tiesiogine peržiūra ir Shift fiksavimu |
| <kbd>C</kbd> | **Kreivė** | 3 paspaudimų kvadratinė Bezjė kreivė |
| <kbd>U</kbd> | **Stačiakampis** | Geometrinis stačiakampis ir kvadratas (kontūras/užpildas) |
| <kbd>O</kbd> | **Elipsė** | Geometrinė elipsė ir apskritimas (kontūras/užpildas) |
| <kbd>D</kbd> | **Rastravimo teptukas** | Tapykite šachmatinius rastravimo raštus |
| <kbd>S</kbd> | **Šešėliavimo įrankis** | Laipsniškas šviesinimas / tamsinimas paletėje |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Purkštuvas / Tepimas / Sklaida** | Pikselių purkštuvas, alfai saugus tepimas ir antspaudų sklaida |
| <kbd>M</kbd> | **Stačiakampė atranka** | Stačiakampės srities pažymėjimas su bėgančiomis skruzdėlėmis |
| <kbd>Q</kbd> | **Laso atranka** | Laisva daugiakampė atranka |
| <kbd>W</kbd> | **Burtų lazdelė** | Pasirinkti gretimas tos pačios spalvos sritis |
| <kbd>P</kbd> | **Atramos taškai** | Nustatyti spraito centrą ir veiksmo taškus |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Fokusavimo režimas / Apversti vaizdą** | Paslėpti šoninius skydelius (<kbd>Tab</kbd>) arba apversti drobės vaizdą (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Sukeisti spalvas** | Sukeisti priekinę ir fono spalvas |
| <kbd>[</kbd> / <kbd>]</kbd> | **Teptuko dydis** | Sumažinti / Padidinti teptuką (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopijuoti** | Kopijuoti pažymėtus pikselius į iškarpinę |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Iškirpti** | Iškirpti pažymėtus pikselius į iškarpinę |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Įklijuoti** | Įklijuoti pikselius iš iškarpinės į aktyvų kadrą |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Ištrinti** | Išvalyti pikselius aktyvioje atrankoje |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Pasirinkti viską** | Pasirinkti visus pikselius aktyviame kadre |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Panaikinti atranką** | Išvalyti aktyvią atrankos kaukę |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Invertuoti atranką** | Invertuoti aktyvią atrankos kaukę |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Dubliuoti kadrą** | Dubliuoti aktyvų kadrą laiko juostoje |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Drobės dydis** | Atverti 9 taškų inkaro drobės dydžio keitimo langą |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Leisti / Pauzė** | Perjungti animacijos atkūrimą laiko juostoje |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Pakeisti spalvą** | Atverti spalvos keitimo langą su tiesiogine peržiūra |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Spalvų reguliavimas** | Atverti HSV atspalvio, sodrumo ir kontrasto langą |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Laisvas pasukimas** | Atverti laisvo kampo pasukimo langą (RotSprite) |
| <kbd>Space</kbd> + Vilkimas / Vidurinis mygtukas | **Stumdyti drobę** | Sklandus begalinis drobės stumdymas |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Ratukas / <kbd>+</kbd> / <kbd>-</kbd> | **Mastelis** | Pikseliškai tikslus mastelis aplink pelės žymeklį |
| <kbd>1</kbd> / <kbd>2</kbd> | **Rodymo režimas** | Perjungti tarp Kadro režimo (<kbd>1</kbd>) ir Atlaso režimo (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Talpinti lange** | Automatiškai centruoti aktyvų kadrą darbo srityje |
| <kbd>F1</kbd> | **Žinynas** | Atverti sparčiųjų klavišų langą |

---

## Pradžia

### Paruošti dvejetainiai failai

Atsisiųskite iš anksto sukompiliuotus, savarankiškus paketus iš **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** arba įsidiekite per **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Atsisiųskite `OniAnvil-1.5.0-windows-x86_64.zip`, išskleiskite ir dukart spustelėkite `OniAnvil.exe`.
- **Linux**: Atsisiųskite `OniAnvil-1.5.0-linux-x86_64.tar.gz` (nešiojamasis) arba įdiekite `onianvil_1.5.0_amd64.deb` Debian/Ubuntu paketą:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Atsisiųskite `OniAnvil-1.5.0-macos-universal.zip`, išskleiskite ir nutempkite `OniAnvil.app` į aplanką Applications. Universalus dvejetainis failas veikia natyviai tiek Apple Silicon (M1/M2/M3/M4), tiek Intel Mac kompiuteriuose.
- **Žiniatinklis**: Paleiskite tiesiogiai naršyklėje be diegimo: **[Paleisti WebAssembly programą](https://rbm13s.github.io/OniAnvil/app/?lang=lt)**.
  > [!WARNING]
  > WebAssembly (naršyklės) versija turi **Eksperimentinės** statusą. Dėl naršyklės smėliadėžės apribojimų, WebGL/WebGPU skirtumų ir iškarpinės ribojimų gali pasitaikyti nedidelių grafinių trikdžių ar našumo skirtumų, palyginti su natyvia darbalaukio versija. Produkcijos darbui primygtinai rekomenduojama naudoti natyvią darbalaukio versiją.

---

### Kompiliavimas iš išeities kodo

#### Reikalavimai
- **Rust įrankių grandinė**: Įdiekite Rust (rekomenduojama 1.88+) iš [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux kūrimo priklausomybės** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Sukompiliuoti ir paleisti natyvią darbalaukio versiją
```bash
# Klonuoti saugyklą
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Paleisti testus
cargo test

# Sukompiliuoti ir paleisti optimizuotą leidimą
cargo run --release
```

#### 2. Sukompiliuoti WebAssembly versiją (per Trunk)
```bash
# Įdiegti wasm32 tikslą ir Trunk
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Paleisti vietinį kūrimo serverį
trunk serve

# Sukurti optimizuotus failus aplanke docs/app/
./build_wasm.sh        # Linux/macOS
./build_wasm.ps1       # Windows PowerShell
```

---

## Failo formatas ir papildinio architektūra

OniAnvil vengia uždarų dvejetainių formatų. Kiekvieną projektą sudaro du švarūs, versijų kontrolei tinkami failai:

```
my_character/
├── my_character.png            # Standartinis PNG spraitų lakšto atlasas (atveriamas bet kuriame variklyje)
└── my_character.onianvil.json  # Papildomas metaduomenų failas
```

`.onianvil.json` saugo:
- Drobės tinklelio konfigūraciją: kadro matmenys, stulpelių skaičius, kadrų skaičius.
- Sluoksnių hierarchijas: takelių pavadinimai, nepermatomumas, matomumas, užrakinimas, grupės, maišymo veiksenos ir apkirpimo kaukės.
- Animacijos žymas: pavadinimas, pradžios/pabaigos kadrų indeksai, atkūrimo kryptis (Pirmyn, Atgal, Pirmyn-atgal), kadrų trukmės.
- Paletės apibrėžimus: aktyvios spalvos, įvardytos išvaizdos, aktyvios išvaizdos indeksas.
- Pavyzdinio eskizo būseną: paveikslėlio kelias, mastelis, poslinkis, pasukimas, nepermatomumas, sluoksnio režimas.
- Atramos taškus: pasirinktiniai veiksmo taškai, ginklų inkarai ir susidūrimo centrai.

---

## Prisidėjimas ir padėkos

Prisidėjimas, klaidų pranešimai ir funkcijų pasiūlymai yra nuoširdžiai laukiami!
1. Sukurkite saugyklos šaką (Fork) GitHub.
2. Sukurkite funkcijos šaką: `git checkout -b feature/my-new-feature`.
3. Įrašykite pakeitimus: `git commit -am 'Add new pixel tool'`.
4. Išsiųskite šaką: `git push origin feature/my-new-feature`.
5. Atidarykite Pull Request.

### Padėkos
- Pradinį demonstracinį spraitą **"Cat 2D Pixel Art"** sukūrė **xzany** ([itch.io projekto puslapis](https://xzany.itch.io/cat-2d-pixel-art)).
- Sukurta su puikia **[egui](https://github.com/emilk/egui)** GUI biblioteka ir **[wgpu](https://wgpu.rs/)** grafikos ekosistema.
- Sąsajos piktogramas teikia **[Font Awesome Free](https://fontawesome.com)** (@fontawesome: piktogramos CC BY 4.0, šriftai SIL OFL 1.1, kodas MIT licencija).
- Įtrauktos retro paletės apima **DawnBringer** (Richard Fhager) paletes **DB8**, **DB16** ir **DB32** ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)) bei klasikinę **Windows 95 (256)** paletę.

---

## Licencija ir atsakomybės ribojimas

Šis projektas licencijuotas pagal **[MIT licenciją](../LICENSE)**. Galite laisvai naudoti, keisti, platinti ir integruoti OniAnvil komerciniuose bei asmeniniuose žaidimų kūrimo procesuose.

### Garantijos ir atsakomybės ribojimas
> [!IMPORTANT]
> **OniAnvil** platinamas **nemokamai** principu **„TOKS, KOKS YRA“** („AS IS“) ir **„KAIP PASIEKIAMAS“** („AS AVAILABLE“) be jokių tiesioginių ar numanomų garantijų.
>
> Jokiomis aplinkybėmis autorius (-iai), autorių teisių turėtojai ar bendraautoriai neatsako už jokią tiesioginę, netiesioginę, atsitiktinę, specialiąją ar pasekminę žalą (įskaitant duomenų praradimą, failų sugadinimą, aparatūros gedimą, prarastą pelną ar veiklos sutrikimą), atsiradusią dėl šios programinės įrangos naudojimo ar negalėjimo ja naudotis, net jei buvo pranešta apie tokios žalos galimybę. Šią programą naudojate visiškai savo pačių rizika.
