<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Pikselitaide- ja sipulinkuorianimaatiostudio pelivalmiille tekstuuriatlaksille**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klassinen-ergonomia-35-teemaa-37-kielt%C3%A4--kaatumisenpalautus)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#aloittaminen)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=fi)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Kokeile OniAnvilia selaimessa (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=fi)** *(⚠️ Kokeellinen koontiversio: voi sisältää WebGL/WASM-rajoituksia ja virheitä)* • **[🌐 Virallinen dokumentaatiosivusto](https://rbm13s.github.io/OniAnvil/fi.html)**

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
**Suomi** •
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

## Sisällysluettelo

- [Johdanto](#johdanto)
- [Keskeiset ominaisuudet yhdellä silmäyksellä](#keskeiset-ominaisuudet-yhdell%C3%A4-silm%C3%A4yksell%C3%A4)
- [Kuvakaappaukset ja visuaalinen kierros](#kuvakaappaukset-ja-visuaalinen-kierros)
- [Kattava työkaluhakemisto (18 työkalua)](#kattava-ty%C3%B6kaluhakemisto-18-ty%C3%B6kalua)
- [Toiminnallinen dokumentaatio](#toiminnallinen-dokumentaatio)
  - [1. Atlas-lähtöinen arkkitehtuuri ja avoin tallennus](#1-atlas-l%C3%A4ht%C3%B6inen-arkkitehtuuri-ja-avoin-tallennus)
  - [2. Tasoryhmät, 16 sekoitustilaa, leikkausmaskit ja aikajana](#2-tasoryhm%C3%A4t-16-sekoitustilaa-leikkausmaskit-ja-aikajana)
  - [3. Reaaliaikainen esikatselu ja koko näytön tila](#3-reaaliaikainen-esikatselu-ja-koko-n%C3%A4yt%C3%B6n-tila)
  - [4. Sipulinkuori (Onion Skinning) ja välikuvien luonti](#4-sipulinkuori-onion-skinning-ja-v%C3%A4likuvien-luonti)
  - [5. Malliluonnoskerros ja luonnoksen polttaminen pikseleiksi](#5-malliluonnoskerros-ja-luonnoksen-polttaminen-pikseleiksi)
  - [6. Proseduraaliset VFX- ja animaatiogeneraattorit](#6-proseduraaliset-vfx--ja-animaatiogeneraattorit)
  - [7. Tarkka valinta, RotSprite ja Scale2x](#7-tarkka-valinta-rotsprite-ja-scale2x)
  - [8. Pikselisuodattimet, reaaliaikaiset tehosteet ja Kynä-valikko](#8-pikselisuodattimet-reaaliaikaiset-tehosteet-ja-kyn%C3%A4-valikko)
  - [9. Paletinhallinta, hahmojen ulkoasut ja väriliu'ut](#9-paletinhallinta-hahmojen-ulkoasut-ja-v%C3%A4riliuut)
  - [10. Älykäs atlassovitus, .aseprite-yhteensopivuus ja vienti pelimoottoreihin](#10-%C3%A4lyk%C3%A4s-atlassovitus-aseprite-yhteensopivuus-ja-vienti-pelimoottoreihin)
  - [11. Klassinen ergonomia, 35 teemaa, 37 kieltä ja kaatumisenpalautus](#11-klassinen-ergonomia-35-teemaa-37-kielt%C3%A4-ja-kaatumisenpalautus)
  - [12. Tiilikartta- ja tiilisarjastudio (Tilemap & Tileset Studio)](#12-tiilikartta--ja-tiilisarjastudio-tilemap--tileset-studio)
  - [13. Sisäänrakennettu työpöydän MCP-palvelin (40 tekoälytyökalua ja PNG-näkö)](#13-sis%C3%A4%C3%A4nrakennettu-ty%C3%B6p%C3%B6yd%C3%A4n-mcp-palvelin-40-teko%C3%A4lyty%C3%B6kalua-ja-png-n%C3%A4k%C3%B6)
- [Ohjaimet ja pikanäppäimet](#ohjaimet-ja-pikan%C3%A4pp%C3%A4imet)
- [Aloittaminen](#aloittaminen)
  - [Valmiit binäärit](#valmiit-bin%C3%A4%C3%A4rit)
  - [Kääntäminen lähdekoodista](#k%C3%A4%C3%A4nt%C3%A4minen-l%C3%A4hdekoodista)
- [Tiedostomuoto ja rinnakkaisarkkitehtuuri](#tiedostomuoto-ja-rinnakkaisarkkitehtuuri)
- [Osallistuminen ja kiitokset](#osallistuminen-ja-kiitokset)
- [Lisenssi ja vastuuvapauslauseke](#lisenssi-ja-vastuuvapauslauseke)

---

## Johdanto

**OniAnvil** (*sanoista **Oni**on-Skinning + **Anvil** Sprite Forge*) on nopea, avoimen lähdekoodin pikselitaide- ja sprite-animaatiostudio, joka on kirjoitettu Rustilla. Se toimii natiivisti laitteistokiihdytyksellä (`wgpu`) Windowsissa, Linuxissa ja macOS Universal -alustalla sekä ilman asennusta nykyaikaisissa selaimissa WebAssemblyn (`glow`) kautta.

Useimmat sprite-editorit käsittelevät animaatioita erillisinä tasoina, jotka täytyy yhdistää, viipaloida ja pakata uudelleen ennen pelimoottoriin viemistä. **OniAnvil toimii atlas-lähtöisesti:** sprite-arkkitekstuuri (`atlas_rgba`) on ensisijainen totuuden lähde. Ruudut, tasoryhmät, sekoitustilat, animaatiotunnisteet, 9-Slice-marginaalit ja pelipisteet pysyvät aina synkronoituina atlaksen kanssa.

## Keskeiset ominaisuudet yhdellä silmäyksellä

- **Klassinen, häiriötön käyttöliittymä**: Tuttu työtila (18 kuvakepohjaista työkalua vasemmalla, piirtoalue keskellä, live-esikatselu ja paletti oikealla, moniraitainen aikajana alhaalla), <kbd>Tab</kbd>-keskittymistila, haettava **Komentovalikoima** ja täysin mukautettavat pikanäppäimet ristiriitojen tunnistuksella.
- **Nopea, kevyt ja kaikkialla toimiva**: Välitön natiivi Rust-käynnistys, inkrementaalinen pikselitarkka piirto, **Windows / Linux (`.tar.gz` & `.deb`) / macOS Universal / Selain (WASM)**, **37 natiivikieltä** ja **35 WCAG AA -tarkistettua teemaa**.
- **Sipulinkuori (Onion Skinning) ja välikuvat**: Moniruutuinen haamukuvatoisto (edellisen/seuraavan ruudun sävytys, peittävyyden vaimennus, silmukan ympärikierto) sekä **4 välikuvien interpolointitilaa** (*Pikselivirtaus*, *Yhtenäinen liike*, *Dither Morph*, *Ristihäivytys*).
- **Malliluonnoskerros ja luonnoksen rasterointi**: Piirrä PNG/JPEG/WebP-mallikuvien päälle (`1:1-pikselit`, skaalaus, kierto, peittävyys) tai muunna konsepti-/tekoälytaide suoraan teräviksi pikselispriteiksi **7 näytteenottotavan**, **10 rasterointialgoritmin** ja Chroma Key -taustanpoiston avulla.
- **Proseduraaliset VFX-, 2.5D-valaistus- ja fysiikkageneraattorit**: Saumattomasti silmukoiva **Tuli / VFX -generaattori** (toimintopisteseurannalla), **Kangasfysiikka FX**, **2.5D-valo- ja tekstuurimoottori** (maalattavat syvyys-/hehku-/kallistuskartat ja enintään 4 palettiin kohdistettua värivaloa), **Spriteen törmäävät fysiikkahiukkaset**, **Tyylitelty pikseliteksti**, **Iskukaari**, *Osumavälähdys*, *Jälkikuva*, *Automaattinen lepoanimaatio*, *Värikierto*, *Maavarjo* sekä live-esikatselulla varustettu **Siirto kierrätyksellä**.
- **Tiilikartta- ja tiilisarjastudio (Tilemap & Tileset Studio)**: Muunna pikselitasoja tiilikartoiksi ja takaisin, vaihda `Tiilet` / `Pikselit` -tilojen välillä (tiilen pikseleiden muokkaus päivittää kaikki esiintymät reaaliajassa), peilaa ja kierrä tiilisiveltimiä (`H`/`V`/`90°`), poista kaksoiskappaleet (`Yhdistä kaksoiskappaleet` symmetriatunnistuksella, `Poista käyttämättömät`) ja vie tiilisarja-arkkeina tai JSON-muodossa.
- **Ammattitason tasopino, `.aseprite`-yhteensopivuus ja WebM-vienti**: Sisäkkäiset **tasoryhmät**, **16 sekoitustilaa**, **leikkausmaskit**, ruutukohtainen **solun peittävyys**, binäärimuotoinen `.aseprite` / `.ase` **tuonti ja vienti**, puhtaasti Rustilla toteutettu **WebM-videovienti**, älykäs atlassovitus kaksoiskappaleiden poistolla, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` ja erävienti `.zip`.
- **Sisäänrakennettu työpöydän MCP-palvelin (40 tekoälytyökalua)**: Paikallinen `127.0.0.1:7842/mcp` Model Context Protocol -palvelin, jossa on **40 työkalua**, **PNG-näkö**, taustasilta, valinnainen Bearer-token-todennus sekä täysi Undo/Redo-tuki, jotta tekoälyagentit (Claude, Cursor, Antigravity) voivat tarkastella, piirtää, animoida ja viedä spritejä turvallisesti.
- **Sisäänrakennettu turvallisuus**: Estoton **45 sekunnin tausta-automaattitallennus** kaatumisenpalautuksella, atomiset `.png` + `.onianvil.json` -tallennukset, usean välilehden projektit ja **Visuaalinen historia** Kumoa/Tee uudelleen -toiminnoille.

---

## Kuvakaappaukset ja visuaalinen kierros

> 🎬 **Katso videodemot verkossa:** Kaikkien 8 työnkulku-, työkalu- ja generaattoridemon interaktiiviset HTML5-soittimet ovat saatavilla osoitteessa **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (tai suoraan kansiossa [`docs/video/`](video)):
> [Työnkulku ja sipulinkuori](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Polta luonnos spriteksi](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Välikuvien luonti](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Tuli-VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Iskukaari](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Proseduraaliset animaatiot](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 Ruudukko ja symmetria](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézier-käyrä](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Pääpiirtoalue ja studion työtila
*Huippusuorituskykyinen pikselityötila laitteistokiihdytetyllä näkymällä, moniraitaisella aikajanalla, reaaliaikaisella live-esikatselulla, palettiväreillä ja tarkoilla työkalupalkeilla.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvilin päätyötila (tumma)" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvilin päätyötila (vaalea)" width="950" />
</p>

<br/><br/>

### 2. Moniraitainen animaation aikajana
*Epälineaarinen moniraitainen aikajana pinotuilla tasoraidoilla (`V1, V2...`), linkitetyillä ruutujen soluilla (`🔗`), keston kertoimilla ja nimetyillä värikoodatuilla animaatiotunnisteilla.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvilin moniraitainen aikajana" width="950" />
</p>

<br/><br/>

### 3. Tarkat työkalut ja toimintopalkki
*Täysi 18 työkalun piirtojärjestelmä 1- ja 2-sarakkeisilla kuvakepohjaisilla telakointitiloilla (`34×28` kuvakepainikkeet vihjeteksteineen) sekä selkeä kontekstipalkki siveltimen koolle, pikselitarkalle piirrolle, alfan lukitukselle, symmetrialle (vaaka, pysty, nelinkertainen, vinottainen, 8×) ja näkymätiloille.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvilin toimintopalkki" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvilin 2-sarakkeinen työkalupaneeli" />
</p>

<br/><br/>

### 4. Reaaliaikainen live-esikatselu ja koko näytön esikatselu
*Erillinen live-toistopaneeli tunnistesuodatuksella, käänteisellä/edestakaisella toistolla, säädettävällä FPS:llä, zoomaus-/vieritysohjaimilla sekä rajatulla koko näytön esikatseluikkunalla (`Sovita` / zoomaus).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvilin live-esikatselu" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvilin live-esikatselun zoomaus" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Koko näytön sprite-esikatselu" />
</p>

<br/><br/>

### 5. Paletinhallinta, värienhaku ja väriliu'ut
*Monipuolinen värimoottori etu-/taustaväriruuduilla, automaattisella kahden pisteen väriliu'un luonnilla ja nimetyillä palettiulkoasujen vaihdoilla.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvilin paletti ja värivaihdot" />
</p>

<br/><br/>

### 6. Malliluonnoksen piirtäminen ja edistynyt "Polta luonnos spriteksi"
*Lataa konseptiluonnoksia tai valokuvia taustakerrokseksi/päällyskerrokseksi muunnosohjaimilla, älykkäällä palettiin kohdistuvalla värinpoiminnalla ja moniruutuisella sipulinkuorella.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvilin luonnoskerros ja sipulinkuori" />
</p>

<br/>

#### Polta luonnos spriteksi (konsepti- ja tekoälytaiteen rasteroija)
*Muunna malliluonnokset ja tekoälytaide suoraan teräviksi pikselispriteiksi 7 tarkan näytteenottoalgoritmin (Hallitseva, Mediaani, Kontrastiprioriteetti, Maksimikroma, Gaussinen, Alueen keskiarvo, Keskipiste), 10 rasterointitilan (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Sininen kohina, Pyyhkäisyjuovat) ääriviivasuojauksella sekä Chroma Key -taustanpoistolla (tukee sekä pikselöidyn spriten että alkuperäisen luonnoksen näytteenottoa).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Polta luonnos spriteksi -ikkuna" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Polta luonnos -live-esikatselu" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Näytteenottotilat" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 rasterointitilaa" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Taustanpoisto ja värisäätö" />
</p>

<br/><br/>

### 7. Nivel- ja toimintopisteet
*Määritä spriten kiintopiste ja mukautetut nimetyt pelipisteet (aseankkurit, ammuksen lähtöpisteet, pää, askel) interaktiivisilla piirtoalueen kahvoilla.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvilin nivel- ja toimintopisteet" />
</p>

<br/><br/>

### 8. Arkkileikkuri, 9-Slice-skaalaus ja interaktiivinen 9-Slice-esikatselu
*Automaattinen sprite-rajojen tunnistus, 9-Slice-käyttöliittymämarginaalien määritys sekä interaktiivinen 9-Slice-koonmuutoksen esikatselu yhden napsautuksen JSON-kopioinnilla.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvilin arkkileikkuri" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvilin 9-Slice-säädin" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktiivinen 9-Slice-esikatselu" />
</p>

<br/><br/>

### 9. Reaaliaikaiset kuvatehosteet ja pikselisuodattimet (live-esikatselulla)
*Kaikissa tehosteikkunoissa on live-esikatselu piirtoalueella, interaktiiviset pipetit, Käyrät/Posterointi/Värikylläisyyden poisto/Pisteenpoisto -pikselisuodattimet sekä tuhoamaton peruutus.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Pikselisuodattimet" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Reunaviivageneraattori" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Korvaa väri" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Sävy, kylläisyys ja kontrasti" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matriisisuodatin" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Kohdista palettiin" />
</p>

<br/><br/>

### 10. Proseduraaliset VFX- ja animaatiogeneraattorit
*Luo saumattomasti silmukoivaa tulta, savua ja plasmaa toimintopisteseurannalla, osumavälähdyksiä / jälkikuvia / lepoanimaatioita / värikiertoja / maavarjoja, iskukaaria sekä live-esikatsellun siirron kierrätyksellä.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Tuli / VFX -generaattori" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Proseduraaliset animaatiogeneraattorit" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Iskukaaren generaattori" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Siirto kierrätyksellä" />
</p>

<br/><br/>

### 11. Piirtoalueen ruudukko- ja taustatilat
*Vaihda saumattomasti pikseliruudukon, tiiliruudukon, tumman ruutukuvion, vaalean ruutukuvion ja mukautetun yksivärisen taustan välillä.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Ruudukko ja tumma ruutukuvio" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Vaalea ruutukuvio" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Mukautettu yksivärinen tausta" />
</p>

<br/><br/>

### 12. Uuden projektin ohjattu toiminto
*Määritä projektin piirtoalueen mitat, ruudut ja sarakeruudukko sekä valitse yli 20 autenttisesta retropaletista projektia luodessasi.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Uusi projekti -ikkuna" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Uuden projektin paletit" />
</p>

<br/><br/>

### 13. 35 autenttista retro- ja modernia teemaa
*Sisältää DaisyUI-tyyliset väripistekuvakkeet, tiiviin vieritettävän pudotusvalikon, tumman ja vaalean studiotilan, CRT-meripihka-/vihreä-/syaanifosforit, retrokonsolit (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) ja suunnittelijateemat.*
<p align="center">
  <img src="screenshots/themes.png" alt="Teemavalikko" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT-meripihkateema" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX-teema" />
</p>

<br/><br/>

### 14. Valikkojärjestelmä, Komentovalikoima ja mukautettavat pikanäppäimet
*Tiiviit kuvakkeilla tasatut ylävalikot (`Tiedosto`, `Muokkaa`, `Valitse`, `Suodattimet`, `Kynä`, `Luo`, `Näytä`, `Kieli`, `Ohje`), haettava Komentovalikoima, täysi pikanäppäinten mukautus ristiriitasuojauksella sekä ryhmitelty yhden näkymän pikanäppäinopas.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Tiedosto-valikko" />
  <img src="screenshots/edit_menu.png" alt="Muokkaa-valikko" />
  <img src="screenshots/select_menu.png" alt="Valitse-valikko" />
  <img src="screenshots/filters_menu.png" alt="Suodattimet-valikko" />
  <img src="screenshots/pen_menu.png" alt="Kynä-valikko (Kokeellinen)" />
  <img src="screenshots/generate_menu.png" alt="Luo-valikko" />
  <img src="screenshots/view_menu.png" alt="Näytä-valikko" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Komentovalikoima" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Määritä pikanäppäimet" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Pikanäppäinohje-ikkuna" />
</p>

<br/><br/>

### 15. 9 pisteen kankaan koon muutos (ankkurikiinnitys)
*Interaktiivinen 9 pisteen ankkuriruudukko (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) piirtoalueen laajentamiseen tai rajaamiseen pitäen pikselisisällön kiinnitettynä mihin tahansa kulmaan tai keskikohtaan.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9 pisteen kankaan koon muutos" />
</p>

<br/><br/>

### 16. Välikuvien luonti ja liikesynteesi
*Luo välikuvia kahden avainkuvan välille 4 erikoistuneella liikealgoritmilla (Pikselivirtaus, Yhtenäinen liike, Dither Morph, Ristihäivytys) live-toiston esikatselulla.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Välikuvien luonti -ikkuna" />
</p>

</div>

---

## Kattava työkaluhakemisto (18 työkalua)

OniAnvil sisältää 18 tarkkaa piirto-, sivellin-, muoto-, valinta- ja metatietotyökalua. Kuvakkeet on piirretty avoimen lähdekoodin **Font Awesome Free** -kuvakepaketin avulla *(Kuvakkeet: CC BY 4.0, Fontit: SIL OFL 1.1)*.

| Työkalu | Kuvake | Pikanäppäin | Sivellinkoko | Pikselitarkka | Kuvaus |
|:---|:---:|:---:|:---:|:---:|:---|
| **Lyijykynä** | ✏️ | <kbd>B</kbd> | 1..32 px | Kyllä | Ensisijainen piirtotyökalu inkrementaalisella **Pikselitarkalla** kulmansiivouksella, mukautetuilla valintaleimasimilla (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) ja leimasimen kierrolla. |
| **Pyyhekumi** | 🧹 | <kbd>E</kbd> | 1..32 px | Kyllä | Pyyhkii pikselit läpinäkyviksi (`[0, 0, 0, 0]`), tukee Pikselitarkkaa tilaa 1 px:llä ja oikean painikkeen värinkorvausta. |
| **Pipetti** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Ei | Vasen napsautus poimii etualavärin; oikea napsautus poimii taustavärin piirtoalueelta, tasoilta tai malliluonnoksesta. |
| **Täyttö** | 🪣 | <kbd>G</kbd> | — | Ei | Jono-pohjainen BFS-täyttö säädettävällä väritoleranssilla (`0..=255`) ja valintarajoituksella. |
| **Liukuväri** | 🌈 | <kbd>G</kbd> *(vaihda)* | — | Ei | Lineaarinen, säteittäinen ja kulmaliukuväri etu- ja taustavärin välillä esiasetuksilla ja Bayer-/rasterointivaihtoehdoilla. |
| **Viiva** | 📏 | <kbd>L</kbd> | 1..16 px | Ei | Bresenham-viivatyökalu reaaliaikaisella esikatselulla ja <kbd>Shift</kbd>-akselilukituksella (45°/90°). |
| **Käyrä** | 〰️ | <kbd>C</kbd> | 1..16 px | Kyllä | 3 napsautuksen neliöllinen Bézier-käyrä (Pikselitarkka tuettu 1 px:llä). |
| **Suorakulmio** | ⬜ | <kbd>U</kbd> | 1..16 px | Ei | Ääriviivalliset tai täytetyt suorakulmiot. Pidä <kbd>Shift</kbd> painettuna 1:1-neliölle. |
| **Ellipsi** | ⭕ | <kbd>O</kbd> | 1..16 px | Ei | Keskipisteellipsit ja -ympyrät. Pidä <kbd>Shift</kbd> painettuna täydelliselle ympyrälle. |
| **Rasterisivellin** | 🏁 | <kbd>D</kbd> | 1..32 px | Ei | Maalaa vuorottelevia shakkiruutukuvioita etuala- ja taustavärin välillä. |
| **Varjostustyökalu** | 🌓 | <kbd>S</kbd> | 1..32 px | Ei | Inkrementaalinen vaalennus (Dodge) ja tummennus (Burn) aktiivisen paletin väriliu'uissa. |
| **Ruisku** | 💨 | <kbd>Y</kbd> | 1..32 px | Ei | Satunnaistettu pikseliruisku säädettävällä tiheydellä/säteellä ja reunakierrätyksellä. |
| **Tahra** | 👆 | <kbd>K</kbd> | 1..32 px | Ei | Esikerrotun alfan suhteen turvallinen pikselitahraus ilman tummia reunakehiä. |
| **Hajonta** | ✨ | <kbd>J</kbd> | 1..32 px | Ei | Hajottaa siveltimen jälkiä tai tallennettuja leimasimia satunnaisella siirtymällä ja kierrolla. |
| **Suorakulmainen valinta** | ⬚ | <kbd>M</kbd> | — | Ei | Suorakulmainen valinta animoiduilla kulkevilla muurahaisilla, Lisää/Vähennä/Leikkaa-tiloilla ja siirrolla. |
| **Lassovalinta** | ➰ | <kbd>Q</kbd> | — | Ei | Vapaamuotoinen monikulmiolasso ruuturajatulla non-zero winding -täytöllä myös itseään leikkaaville silmukoille. |
| **Taikasauva** | 🪄 | <kbd>W</kbd> | — | Ei | Yhtenäinen tai koko ruudun samanväristen pikselien valinta säädettävällä RGB-toleranssilla. |
| **Nivel- ja toimintopisteet** | 🎯 | <kbd>P</kbd> | — | Ei | Spriten kiintopisteen (`0..=fw`, `0..=fh`) ja nimettyjen pelipisteiden (`ase`, `pää`, `lähtöpiste` jne.) interaktiivinen asetus. |

---

## Toiminnallinen dokumentaatio

### 1. Atlas-lähtöinen arkkitehtuuri ja avoin tallennus

OniAnvilissa päätekstuuriatlas (`atlas_rgba`) edustaa todellista sprite-arkkitekstuuria sellaisena kuin pelimoottori sen lataa:
- **Ruututila (`1`)**: Keskittyy yhteen aktiiviseen animaation ruutuun päivittäen sen solun atlakseen välittömästi.
- **Atlastila (`2`)**: Näyttää koko sprite-arkin ruudukon yleiskatsausta ja erämuokkauksia varten.
- **Kaksoisrinnakkaistallennus**: Projektit tallennetaan tavallisena häviöttömänä `.png`-sprite-arkkina sekä kevyenä `.onianvil.json`-rinnakkaistiedostona, joka sisältää tasoryhmät, sekoitustilat, tunnisteet, keston kertoimet, nivelpisteet, 9-Slice-marginaalit ja palettiulkoasut.
- **9 pisteen kankaan koon muutos, uudelleenruudukointi ja automaattirajaus**: Laajenna tai rajaa piirtoalue kiinnitettynä mihin tahansa 9 pisteestä (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), määritä ruudukko uudelleen tai rajaa tyhjät reunat `Muokkaa`-valikosta.

### 2. Tasoryhmät, 16 sekoitustilaa, leikkausmaskit ja aikajana

Alapaneelin aikajana yhdistää epälineaarisen editoinnin raidat ammattitason kompositio-ohjaimiin:
- **Tasoryhmät ja hierarkia**: Järjestä tasot kutistettaviin kansioihin sisennys-/ulonnuspainikkeilla.
- **16 sekoitustilaa, leikkausmaskit ja solun peittävyys**: Kompositioi tiloilla Normaali, Kerto, Suodin, Peitto, Tummenna, Vaalenna, Värivaalennus, Väritummennus, Kova valo, Pehmeä valo, Erotus, Poissulkeminen, Sävy, Kylläisyys, Väri ja Kirkkaus; leikkaa tasot alempaan tasoon; ja säädä ruutukohtaista solun peittävyyttä ilman raitojen monistamista.
- **Raita- ja ruututoiminnot**: Näkyvyys, muokkauslukitus, yhdistäminen alaspäin, keston kertoimet (`2×`, `3×`), linkitetyt solut (`🔗`), värikoodatut animaatiotunnisteet (`idle`, `walk`, `attack`) ja Eteenpäin / Taaksepäin / Edestakainen toisto (`1..=120` FPS).

### 3. Reaaliaikainen esikatselu ja koko näytön tila

- **Live-esikatselupaneeli**: Toistaa animaatiot riippumatta piirtoalueen zoomauksesta/panoroinnista tunnistesuodatuksella, nopeudensäädöllä, zoomaus-/vieritysohjaimilla ja synkronoiduilla taustoilla (tumma/vaalea ruutukuvio, mukautettu yksivärinen tai magenta `#FF00FF`).
- **Koko näytön sprite-esikatselu**: Häiriötön ikkuna siluetin ja animaation ajoituksen tarkasteluun koko näytöllä (`Sovita` / zoomaus).

### 4. Sipulinkuori (Onion Skinning) ja välikuvien luonti

- **Edistynyt sipulinkuori**: Edellisen/seuraavan ruudun itsenäinen sävytys, säädettävät peittävyyden vaimennuskäyrät, silmukan ympärikierto ensimmäisen ja viimeisen ruudun välillä sekä <kbd>Välilyönti</kbd>-pikavilkaisu.
- **Välikuvien luonti (Kokeellinen)**: Syntetisoi välikuvia kahden avainkuvan välille **4 liikealgoritmilla**:
  - **Pikselivirtaus** (vektorisiirtymäpolut),
  - **Yhtenäinen liike** (jäykkien klustereiden seuranta säilyttäen yhtenäiset siluetit),
  - **Dither Morph** (järjestetty Bayer-siirtymä),
  - **Ristihäivytys** (pehmeä alfasekoitus),
  kaksisuuntaisella / eteenpäin / taaksepäin -virtauksella, aktiivisen tason tai kaikkien tasojen laajuudella ja interaktiivisella esikatselulla.

### 5. Malliluonnoskerros ja luonnoksen polttaminen pikseleiksi

- **Malliluonnoskerros**: Lataa PNG-, JPEG- tai WebP-mallikuvia tausta- tai päällyskerrokseksi zoomauksella, siirrolla, kierrolla, peittävyydellä, `1:1-pikselit`-valinnalla ja palettiin kohdistuvalla pipetillä.
- **Polta luonnos spriteksi**: Muunna konseptitaide tai tekoälykuvat teräviksi pikselispriteiksi **7 näytteenottotavalla** (*Hallitseva*, *Mediaani*, *Kontrastiprioriteetti*, *Maksimikroma*, *Gaussinen*, *Alueen keskiarvo*, *Keskipiste*), **10 rasterointialgoritmilla** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Sininen kohina*, *Pyyhkäisyjuovat*) ääriviivasuojauksella, Chroma Key -taustanpoistolla sekä kontrastin ja kylläisyyden säädöllä.

### 6. Proseduraaliset VFX- ja animaatiogeneraattorit

- **Tuli / VFX -generaattori**: Saumattomasti silmukoiva tuli, savu ja plasma esiasetuksilla, rasteroinnilla, tuuli-/turbulenssisäätimillä, `Toimintopiste`-seurannalla ja yhden napsautuksen leipomisella uudelle tasolle.
- **Kangasfysiikka FX**: Animoi viitat, liput, viirit, hiukset ja hameet 5 esiasetuksella, interaktiivisella kiinnityspisteiden asettamisella suoraan esikatselussa, tuuli-/aalto-/puuskafysiikalla, dynaamisella laskosvarjostuksella, palettikohdistuksella ja saumattomalla `4/6/8/12/16` ruudun silmukan leipomisella.
- **2.5D-valo- ja tekstuurimoottori**: Automaattisesti viistetyt ja maalattavat syvyys-/kohokuvio-/kallistuskartat (`Koholla`, `Tasainen`, `Syvä`, `Hehku`, `Kallistus`), enintään **4 raahattavaa värivaloa** tiukasti aktiiviseen palettiin kvantisoituina, 5 proseduraalista mikrokohokuviotekstuuria (`Kivi`, `Metalli`, `Puu`, `Tiili`, `Suomut`) sekä saumaton `Staattinen / Kiertorata / Pyyhkäisy / Pulssi` -valosilmukoiden leipominen.
- **Spriteen törmäävien fysiikkahiukkasten generaattori**: 6 esiasetusta (`Kipinät`, `Sade`, `Lumi`, `Pöly`, `Lima`, `Hehkut`), 4 lähetintä (`Piste`, `Viiva`, `Ympyrä`, `Spriten reuna`), aliaskellettu pikselitörmäys ja pinnan normaalin mukainen kimpoaminen peittävistä sprite-silueteista ja lattiasta, 3-väriset elinkaaren liukuvärit, palettikohdistus ja saumaton silmukan leipominen.
- **Tyylitelty pikseliteksti**: 3 sisäänrakennettua puhdasta Rust-bittikarttafonttia (`Classic 5×7` täydellä latinalaisella ja kyrillisellä merkistöllä, `Compact 3×5`, `Bold 7×7`), 5 tyyliesiasetusta (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), liukuvärit Bayer 2×2 -rasteroinnilla, ääriviivat, varjot ja valinnainen aaltoanimaatio.
- **Proseduraaliset animaatiogeneraattorit**: Luo *Osumavälähdys*, *Jälkikuva*, *Automaattinen lepoanimaatio*, *Värikierto* ja *Maavarjo* suoraan atlakseen.
- **Iskukaaren generaattori**: Luo pyyhkäiseviä lähitaisteluaseen kaaria säädettävällä kaarella, paksuudella ja häivytyksellä.
- **Siirto kierrätyksellä**: Siirrä piirtoalueen pikseleitä vaaka-/pystysuunnassa reunojen yli live-esikatselulla saumattomien tiilien rakentamiseen.

### 7. Tarkka valinta, RotSprite ja Scale2x

- **Valintatyökalut**: Suorakulmainen valinta, scanline non-zero winding -monikulmiolasso, Taikasauva, Laajenna / Supista / Reunus (ympyrä, neliö, vinoneliö), Käännä valinta, Poista sekä ruutujen välinen leikepöytä Kopioi/Leikkaa/Liitä.
- **Pikseliturvalliset muunnokset**: Vapaa kulmakierto **RotSprite**- tai Lähin naapuri -algoritmilla (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) sekä **Scale2x**-skaalaus ilman sumennusta.
- **Piirtoalueen ergonomia**: Lukitse alfa, tilapäinen vaakasuuntainen näkymän peilaus (<kbd>Alt</kbd>+<kbd>F</kbd>), viivaimet ja apuviivat (<kbd>Ctrl</kbd>+<kbd>R</kbd>) sekä **8-suuntainen / vinottainen symmetria** ja `3×3`-, vaaka- ja pystysuuntainen toistuva maalaus reunojen yli.

### 8. Pikselisuodattimet, reaaliaikaiset tehosteet ja Kynä-valikko

- **Pikselisuodattimet**: Käyrät (RGB + R/G/B-kanavat), Posterointi, Värikylläisyyden poisto (Rec.709-luminanssi) ja Pisteenpoisto reaaliaikaisella esikatselulla.
- **Reaaliaikaiset tehosteet**: Korvaa väri (<kbd>Shift</kbd>+<kbd>R</kbd>) piirtoalue-/palettipipeteillä, HSV-säätö (<kbd>Ctrl</kbd>+<kbd>U</kbd>), automaattinen reunaviivageneraattori (ulkopuoli/sisäpuoli, ympyrä/neliö/vinoneliöliitokset), 3×3-konvoluutiomatriisit (Sumennus, Terävöitys, Reunantunnistus, Kohokuvio) sekä yhden napsautuksen yksittäisten pikselien siivous.
- **Kynä-valikko (Kokeellinen)**: Selkeästi eroteltu ylävalikko piirtopöydän paineohjaukselle (Koko / Peittävyys), siveltimen vakaimelle ja sivellinesiasetuksille.

### 9. Paletinhallinta, hahmojen ulkoasut ja väriliu'ut

- **25+ sisäänrakennettua palettia**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 ja monet muut.
- **Tuonti ja vienti**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) ja `.png`-värikartat.
- **Hahmojen ulkoasut (palettivaihdot) ja liu'ut**: Määritä nimettyjä ulkoasuja (Oletus, Kulta, Varjo jne.) välittömällä koko atlaksen uudelleenvärityksellä, palettiin kohdistuksella rasteroinnilla sekä automaattisella 2 pisteen väriliu'un luonnilla.

### 10. Älykäs atlassovitus, .aseprite-yhteensopivuus ja vienti pelimoottoreihin

- **Älykäs atlassovitus**: Rajaa tyhjät reunat, kahden potenssi (POT) -koot, reunojen ekstruusio (estää tekstuurivuodon), **ohita tyhjät ruudut** ja **tallenna identtiset ruudut kerran** tunnisteet ja leikkaukset tarkasti säilyttäen.
- **Binäärimuotoinen `.aseprite` / `.ase` tuonti ja vienti**: Säilyttää tasot, ryhmät, linkitetyt solut, sekoitustilat, ruutujen kestot, tunnisteet ja leikkaukset (8-bittinen indeksoitu ja RGBA).
- **Moottori- ja resurssiviennit**: Puhtaasti Rustilla toteutettu **WebM-videovienti** (`.webm` VP8-kooderi laatu-/skaala-/FPS-esiasetuksilla), Godot 4 `SpriteFrames` (`.tres`), standardi sprite-arkin JSON, animoitu `GIF`, animoitu `APNG`, Windows `.ico` / `.cur` (nivelpisteillä), PNG-sarja `.zip` sekä **Erävienti (.zip)** tunnisteen, tason tai 9-Slice-osien mukaan.
- **Arkkileikkuri ja interaktiivinen 9-Slice**: Tunnista ruutujen rajat automaattisesti raaka-arkeista ja testaa skaalautuvia 9-Slice-elementtejä yhden napsautuksen JSON-viennillä.

### 11. Klassinen ergonomia, 35 teemaa, 37 kieltä ja kaatumisenpalautus

- **Komentovalikoima ja mukautettavat pikanäppäimet**: Etsi mikä tahansa toiminto Komentovalikoimasta, määritä pikanäppäimet uudelleen ristiriitasuojauksella ja tarkastele kaikkia sidontoja ryhmitellyssä yhden näkymän Pikanäppäin-ikkunassa (<kbd>F1</kbd>).
- **Keskittymistila ja välilehdet**: Piilota kaikki paneelit painamalla <kbd>Tab</kbd>, työskentele useassa projektissa välilehdillä ja avaa viimeisimmät tiedostot aloitusnäytöstä tai kohdasta `Tiedosto → Avaa viimeisimmät`.
- **35 teemaa ja 37 kieltä**: Studio Tumma/Vaalea, Järjestelmä (automaattisesti synkronoituva vaalea aikajana), CRT-päätteet ja retrokonsoli-/PC-teemat — kaikki WCAG AA -kontrastitarkistettuja — sekä täydet natiivikäännökset **37 kielellä**.
- **Automaattitallennus ja visuaalinen historia**: 45 sekunnin estoton tausta-automaattitallennus kaatumisenpalautuksella, atomiset rinnakkaistallennukset ja Visuaalinen historia Kumoa/Tee uudelleen -toiminnoille.

### 12. Tiilikartta- ja tiilisarjastudio (Tilemap & Tileset Studio)

- **Kaksisuuntainen tasomuunnos**: Muunna mikä tahansa pikselitaso `8×8`, `16×16`, `24×24` tai `32×32` tiilikartaksi ja leivo takaisin pikseleiksi (aktiiviselle tai uudelle tasolle) täydellä Undo-tuella.
- **`Tiilet`- ja `Pikselit`-tilat reaaliaikaisella synkronoinnilla**: Aseta, pyyhi ja poimi tiiliä `Peilaa H`, `Peilaa V` ja `Kierrä 90°` -muunnoksilla `Tiilet`-tilassa, tai maalaa yksittäisen tiilen pikseleitä `Pikselit`-tilassa päivittääksesi kaikki esiintymät koko kartassa välittömästi.
- **Tiilisarjan optimointi ja vienti**: Poista kaksoiskappaleet **Yhdistä kaksoiskappaleet** -toiminnolla (tunnistaa valinnaisesti peilatut/kierretyt symmetriat), poista käyttämättömät tiilet **Poista käyttämättömät** -toiminnolla, kopioi tiivis **Tiilikartan JSON** tai leivo optimoitu **Tiilisarja-arkki** uudelle tasolle.

### 13. Sisäänrakennettu työpöydän MCP-palvelin (40 tekoälytyökalua ja PNG-näkö)

OniAnvil sisältää työpöytäversioissa sisäänrakennetun paikallisen **Model Context Protocol (MCP)** -palvelimen (`Ohje → MCP-palvelin (AI-agentit)...`), jonka avulla tekoälyagentit (Claude, Cursor, Antigravity ja muut MCP-asiakkaat) voivat tarkastella, piirtää, animoida, suodattaa ja viedä avoimia sprite-projekteja turvallisesti.

- **Paikallinen ja turvallinen**: Sitoutuu tiukasti osoitteeseen `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), on oletuksena pois päältä, tukee valinnaista **Bearer-token**-todennusta, näyttää reaaliaikaisen **Viimeaikainen agenttitoiminta** -tarkastuslokin, sisältää yhden napsautuksen **Kopioi MCP-asetus-JSON** -painikkeen, ajaa taustasiltaa jotta agentit toimivat myös ikkunan ollessa taustalla, ja käärii jokaisen muokkaavan työkalun täyteen **Undo/Redo**-historiaan.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Luokka | Määrä | Toteutetut MCP-työkalut |
|:---|:---:|:---|
| **Projekti, navigointi ja historia** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Näkö ja pikselitarkastus** | 3 | `render_frame_png` *(base64 PNG -kuvasisältö)*, `render_spritesheet_png` *(base64 PNG -atlas)*, `get_frame_pixels` |
| **Piirtoprimitiivit ja pikseliruudukko** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII-palettitaide)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Ruututoiminnot ja muunnokset** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Tasot ja sekoitus** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(näkyvyys, peittävyys, sekoitustila, lukitus)*, `move_layer`, `merge_layer_down` |
| **Paletit** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Suodattimet, proseduraaliset FX:t ja välikuvat** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Nivelpiste, liitospisteet ja vienti** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Ohjaimet ja pikanäppäimet

> [!NOTE]
> Käytä macOS:ssa **<kbd>Command (⌘)</kbd>** -näppäintä kaikkialla, missä alla lukee **<kbd>Ctrl</kbd>**.

| Pikanäppäin | Työkalu / Toiminto | Kuvaus |
|:---|:---|:---|
| <kbd>B</kbd> | **Lyijykynä** | 1 px tarkka piirto valinnaisella Pikselitarkka-tilalla |
| <kbd>E</kbd> | **Pyyhekumi** | Pyyhi pikselit läpinäkyviksi |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipetti** | Poimi väri piirtoalueelta tai malliluonnoksesta |
| <kbd>G</kbd> | **Täyttö / Liukuväri** | Vaihda täytön ja rasteroidun liukuvärin välillä |
| <kbd>L</kbd> | **Viiva** | Piirrä suoria viivoja live-esikatselulla ja Shift-lukituksella |
| <kbd>C</kbd> | **Käyrä** | 3 napsautuksen neliöllinen Bézier-käyrätyökalu |
| <kbd>U</kbd> | **Suorakulmio** | Geometrinen suorakulmio ja neliö (ääriviiva/täyttö) |
| <kbd>O</kbd> | **Ellipsi** | Geometrinen ellipsi ja ympyrä (ääriviiva/täyttö) |
| <kbd>D</kbd> | **Rasterisivellin** | Maalaa shakkiruutukuvioisia rasterikuvioita |
| <kbd>S</kbd> | **Varjostustyökalu** | Inkrementaalinen vaalennus / tummennus palettiliu'ussa |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Ruisku / Tahra / Hajonta** | Pikseliruisku, alfan suhteen turvallinen tahra ja leimasinhajonta |
| <kbd>M</kbd> | **Suorakulmainen valinta** | Suorakulmainen aluevalinta kulkevilla muurahaisilla |
| <kbd>Q</kbd> | **Lassovalinta** | Vapaamuotoinen monikulmiovalinta |
| <kbd>W</kbd> | **Taikasauva** | Valitse yhtenäiset värialueet |
| <kbd>P</kbd> | **Nivelpisteet** | Aseta spriten kiintopiste ja toimintopisteet |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Keskittymistila / Peilaa näkymä** | Piilota sivupaneelit (<kbd>Tab</kbd>) tai peilaa näkymä (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Vaihda värit** | Vaihda etuala- ja taustaväri keskenään |
| <kbd>[</kbd> / <kbd>]</kbd> | **Siveltimen koko** | Pienennä / Suurenna sivellintä (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopioi** | Kopioi valitut pikselit leikepöydälle |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Leikkaa** | Leikkaa valitut pikselit leikepöydälle |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Liitä** | Liitä pikselit leikepöydältä aktiiviseen ruutuun |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Poista** | Tyhjennä aktiivisen valinnan pikselit |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Valitse kaikki** | Valitse kaikki pikselit aktiivisessa ruudussa |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Poista valinta** | Tyhjennä aktiivinen valintamaski |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Käännä valinta** | Käännä aktiivinen valintamaski |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Kahdenna ruutu** | Kahdenna aktiivinen ruutu aikajanalla |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Kankaan koko** | Avaa 9 pisteen ankkurikoonmuutosikkuna |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Toista / Tauko** | Vaihda animaation toisto päälle/pois aikajanalla |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Korvaa väri** | Avaa Korvaa väri -ikkuna live-esikatselulla |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Värisäätö** | Avaa HSV-sävy-, kylläisyys- ja kontrastisäätö |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Vapaa kierto** | Avaa vapaan kulmakierron ikkuna (RotSprite) |
| <kbd>Space</kbd> + Veto / Keskipainike | **Panoroi** | Tasainen ääretön panorointi piirtoalueella |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Rulla / <kbd>+</kbd> / <kbd>-</kbd> | **Zoomaa** | Pikselitarkka zoomaus osoittimen kohdalle |
| <kbd>1</kbd> / <kbd>2</kbd> | **Näkymätila** | Vaihda Ruututilan (<kbd>1</kbd>) ja Atlastilan (<kbd>2</kbd>) välillä |
| <kbd>F</kbd> | **Sovita näkymään** | Keskitä ja sovita aktiivinen ruutu työtilaan |
| <kbd>F1</kbd> | **Ohje** | Avaa pikanäppäinikkuna |

---

## Aloittaminen

### Valmiit binäärit

Lataa esikäännetyt, itsenäiset binäärit **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** -sivulta tai asenna **[itch.io](https://rbm13s.itch.io/onianvil)** -palvelun kautta:

- **Windows**: Lataa `OniAnvil-1.5.0-windows-x86_64.zip`, pura ja kaksoisnapsauta `OniAnvil.exe`.
- **Linux**: Lataa `OniAnvil-1.5.0-linux-x86_64.tar.gz` (kannettava) tai asenna `onianvil_1.5.0_amd64.deb` Debian/Ubuntu-paketti:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Lataa `OniAnvil-1.5.0-macos-universal.zip`, pura ja vedä `OniAnvil.app` Ohjelmat-kansioon. Universaali binääri toimii natiivisti sekä Apple Silicon (M1/M2/M3/M4) että Intel Mac -koneissa.
- **Selain**: Käytä suoraan selaimessa ilman asennusta: **[Käynnistä WebAssembly-sovellus](https://rbm13s.github.io/OniAnvil/app/?lang=fi)**.
  > [!WARNING]
  > WebAssembly-selainversio on **Kokeellinen**. Selaimen hiekkalaatikkorajoitusten, WebGL/WebGPU-erojen ja leikepöytärajoitusten vuoksi saattaa esiintyä pieniä graafisia häiriöitä tai suorituskykyeroja natiiviin työpöytäversioon verrattuna. Tuotantokäyttöön suositellaan vahvasti natiivia työpöytäversiota.

---

### Kääntäminen lähdekoodista

#### Esivaatimukset
- **Rust-työkaluketju**: Asenna Rust (1.88+ suositeltu) osoitteesta [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linuxin käännösriippuvuudet** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Käännä ja suorita natiivi työpöytäversio
```bash
# Kloonaa arkisto
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Suorita testisarja
cargo test

# Käännä ja suorita optimoitu julkaisuversio
cargo run --release
```

#### 2. Käännä WebAssembly-versio (Trunkin avulla)
```bash
# Asenna wasm32-kohde ja Trunk-kääntäjä
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Käynnistä paikallinen kehityspalvelin
trunk serve

# Rakenna optimoidut julkaisutiedostot kansioon docs/app/
./build_wasm.sh        # Linux/macOS
./build_wasm.ps1       # Windows PowerShell
```

---

## Tiedostomuoto ja rinnakkaisarkkitehtuuri

OniAnvil välttää suljettuja binäärimuotoja. Jokainen projekti koostuu kahdesta selkeästä, versionhallintaan sopivasta tiedostosta:

```
my_character/
├── my_character.png            # Tavallinen PNG-sprite-arkkiatlas (avattavissa missä tahansa moottorissa)
└── my_character.onianvil.json  # Rinnakkainen metatietotiedosto
```

`.onianvil.json`-tiedosto tallentaa:
- Piirtoalueen ruudukkoasetukset: ruudun mitat, sarakemäärä, ruutumäärä.
- Tasohierarkiat: raitojen nimet, peittävyys, näkyvyys, lukitukset, ryhmät, sekoitustilat ja leikkausmaskit.
- Animaatiotunnisteet: nimi, alku-/loppuruutujen indeksit, toistosuunta (Eteenpäin, Taaksepäin, Edestakainen), ruutujen kestot.
- Palettimääritelmät: aktiiviset värikartat, nimetyt ulkoasut, aktiivisen ulkoasun indeksi.
- Malliluonnoksen tila: kuvapolku, mittakaava, siirtymä, kierto, peittävyys, kerrostila.
- Nivelpisteet: mukautetut toimintopisteet, aseankkurit ja törmäyskeskipisteet.

---

## Osallistuminen ja kiitokset

Osallistuminen, virheraportit ja ominaisuusehdotukset ovat lämpimästi tervetulleita!
1. Haarauta (Fork) arkisto GitHubissa.
2. Luo ominaisuushaara: `git checkout -b feature/my-new-feature`.
3. Tee commit muutoksista: `git commit -am 'Add new pixel tool'`.
4. Työnnä haara: `git push origin feature/my-new-feature`.
5. Avaa Pull Request.

### Kiitokset
- Aloitusdemo-spriten **"Cat 2D Pixel Art"** on luonut **xzany** ([itch.io-projektisivu](https://xzany.itch.io/cat-2d-pixel-art)).
- Rakennettu upeilla **[egui](https://github.com/emilk/egui)**-käyttöliittymäkirjastolla ja **[wgpu](https://wgpu.rs/)**-grafiikkaekosysteemillä.
- Käyttöliittymän kuvakkeet tarjoaa **[Font Awesome Free](https://fontawesome.com)** (@fontawesome: kuvakkeet CC BY 4.0, fontit SIL OFL 1.1, koodi MIT-lisenssi).
- Sisäänrakennettuihin retropaletteihin kuuluvat **DawnBringerin** (Richard Fhager) **DB8**, **DB16** ja **DB32** ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)) sekä klassinen **Windows 95 (256)** -paletti.

---

## Lisenssi ja vastuuvapauslauseke

Tämä projekti on lisensoitu **[MIT-lisenssillä](../LICENSE)**. Voit vapaasti käyttää, muokata, jakaa ja integroida OniAnvilia kaupallisiin ja henkilökohtaisiin pelinkehitysputkiin.

### Takuun ja vastuun rajoitus
> [!IMPORTANT]
> **OniAnvil** jaetaan **maksutta** **"SELLAISENAAN"** ("AS IS") ja **"SAATAVUUDEN MUKAAN"** ilman minkäänlaisia suoria tai epäsuoria takuita.
>
> Tekijät, tekijänoikeuksien haltijat tai avustajat eivät ole missään olosuhteissa vastuussa mistään välittömistä, välillisistä, satunnaisista, erityisistä tai seurannaisvahingoista (mukaan lukien tietojen menetys, tiedostojen korruptoituminen, laitteistovika, tulonmenetys tai liiketoiminnan keskeytyminen), jotka johtuvat tämän ohjelmiston käytöstä tai kyvyttömyydestä käyttää sitä, vaikka tällaisen vahingon mahdollisuudesta olisi ilmoitettu. Käytät tätä ohjelmaa täysin omalla vastuullasi.
