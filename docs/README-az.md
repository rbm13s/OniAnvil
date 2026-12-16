<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Loqosu" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Oyun atlasları bazasında piksel qrafikası və kadrba-kadr (Onion-Skin) animasiya studiyası**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klassik-erqonomika-35-mövzu-37-dil-və-qəzadan-bərpa)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#başlanğıc)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=az)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 OniAnvil-i Brauzerdə Sınayın (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=az)** *(⚠️ Eksperimental versiya: WebGL/WASM məhdudiyyətləri və xətalar ola bilər)* • **[🌐 Rəsmi Sənədləşmə Saytı](https://rbm13s.github.io/OniAnvil/az.html)**

<br/>

**Languages / Языки / Мови / Sprachen / 语言:**<br/>
[English](../README.md) •
[Русский](README-ru.md) •
[Українська](README-uk.md) •
[Беларуская](README-be.md) •
[Қазақша](README-kk.md) •
[ქართული](README-ka.md) •
[Հայերեն](README-hy.md) •
**Azərbaycan** •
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
[Română](README-ro.md) •
[Türkçe](README-tr.md) •
[Ελληνικά](README-el.md) •
[简体中文](README-zh-cn.md) •
[繁體中文](README-zh-tw.md) •
[日本語](README-ja.md) •
[한국어](README-ko.md)

</div>

---

## Mündəricat

