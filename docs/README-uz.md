<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logotipi" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Oʻyin atlaslari asosida piksel grafika va kadrba-kadr (Onion-Skin) animatsiya studiyasi**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klassik-ergonomika-35-mavzu-37-til-va-nosozlikdan-tiklash)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#boshlash)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=uz)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 OniAnvil-ni Brauzerda Sinab Koʻring (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=uz)** *(⚠️ Eksperimental versiya: WebGL/WASM cheklovlari va xatolar boʻlishi mumkin)* • **[🌐 Rasmiy Hujjatlar Sayti](https://rbm13s.github.io/OniAnvil/uz.html)**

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
**Oʻzbekcha** •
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
[Română](README-ro.md) •
[Türkçe](README-tr.md) •
[Ελληνικά](README-el.md) •
[简体中文](README-zh-cn.md) •
[繁體中文](README-zh-tw.md) •
[日本語](README-ja.md) •
[한국어](README-ko.md)

</div>

---

## Mundarija

- [Kirish](#kirish)
- [Asosiy Afzalliklar](#asosiy-afzalliklar)
- [Skrinshotlar va Vizual Sayohat](#skrinshotlar-va-vizual-sayohat)
- [Asboblarning Toʻliq Maʼlumotnomasi (18 Asbob)](#asboblarning-toʻliq-maʼlumotnomasi-18-asbob)
- [Funksional Hujjatlar](#funksional-hujjatlar)
  - [1. Atlasga Asoslangan Arxitektura va Ochiq Saqlash](#1-atlasga-asoslangan-arxitektura-va-ochiq-saqlash)
  - [2. Qatlam Guruhlari, 16 Aralashtirish Rejimi, Kesish Niqoblari va Vaqt Shkalasi](#2-qatlam-guruhlari-16-aralashtirish-rejimi-kesish-niqoblari-va-vaqt-shkalasi)
  - [3. Real Vaqtda Jonli Koʻrish va Toʻliq Ekran Rejimi](#3-real-vaqtda-jonli-koʻrish-va-toʻliq-ekran-rejimi)
  - [4. Kalka (Onion Skinning) va Oraliq Kadrlarni Yaratish](#4-kalka-onion-skinning-va-oraliq-kadrlarni-yaratish)
  - [5. Namunaviy Eskiz va Eskizni Spraytga Aylantirish](#5-namunaviy-eskiz-va-eskizni-spraytga-aylantirish)
  - [6. Protsedurali VFX va Animatsiya Generatorlari](#6-protsedurali-vfx-va-animatsiya-generatorlari)
  - [7. Aniq Tanlash, RotSprite va Scale2x](#7-aniq-tanlash-rotsprite-va-scale2x)
  - [8. Piksel Filtrlari, Jonli Effektlar va Eksperimental Qalam Menyusi](#8-piksel-filtrlari-jonli-effektlar-va-eksperimental-qalam-menyusi)
  - [9. Palitra Boshqaruvi, Personaj Koʻrinishlari va Rang Gradiyentlari](#9-palitra-boshqaruvi-personaj-koʻrinishlari-va-rang-gradiyentlari)
  - [10. Aqlli Atlas Qadoqlash, .aseprite Almashinuvi va Oʻyin Dvigatellariga Eksport](#10-aqlli-atlas-qadoqlash-aseprite-almashinuvi-va-oʻyin-dvigatellariga-eksport)
  - [11. Klassik Ergonomika, 35 Mavzu, 37 Til va Nosozlikdan Tiklash](#11-klassik-ergonomika-35-mavzu-37-til-va-nosozlikdan-tiklash)
  - [12. Taylmap va Taylset Studiyasi](#12-taylmap-va-taylset-studiyasi)
  - [13. Oʻrnatilgan Ish Stoli MCP Serveri (40 AI Agent Asbobi va PNG Koʻrish)](#13-oʻrnatilgan-ish-stoli-mcp-serveri-40-ai-agent-asbobi-va-png-koʻrish)
- [Boshqaruv va Tezkor Tugmalar](#boshqaruv-va-tezkor-tugmalar)
- [Boshlash](#boshlash)
  - [Tayyor Ijro Fayllari](#tayyor-ijro-fayllari)
  - [Manba Koddan Yigʻish](#manba-koddan-yigʻish)
- [Fayl Formati va Hamroh Arxitektura](#fayl-formati-va-hamroh-arxitektura)
- [Hissa Qoʻshish va Minnatdorchilik](#hissa-qoʻshish-va-minnatdorchilik)
- [Litsenziya va Masʼuliyatdan Voz Kechish](#litsenziya-va-masʼuliyatdan-voz-kechish)

---

## Kirish

**OniAnvil** (*"**Oni**on-Skinning" + "**Anvil** Sprite Forge" soʻzlaridan*) — Rust tilida yozilgan tezkor, ochiq manbali piksel-art va sprayt animatsiyasi studiyasi. U Windows, Linux va macOS Universal tizimlarida apparat tezlatish (`wgpu`) bilan mahalliy tarzda, shuningdek WebAssembly (`glow`) orqali oʻrnatishsiz zamonaviy brauzerlarda ishlaydi.

Koʻpchilik sprayt muharrirlari animatsiyani oʻyin dvigateliga yuborishdan oldin birlashtirish, boʻlaklash va qayta qadoqlash kerak boʻlgan alohida qatlamlar sifatida koʻradi. **OniAnvil atlas asosida ishlaydi:** sprayt varagʻi teksturasi (`atlas_rgba`) asosiy haqiqat manbaidir. Kadrlar, qatlam guruhlari, aralashtirish rejimlari, animatsiya teglari, 9-boʻlak chetlari va oʻyin nuqtalari doimo atlas bilan sinxronlashtirilgan boʻladi.

## Asosiy Afzalliklar

- **Klassik, Chalgʻitmaydigan Interfeys**: Tanish ish maydoni tartibi (chapda 18 ta belgili asbob, markazda xolst, oʻngda jonli koʻrish va palitra, pastda koʻp yoʻlakli vaqt shkalasi), <kbd>Tab</kbd> Fokus Rejimi, qidiruvli **Buyruqlar Palitrasi** va ziddiyatlarni aniqlovchi toʻliq tezkor tugma sozlamasi.
- **Tezkor, Yengil va Hamma Joyda**: Rust-da bir zumda ishga tushish, bosqichma-bosqich Aniq Piksel (Pixel-Perfect) chizish, **Windows / Linux (`.tar.gz` va `.deb`) / macOS Universal / Brauzer (WASM)**, **37 ta mahalliy til** va **35 ta WCAG AA tekshirilgan mavzu**.
- **Kalka (Onion Skinning) va Oraliq Kadrlar**: Koʻp kadrli soya koʻrinishi (oldingi/keyingi ranglash, shaffoflik pasayishi, sikl oʻtishi) hamda **4 ta kadr interpolyatsiya rejimi** (*Pixel Flow*, *Coherent Motion*, *Dither Morph*, *Cross Dissolve*).
- **Namunaviy Qatlam va Moslashuvchan Eskiz Rasterizatori**: PNG/JPEG/WebP namunalari ustidan chizing (`1:1 Piksel`, masshtab, burish, shaffoflik) yoki **7 ta namuna olish rejimi**, **10 ta ditering algoritmi** va Xroma Kalit fon oʻchirish yordamida konsept/AI rasmlarni aniq piksel spraytlarga aylantiring.
- **Protsedurali VFX, 2.5D Yoritish va Fizika Generatorlari**: Harakat Nuqtasi kuzatuvi bilan uzluksiz siklli **Olov / VFX Generator**, **Mato Fizikasi FX**, **2.5D Yoritish va Tekstura Dvigateli** (chiziladigan chuqurlik/yorqinlik/qiyalik xaritalari va palitraga moslashtirilgan 4 tagacha rangli chiroq), **Sprayt bilan Toʻqnashuvchi Fizika Zarrachalari**, **Uslublashtirilgan Piksel Matni**, **Zarba Yoyi**, *Zarba Chaqnashi*, *Qoldiq Iz*, *Avto-Harakatsiz*, *Rang Sikli*, *Yer Soyasi* va jonli koʻrishli **Oʻrash bilan Siljitish**.
- **Taylmap va Taylset Studiyasi**: Piksel qatlamlarini taylmaplarga va aksincha aylantiring, `Tayllar` / `Piksellar` rejimlari oʻrtasida almashing (tayl piksellarini tahrirlash barcha nusxalarni jonli yangilaydi), tayl moʻyqalamlarini aylantiring/burang (`G`/`V`/`90°`), dublikatlarni birlashtiring (simmetriya mosligi bilan `Dublikatlarni Birlashtirish`, `Foydalanilmaganlarni Oʻchirish`) va taylset varaqlari yoki JSON eksport qiling.
- **Pro Qatlamlar, `.aseprite` Almashinuvi va WebM Eksporti**: Ichma-ich **qatlam guruhlari**, **16 ta aralashtirish rejimi**, **kesish niqoblari**, har bir kadr uchun **kadr shaffofligi (Cel Opacity)**, ikkilik `.aseprite` / `.ase` **import va eksporti**, sof Rust **WebM video eksporti**, aqlli atlas dublikatlarini oʻchirish, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` va Ommaviy `.zip` eksporti.
- **Oʻrnatilgan Ish Stoli MCP Serveri (40 AI Asbobi)**: AI agentlari (Claude, Cursor, Antigravity) spraytlarni xavfsiz tekshirish, chizish, animatsiya qilish va eksport qilish uchun **40 ta asbob**, **PNG koʻrish**, fon koʻprigi, ixtiyoriy Bearer token autentifikatsiyasi va toʻliq Bekor qilish/Qaytarish bilan mahalliy `127.0.0.1:7842/mcp` Model Context Protocol serveri.
- **Oʻrnatilgan Xavfsizlik**: Nosozlikdan tiklash bilan bloklamaydigan **45 soniyalik fon avtosaqlashi**, atomar `.png` + `.onianvil.json` saqlashlari, koʻp varaqli hujjatlar va **Vizual Tarix** Bekor qilish/Qaytarish.

---

## Skrinshotlar va Vizual Sayohat

> 🎬 **Video Demolarni Onlayn Tomosha Qiling:** Barcha 8 ta ish jarayoni, asbob va generator demosi uchun interaktiv HTML5 pleyerlar **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** manzilida (yoki toʻgʻridan-toʻgʻri [`video/`](video) papkasida) mavjud:
> [Ish Jarayoni va Kalka](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Eskizni Spraytga Aylantirish](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Oraliq Kadrlar](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Olov VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Zarba Yoyi](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Protsedurali Animatsiyalar](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 Plitka va Simmetriya](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bezye Egri Chizigʻi](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Asosiy Xolst va Studiya Ish Maydoni
*Apparat tezlatishli koʻrish maydoni, koʻp yoʻlakli vaqt shkalasi, real vaqtda jonli koʻrish, palitra namunalari va aniq asboblar paneliga ega yuqori unumdorlikli piksel ish maydoni.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil Asosiy Ish Maydoni Qorongʻi" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil Asosiy Ish Maydoni Yorugʻ" width="950" />
</p>

<br/><br/>

### 2. Koʻp Yoʻlakli Animatsiya Vaqt Shkalasi
*Ustma-ust qatlam yoʻlaklari (`V1, V2...`), bogʻlangan kadr nusxalari (`🔗`), ushlab turish koʻpaytirgichlari va rangli animatsiya teglariga ega nochiziqli koʻp yoʻlakli vaqt shkalasi.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil Koʻp Yoʻlakli Vaqt Shkalasi" width="950" />
</p>

<br/><br/>

### 3. Aniq Asboblar va Harakat Paneli
*1 ustunli va 2 ustunli joylashtirish rejimlariga ega toʻliq 18 asbobli chizish toʻplami (`34×28` belgili tugmalar), moʻyqalam oʻlchami, aniq piksel, shaffoflikni qulflash, simmetriya (Goriz., Vert., Toʻrt tomonli, Diagonal, 8×) va koʻrinish almashtirgichlari uchun toza kontekst paneli.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil Harakat Paneli" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil 2 Ustunli Asboblar" />
</p>

<br/><br/>

### 4. Real Vaqtda Jonli Animatsiya va Toʻliq Ekran Koʻrish
*Teg filtrlash, Teskari/Ping-Pong rejimlari, oʻzgaruvchan FPS, masshtab/surish boshqaruvi va Toʻliq Ekranda Spraytni Koʻrish oynasi (`Moslash` / masshtab) bilan maxsus jonli ijro paneli.*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil Jonli Koʻrish" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil Jonli Koʻrish Masshtabi" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Toʻliq Ekranda Spraytni Koʻrish" />
</p>

<br/><br/>

### 5. Palitra Boshqaruvi, Almashtirish va Rang Gradiyentlari
*Asosiy/Fon rang katakchalari, avtomatik ikki nuqtali rang gradiyenti yaratish va nomlangan palitra koʻrinishlariga ega keng qamrovli rang dvigateli.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil Palitra va Almashtirish" />
</p>

<br/><br/>

### 6. Namunaviy Eskiz Chizish va Kengaytirilgan «Eskizni Spraytga Aylantirish»
*Oʻzgartirish boshqaruvlari, palitraga yopishuvchi aqlli rang tanlash va koʻp kadrli kalka soyasi bilan konsept eskizlar yoki fotosuratlarni taglik/ustlik sifatida yuklang.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil Eskiz va Kalka" />
</p>

<br/>

#### Eskizni Spraytga Aylantirish (Konsept va AI Rasm Rasterizatori)
*Namunaviy eskizlar va AI rasmlarni 7 ta aniq namuna olish algoritmi (Dominant, Median, Kontrast Ustuvorligi, Maksimal Xroma, Gauss, Maydon Oʻrtachasi, Markaz Nuqtasi), kontur chetini himoyalovchi 10 ta ditering rejimi (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Koʻk Shovqin, Skanerlash Chiziqlari) va Xroma Kalit fon oʻchirish (ham piksellangan sprayt, ham asl eskiz namunasini qoʻllab-quvvatlaydi) yordamida toʻgʻridan-toʻgʻri aniq piksel spraytlarga aylantiring.*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Eskizni Spraytga Aylantirish Oynasi" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Eskiz Aylantirish Jonli Koʻrish" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Namuna Olish Rejimlari" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 Ditering Rejimi" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Fon Oʻchirish va Rang Sozlash" />
</p>

<br/><br/>

### 7. Tayanch Nuqtalari va Toʻqnashuv Harakat Nuqtalari
*Interaktiv xolst gizmolar bilan sprayt markazi va maxsus nomlangan oʻyin nuqtalarini (qurol tayanchi, oʻq chiqish joyi, bosh, qadam) belgilang.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil Tayanch va Harakat Nuqtalari" />
</p>

<br/><br/>

### 8. Sprayt Varagʻi Boʻlaklagichi, 9-Toʻr Masshtablagichi va Interaktiv 9-Slice Koʻrish
*Avtomatik sprayt chegaralarini aniqlab boʻlaklash, 9-boʻlakli UI chekka sozlamalari va bir bosishda JSON nusxalash bilan Interaktiv 9-Slice oʻlchamini oʻzgartirish koʻrinishi.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil Varaq Boʻlaklagichi" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Slice Oʻlchagich" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktiv 9-Slice Koʻrish" />
</p>

<br/><br/>

### 9. Real Vaqtda Tasvir Effektlari va Piksel Filtrlari (Jonli Koʻrish bilan)
*Barcha effekt oynalarida jonli xolst koʻrinishi, interaktiv pipetkalar, Egrilar/Posterizatsiya/Rangsizlantirish/Dogʻ Tozalash Piksel Filtrlari va zararsiz bekor qilish mavjud.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Piksel Filtrlari" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Kontur Generator" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Rangni Almashtirish" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Tus Toʻyinganlik Kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matritsa Filtri" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Palitraga Moslashtirish" />
</p>

<br/><br/>

### 10. Protsedurali VFX va Animatsiya Generatorlari
*Harakat Nuqtasi kuzatuvi bilan uzluksiz siklli olov/tutun/plazma, Zarba Chaqnashi / Qoldiq Iz / Avto-Harakatsiz / Rang Sikli / Yer Soyasi, Zarba Yoylari va jonli koʻrishli Oʻrash bilan Siljitish yarating.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Olov / VFX Generator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Protsedurali Animatsiya Generatorlari" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Zarba Yoyi Generator" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Oʻrash bilan Siljitish" />
</p>

<br/><br/>

### 11. Xolst Toʻri va Fon Rejimlari
*Piksel toʻrlari, plitka toʻrlari, qorongʻi shaxmat taxtasi, yorugʻ shaxmat taxtasi va maxsus bir xil rang fonlari oʻrtasida bemalol almashing.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Toʻr va Qorongʻi Shaxmat Taxtasi" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Yorugʻ Shaxmat Taxtasi" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Maxsus Bir Xil Fon" />
</p>

<br/><br/>

### 12. Yangi Loyiha Yaratish Ustasi
*Loyiha ishga tushirilganda xolst oʻlchamlari, kadrlar, ustun toʻr tartibini sozlang va 20 dan ortiq haqiqiy retro palitralardan tanlang.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Yangi Loyiha Ustasi" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Yangi Loyiha Palitralari" />
</p>

<br/><br/>

### 13. 35 Haqiqiy Retro va Zamonaviy Mavzular
*DaisyUI uslubidagi vizual rang nuqtalari, ixcham aylantiriladigan menyu, Studio Dark, Studio Light, CRT Amber/Green/Cyan fosforlari, retro konsollar (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) va dizayner mavzularini oʻz ichiga oladi.*
<p align="center">
  <img src="screenshots/themes.png" alt="Mavzular Menyusi" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT Qahrabo Mavzusi" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX Mavzusi" />
</p>

<br/><br/>

### 14. Menyu Tizimi, Buyruqlar Palitrasi va Sozlanadigan Tezkor Tugmalar
*Belgiga moslashtirilgan yuqori menyular (`Fayl`, `Tahrirlash`, `Tanlash`, `Filtrlar`, `Qalam`, `Yaratish`, `Koʻrinish`, `Til`, `Yordam`), qidiruvli Buyruqlar Palitrasi, ziddiyatdan himoyalangan toʻliq tugma sozlamasi va guruhlangan bir ekranli Tugmalar jadvali.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Fayl Menyusi" />
  <img src="screenshots/edit_menu.png" alt="Tahrirlash Menyusi" />
  <img src="screenshots/select_menu.png" alt="Tanlash Menyusi" />
  <img src="screenshots/filters_menu.png" alt="Filtrlar Menyusi" />
  <img src="screenshots/pen_menu.png" alt="Qalam Menyusi (Eksperimental)" />
  <img src="screenshots/generate_menu.png" alt="Yaratish Menyusi" />
  <img src="screenshots/view_menu.png" alt="Koʻrinish Menyusi" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Buyruqlar Palitrasi" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Tezkor Tugmalarni Sozlash" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Tezkor Tugmalar Yordam Oynasi" />
</p>

<br/><br/>

### 15. 9 Nuqtali Xolst Oʻlchamini Oʻzgartirish (Langar Mahkamlash)
*Piksel tarkibini istalgan burchak yoki markazga mahkamlab, xolst oʻlchamlarini kengaytirish yoki qirqish uchun interaktiv 9 nuqtali yoʻnalish langar toʻri (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>).*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9 Nuqtali Xolst Oʻlchami" />
</p>

<br/><br/>

### 16. Oraliq Kadrlarni Yaratish va Harakat Sintezi
*Jonli ijro koʻrinishi bilan 4 ta maxsus harakat algoritmi (Pixel Flow vektor siljishi, Coherent Motion klaster kuzatuvi, Dither Morphing, Cross Dissolve) yordamida oraliq kadrlarni sintez qiling.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Oraliq Kadrlar Yaratish Oynasi" />
</p>

</div>

---

## Asboblarning Toʻliq Maʼlumotnomasi (18 Asbob)

OniAnvil 18 ta aniq chizish, moʻyqalam, shakl, tanlash va metamaʼlumot asboblarini oʻz ichiga oladi. Belgilar ochiq manbali **Font Awesome Free** toʻplami orqali koʻrsatiladi *(Belgilar: CC BY 4.0, Shriftlar: SIL OFL 1.1)*.

| Asbob | Belgi | Tezkor Tugma | Moʻyqalam Oʻlchami | Aniq Piksel | Tavsif |
|:---|:---:|:---:|:---:|:---:|:---|
| **Qalam** | ✏️ | <kbd>B</kbd> | 1..32 px | Ha | Bosqichma-bosqich **Aniq Piksel** burchak tozalash, maxsus tanlov muhr moʻyqalamlari (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) va muhr burish bilan asosiy chizish asbobi. |
| **Oʻchirgʻich** | 🧹 | <kbd>E</kbd> | 1..32 px | Ha | Piksellarni shaffoflikkacha (`[0, 0, 0, 0]`) oʻchiradi, 1px da Aniq Piksel va oʻng tugma bilan rang almashtirishni qoʻllab-quvvatlaydi. |
| **Pipetka** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Yoʻq | Chap tugma Asosiy rangni, oʻng tugma esa Fon rangini xolst, qatlamlar yoki namunaviy eskizdan oladi. |
| **Boʻyoq idishi** | 🪣 | <kbd>G</kbd> | Yoʻq | Yoʻq | Sozlanadigan Rang Aniqligi (`0..=255`) va tanlov chegaralari bilan navbat asosidagi BFS toʻldirish. |
| **Gradient** | 🌈 | <kbd>G</kbd> *(almashtirish)* | Yoʻq | Yoʻq | Asosiy va Fon ranglari oʻrtasida tayyor shablonlar va Bayer/ditering parametrlari bilan Chiziqli, Radial va Burchakli gradientlar. |
| **Chiziq** | 📏 | <kbd>L</kbd> | 1..16 px | Yoʻq | Jonli tortish koʻrinishi va <kbd>Shift</kbd> bilan 45°/90° oʻqni mahkamlashga ega Bresenham chiziq asbobi. |
| **Egri chiziq** | 〰️ | <kbd>C</kbd> | 1..16 px | Ha | 3 marta bosishli kvadratik Bezye egri chizigʻi (1px da Aniq Piksel qoʻllab-quvvatlanadi). |
| **Toʻgʻri toʻrtburchak** | ⬜ | <kbd>U</kbd> | 1..16 px | Yoʻq | Konturli yoki boʻyalgan toʻrtburchaklar. 1:1 kvadrat uchun <kbd>Shift</kbd> ni bosing. |
| **Ellips** | ⭕ | <kbd>O</kbd> | 1..16 px | Yoʻq | Oʻrta nuqtali ellipslar va doiralar. Mukammal doira uchun <kbd>Shift</kbd> ni bosing. |
| **Ditering moʻyqalami** | 🏁 | <kbd>D</kbd> | 1..32 px | Yoʻq | Asosiy va Fon ranglari oʻrtasida almashinadigan shaxmat ditering naqshlarini chizadi. |
| **Soyalash vositasi** | 🌓 | <kbd>S</kbd> | 1..32 px | Yoʻq | Faol palitra gradiyentlari boʻylab bosqichma-bosqich Yoritish (Dodge) va Qoraytirish (Burn) soyalash. |
| **Purkagich** | 💨 | <kbd>Y</kbd> | 1..32 px | Yoʻq | Zichligi/radiusi sozlanadigan va plitka oʻrashini qoʻllab-quvvatlaydigan tasodifiy piksel purkagich. |
| **Surish** | 👆 | <kbd>K</kbd> | 1..32 px | Yoʻq | Qorongʻi chet halqalarisiz oldindan koʻpaytirilgan alfa-xavfsiz piksel surish. |
| **Sochish** | ✨ | <kbd>J</kbd> | 1..32 px | Yoʻq | Moʻyqalam izlari yoki olingan maxsus muhrlarni tebranish va burish bilan sochadi. |
| **Toʻrtburchak tanlov** | ⬚ | <kbd>M</kbd> | Yoʻq | Yoʻq | Animatsiyali «yuguruvchi chumolilar», Qoʻshish/Ayirish/Kesishish modifikatorlari va sudrab koʻchirish bilan toʻrtburchak tanlov. |
| **Lasso tanlovi** | ➰ | <kbd>Q</kbd> | Yoʻq | Yoʻq | Oʻzini kesib oʻtuvchi halqalar boʻylab kadrga kesilgan skan-chiziqli toʻldirishga ega erkin koʻpburchakli lasso. |
| **Sehrli tayoqcha** | 🪄 | <kbd>W</kbd> | Yoʻq | Yoʻq | Sozlanadigan RGB aniqligi bilan tutash yoki global mos rang tanlovi. |
| **Tayanch va Harakat Nuqtasi** | 🎯 | <kbd>P</kbd> | Yoʻq | Yoʻq | Sprayt Markazi (`0..=fw`, `0..=fh`) va nomlangan oʻyin Harakat Nuqtalarini (`weapon`, `head`, `emitter` va b.) interaktiv joylashtirish. |

---

## Funksional Hujjatlar

### 1. Atlasga Asoslangan Arxitektura va Ochiq Saqlash

OniAnvil-da asosiy tekstura atlasi (`atlas_rgba`) oʻyin dvigatelingiz tomonidan yuklanadigan haqiqiy sprayt varagʻi teksturasini anglatadi:
- **Kadr Rejimi (`1`)**: Atlasdagi katagini darhol yangilab, bitta faol animatsiya kadriga eʼtibor qaratadi.
- **Atlas Rejimi (`2`)**: Makro tekislash tekshiruvlari va ommaviy tahrirlar uchun butun sprayt varagʻi toʻrini koʻrsatadi.
- **Ikkilik Hamroh Saqlash**: Loyihalar standart yoʻqotishsiz `.png` sprayt varagʻi va qatlam guruhlari, aralashtirish rejimlari, teglar, ushlab turish koʻpaytirgichlari, tayanch nuqtalari, 9-slice chetlari va palitra koʻrinishlarini saqlaydigan yengil `.onianvil.json` fayli sifatida saqlanadi.
- **9 Nuqtali Xolst Oʻlchami, Qayta Toʻrlash va Avto-Qirqish**: Xolst oʻlchamlarini 9 ta yoʻnalishdan biriga mahkamlab kengaytiring yoki qirqing (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), toʻr oʻlchamlarini qayta boʻling yoki `Tahrirlash` menyusidan boʻsh chetlarni avtomatik qirqing.

### 2. Qatlam Guruhlari, 16 Aralashtirish Rejimi, Kesish Niqoblari va Vaqt Shkalasi

Pastki vaqt shkalasi NLE uslubidagi kadr yoʻlaklarini pro kompozitsiya boshqaruvlari bilan birlashtiradi:
- **Qatlam Guruhlari va Ierarxiya**: Chekinish/chiqarish boshqaruvlari bilan qatlamlarni yigʻiladigan papkalarga tartiblang.
- **16 Aralashtirish Rejimi, Kesish Niqoblari va Kadr Shaffofligi**: Oddiy, Koʻpaytirish, Ekran, Qoplama, Qoraytirish, Yoritish, Asosni yoritish, Asosni qoraytirish, Qattiq nur, Yumshoq nur, Farq, Istisno, Tus, Toʻyinganlik, Rang va Yorqinlik rejimlari bilan aralashtiring; qatlamlarni pastdagi qatlamga kesib biriktiring; va yoʻlaklarni nusxalamasdan har bir kadr uchun Cel Shaffofligini sozlang.
- **Yoʻlak va Kadr Boshqaruvi**: Koʻrinuvchanlik, tahrirlash qulfi, pastga birlashtirish, ushlab turish koʻpaytirgichlari (`2×`, `3×`), bogʻlangan kadrlar (`🔗`), rangli animatsiya teglari (`idle`, `walk`, `attack`) va Oldinga / Teskari / Ping-Pong ijrosi (`1..=120` FPS).

### 3. Real Vaqtda Jonli Koʻrish va Toʻliq Ekran Rejimi

- **Jonli Koʻrish Paneli**: Xolst masshtabidan/surishidan mustaqil ravishda teg filtrlash, oʻzgaruvchan tezlik, Masshtab/Surish boshqaruvi va sinxronlashtirilgan fonlar (Qorongʻi/Yorugʻ Shaxmat taxtasi, Maxsus Bir Xil Rang yoki Siyohrang `#FF00FF`) bilan animatsiyalarni ijro etadi.
- **Toʻliq Ekranda Spraytni Koʻrish**: Siluet va animatsiya vaqtini `Moslash` / masshtablash bilan toʻliq ekranda tekshirish uchun chalgʻitmaydigan maxsus oyna.

### 4. Kalka (Onion Skinning) va Oraliq Kadrlarni Yaratish

- **Kengaytirilgan Kalka**: Mustaqil oldingi/keyingi kadr ranglash, sozlanadigan shaffoflik pasayish egrilari, 1- va oxirgi kadr oʻrtasidagi sikl oʻtishi va <kbd>Boʻsh joy</kbd> tezkor qarashi.
- **Oraliq Kadrlar Kiritish (Eksperimental)**: **4 ta harakat algoritmi** yordamida ikkita asosiy poza oʻrtasida oraliq kadrlarni sintez qiling:
  - **Pixel Flow** (vektor siljish trayektoriyalari),
  - **Coherent Motion** (yaxlit siluetlarni saqlovchi qattiq klaster kuzatuvi),
  - **Dither Morph** (tartibli Bayer oʻtishi),
  - **Cross Dissolve** (silliq alfa aralashmasi),
  Ikki tomonlama / Oldinga / Orqaga yoʻnalish rejimlari, faol qatlam yoki barcha qatlamlar sohasi va interaktiv ijro koʻrinishi bilan.

### 5. Namunaviy Eskiz va Eskizni Spraytga Aylantirish

- **Namunaviy Qatlam**: Masshtab, siljish, burish, shaffoflik, `1:1 Piksel` almashtirgichi va palitraga yopishuvchi pipetka namuna olishi bilan PNG, JPEG yoki WebP namunalarini Taglik yoki Ustlik sifatida yuklang.
- **Eskizni Spraytga Aylantirish**: **7 ta namuna olish rejimi** (*Dominant*, *Median*, *Kontrast Ustuvorligi*, *Maksimal Xroma*, *Gauss*, *Maydon Oʻrtachasi*, *Markaz Nuqtasi*), kontur chetini himoyalovchi **10 ta ditering algoritmi** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Koʻk Shovqin*, *Skanerlash Chiziqlari*), Xroma Kalit fon oʻchirish (asl yoki piksellangan manbada toʻldirish yoki global) va Kontrast/Toʻyinganlik sozlash yordamida konsept-art yoki AI rasmlarni aniq piksel spraytlarga aylantiring.

### 6. Protsedurali VFX va Animatsiya Generatorlari

- **Olov / VFX Generator**: Tayyor shablonlar, ditering, shamol/turbulentlik slayderlari, `Harakat Nuqtasi` emitter kuzatuvi va bir bosishda yangi qatlamga pishirish bilan uzluksiz siklli olov, tutun va plazma.
- **Mato Fizikasi FX**: 5 ta tayyor shablon, koʻrish oynasida toʻgʻridan-toʻgʻri interaktiv qistirgich joylashtirish, shamol/toʻlqin/shiddat fizikasi, dinamik burma soyalashi, palitraga yopishish va uzluksiz `4/6/8/12/16`-kadrli sikl pishirish bilan plashlar, bayroqlar, bannerlar, sochlar va etaklarni animatsiya qiling.
- **2.5D Yoritish va Tekstura Dvigateli**: Avto-faska va chiziladigan chuqurlik/relyef/qiyalik xaritalari (`Koʻtarilgan`, `Tekis`, `Chuqur`, `Yorqinlik`, `Qiyalik`), faol palitraga qatʼiy moslashtirilgan **4 tagacha sudraladigan rangli chiroq**, 5 ta protsedurali mikro-relyef teksturasi (`Tosh`, `Metall`, `Yogʻoch`, `Gʻisht`, `Tangachalar`) va uzluksiz `Statik / Orbita / Supurish / Puls` animatsiyali yorugʻlik siklini pishirish.
- **Sprayt bilan Toʻqnashuvchi Fizika Zarrachalari Generatori**: 6 ta tayyor shablon (`Uchqunlar`, `Yomgʻir`, `Qor`, `Chang`, `Shilliq`, `Choʻgʻlar`), 4 ta emitter (`Nuqta`, `Chiziq`, `Doira`, `Sprayt Cheti`), shaffof boʻlmagan sprayt siluetlari va pol bilan kichik qadamli piksel toʻqnashuvi hamda sirt normali boʻyicha sakrash, 3 rangli hayot gradiyentlari, palitraga yopishish va uzluksiz sikl pishirish.
- **Uslublashtirilgan Piksel Matni**: 3 ta oʻrnatilgan sof Rust piksel-aniq bitmap shrift (toʻliq Lotin va Kirill bilan `Klassik 5×7`, `Ixcham 3×5`, `Qalin 7×7`), 5 ta uslub shabloni (`Arkada Oltin`, `RPG Dialog`, `Kiber Neon`, `Zarar Pop`, `Tosh Oʻyma`), Bayer 2×2 diteringli gradiyentlar, konturlar, tushuvchi soyalar va ixtiyoriy toʻlqin animatsiyasi.
- **Protsedurali Animatsiya Generatorlari**: Toʻgʻridan-toʻgʻri atlasga *Zarba Chaqnashi*, *Qoldiq Iz*, *Avto-Harakatsiz*, *Rang Sikli* va *Yer Soyasi* animatsiyalarini yarating.
- **Zarba Yoyi Generator**: Sozlanadigan yoyilish, qalinlik va soʻnish bilan yaqin jang qurollari zarba yoylarini sintez qiling.
- **Oʻrash bilan Siljitish**: Uzluksiz plitka teksturalarini yaratish uchun jonli koʻrish bilan xolst piksellarini gorizontal/vertikal oʻrab siljiting.

### 7. Aniq Tanlash, RotSprite va Scale2x

- **Tanlash Toʻplami**: Toʻrtburchak tanlov, skan-chiziqli Koʻpburchakli Lasso, Sehrli Tayoqcha, Kengaytirish / Toraytirish / Hoshiya (Doira, Kvadrat, Romb), Teskarisiga aylantirish, Oʻchirish va kadrlararo Nusxa olish/Qirqish/Joylashtirish.
- **Piksel-Xavfsiz Oʻzgartirishlar**: **RotSprite** yoki Eng Yaqin Qoʻshni (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) orqali ixtiyoriy burchakka burish hamda xiralashtirishsiz **Scale2x** kattalashtirish.
- **Xolst Ergonomikasi**: Shaffoflikni qulflash, vaqtinchalik gorizontal akslantirish (<kbd>Alt</kbd>+<kbd>F</kbd>), chizgʻichlar va yoʻnaltiruvchilar (<kbd>Ctrl</kbd>+<kbd>R</kbd>), hamda `3×3`, Gorizontal va Vertikal plitka oʻrashi bilan **8 tomonlama / diagonal simmetriya**.

### 8. Piksel Filtrlari, Jonli Effektlar va Eksperimental Qalam Menyusi

- **Piksel Filtrlari**: Real vaqtda xolst koʻrinishi bilan Egrilar (RGB + R/G/B kanallari), Posterizatsiya, Rangsizlantirish (Luminance Rec.709) va Dogʻ Tozalash.
- **Jonli Effektlar**: Xolst/palitra pipetkalari bilan Rangni Almashtirish (<kbd>Shift</kbd>+<kbd>R</kbd>), HSV Rang Sozlash (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Avto-Kontur Generator (Tashqari/Ichkari, Doira/Kvadrat/Romb birikmalari), 3×3 Konvolyutsiya Matritsalari (Xiralashtirish, Keskinlashtirish, Chetni Aniqlash, Boʻrtirish) va 1 bosishda Yakkalangan Piksellarni Tozalash.
- **Qalam Menyusi (Eksperimental)**: Planshet bosim dinamikasi (Oʻlcham / Shaffoflik), moʻyqalam barqarorlashtirgich slayderi + raqamli kiritish va moʻyqalam shablonlari uchun alohida yuqori menyu.

### 9. Palitra Boshqaruvi, Personaj Koʻrinishlari va Rang Gradiyentlari

- **25+ Oʻrnatilgan Palitra**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 va boshqalar.
- **Import va Eksport**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) va `.png` namunalari.
- **Personaj Koʻrinishlari (Palitra Almashtirish) va Gradiyentlar**: Atlas boʻylab tezkor qayta boʻyash bilan nomlangan koʻrinishlar (Standart, Oltin, Soya va b.), ditering bilan Palitraga Moslashtirish va avtomatik 2 nuqtali Rang Gradiyenti yaratish.

### 10. Aqlli Atlas Qadoqlash, .aseprite Almashinuvi va Oʻyin Dvigatellariga Eksport

- **Aqlli Atlas Qadoqlagich**: Boʻsh chetlarni qirqish, Ikki Darajasi (POT) oʻlchami, chet choʻzish (tekstura oqishini bartaraf etadi), **boʻsh kadrlarni oʻtkazib yuborish** va **bir xil kadrlarni bir marta saqlab**, teglar va boʻlaklarni aniq qayta xaritash.
- **Ikkilik `.aseprite` / `.ase` Import va Eksport**: Qatlamlar, guruhlar, bogʻlangan kadrlar, aralashtirish rejimlari, kadr davomiyliklari, teglar va boʻlaklar (8-bit indekslangan va RGBA) bilan toʻliq almashinuv.
- **Dvigatel va Resurs Eksportlari**: Sof Rust **WebM Video Eksporti** (sifat/masshtab/FPS shablonlari bilan `.webm` VP8 kodlovchisi), Godot 4 `SpriteFrames` (`.tres`), standart Sprayt Varagʻi JSON, animatsiyali `GIF` (fon tozalash bilan), animatsiyali `APNG`, Windows `.ico` / `.cur` (Tayanch nuqtasi issiq nuqtalari bilan), PNG ketma-ketligi `.zip` va animatsiya tegi, qatlam yoki 9-slice qismlari boʻyicha **Ommaviy Eksport (.zip)**.
- **Varaq Boʻlaklagichi va Interaktiv 9-Slice**: Xom varaqlardan kadr chegaralarini avtomatik aniqlang va 1 bosishda JSON eksporti bilan masshtablanadigan 9-slice UI qutilarini sinab koʻring.

### 11. Klassik Ergonomika, 35 Mavzu, 37 Til va Nosozlikdan Tiklash

- **Buyruqlar Palitrasi va Maxsus Tezkor Tugmalar**: Buyruqlar Palitrasi orqali istalgan amalni qidiring, ziddiyatdan himoyalangan holda tugmalarni qayta tayinlang va guruhlangan bir ekranli Tezkor Tugmalar oynasida (<kbd>F1</kbd>) barcha bogʻlamalarni tekshiring.
- **Fokus Rejimi va Koʻp Varaqli Ish**: <kbd>Tab</kbd> bilan barcha panellarni yashiring, varaqlarda bir nechta ochiq loyihalar ustida ishlang va Boshlash Ekranidan yoki `Fayl → Oxirgi loyihalar` orqali oxirgi fayllarga kiring.
- **35 Mavzu va 37 Til**: Studio Dark/Light, Tizim (avtomatik yorugʻ vaqt shkalasi sinxronizatsiyasi), CRT terminallar va retro konsol/PK mavzulari — barchasi WCAG AA kontrasti tekshirilgan — hamda **37 tilda** toʻliq mahalliy interfeys tarjimasi.
- **Avtosaqlash va Vizual Tarix**: Nosozlikdan tiklash bilan 45 soniyalik bloklamaydigan fon avtosaqlashi, atomar hamroh fayl yozuvlari va Vizual Tarix Bekor qilish/Qaytarish.

### 12. Taylmap va Taylset Studiyasi

- **Ikki Tomonlama Qatlam Aylantirish**: Istalgan piksel qatlamini `8×8`, `16×16`, `24×24` yoki `32×32` taylmapga aylantiring va toʻliq Bekor qilish bilan qaytadan piksellarga (faol yoki yangi qatlamga) pishiring.
- **`Tayllar` va `Piksellar` Jonli Sinxronlashtirilgan Rejimlari**: `Tayllar Rejimi`da `Gorizontal Aylantirish`, `Vertikal Aylantirish` va `90° Burish` oʻzgartirishlari bilan tayllarni joylashtiring, oʻchiring va tanlang, yoki butun xarita boʻylab barcha nusxalarni bir zumda yangilash uchun `Piksellar Rejimi`da alohida tayl piksellarini chizing.
- **Taylsetni Optimallashtirish va Eksport**: **Dublikatlarni Birlashtirish** (ixtiyoriy aylantirilgan/burilgan simmetriyalarni moslashtirib) orqali tayllardan dublikatlarni olib tashlang, **Foydalanilmaganlarni Oʻchirish** bilan ortiqcha tayllarni tozalang, ixcham **Taylmap JSON** nusxalang yoki optimallashtirilgan **Taylset Varagʻi**ni yangi qatlamga pishiring.

### 13. Oʻrnatilgan Ish Stoli MCP Serveri (40 AI Agent Asbobi va PNG Koʻrish)

OniAnvil ish stoli versiyalarida oʻrnatilgan mahalliy **Model Context Protocol (MCP)** serveri (`Yordam → MCP Serveri (AI Agentlar)...`) bilan birga keladi, bu AI dasturlash va rasm agentlariga (Claude, Cursor, Antigravity va har qanday MCP mijozi) ochiq sprayt loyihalarini xavfsiz tekshirish, chizish, animatsiya qilish, filtrlash va eksport qilish imkonini beradi.

- **Mahalliy-Birinchi va Xavfsiz**: Qatʼiy ravishda `127.0.0.1:7842/mcp` manziliga ulanadi (Streamable HTTP + JSON-RPC 2.0, `GET /health`), sukut boʻyicha oʻchirilgan, ixtiyoriy **Bearer token** autentifikatsiyasini qoʻllab-quvvatlaydi, jonli **Soʻnggi Agent Faoliyati** audit jurnalini koʻrsatadi, 1 bosishda **MCP Konfiguratsiya JSON Nusxalash** tugmasini oʻz ichiga oladi, oyna fokusda boʻlmaganda ham agentlar ishlashi uchun fon koʻprigini yuritadi va har bir oʻzgartiruvchi asbobni toʻliq **Undo/Redo** bilan oʻraydi.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategoriya | Soni | Amalga Oshirilgan MCP Asboblari |
|:---|:---:|:---|
| **Loyiha, Navigatsiya va Tarix** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Koʻrish va Piksel Tekshiruvi** | 3 | `render_frame_png` *(base64 PNG rasm mazmuni)*, `render_spritesheet_png` *(base64 PNG atlas)*, `get_frame_pixels` |
| **Chizish Primitivlari va Piksel Toʻri** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII palitra rasmi)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Kadr Amallari va Oʻzgartirishlar** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Qatlamlar va Aralashtirish** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(koʻrinish, shaffoflik, aralashtirish rejimi, qulf)*, `move_layer`, `merge_layer_down` |
| **Palitralar** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtrlar, Protsedurali FX va Oraliq Kadrlar** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Tayanch Nuqtasi, Soketlar va Eksport** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Boshqaruv va Tezkor Tugmalar

> [!NOTE]
> macOS tizimida quyida **<kbd>Ctrl</kbd>** koʻrsatilgan barcha joyda **<kbd>Command (⌘)</kbd>** tugmasidan foydalaning.

| Tezkor Tugma | Asbob / Amal | Tavsif |
|:---|:---|:---|
| <kbd>B</kbd> | **Qalam** | Ixtiyoriy Aniq Piksel rejimi bilan 1px aniq chizish |
| <kbd>E</kbd> | **Oʻchirgʻich** | Piksellarni shaffoflikkacha oʻchiradi |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipetka** | Xolst piksellari yoki namunaviy eskizdan rang oladi |
| <kbd>G</kbd> | **Boʻyoq idishi / Gradient** | Boʻyoq idishi va Ditering Gradient oʻrtasida almashish |
| <kbd>L</kbd> | **Chiziq** | Jonli koʻrish va Shift mahkamlashi bilan toʻgʻri chiziqlar chizadi |
| <kbd>C</kbd> | **Egri chiziq** | 3 marta bosishli kvadratik Bezye egri chizigʻi asbobi |
| <kbd>U</kbd> | **Toʻgʻri toʻrtburchak** | Geometrik toʻrtburchak va kvadrat konturi/toʻldirish |
| <kbd>O</kbd> | **Ellips** | Geometrik ellips va doira konturi/toʻldirish |
| <kbd>D</kbd> | **Ditering moʻyqalami** | Shaxmat ditering matritsa naqshlarini chizadi |
| <kbd>S</kbd> | **Soyalash vositasi** | Palitra gradiyenti boʻylab bosqichma-bosqich Yoritish / Qoraytirish |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Purkagich / Surish / Sochish** | Tekstura purkagichi, alfa-xavfsiz surish va maxsus muhr sochish |
| <kbd>M</kbd> | **Toʻrtburchak tanlov** | «Yuguruvchi chumolilar» bilan toʻrtburchak sohani tanlash |
| <kbd>Q</kbd> | **Lasso tanlovi** | Erkin yaxlit koʻpburchakli tanlov |
| <kbd>W</kbd> | **Sehrli tayoqcha** | Tutash bir xil rangli sohalarni tanlaydi |
| <kbd>P</kbd> | **Tayanch Nuqtalari** | Sprayt markazi va harakat nuqtalarini joylashtiradi |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Fokus Rejimi / Koʻrinishni Aylantirish** | Yon panellarni yashiradi (<kbd>Tab</kbd>) yoki xolstni akslantiradi (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Ranglarni Almashtirish** | Asosiy va Fon ranglarini almashtiradi |
| <kbd>[</kbd> / <kbd>]</kbd> | **Moʻyqalam Oʻlchami** | Moʻyqalam oʻlchamini kichraytirish / kattalashtirish (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Nusxa olish** | Tanlangan piksellarni tizim vaqtinchalik xotirasiga nusxalaydi |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Qirqib olish** | Tanlangan piksellarni tizim vaqtinchalik xotirasiga qirqadi |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Joylashtirish** | Vaqtinchalik xotiradagi piksellarni faol kadrga joylashtiradi |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Oʻchirish** | Faol tanlov ichidagi piksellarni tozalaydi |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Hammasini tanlash** | Faol kadrdagi barcha piksellarni tanlaydi |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Tanlovni bekor qilish** | Faol tanlov niqobini tozalaydi |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Tanlovni teskarisiga aylantirish** | Faol tanlov niqobini teskarisiga aylantiradi |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Kadrni dublikat qilish** | Vaqt shkalasida faol kadr nusxasini yaratadi |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Xolst Oʻlchami** | 9 nuqtali xolst oʻlchamini oʻzgartirish va langar mahkamlash oynasini ochadi |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Ijro / Pauza** | Vaqt shkalasida animatsiya ijrosini almashtiradi |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Rangni almashtirish** | Jonli koʻrish bilan Rangni Almashtirish oynasini ochadi |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Rang Sozlash** | HSV Tus / Toʻyinganlik / Kontrast oynasini ochadi |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Erkin Burish** | Ixtiyoriy burchakka burish oynasini ochadi (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Bekor qilish** | Oxirgi xolst chizigʻi yoki asbob amalini bekor qiladi |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Qaytarish** | Oldin bekor qilingan amalni qaytaradi |
| <kbd>Space</kbd> + Tortish / Oʻrta Tugma | **Xolstni Surish** | Xolst koordinatalari boʻylab silliq cheksiz surish |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Gʻildirak / <kbd>+</kbd> / <kbd>-</kbd> | **Masshtab** | Sichqoncha kursori atrofida markazlashtirilgan piksel-aniq masshtablash |
| <kbd>1</kbd> / <kbd>2</kbd> | **Koʻrinish Rejimi** | Kadr Koʻrinishi (<kbd>1</kbd>) va Atlas Koʻrinishi (<kbd>2</kbd>) oʻrtasida almashish |
| <kbd>F</kbd> | **Xolstni Moslashtirish** | Faol kadrni ish maydoni markaziga avtomatik moslashtiradi |
| <kbd>F1</kbd> | **Yordam** | Tezkor Tugmalar oynasini ochadi |

---

## Boshlash

### Tayyor Ijro Fayllari

Oldindan yigʻilgan, qaramliklarsiz ijro fayllarini **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** sahifasidan yuklab oling yoki **[itch.io](https://rbm13s.itch.io/onianvil)** orqali oʻrnating:

- **Windows**: `OniAnvil-1.5.0-windows-x86_64.zip` faylini yuklab oling, arxivdan chiqaring va `OniAnvil.exe` ni ishga tushiring.
- **Linux**: `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portativ) faylini yuklab oling yoki `onianvil_1.5.0_amd64.deb` Debian/Ubuntu paketini oʻrnating:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: `OniAnvil-1.5.0-macos-universal.zip` faylini yuklab oling, arxivdan chiqaring va `OniAnvil.app` ni Applications papkasiga koʻchiring. Universal ikkilik fayl Apple Silicon (M1/M2/M3/M4) va Intel Mac kompyuterlarida mahalliy ishlaydi.
- **Web**: Hech narsa oʻrnatmasdan toʻgʻridan-toʻgʻri brauzerda ishga tushiring: **[WebAssembly Ilovasini Ochish](https://rbm13s.github.io/OniAnvil/app/?lang=uz)**.
  > [!WARNING]
  > WebAssembly (brauzer) versiyasi **Eksperimental** maqomga ega. Brauzer cheklovlari, WebGL/WebGPU farqlari va vaqtinchalik xotira cheklovlari tufayli mahalliy ish stoli versiyasiga nisbatan kichik grafik nuqsonlar yoki unumdorlik pasayishi boʻlishi mumkin. Ishlab chiqarish ishlari uchun mahalliy ish stoli versiyalari qatʼiy tavsiya etiladi.

---

### Manba Koddan Yigʻish

#### Dastlabki Talablar
- **Rust Asboblar Toʻplami**: [rustup.rs](https://rustup.rs/) orqali Rust-ni (1.88+ tavsiya etiladi) oʻrnating:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux Yigʻish Qaramliklari** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Mahalliy Ish Stoli Versiyasini Yigʻish va Ishga Tushirish
```bash
# Repozitoriyni klonlang
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Test toʻplamini ishga tushiring
cargo test

# Optimallashtirilgan reliz faylini yigʻing va ishga tushiring
cargo run --release
```

#### 2. WebAssembly Versiyasini Yigʻish (Trunk orqali)
```bash
# wasm32 nishoni va Trunk yigʻuvchisini oʻrnating
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Hot-reload bilan mahalliy ishlab chiqish serverini ishga tushiring
trunk serve

# Optimallashtirilgan reliz fayllarini docs/app/ papkasiga yigʻing
./build_wasm.sh        # Linux/macOS da
./build_wasm.ps1       # Windows PowerShell da
```

---

## Fayl Formati va Hamroh Arxitektura

OniAnvil yopiq ikkilik formatlardan qochadi. Har bir loyiha ikkita toza, versiya nazorati qilinadigan fayldan iborat:

```
my_character/
├── my_character.png            # Standart PNG sprayt varagʻi atlasi (istalgan dvigatelda ochiladi)
└── my_character.onianvil.json  # Hamroh metamaʼlumot fayli
```

`.onianvil.json` fayli quyidagilarni saqlaydi:
- Xolst toʻri sozlamalari: kadr oʻlchamlari, ustunlar soni, kadrlar soni.
- Qatlam ierarxiyasi: yoʻlak nomlari, shaffoflik darajalari, koʻrinuvchanlik bayroqlari, qulflangan holatlar.
- Animatsiya teglari: nom, boshlangʻich/yakuniy kadr indekslari, ijro yoʻnalishi (Oldinga, Teskari, Ping-Pong), kadr davomiyliklari.
- Palitra taʼriflari: faol rang namunalari, nomlangan koʻrinish variantlari, faol koʻrinish indeksi.
- Namunaviy eskiz holati: rasm yoʻli, masshtab, surish, burish, shaffoflik, qatlam rejimi.
- Tayanch nuqtalari: maxsus harakat nuqtalari, qurol tayanchlari va toʻqnashuv markazlari.

---

## Hissa Qoʻshish va Minnatdorchilik

Hissalar, xato hisobotlari va yangi funksiya takliflari mamnuniyat bilan qabul qilinadi!
1. GitHub-da repozitoriyni Fork qiling.
2. Funksiya tarmogʻini yarating: `git checkout -b feature/my-new-feature`.
3. Oʻzgarishlaringizni saqlang: `git commit -am 'Add new pixel tool'`.
4. Tarmoqni yuboring: `git push origin feature/my-new-feature`.
5. Pull Request oching.

### Minnatdorchilik
- Boshlangʻich demo sprayt **"Cat 2D Pixel Art"** muallifi **xzany** ([itch.io loyiha sahifasi](https://xzany.itch.io/cat-2d-pixel-art)).
- Ajoyib **[egui](https://github.com/emilk/egui)** GUI kutubxonasi va **[wgpu](https://wgpu.rs/)** grafika ekotizimi yordamida yaratilgan.
- Interfeys belgilari @fontawesome tomonidan **[Font Awesome Free](https://fontawesome.com)** bilan taʼminlangan (Belgilar: CC BY 4.0, Shriftlar: SIL OFL 1.1, Kod: MIT Litsenziyasi).
- Tanlangan retro palitralar qatoriga **DawnBringer** (Richard Fhager) tomonidan yaratilgan **DB8**, **DB16** va **DB32** ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)) hamda klassik **Windows 95 (256)** palitrasi kiradi.

---

## Litsenziya va Masʼuliyatdan Voz Kechish

Ushbu loyiha **[MIT Litsenziyasi](../LICENSE)** ostida litsenziyalangan. Siz OniAnvil-dan tijorat va shaxsiy oʻyin ishlab chiqish jarayonlarida erkin foydalanishingiz, oʻzgartirishingiz, tarqatishingiz va integratsiya qilishingiz mumkin.

### Kafolatdan Voz Kechish va Javobgarlikni Cheklash
> [!IMPORTANT]
> **OniAnvil** hech qanday kafolat yoki shartlarsiz **"BORICHA"** va **"MAVJUD BOʻLGANICHA"** asosida **bepul** tarqatiladi.
> 
> Hech qanday holatda muallif(lar), mualliflik huquqi egalari yoki hissa qoʻshuvchilar ushbu dasturiy taʼminotdan foydalanish yoki foydalana olmaslik natijasida kelib chiqadigan har qanday toʻgʻridan-toʻgʻri, bilvosita, tasodifiy, maxsus, namunaviy yoki oqibatli zararlar (jumladan, maʼlumotlarning yoʻqolishi, fayl buzilishi, apparat nosozligi, foyda yoʻqotilishi yoki ishning toʻxtashi) uchun javobgar boʻlmaydilar. Ushbu dasturdan foydalanish bilan bogʻliq barcha masʼuliyat va xavfni oʻz zimmangizga olasiz.