- [Giriş](#giriş)
- [Əsas Üstünlüklər](#əsas-üstünlüklər)
- [Skrinşotlar və Vizual Tur](#skrinşotlar-və-vizual-tur)
- [Alətlərin Tam Təsviri (18 Alət)](#alətlərin-tam-təsviri-18-alət)
- [Funksional Sənədləşmə](#funksional-sənədləşmə)
  - [1. Atlas Mərkəzli Arxitektura və Açıq Saxlama](#1-atlas-mərkəzli-arxitektura-və-açıq-saxlama)
  - [2. Qat Qrupları, 16 Qarışdırma Rejimi, Kəsmə Maskaları və Zaman Xətti](#2-qat-qrupları-16-qarışdırma-rejimi-kəsmə-maskaları-və-zaman-xətti)
  - [3. Real-Vaxt Canlı Önizləmə və Tam Ekran Rejimi](#3-real-vaxt-canlı-önizləmə-və-tam-ekran-rejimi)
  - [4. Kalka (Onion Skinning) və Aralıq Kadrların Yaradılması](#4-kalka-onion-skinning-və-aralıq-kadrların-yaradılması)
  - [5. İstinad Eskizi və Eskizi Spryta Çevirmə](#5-i̇stinad-eskizi-və-eskizi-spryta-çevirmə)
  - [6. Prosedur VFX və Animasiya Generatorları](#6-prosedur-vfx-və-animasiya-generatorları)
  - [7. Dəqiq Seçim, RotSprite və Scale2x](#7-dəqiq-seçim-rotsprite-və-scale2x)
  - [8. Piksel Filtrləri, Canlı Effektlər və Eksperimental Qələm Menyusu](#8-piksel-filtrləri-canlı-effektlər-və-eksperimental-qələm-menyusu)
  - [9. Palitra İdarəetməsi, Personaj Dəriləri və Rəng Qradasiyaları](#9-palitra-i̇darəetməsi-personaj-dəriləri-və-rəng-qradasiyaları)
  - [10. Ağıllı Atlas Paketləmə, .aseprite Mübadiləsi və Oyun Mühərriklərinə İxrac](#10-ağıllı-atlas-paketləmə-aseprite-mübadiləsi-və-oyun-mühərriklərinə-i̇xrac)
  - [11. Klassik Erqonomika, 35 Mövzu, 37 Dil və Qəzadan Bərpa](#11-klassik-erqonomika-35-mövzu-37-dil-və-qəzadan-bərpa)
  - [12. Taylmap və Taylset Studiyası](#12-taylmap-və-taylset-studiyası)
  - [13. Daxili Masaüstü MCP Serveri (40 AI Agent Aləti və PNG Görüşü)](#13-daxili-masaüstü-mcp-serveri-40-ai-agent-aləti-və-png-görüşü)
- [İdarəetmə və Klaviatura Qısayolları](#i̇darəetmə-və-klaviatura-qısayolları)
- [Başlanğıc](#başlanğıc)
  - [Hazır İcra Faylları](#hazır-i̇cra-faylları)
  - [Mənbə Koddan Yığma](#mənbə-koddan-yığma)
- [Fayl Formatı və Müşayiətçi Arxitektura](#fayl-formatı-və-müşayiətçi-arxitektura)
- [Töhfə və Təşəkkürlər](#töhfə-və-təşəkkürlər)
- [Lisenziya və Məsuliyyətdən İmtina](#lisenziya-və-məsuliyyətdən-i̇mtina)

---

## Giriş

**OniAnvil** (*"**Oni**on-Skinning" + "**Anvil** Sprite Forge" sözlərindən*) Rust dilində yazılmış sürətli, açıq mənbəli piksel-art və spryt animasiya studiyasıdır. Windows, Linux və macOS Universal sistemlərində aparat sürətləndirməsi (`wgpu`) ilə yerli olaraq, həmçinin WebAssembly (`glow`) vasitəsilə quraşdırma tələb etmədən müasir brauzerlərdə işləyir.

Əksər spryt redaktorları animasiyanı oyun mühərrikinə göndərməzdən əvvəl birləşdirməli, kəsməli və yenidən paketləməli olduğunuz ayrı qatlar kimi emal edir. **OniAnvil atlas mərkəzli işləyir:** spryt vərəqi teksturası (`atlas_rgba`) əsas həqiqət mənbəyidir. Kadrlar, qat qrupları, qarışdırma rejimləri, animasiya teqləri, 9-dilim kənarları və oyun nöqtələri hər zaman atlasla sinxronlaşdırılmış qalır.

## Əsas Üstünlüklər

- **Klassik, Diqqəti Yayındırmayan İnterfeys**: Tanış iş sahəsi düzümü (solda 18 ikonalı alət, mərkəzdə kətan, sağda canlı önizləmə və palitra, aşağıda çoxcığırlı zaman xətti), <kbd>Tab</kbd> Fokus Rejimi, axtarışlı **Əmr Palitrası** və münaqişə aşkarlanması ilə tam qısayol tənzimləməsi.
- **Sürətli, Yüngül və Hər Yerdə**: Rust-da ani yerli işə düşmə, artımlı Dəqiq Piksel (Pixel-Perfect) vizuallaşdırma, **Windows / Linux (`.tar.gz` və `.deb`) / macOS Universal / Brauzer (WASM)** dəstəyi, **37 yerli dil** və **35 WCAG AA yoxlanılmış mövzu**.
- **Kalka (Onion Skinning) və Aralıq Kadrlar**: Çoxkadrlı kölgələmə (əvvəlki/növbəti rəngləndirmə, şəffaflıq azalması, dövrə keçidi) və **4 kadr interpolyasiya rejimi** (*Pixel Flow*, *Coherent Motion*, *Dither Morph*, *Cross Dissolve*).
- **İstinad Qatı və Çevik Eskiz Rasterizatoru**: PNG/JPEG/WebP istinadlarının üzərindən çəkin (`1:1 Piksel`, miqyas, fırlanma, şəffaflıq) və ya **7 nümunəalma rejimi**, **10 dizerinq alqoritmi** və Xroma Açar fon silməsi ilə konsept/AI rəsmlərini birbaşa dəqiq piksel sprytlarına çevirin.
- **Prosedur VFX, 2.5D İşıqlandırma və Fizika Generatorları**: Fəaliyyət nöqtəsi izləməli fasiləsiz dövrələnən **Alov / VFX Generatoru**, **Parça Fizikası FX**, **2.5D İşıq və Tekstura Mühərriki** (çəkilə bilən dərinlik/parıltı/əyilmə xəritələri və palitraya uyğunlaşdırılmış 4-ə qədər rəngli işıq), **Sprytla Toqquşan Fizika Hissəcikləri**, **Üslublaşdırılmış Piksel Mətni**, **Zərbə Qövsü**, *Zərbə Parıltısı*, *Qalıq İz*, *Avto-Hərəkətsiz*, *Rəng Dövrü*, *Yer Kölgəsi* və canlı önizləməli **Sarımla Sürüşdürmə**.
- **Taylmap və Taylset Studiyası**: Piksel qatlarını taylmaplara və geriyə çevirin, `Tayllar` / `Piksellər` rejimləri arasında keçid edin (tayl piksellərinin redaktəsi bütün nüsxələri canlı yeniləyir), tayl fırçalarını çevirin/fırladın (`Ü`/`Ş`/`90°`), dublikatları birləşdirin (simmetriya uyğunluğu ilə `Dublikatları Birləşdir`, `İstifadə Olunmayanları Sil`) və taylset vərəqlərini və ya JSON ixrac edin.
- **Peşəkar Qat Yığını, `.aseprite` Mübadiləsi və WebM İxracı**: İç-içə **qat qrupları**, **16 qarışdırma rejimi**, **kəsmə maskaları**, hər kadr üçün **kadr şəffaflığı (Cel Opacity)**, ikili `.aseprite` / `.ase` **idxal və ixracı**, təmiz Rust **WebM video ixracı**, ağıllı atlas dublikat təmizləmə, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` və Toplu `.zip` ixracı.
- **Daxili Masaüstü MCP Serveri (40 AI Aləti)**: AI agentlərinin (Claude, Cursor, Antigravity) sprytları təhlükəsiz şəkildə yoxlaması, çəkməsi, animasiya etməsi və ixrac etməsi üçün **40 alət**, **PNG görüşü**, arxa plan körpüsü, istəyə bağlı Bearer token autentifikasiyası və tam Geri al/Təkrarla dəstəyi olan yerli `127.0.0.1:7842/mcp` Model Context Protocol serveri.
- **Daxili Təhlükəsizlik**: Qəzadan bərpa ilə bloklamayan **45 saniyəlik arxa plan avtosaxlaması**, atomar `.png` + `.onianvil.json` yazmaları, çoxvərəqli sənədlər və **Vizual Tarixçə** Geri al/Təkrarla.

---

## Skrinşotlar və Vizual Tur

> 🎬 **Video Demoları Onlayn İzləyin:** Bütün 8 iş prosesi, alət və generator demosu üçün interaktiv HTML5 pleyerlər **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** ünvanında (və ya birbaşa [`video/`](video) qovluğunda) mövcuddur:
> [İş Prosesi və Kalka](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Eskizi Spryta Çevirmə](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Aralıq Kadrlar](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Alov VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Zərbə Qövsü](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Prosedur Animasiyalar](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 Mozaika və Simmetriya](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bezye Əyrisi](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Əsas Kətan və Studiya İş Sahəsi
*Aparat sürətləndirməli baxış sahəsi, çoxcığırlı zaman xətti, real-vaxt canlı önizləmə, palitra nümunələri və dəqiq alətlər paneli ilə yüksək məhsuldarlıqlı piksel iş sahəsi.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil Əsas İş Sahəsi Qaranlıq" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil Əsas İş Sahəsi İşıqlı" width="950" />
</p>

<br/><br/>

### 2. Çoxcığırlı Animasiya Zaman Xətti
*Üst-üstə düzülmüş qat cığırları (`V1, V2...`), əlaqəli kadr nüsxələri (`🔗`), saxlama çarpanları və rənglə kodlanmış animasiya teqləri olan qeyri-xətti çoxcığırlı zaman xətti.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil Çoxcığırlı Zaman Xətti" width="950" />
</p>

<br/><br/>

### 3. Dəqiq Alətlər və Hərəkət Paneli
*1 sütunlu və 2 sütunlu yerləşdirmə rejimli tam 18 alətlik rəsm dəsti (`34×28` ikona düymələri), fırça ölçüsü, dəqiq piksel, şəffaflıq kilidi, simmetriya (Üfüqi, Şaquli, Dördlü, Diaqonal, 8×) və görünüş keçidləri üçün təmiz kontekstual panel.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil Hərəkət Paneli" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil 2 Sütunlu Alətlər" />
</p>

<br/><br/>

### 4. Real-Vaxt Canlı Animasiya və Tam Ekran Önizləmə
*Teq filtrləməsi, Əks/Pinq-Ponq rejimləri, dəyişən FPS, miqyas/sürüşdürmə idarəetməsi və kəsilmiş Tam Ekran Spryt Önizləmə pəncərəsi (`Sığdır` / miqyas) ilə xüsusi canlı oxutma paneli.*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil Canlı Önizləmə" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil Canlı Önizləmə Miqyası" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Tam Ekran Spryt Önizləməsi" />
</p>

<br/><br/>

### 5. Palitra İdarəetməsi, Dəyişdirmə və Rəng Qradasiyaları
*Ön/Arxa plan rəng qutuları, avtomatik iki nöqtəli rəng qradasiyası yaratma və adlandırılmış palitra dəriləri ilə hərtərəfli rəng mühərriki.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil Palitra və Dəyişdirmə" />
</p>

<br/><br/>

### 6. İstinad Eskizi İzələmə və Təkmilləşdirilmiş «Eskizi Spryta Çevirmə»
*Transformasiya idarəetməsi, palitraya yapışmalı ağıllı rəng nümunəsi və çoxkadrlı kalka kölgələməsi ilə konsept eskizlərini və ya fotoları altlıq/üstlük kimi yükləyin.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil Eskiz və Kalka" />
</p>

<br/>

#### Eskizi Spryta Çevirmə (Konsept və AI Rəsm Rasterizatoru)
*İstinad eskizlərini və AI rəsmlərini 7 dəqiq nümunəalma alqoritmi (Dominant, Median, Kontrast Üstünlüyü, Maksimum Xroma, Qauss, Sahə Ortalaması, Mərkəz Nöqtəsi), kontur kənarı qorumalı 10 dizerinq rejimi (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Mavi Səs-küy, Skan Xətləri) və Xroma Açar fon silməsi (həm pikselləşdirilmiş spryt, həm də orijinal eskiz nümunəalması ilə) vasitəsilə birbaşa dəqiq piksel sprytlarına çevirin.*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Eskizi Spryta Çevirmə Pəncərəsi" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Eskiz Çevirmə Canlı Önizləmə" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Nümunəalma Rejimləri" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 Dizerinq Rejimi" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Fon Silmə və Rəng Tənzimləmə" />
</p>

<br/><br/>

### 7. Dayaq Nöqtələri və Toqquşma Fəaliyyət Nöqtələri
*İnteraktiv kətan qizmoları ilə sprytın mərkəzi dayağını və xüsusi adlandırılmış oyun nöqtələrini (silah dayağı, mərmi çıxışı, baş, addım) təyin edin.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil Dayaq və Fəaliyyət Nöqtələri" />
</p>

<br/><br/>

### 8. Spryt Vərəqi Kəsicisi, 9-Tor Miqyaslayıcı və İnteraktiv 9-Dilim Önizləməsi
*Avtomatik spryt sərhədi kəsilməsi, 9-dilimli UI kənar konfiqurasiyası və bir kliklə JSON kopyalama ilə İnteraktiv 9-Dilim ölçüləndirmə önizləməsi.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil Vərəq Kəsicisi" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Dilim Ölçüləndirici" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="İnteraktiv 9-Dilim Önizləməsi" />
</p>

<br/><br/>

### 9. Real-Vaxt Şəkil Effektləri və Piksel Filtrləri (Canlı Önizləmə ilə)
*Bütün effekt dialoqlarında canlı kətan önizləməsi, interaktiv pipetlər, Əyrilər/Posterizasiya/Rəngsizləşdirmə/Ləkə Təmizləmə Piksel Filtrləri və zərərsiz ləğv etmə mövcuddur.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Piksel Filtrləri" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Kontur Generatoru" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Rəngi Əvəz Et" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Çalar Doyğunluq Kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matris Filtri" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Palitraya Uyğunlaşdır" />
</p>

<br/><br/>

### 10. Prosedur VFX və Animasiya Generatorları
*Fəaliyyət Nöqtəsi izləməli fasiləsiz dövrələnən alov/tüstü/plazma, Zərbə Parıltısı / Qalıq İz / Avto-Hərəkətsiz / Rəng Dövrü / Yer Kölgəsi, Zərbə Qövsləri və canlı önizləməli Sarımla Sürüşdürmə yaradın.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Alov / VFX Generatoru" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Prosedur Animasiya Generatorları" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Zərbə Qövsü Generatoru" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Sarımla Sürüşdürmə" />
</p>

<br/><br/>

### 11. Kətan Toru və Arxa Fon Rejimləri
*Piksel torları, mozaika torları, tünd şahmat lövhəsi, açıq şahmat lövhəsi və fərdi bütöv rəng fonları arasında rahat keçid edin.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Tor və Tünd Şahmat Lövhəsi" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Açıq Şahmat Lövhəsi" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Fərdi Bütöv Rəng Fonu" />
</p>

<br/><br/>

### 12. Yeni Layihə Yaratma Sehrbazı
*Layihə başladılarkən kətan ölçülərini, kadrları, sütun tor düzümünü tənzimləyin və 20-dən çox orijinal retro palitra arasından seçim edin.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Yeni Layihə Sehrbazı" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Yeni Layihə Palitraları" />
</p>

<br/><br/>

### 13. 35 Orijinal Retro və Müasir Mövzu
*DaisyUI üslublu vizual rəng nöqtəsi nümunələri, yığcam sürüşdürülən menyu, Studio Dark, Studio Light, CRT Amber/Green/Cyan fosforları, retro konsollar (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) və dizayner mövzuları daxildir.*
<p align="center">
  <img src="screenshots/themes.png" alt="Mövzular Menyusu" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT Kəhrəba Mövzusu" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX Mövzusu" />
</p>

<br/><br/>

### 14. Menyu Sistemi, Əmr Palitrası və Tənzimlənən Qısayollar
*İkona uyğunlaşdırılmış yuxarı menyular (`Fayl`, `Düzəliş`, `Seçim`, `Filtrlər`, `Qələm`, `Yaradılış`, `Görünüş`, `Dil`, `Kömək`), axtarışlı Əmr Palitrası, münaqişə qorumalı tam qısayol fərdiləşdirməsi və qruplaşdırılmış tək ekranlı Qısayollar cədvəli.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Fayl Menyusu" />
  <img src="screenshots/edit_menu.png" alt="Düzəliş Menyusu" />
  <img src="screenshots/select_menu.png" alt="Seçim Menyusu" />
  <img src="screenshots/filters_menu.png" alt="Filtrlər Menyusu" />
  <img src="screenshots/pen_menu.png" alt="Qələm Menyusu (Eksperimental)" />
  <img src="screenshots/generate_menu.png" alt="Yaradılış Menyusu" />
  <img src="screenshots/view_menu.png" alt="Görünüş Menyusu" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Əmr Palitrası" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Qısa Yolları Tənzimlə" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Klaviatura Qısayolları Kömək Pəncərəsi" />
</p>

<br/><br/>

### 15. 9 Nöqtəli Kətan Ölçüləndirməsi (Lövbər Bərkitmə)
*Piksel məzmununu istənilən küncə və ya mərkəzə bərkidərək kətan ölçülərini genişləndirmək və ya kəsmək üçün interaktiv 9 nöqtəli istiqamət lövbər toru (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>).*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9 Nöqtəli Kətan Ölçüləndirməsi" />
</p>

<br/><br/>

### 16. Aralıq Kadrların Yaradılması və Hərəkət Sintezi
*Canlı oxutma önizləməsi ilə 4 xüsusi hərəkət alqoritmi (Pixel Flow vektor yerdəyişməsi, Coherent Motion klaster izləməsi, Dither Morphing, Cross Dissolve) istifadə edərək aralıq kadrlar sintez edin.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Aralıq Kadrların Yaradılması Pəncərəsi" />
</p>

</div>

---

## Alətlərin Tam Təsviri (18 Alət)

OniAnvil 18 dəqiq rəsm, fırça, forma, seçim və metaməlumat alətini ehtiva edir. İkonalar açıq mənbəli **Font Awesome Free** ikona dəsti ilə göstərilir *(İkonalar: CC BY 4.0, Şriftlər: SIL OFL 1.1)*.

| Alət | İkona | Qısayol | Fırça Ölçüsü | Dəqiq Piksel | Təsvir |
|:---|:---:|:---:|:---:|:---:|:---|
| **Qələm** | ✏️ | <kbd>B</kbd> | 1..32 px | Bəli | Artımlı **Dəqiq Piksel** künc təmizləməsi, xüsusi seçim ştamp fırçaları (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) və ştamp fırlatması ilə əsas rəsm aləti. |
| **Pozan** | 🧹 | <kbd>E</kbd> | 1..32 px | Bəli | Pikselləri şəffaflığa (`[0, 0, 0, 0]`) qədər silir, 1px-də Dəqiq Piksel və sağ kliklə rəng əvəzləməsini dəstəkləyir. |
| **Pipet** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Xeyr | Sol klik Əsas rəngi, sağ klik isə İkinci rəngi kətandan, qatlardan və ya istinad eskizindən götürür. |
| **Boya qabı** | 🪣 | <kbd>G</kbd> | Yoxdur | Xeyr | Tənzimlənən Rəng Dözümlülüyü (`0..=255`) və seçim sərhədləri ilə növbə əsaslı BFS doldurma. |
| **Qradiyent** | 🌈 | <kbd>G</kbd> *(keçid)* | Yoxdur | Xeyr | Əsas və İkinci rənglər arasında hazır şablonlar və Bayer/dizerinq seçimləri ilə Xətti, Radial və Bucaqlı qradiyentlər. |
| **Xətt** | 📏 | <kbd>L</kbd> | 1..16 px | Xeyr | Canlı dartma önizləməsi və <kbd>Shift</kbd> ilə 45°/90° ox kilidi olan Bresenham xətt aləti. |
| **Əyri** | 〰️ | <kbd>C</kbd> | 1..16 px | Bəli | 3 klikli kvadratik Bezye əyrisi (1px-də Dəqiq Piksel dəstəklənir). |
| **Düzbucaqlı** | ⬜ | <kbd>U</kbd> | 1..16 px | Xeyr | Konturlu və ya Dolu düzbucaqlılar. 1:1 kvadrat üçün <kbd>Shift</kbd> saxlayın. |
| **Elips** | ⭕ | <kbd>O</kbd> | 1..16 px | Xeyr | Orta nöqtəli elipslər və dairələr. Dəqiq dairə üçün <kbd>Shift</kbd> saxlayın. |
| **Dizerinq fırçası** | 🏁 | <kbd>D</kbd> | 1..32 px | Xeyr | Ön və Arxa plan rəngləri arasında növbələşən şahmat dizerinq naxışları çəkir. |
| **Kölgələndirmə aləti** | 🌓 | <kbd>S</kbd> | 1..32 px | Xeyr | Aktiv palitra qradasiyaları boyunca artımlı Açıqlaşdırma (Dodge) və Tündləşdirmə (Burn) kölgələndirməsi. |
| **Sprey** | 💨 | <kbd>Y</kbd> | 1..32 px | Xeyr | Tənzimlənən sıxlıq/radius və mozaika dövrü dəstəyi ilə təsadüfi piksel püskürtməsi. |
| **Bulandırma** | 👆 | <kbd>K</kbd> | 1..32 px | Xeyr | Qaranlıq kənar haloları olmadan əvvəlcədən vurulmuş alfa-təhlükəsiz piksel bulandırması. |
| **Səpələmə** | ✨ | <kbd>J</kbd> | 1..32 px | Xeyr | Fırça toxunuşlarını və ya tutulmuş xüsusi ştampları titrəmə və fırlanma ilə səpələyir. |
| **Düzbucaqlı seçim** | ⬚ | <kbd>M</kbd> | Yoxdur | Xeyr | Animasiyalı «qaçan qarışqalar», Əlavə et/Çıxar/Kəsişdir modifikatorları və dartıb aparma ilə düzbucaqlı seçim. |
| **Lasso seçimi** | ➰ | <kbd>Q</kbd> | Yoxdur | Xeyr | Öz-özünü kəsən ilgəklər üzərində kadrla kəsilmiş skan xətti doldurması ilə sərbəst çoxbucaqlı lasso. |
| **Sehrli çubuq** | 🪄 | <kbd>W</kbd> | Yoxdur | Xeyr | Tənzimlənən RGB dözümlülüyü ilə qonşu və ya qlobal uyğun rəng seçimi. |
| **Dayaq və Fəaliyyət Nöqtəsi** | 🎯 | <kbd>P</kbd> | Yoxdur | Xeyr | Spryt Mərkəzinin (`0..=fw`, `0..=fh`) və adlandırılmış oyun Fəaliyyət Nöqtələrinin (`weapon`, `head`, `emitter` və s.) interaktiv yerləşdirilməsi. |

---

## Funksional Sənədləşmə

### 1. Atlas Mərkəzli Arxitektura və Açıq Saxlama

OniAnvil-də əsas tekstura atlası (`atlas_rgba`) oyun mühərrikiniz tərəfindən yüklənən həqiqi spryt vərəqi teksturasını təmsil edir:
- **Kadr Rejimi (`1`)**: Atlasdakı xanəsini dərhal yeniləyərək tək aktiv animasiya kadrına fokuslanır.
- **Atlas Rejimi (`2`)**: Makro uyğunlaşdırma yoxlamaları və toplu düzəlişlər üçün bütün spryt vərəqi torunu göstərir.
- **İkili Müşayiətçi Saxlama**: Layihələr standart itkisiz `.png` spryt vərəqi və qat qruplarını, qarışdırma rejimlerini, teqləri, saxlama çarpanlarını, dayaq nöqtələrini, 9-dilim kənarlarını və palitra dərilərini saxlayan yüngül `.onianvil.json` faylı kimi yadda saxlanılır.
- **9 Nöqtəli Kətan Ölçüləndirməsi, Yenidən Torlama və Avto-Kəsmə**: Kətan ölçülərini 9 istiqamətdən birinə bərkidərək genişləndirin və ya kəsin (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), tor ölçülərini yenidən bölün və ya `Düzəliş` menyusundan boş kənarları avtomatik kəsin.

### 2. Qat Qrupları, 16 Qarışdırma Rejimi, Kəsmə Maskaları və Zaman Xətti

Aşağı zaman xətti NLE üslublu kadr cığırlarını peşəkar kompozisiya idarəetməsi ilə birləşdirir:
- **Qat Qrupları və İyerarxiya**: Girinti/çıxıntı idarəetməsi ilə qatları yığıla bilən qovluqlarda təşkil edin.
- **16 Qarışdırma Rejimi, Kəsmə Maskaları və Kadr Şəffaflığı**: Adi, Vurma, Ekran, Üst-üstə, Tündləşdir, Açıqlaşdır, Rəngi aç, Rəngi yandır, Sərt işıq, Yumşaq işıq, Fərq, İstisna, Çalar, Doyğunluq, Rəng və Parlaqlıq rejimləri ilə qarışdırın; qatları aşağıdakı qata kəsin; və cığırları təkrarlamadan hər kadr üçün Cel Şəffaflığını tənzimləyin.
- **Cığır və Kadr İdarəetməsi**: Görünürlük, düzəliş kilidi, aşağı birləşdirmə, saxlama çarpanları (`2×`, `3×`), əlaqəli kadrlar (`🔗`), rəngli animasiya teqləri (`idle`, `walk`, `attack`) və İrəli / Əks / Pinq-Ponq oxutma (`1..=120` FPS).

### 3. Real-Vaxt Canlı Önizləmə və Tam Ekran Rejimi

- **Canlı Önizləmə Paneli**: Kətan miqyasından/sürüşdürməsindən asılı olmayaraq teq filtrləməsi, dəyişən sürət, Miqyas/Sürüşdürmə idarəetməsi və sinxronlaşdırılmış baxış sahəsi fonları (Tünd/Açıq Şahmat lövhəsi, Fərdi Bütöv Rəng və ya Bənövşəyi `#FF00FF`) ilə animasiyaları oynadır.
- **Tam Ekran Spryt Önizləməsi**: Silueti və animasiya zamanlamasını `Sığdır` / miqyaslama ilə tam ekranda yoxlamaq üçün diqqəti yayındırmayan xüsusi pəncərə.

### 4. Kalka (Onion Skinning) və Aralıq Kadrların Yaradılması

- **Təkmilləşdirilmiş Kalka**: Müstəqil əvvəlki/növbəti kadr rəngləndirməsi, tənzimlənən şəffaflıq azalma əyriləri, 1-ci və sonuncu kadr arasında dövrə keçidi və <kbd>Boşluq</kbd> sürətli baxışı.
- **Aralıq Kadrların Yaradılması (Eksperimental)**: **4 hərəkət alqoritmi** istifadə edərək iki əsas poza arasında aralıq kadrlar sintez edin:
  - **Pixel Flow** (vektor yerdəyişmə trayektoriyaları),
  - **Coherent Motion** (bütöv siluetləri qoruyan sərt klaster izləməsi),
  - **Dither Morph** (nizamlı Bayer keçidi),
  - **Cross Dissolve** (hamar alfa qarışığı),
  İkitərəfli / İrəli / Geri istiqamət rejimləri, aktiv qat və ya bütün qatlar əhatəsi və interaktiv oxutma önizləməsi ilə.

### 5. İstinad Eskizi və Eskizi Spryta Çevirmə

- **İstinad Qatı**: Miqyas, sürüşdürmə, fırlanma, şəffaflıq, `1:1 Piksel` keçidi və palitraya yapışmalı pipet nümunəalması ilə PNG, JPEG və ya WebP istinadlarını Altlıq və ya Üstlük kimi yükləyin.
- **Eskizi Spryta Çevirmə**: **7 nümunəalma rejimi** (*Dominant*, *Median*, *Kontrast Üstünlüyü*, *Maksimum Xroma*, *Qauss*, *Sahə Ortalaması*, *Mərkəz Nöqtəsi*), kontur kənarı qorumalı **10 dizerinq alqoritmi** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Mavi Səs-küy*, *Skan Xətləri*), Xroma Açar fon silməsi (orijinal və ya pikselləşdirilmiş mənbədə doldurma və ya qlobal) və Kontrast/Doyğunluq tənzimləməsi ilə konsept artı və ya AI rəsmlərini dəqiq piksel sprytlarına çevirin.

### 6. Prosedur VFX və Animasiya Generatorları

- **Alov / VFX Generatoru**: Hazır şablonlar, dizerinq, külək/turbulentlik sürgüləri, `Fəaliyyət Nöqtəsi` emitter izləməsi və bir kliklə yeni qata bişirmə ilə fasiləsiz dövrələnən alov, tüstü və plazma.
- **Parça Fizikası FX**: 5 hazır şablon, önizləmə üzərində birbaşa interaktiv sancaq yerləşdirmə, külək/dalğa/qasırğa fizikası, dinamik büküş kölgələməsi, palitraya yapışma və fasiləsiz `4/6/8/12/16`-kadrlıq dövrə bişirmə ilə plaşlar, bayraqlar, plakatlar, saçlar və ətəkləri animasiya edin.
- **2.5D İşıq və Tekstura Mühərriki**: Avto-faska və çəkilə bilən dərinlik/relyef/əyilmə xəritələri (`Qabarıq`, `Düz`, `Dərin`, `Parıltı`, `Əyilmə`), aktiv palitraya ciddi uyğunlaşdırılmış **4-ə qədər sürüklənə bilən rəngli işıq**, 5 prosedur mikro-relyef teksturası (`Daş`, `Metal`, `Ağac`, `Kərpic`, `Pulcuqlar`) və fasiləsiz `Statik / Orbit / Süpürmə / Nəbz` animasiyalı işıq dövrü bişirməsi.
- **Sprytla Toqquşan Fizika Hissəcikləri Generatoru**: 6 hazır şablon (`Qığılcımlar`, `Yağış`, `Qar`, `Toz`, `Selik`, `Közlər`), 4 emitter (`Nöqtə`, `Xətt`, `Dairə`, `Spryt Kənarı`), qeyri-şəffaf spryt siluetləri və döşəmə ilə alt-addımlı piksel toqquşması və səth normalı sıçraması, 3 rəngli ömür qradiyentləri, palitraya yapışma və fasiləsiz dövrə bişirməsi.
- **Üslublaşdırılmış Piksel Mətni**: 3 daxili təmiz Rust piksel-dəqiq bitmap şrifti (tam Latın və Kiril dəstəkli `Klassik 5×7`, `Yığcam 3×5`, `Qalın 7×7`), 5 üslub şablonu (`Arkada Qızılı`, `RPG Dialoq`, `Kiber Neon`, `Zərər Pop`, `Daş Oyma`), Bayer 2×2 dizerinqli qradiyentlər, konturlar, düşən kölgələr və istəyə bağlı dalğa animasiyası.
- **Prosedur Animasiya Generatorları**: Birbaşa atlasa *Zərbə Parıltısı*, *Qalıq İz*, *Avto-Hərəkətsiz*, *Rəng Dövrü* və *Yer Kölgəsi* animasiyaları yaradın.
- **Zərbə Qövsü Generatoru**: Tənzimlənən açılış, qalınlıq və solma ilə yaxın döyüş silahı zərbə qövsləri sintez edin.
- **Sarımla Sürüşdürmə**: Fasiləsiz mozaika teksturaları qurmaq üçün canlı önizləmə ilə kətan piksellərini üfüqi/şaquli dövr etdirərək sürüşdürün.

### 7. Dəqiq Seçim, RotSprite və Scale2x

- **Seçim Dəsti**: Düzbucaqlı seçim, skan xəttli Çoxbucaqlı Lasso, Sehrli Çubuq, Genişləndir / Daralt / Haşiyə (Dairə, Kvadrat, Romb), Tərsinə çevir, Sil və kadrlararası Kopyala/Kəs/Yapışdır.
- **Piksel-Təhlükəsiz Transformasiyalar**: **RotSprite** və ya Ən Yaxın Qonşu (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) vasitəsilə ixtiyari bucaqla fırlatma və bulanıqlıq olmadan **Scale2x** böyütmə.
- **Kətan Erqonomikası**: Şəffaflığı kilidlə, müvəqqəti üfüqi əks etdirmə (<kbd>Alt</kbd>+<kbd>F</kbd>), xətkeşlər və istiqamətləndiricilər (<kbd>Ctrl</kbd>+<kbd>R</kbd>), həmçinin `3×3`, Üfüqi və Şaquli mozaika dövrü ilə **8 tərəfli / diaqonal simmetriya**.

### 8. Piksel Filtrləri, Canlı Effektlər və Eksperimental Qələm Menyusu

- **Piksel Filtrləri**: Real-vaxt kətan önizləməsi ilə Əyrilər (RGB + R/G/B kanalları), Posterizasiya, Rəngsizləşdirmə (Luminance Rec.709) və Ləkə Təmizləmə.
- **Canlı Effektlər**: Kətan/palitra pipetləri ilə Rəngi Əvəz Et (<kbd>Shift</kbd>+<kbd>R</kbd>), HSV Rəng Tənzimləməsi (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Avto-Kontur Generatoru (Xaricə/Daxilə, Dairə/Kvadrat/Romb birləşmələri), 3×3 Konvolyusiya Matrisləri (Bulanıqlıq, Kəskinləşdirmə, Kənar Aşkarlama, Qabartma) və 1 kliklə Tək Pikselləri Təmizlə.
- **Qələm Menyusu (Eksperimental)**: Planşet təzyiq dinamikası (Ölçü / Şəffaflıq), fırça sabitləşdirici sürgü + rəqəmsal giriş və fırça şablonları üçün ayrıca yuxarı menyu.

### 9. Palitra İdarəetməsi, Personaj Dəriləri və Rəng Qradasiyaları

- **25+ Daxili Palitra**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 və daha çoxu.
- **İdxal və İxrac**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) və `.png` nümunələri.
- **Personaj Dəriləri (Palitra Dəyişdirmə) və Qradasiyalar**: Ani atlas boyu yenidən rəngləmə ilə adlandırılmış dərilər (Standart, Qızıl, Kölgə və s.), dizerinqlə Palitraya Uyğunlaşdırma və avtomatik 2 nöqtəli Rəng Qradasiyası yaratma.

### 10. Ağıllı Atlas Paketləmə, .aseprite Mübadiləsi və Oyun Mühərriklərinə İxrac

- **Ağıllı Atlas Paketləyici**: Boş kənarları kəsmə, İkinin Qüvvəti (POT) ölçüləndirmə, kənar uzatma (tekstura sızmasının qarşısını alır), **boş kadrları ötürmə** və **eyni kadrları bir dəfə saxlayaraq** teqləri və dilimləri dəqiq yenidən xəritələmə.
- **İkili `.aseprite` / `.ase` İdxal və İxrac**: Qatlar, qruplar, əlaqəli kadrlar, qarışdırma rejimləri, kadr müddətləri, teqlər və dilimlər (8-bit indekslənmiş və RGBA) ilə tam mübadilə.
- **Mühərrik və Resurs İxracları**: Təmiz Rust **WebM Video İxracı** (keyfiyyət/miqyas/FPS şablonlu `.webm` VP8 kodlayıcısı), Godot 4 `SpriteFrames` (`.tres`), standart Spryt Vərəqi JSON, animasiyalı `GIF` (fon təmizləməsi ilə), animasiyalı `APNG`, Windows `.ico` / `.cur` (Dayaq nöqtəsi qaynar nöqtələri ilə), PNG ardıcıllığı `.zip` və animasiya teqi, qat və ya 9-dilim hissələri üzrə **Toplu İxrac (.zip)**.
- **Vərəq Kəsicisi və İnteraktiv 9-Dilim**: Xam vərəqlərdən kadr sərhədlərini avtomatik aşkarlayın və 1 kliklə JSON ixracı ilə miqyaslana bilən 9-dilim UI qutularını sınayın.

### 11. Klassik Erqonomika, 35 Mövzu, 37 Dil və Qəzadan Bərpa

- **Əmr Palitrası və Fərdi Qısayollar**: Əmr Palitrası ilə istənilən əməliyyatı axtarın, münaqişə qoruması ilə qısayolları yenidən təyin edin və qruplaşdırılmış tək ekranlı Qısayollar pəncərəsində (<kbd>F1</kbd>) bütün bağlamaları yoxlayın.
- **Fokus Rejimi və Çoxvərəqli İş**: <kbd>Tab</kbd> ilə bütün panelləri gizlədin, vərəqlərdə bir neçə açıq layihə üzərində işləyin və Başlanğıc Ekranından və ya `Fayl → Son layihələr` bölməsindən son fayllara daxil olun.
- **35 Mövzu və 37 Dil**: Studio Dark/Light, Sistem (avtomatik işıqlı zaman xətti sinxronizasiyası), CRT terminallar və retro konsol/PC mövzuları — hamısı WCAG AA kontrastı ilə yoxlanılmış — üstəlik **37 dildə** tam yerli interfeys tərcüməsi.
- **Avtosaxlama və Vizual Tarixçə**: Qəzadan bərpa ilə 45 saniyəlik bloklamayan arxa plan avtosaxlaması, atomar müşayiətçi fayl yazmaları və Vizual Tarixçə Geri al/Təkrarla.

### 12. Taylmap və Taylset Studiyası

- **İkitərəfli Qat Çevrilməsi**: İstənilən piksel qatını `8×8`, `16×16`, `24×24` və ya `32×32` taylmapa çevirin və tam Geri al dəstəyi ilə yenidən piksellərə (aktiv və ya yeni qata) bişirin.
- **`Tayllar` və `Piksellər` Canlı Sinxronlaşdırılmış Rejimləri**: `Tayllar Rejimi`-ndə `Üfüqi Çevir`, `Şaquli Çevir` və `90° Fırlat` transformasiyaları ilə taylları yerləşdirin, silin və seçin, ya da bütün xəritə üzrə hər bir nüsxəni anında yeniləmək üçün `Piksellər Rejimi`-ndə fərdi tayl piksellərini çəkin.
- **Taylset Optimallaşdırılması və İxracı**: **Dublikatları Birləşdir** (istəyə bağlı çevrilmiş/fırladılmış simmetriyaları uyğunlaşdırmaqla) vasitəsilə taylları dublikatlardan təmizləyin, **İstifadə Olunmayanları Sil** ilə artıq taylları təmizləyin, yığcam **Taylmap JSON** kopyalayın və ya optimallaşdırılmış **Taylset Vərəqi**-ni yeni qata bişirin.

### 13. Daxili Masaüstü MCP Serveri (40 AI Agent Aləti və PNG Görüşü)

OniAnvil masaüstü versiyalarında daxili yerli **Model Context Protocol (MCP)** serveri (`Kömək → MCP Serveri (AI Agentləri)...`) ilə gəlir və AI kodlaşdırma və rəsm agentlərinin (Claude, Cursor, Antigravity və istənilən MCP müştərisi) açıq spryt layihələrini təhlükəsiz şəkildə yoxlamasına, çəkməsinə, animasiya etməsinə, filtrləməsinə və ixrac etməsinə imkan verir.

- **Yerli-Birinci və Təhlükəsiz**: Ciddi şəkildə `127.0.0.1:7842/mcp` ünvanına bağlanır (Streamable HTTP + JSON-RPC 2.0, `GET /health`), standart olaraq söndürülüb, istəyə bağlı **Bearer token** autentifikasiyasını dəstəkləyir, canlı **Son Agent Fəaliyyəti** audit jurnalını göstərir, 1 kliklə **MCP Konfiqurasiya JSON-u Kopyala** düyməsini ehtiva edir, pəncərə fokusda olmasa belə agentlərin işləməsi üçün arxa plan körpüsü işlədir və hər bir dəyişdirici aləti tam **Undo/Redo** ilə əhatə edir.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kateqoriya | Say | Tətbiq Edilmiş MCP Alətləri |
|:---|:---:|:---|
| **Layihə, Naviqasiya və Tarixçə** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Görüş və Piksel Yoxlaması** | 3 | `render_frame_png` *(base64 PNG şəkil məzmunu)*, `render_spritesheet_png` *(base64 PNG atlas)*, `get_frame_pixels` |
| **Rəsm Primitivləri və Piksel Toru** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII palitra rəsmi)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Kadr Əməliyyatları və Transformasiyalar** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Qatlar və Qarışdırma** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(görünürlük, şəffaflıq, qarışdırma rejimi, kilid)*, `move_layer`, `merge_layer_down` |
| **Palitralar** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtrlər, Prosedur FX və Aralıq Kadrlar** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Dayaq Nöqtəsi, Soketlər və İxrac** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## İdarəetmə və Klaviatura Qısayolları

> [!NOTE]
> macOS-da aşağıda **<kbd>Ctrl</kbd>** göstərilən hər yerdə **<kbd>Command (⌘)</kbd>** düyməsindən istifadə edin.

| Qısayol | Alət / Əməliyyat | Təsvir |
|:---|:---|:---|
| <kbd>B</kbd> | **Qələm** | İstəyə bağlı Dəqiq Piksel rejimi ilə 1px dəqiq rəsm |
| <kbd>E</kbd> | **Pozan** | Pikselləri şəffaflığa qədər silir |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipet** | Kətan piksellərindən və ya istinad eskizindən rəng götürür |
| <kbd>G</kbd> | **Boya qabı / Qradiyent** | Boya qabı və Dizerinq Qradiyenti arasında keçid |
| <kbd>L</kbd> | **Xətt** | Canlı önizləmə və Shift bərkitməsi ilə düz xətlər çəkir |
| <kbd>C</kbd> | **Əyri** | 3 klikli kvadratik Bezye əyrisi aləti |
| <kbd>U</kbd> | **Düzbucaqlı** | Həndəsi düzbucaqlı və kvadrat konturu/doldurması |
| <kbd>O</kbd> | **Elips** | Həndəsi elips və dairə konturu/doldurması |
| <kbd>D</kbd> | **Dizerinq fırçası** | Şahmat dizerinq matris naxışları çəkir |
| <kbd>S</kbd> | **Kölgələndirmə aləti** | Palitra qradasiyası üzrə artımlı Açıqlaşdırma / Tündləşdirmə |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Sprey / Bulandırma / Səpələmə** | Tekstura spreyi, alfa-təhlükəsiz bulandırma və xüsusi ştamp səpələməsi |
| <kbd>M</kbd> | **Düzbucaqlı seçim** | «Qaçan qarışqalar» ilə düzbucaqlı sahə seçimi |
| <kbd>Q</kbd> | **Lasso seçimi** | Sərbəst bütöv çoxbucaqlı seçimi |
| <kbd>W</kbd> | **Sehrli çubuq** | Qonşu eyni rəngli sahələri seçir |
| <kbd>P</kbd> | **Dayaq Nöqtələri** | Spryt mərkəzini və fəaliyyət nöqtələrini yerləşdirir |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Fokus Rejimi / Görünüşü Əks Etdir** | Yan panelləri gizlədir (<kbd>Tab</kbd>) və ya kətanı güzgüləyir (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Rəngləri Dəyişdir** | Əsas və İkinci rəngləri dəyişdirir |
| <kbd>[</kbd> / <kbd>]</kbd> | **Fırça Ölçüsü** | Fırça ölçüsünü kiçildir / böyüdür (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopyala** | Seçilmiş pikselləri sistem mübadilə buferinə kopyalayır |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Kəs** | Seçilmiş pikselləri sistem mübadilə buferinə kəsir |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Yapışdır** | Bufer piksellərini aktiv kadra yapışdırır |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Sil** | Aktiv seçim daxilindəki pikselləri təmizləyir |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Hamısını seç** | Aktiv kadrdakı bütün pikselləri seçir |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Seçimi ləğv et** | Aktiv seçim maskasını təmizləyir |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Seçimi tərsinə çevir** | Aktiv seçim maskasını tərsinə çevirir |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Kadrı dublikat et** | Zaman xəttində aktiv kadrın surətini yaradır |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Kətan Ölçüsü** | 9 nöqtəli kətan ölçüləndirməsi və lövbər bərkitmə pəncərəsini açır |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Oynat / Fasilə** | Zaman xəttində animasiya oxutmasını dəyişdirir |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Rəngi əvəz et** | Canlı önizləmə ilə Rəngi Əvəz Et pəncərəsini açır |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Rəng Tənzimləməsi** | HSV Çalar / Doyğunluq / Kontrast pəncərəsini açır |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **İxtiyari Fırlatma** | İxtiyari bucaqla fırlatma pəncərəsini açır (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Geri al** | Son kətan toxunuşunu və ya alət əməliyyatını geri qaytarır |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Təkrarla** | Əvvəl geri alınmış əməliyyatı təkrarlayır |
| <kbd>Space</kbd> + Dartma / Orta Düymə | **Kətanı Sürüşdür** | Kətan koordinatları üzrə hamar sonsuz sürüşdürmə |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Çarx / <kbd>+</kbd> / <kbd>-</kbd> | **Miqyas** | Siçan kursorunun ətrafında mərkəzlənmiş piksel-dəqiq miqyaslama |
| <kbd>1</kbd> / <kbd>2</kbd> | **Görünüş Rejimi** | Kadr Görünüşü (<kbd>1</kbd>) və Atlas Görünüşü (<kbd>2</kbd>) arasında keçid |
| <kbd>F</kbd> | **Kətanı Sığdır** | Aktiv kadrı iş sahəsinin mərkəzinə sığdırır |
| <kbd>F1</kbd> | **Kömək** | Klaviatura Qısayolları pəncərəsini açır |

---

## Başlanğıc

### Hazır İcra Faylları

Əvvəlcədən yığılmış, asılılıqsız icra fayllarını **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** səhifəsindən yükləyin və ya **[itch.io](https://rbm13s.itch.io/onianvil)** vasitəsilə quraşdırın:

- **Windows**: `OniAnvil-1.5.0-windows-x86_64.zip` faylını yükləyin, arxivdən çıxarın və `OniAnvil.exe` faylını işə salın.
- **Linux**: `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portativ) faylını yükləyin və ya `onianvil_1.5.0_amd64.deb` Debian/Ubuntu paketini quraşdırın:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: `OniAnvil-1.5.0-macos-universal.zip` faylını yükləyin, arxivdən çıxarın və `OniAnvil.app` tətbiqini Applications qovluğuna köçürün. Universal binar fayl həm Apple Silicon (M1/M2/M3/M4), həm də Intel Mac kompüterlərində yerli olaraq işləyir.
- **Web**: Heç nə quraşdırmadan birbaşa brauzerdə işə salın: **[WebAssembly Tətbiqini Aç](https://rbm13s.github.io/OniAnvil/app/?lang=az)**.
  > [!WARNING]
  > WebAssembly (brauzer) versiyası **Eksperimental** statusa malikdir. Brauzer məhdudiyyətləri, WebGL/WebGPU fərqləri və mübadilə buferi məhdudiyyətlərinə görə yerli masaüstü versiya ilə müqayisədə kiçik qrafik qüsurlar və ya performans azalması ola bilər. İstehsal işləri üçün yerli masaüstü versiyalar qətiyyətlə tövsiyə olunur.

---

### Mənbə Koddan Yığma

#### İlkin Tələblər
- **Rust Alət Dəsti**: [rustup.rs](https://rustup.rs/) vasitəsilə Rust-ı (1.88+ tövsiyə olunur) quraşdırın:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux Yığma Asılılıqları** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Yerli Masaüstü Versiyasını Yığmaq və İşə Salmaq
```bash
# Repozitoriyanı klonlayın
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Test dəstini işə salın
cargo test

# Optimallaşdırılmış buraxılış faylını yığın və işə salın
cargo run --release
```

#### 2. WebAssembly Versiyasını Yığmaq (Trunk vasitəsilə)
```bash
# wasm32 hədəfini və Trunk qurucusunu quraşdırın
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Hot-reload ilə yerli inkişaf serverini işə salın
trunk serve

# Optimallaşdırılmış buraxılış fayllarını docs/app/ qovluğuna yığın
./build_wasm.sh        # Linux/macOS-da
./build_wasm.ps1       # Windows PowerShell-də
```

---

## Fayl Formatı və Müşayiətçi Arxitektura

OniAnvil xüsusi ikili formatlardan qaçınır. Hər bir layihə iki təmiz, versiyaya nəzarət edilə bilən fayldan ibarətdir:

```
my_character/
├── my_character.png            # Standart PNG spryt vərəqi atlası (istənilən mühərrikdə açılır)
└── my_character.onianvil.json  # Müşayiətçi metaməlumat faylı
```

`.onianvil.json` faylı bunları saxlayır:
- Kətan toru konfiqurasiyası: kadr ölçüləri, sütun sayı, kadr sayı.
- Qat iyerarxiyası: cığır adları, şəffaflıq səviyyələri, görünürlük bayraqları, kilid vəziyyətləri.
- Animasiya teqləri: ad, başlanğıc/son kadr indeksləri, oxutma istiqaməti (İrəli, Əks, Pinq-Ponq), kadr müddətləri.
- Palitra tərifləri: aktiv rəng nümunələri, adlandırılmış dəri variasiyaları, aktiv dəri indeksi.
- İstinad eskizi vəziyyəti: şəkil yolu, miqyas, sürüşdürmə, fırlanma, şəffaflıq, qat rejimi.
- Dayaq nöqtələri: xüsusi fəaliyyət nöqtələri, silah dayaqları və toqquşma mərkəzləri.

---

## Töhfə və Təşəkkürlər

Töhfələr, xəta hesabatları və yeni funksiya təklifləri məmnuniyyətlə qarşılanır!
1. GitHub-da repozitoriyanı Fork edin.
2. Funksiya budağı yaradın: `git checkout -b feature/my-new-feature`.
3. Dəyişikliklərinizi qeyd edin: `git commit -am 'Add new pixel tool'`.
4. Budağı göndərin: `git push origin feature/my-new-feature`.
5. Pull Request açın.

### Təşəkkürlər
- Başlanğıc demo spryt **"Cat 2D Pixel Art"** müəllifi **xzany** ([itch.io layihə səhifəsi](https://xzany.itch.io/cat-2d-pixel-art)).
- Möhtəşəm **[egui](https://github.com/emilk/egui)** GUI kitabxanası və **[wgpu](https://wgpu.rs/)** qrafika ekosistemi ilə qurulub.
- İnterfeys ikonaları @fontawesome tərəfindən **[Font Awesome Free](https://fontawesome.com)** ilə təmin edilib (İkonalar: CC BY 4.0, Şriftlər: SIL OFL 1.1, Kod: MIT Lisenziyası).
- Seçilmiş retro palitralara **DawnBringer** (Richard Fhager) tərəfindən yaradılmış **DB8**, **DB16** və **DB32** ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)) və klassik **Windows 95 (256)** palitrası daxildir.

---

## Lisenziya və Məsuliyyətdən İmtina

Bu layihə **[MIT Lisenziyası](../LICENSE)** altında lisenziyalaşdırılıb. OniAnvil-i kommersiya və şəxsi oyun inkişafı proseslərində sərbəst istifadə edə, dəyişdirə, yaya və inteqrasiya edə bilərsiniz.

### Zəmanətdən İmtina və Məsuliyyətin Məhdudlaşdırılması
> [!IMPORTANT]
> **OniAnvil** heç bir zəmanət və ya şərt olmadan **"OLDUĞU KİMİ"** və **"MÖVCUD OLDUĞU KİMİ"** əsasında **ödənişsiz** paylanır.
> 
> Heç bir halda müəllif(lər), müəllif hüquqları sahibləri və ya töhfə verənlər bu proqram təminatının istifadəsindən və ya istifadə edilə bilməməsindən irəli gələn hər hansı birbaşa, dolayı, təsadüfi, xüsusi, nümunəvi və ya nəticəvi zərərlərə (o cümlədən məlumat itkisi, fayl korlanması, avadanlıq nasazlığı, mənfəət itkisi və ya işin dayanması) görə məsuliyyət daşımırlar. Bu proqramdan istifadə ilə bağlı bütün məsuliyyəti və riski öz üzərinizə götürürsünüz.
