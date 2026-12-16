<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logosu" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Oyun Hazır Atlaslar Etrafında İnşa Edilmiş Piksel Sprite ve Soğan Zarı (Onion-Skin) Animasyon Stüdyosu**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klasik-ergonomi-35-tema-37-dil-ve-çökme-kurtarma)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#başlarken)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=tr)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 OniAnvil'i Tarayıcıda Deneyin (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=tr)** *(⚠️ Deneysel sürüm: WebGL/WASM kısıtlamaları ve hatalar içerebilir)* • **[🌐 Resmi Dokümantasyon Web Sitesi](https://rbm13s.github.io/OniAnvil/tr.html)**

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
[Română](README-ro.md) •
**Türkçe** •
[Ελληνικά](README-el.md) •
[简体中文](README-zh-cn.md) •
[繁體中文](README-zh-tw.md) •
[日本語](README-ja.md) •
[한국어](README-ko.md)

</div>

---

## İçindekiler

- [Giriş](#giriş)
- [Bir Bakışta Temel Özellikler](#bir-bakışta-temel-özellikler)
- [Ekran Görüntüleri ve Görsel Tur](#ekran-görüntüleri-ve-görsel-tur)
- [Kapsamlı Araç Referansı (18 Araç)](#kapsamlı-araç-referansı-18-araç)
- [İşlevsel Dokümantasyon](#işlevsel-dokümantasyon)
  - [1. Atlas Odaklı Mimari ve Kilitsiz Depolama](#1-atlas-odaklı-mimari-ve-kilitsiz-depolama)
  - [2. Katman Grupları, 16 Karıştırma Modu, Kırpma Maskeleri ve Zaman Çizelgesi](#2-katman-grupları-16-karıştırma-modu-kırpma-maskeleri-ve-zaman-çizelgesi)
  - [3. Gerçek Zamanlı Canlı Animasyon ve Tam Ekran Önizleme](#3-gerçek-zamanlı-canlı-animasyon-ve-tam-ekran-önizleme)
  - [4. Soğan Zarı (Onion Skin) ve Ara Kare Oluşturma](#4-soğan-zarı-onion-skin-ve-ara-kare-oluşturma)
  - [5. Eskiz Referansı ve Eskizi Piksellere Dönüştür](#5-eskiz-referansı-ve-eskizi-piksellere-dönüştür)
  - [6. Prosedürel VFX ve Animasyon Üreteçleri](#6-prosedürel-vfx-ve-animasyon-üreteçleri)
  - [7. Hassas Seçim, RotSprite ve Scale2x](#7-hassas-seçim-rotsprite-ve-scale2x)
  - [8. Piksel Filtreleri, Canlı Efektler ve Deneysel Kalem Menüsü](#8-piksel-filtreleri-canlı-efektler-ve-deneysel-kalem-menüsü)
  - [9. Palet Yönetimi, Karakter Görünümleri ve Renk Geçişleri](#9-palet-yönetimi-karakter-görünümleri-ve-renk-geçişleri)
  - [10. Akıllı Atlas Paketleme, .aseprite Dönüşümü ve Oyun Motoru Dışa Aktarımı](#10-akıllı-atlas-paketleme-aseprite-dönüşümü-ve-oyun-motoru-dışa-aktarımı)
  - [11. Klasik Ergonomi, 35 Tema, 37 Dil ve Çökme Kurtarma](#11-klasik-ergonomi-35-tema-37-dil-ve-çökme-kurtarma)
  - [12. Karo Haritası ve Karo Seti Stüdyosu](#12-karo-haritası-ve-karo-seti-stüdyosu)
  - [13. Yerleşik Masaüstü MCP Sunucusu (40 Yapay Zeka Aracı ve PNG Görüşü)](#13-yerleşik-masaüstü-mcp-sunucusu-40-yapay-zeka-aracı-ve-png-görüşü)
- [Kontroller ve Klavye Kısayolları](#kontroller-ve-klavye-kısayolları)
- [Başlarken](#başlarken)
  - [Hazır İkili Dosyalar](#hazır-ikili-dosyalar)
  - [Kaynaktan Derleme](#kaynaktan-derleme)
- [Dosya Biçimi ve Yardımcı Mimari](#dosya-biçimi-ve-yardımcı-mimari)
- [Katkıda Bulunma ve Teşekkürler](#katkıda-bulunma-ve-teşekkürler)
- [Lisans](#lisans-ve-sorumluluk-reddi)

---

## Giriş

**OniAnvil** (*İngilizce **Oni**on-Skinning + **Anvil** Sprite Forge kelimelerinden*), Rust ile yazılmış hızlı, açık kaynaklı bir piksel sanatı ve sprite animasyon stüdyosudur. Windows, Linux ve macOS Universal üzerinde donanım hızlandırmalı (`wgpu`) olarak yerel şekilde çalışır; ayrıca WebAssembly (`glow`) aracılığıyla modern tarayıcılarda kurulumsuz olarak da kullanılabilir.

Çoğu sprite düzenleyici, animasyonu bir oyun motoruna ulaşmadan önce düzleştirmeniz, dilimlemeniz ve yeniden paketlemeniz gereken yalıtılmış katmanlar olarak ele alır. **OniAnvil atlas odaklı çalışır:** sprite sayfası dokusu (`atlas_rgba`) tek gerçek kaynaktır. Kareler, katman grupları, karıştırma modları, animasyon etiketleri, 9-slice kenar boşlukları ve oynanış soket noktaları her zaman atlas ile senkronize kalır.

## Bir Bakışta Temel Özellikler

- **Klasik, Dikkat Dağıtmayan Arayüz**: Alışıldık çalışma alanı düzeni (solda simge öncelikli 18 araç, ortada tuval, sağda canlı önizleme ve palet, altta çok kanallı zaman çizelgesi), <kbd>Tab</kbd> Odak Modu, aranabilir **Komut Paleti** ve çakışma algılamalı tam kısayol yeniden atama.
- **Hızlı, Hafif ve Her Yerde**: Anında yerel Rust başlatma, artımlı Piksel Kusursuz çizim, **Windows / Linux (`.tar.gz` ve `.deb`) / macOS Universal / Tarayıcı (WASM)** desteği, **37 yerel dil** ve **35 WCAG AA uyumlu tema**.
- **Soğan Zarı (Onion Skin) ve Ara Kare Oluşturma**: Çok kareli hayalet görünümü (önceki/sonraki renklendirme, opaklık düşüşü, döngü sarması) ile birlikte **4 kare enterpolasyon modu** (*Piksel Akışı*, *Uyumlu Hareket*, *Dither Morph*, *Çapraz Çözünme*).
- **Eskiz Referansı ve Esnek Eskiz Dönüştürücü**: PNG/JPEG/WebP referanslarının üzerinden çizin (`1:1 Pikseller`, ölçek, döndürme, opaklık) veya **7 örnekleme modu**, **10 noktalama (dithering) algoritması** ve Kroma Anahtarı (Chroma Key) arka plan kaldırma ile konsept/yapay zeka görsellerini doğrudan keskin piksel sprite'lara dönüştürün.
- **Prosedürel VFX, 2.5D Aydınlatma ve Fizik Üreteçleri**: Kusursuz döngülü **Ateş / VFX Oluşturucu** (Eylem Noktası takibi ile), **Kumaş Fiziği FX**, **2.5D Işık ve Doku Motoru** (boyanabilir derinlik/parlama/eğim haritaları ve palete tutturulan 4 adede kadar renkli ışık), **Sprite ile Çarpışan Fizik Parçacıkları**, **Stilli Piksel Metin**, **Darbe Yayı (Slash Arc)**, *Vuruş Parlaması (Hit Flash)*, *Ardıl Görüntü (Afterimage)*, *Otomatik Boşta Kalma (Auto-Idle)*, *Renk Döngüsü*, *Zemin Gölgesi* ve canlı önizlemeli **Sarma ile Kaydır (Offset Canvas with Wrap)**.
- **Karo Haritası ve Karo Seti Stüdyosu**: Piksel katmanlarını karo haritasına ve geri dönüştürün, `Karolar` / `Pikseller` modları arasında geçiş yapın (karo piksellerini düzenlemek tüm örnekleri anında günceller), karo fırçalarını çevirin/döndürün (`Y`/`D`/`90°`), karoları tekilleştirin (simetri eşleştirmeli `Yinelemeleri Birleştir`, `Kullanılmayanları Kaldır`) ve karo seti sayfalarını veya JSON'u dışa aktarın.
- **Profesyonel Katman Yığını, `.aseprite` Dönüşümü ve WebM Dışa Aktarımı**: İç içe **katman grupları**, **16 karıştırma modu**, **kırpma maskeleri**, kare başına **hücre opaklığı**, ikili `.aseprite` / `.ase` **içe ve dışa aktarımı**, saf Rust **WebM video dışa aktarımı**, akıllı atlas tekilleştirme, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` ve Toplu `.zip` dışa aktarımı.
- **Yerleşik Masaüstü MCP Sunucusu (40 Yapay Zeka Aracı)**: **40 araç**, **PNG görüşü**, arka plan köprüsü, isteğe bağlı Bearer belirteci kimlik doğrulaması ve tam Undo/Redo desteği sunan yerel `127.0.0.1:7842/mcp` Model Context Protocol sunucusu sayesinde yapay zeka ajanları (Claude, Cursor, Antigravity) sprite'ları güvenle inceleyebilir, çizebilir, canlandırabilir ve dışa aktarabilir.
- **Yerleşik Güvenlik**: Çökme kurtarmalı kesintisiz **45 saniyelik arka plan otomatik kaydetme**, atomik `.png` + `.onianvil.json` kayıtları, çok sekmeli belgeler ve **Görsel Geçmiş** Geri Al/Yinele.

---

## Ekran Görüntüleri ve Görsel Tur

> 🎬 **Video Demoları Çevrimiçi İzleyin:** 8 iş akışı, araç ve üreteç demosunun etkileşimli HTML5 oynatıcıları **[rbm13s.github.io/OniAnvil/tr.html#videos](https://rbm13s.github.io/OniAnvil/tr.html#videos)** adresinde (veya doğrudan [`video/`](video) klasöründe) mevcuttur:
> [İş Akışı ve Soğan Zarı](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Eskizi Piksellere Dönüştür](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Ara Kare Oluşturma](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Ateş VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Darbe Yayı](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Prosedürel Animasyonlar](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [3×3 Döşeli Boyama ve Simetri](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Bézier Eğrisi](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Ana Tuval ve Stüdyo Çalışma Alanı
*Donanım hızlandırmalı görünüm penceresi, çok kanallı zaman çizelgesi, gerçek zamanlı canlı önizleme, palet örnekleri ve hassas araç çubukları içeren yüksek performanslı piksel çalışma alanı.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil Ana Çalışma Alanı Koyu" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil Ana Çalışma Alanı Açık" width="950" />
</p>

<br/><br/>

### 2. Çok Kanallı Animasyon Zaman Çizelgesi
*Yığılmış katman izleri (`V1, V2...`), bağlantılı kare hücre örnekleri (`🔗`), bekleme çarpanları ve adlandırılmış renk kodlu animasyon etiketleri içeren doğrusal olmayan çok kanallı zaman çizelgesi.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil Çok Kanallı Zaman Çizelgesi" width="950" />
</p>

<br/><br/>

### 3. Hassas Araçlar ve Eylem Araç Çubuğu
*Simge öncelikli 1 sütunlu ve 2 sütunlu yerleştirme modlarına (`34×28` simge düğmeleri ve ipuçları) sahip tam 18 araçlık çizim paketi; fırça boyutu, piksel kusursuz, alfayı kilitle, simetri (Yatay, Dikey, Dörtlü, Çapraz, 8×) ve görünüm geçişleri için sade bağlamsal araç çubuğu ile birlikte.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil Eylem Araç Çubuğu" width="750" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil Araçlar 2 Sütunlu" />
</p>

<br/><br/>

### 4. Gerçek Zamanlı Canlı Animasyon ve Tam Ekran Önizleme
*Etiket filtreleme, Geri/Pinpon modları, değişken FPS, yakınlaştırma/kaydırma kontrolleri ve kırpılmış Tam Ekran Sprite Önizleme penceresi (`Sığdır` / yakınlaştırma) içeren özel canlı oynatma paneli.*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil Canlı Önizleme" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil Canlı Önizleme Yakınlaştırma" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Tam Ekran Sprite Önizleme" />
</p>

<br/><br/>

### 5. Palet Yönetimi, Değiştirme ve Renk Geçişleri
*Ön Plan/Arka Plan renk kutuları, otomatik iki noktalı renk geçişi (ramp) oluşturma ve adlandırılmış palet görünümü değişimleri içeren kapsamlı renk motoru.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil Palet ve Görünümler" />
</p>

<br/><br/>

### 6. Referans Eskiz Takibi ve Gelişmiş "Eskizi Piksellere Dönüştür"
*Dönüştürme kontrolleri, palete tutturmalı akıllı renk örnekleme ve çok kareli soğan zarı hayalet görünümü ile konsept eskizleri veya fotoğrafları alt/üst katman olarak yükleyin.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil Eskiz ve Soğan Zarı" />
</p>

<br/>

#### Eskizi Piksellere Dönüştür (Konsept ve Yapay Zeka Görseli Dönüştürücüsü)
*7 hassas örnekleme algoritması (Baskın, Medyan, Kontrast Önceliği, Maksimum Kroma, Gauss, Alan Ortalaması, Merkez Nokta), dış çizgi kenar korumalı 10 noktalama modu (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Mavi Gürültü, Tarama Çizgileri) ve Kroma Anahtarı arka plan kaldırma (hem pikselleştirilmiş sprite hem de orijinal eskiz örneklemeyi destekler) ile referans eskizleri doğrudan keskin piksel sprite'lara dönüştürün.*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Eskizi Piksellere Dönüştür Penceresi" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Eskizi Dönüştür Canlı Önizleme" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Örnekleme Modları" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 Noktalama Modu" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Arka Plan Kaldırma ve Renk Ayarı" />
</p>

<br/><br/>

### 7. Dayanak (Pivot) ve Çarpışma Eylem Noktaları
*Etkileşimli tuval gizmoleri ile sprite başlangıç merkezini ve özel adlandırılmış oynanış noktalarını (silah çapası, mermi çıkışı, baş, ayak izi) tanımlayın.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil Dayanak ve Eylem Noktaları" />
</p>

<br/><br/>

### 8. Sprite Sayfası Dilimleyici, 9-Izgara Ölçekleyici ve Etkileşimli 9-Slice Önizleme
*Otomatik sprite sınırı algılamalı sayfa dilimleme, 9-slice kullanıcı arayüzü kenar boşluğu yapılandırması ve tek tıkla JSON kopyalamalı Etkileşimli 9-Slice boyutlandırma önizlemesi.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil Sayfa Dilimleyici" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil 9-Slice Boyutlandırıcı" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Etkileşimli 9-Slice Önizleme" />
</p>

<br/><br/>

### 9. Gerçek Zamanlı Görüntü Efektleri ve Piksel Filtreleri (Canlı Önizlemeli)
*Tüm efekt pencereleri canlı tuval önizlemesi, etkileşimli damlalıklar, Eğriler/Posterleştir/Doygunluğu Azalt/Leke Temizle piksel filtreleri ve tahribatsız iptal özelliği sunar.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Piksel Filtreleri" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Dış Çizgi Oluşturucu" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Renk Değiştir" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Ton Doygunluk Kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Matris Filtresi" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Palete Yeniden Eşle" />
</p>

<br/><br/>

### 10. Prosedürel VFX ve Animasyon Üreteçleri
*Eylem Noktası takipli kesintisiz döngülü ateş/duman/plazma, Vuruş Parlaması / Ardıl Görüntü / Otomatik Boşta Kalma / Renk Döngüsü / Zemin Gölgesi, Darbe Yayları ve canlı önizlemeli Sarma ile Kaydır.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Ateş / VFX Oluşturucu" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Prosedürel Animasyon Üreteçleri" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Darbe Yayı Üreteci" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Sarma ile Kaydır" />
</p>

<br/><br/>

### 11. Tuval Izgarası ve Arka Plan Modları
*Piksel ızgaraları, döşeme ızgaraları, koyu dama tahtası, açık dama tahtası ve özel düz arka plan renkleri arasında sorunsuz geçiş yapın.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Izgara ve Koyu Dama Tahtası" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Açık Dama Tahtası" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Özel Düz Arka Plan" />
</p>

<br/><br/>

### 12. Yeni Proje Oluşturma Sihirbazı
*Proje başlatılırken tuval boyutlarını, kare sayısını, sütun ızgarası düzenini yapılandırın ve 20'den fazla özgün retro palet arasından seçim yapın.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Yeni Proje Sihirbazı" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Yeni Proje Paletleri" />
</p>

<br/><br/>

### 13. 35 Özgün Retro ve Modern Tema
*DaisyUI tarzı görsel renk noktası örnekleri, kompakt kaydırılabilir açılır menü, Stüdyo Koyu, Stüdyo Açık, CRT Kehribar/Yeşil/Camgöbeği fosforları, retro konsollar (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) ve tasarımcı temaları içerir.*
<p align="center">
  <img src="screenshots/themes.png" alt="Temalar Menüsü" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="CRT Kehribar Teması" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="PSX Teması" />
</p>

<br/><br/>

### 14. Menü Sistemi, Komut Paleti ve Yapılandırılabilir Kısayollar
*Simge hizalı kompakt üst menüler (`Dosya`, `Düzenle`, `Seçim`, `Filtreler`, `Kalem`, `Oluştur`, `Görünüm`, `Dil`, `Yardım`), aranabilir Komut Paleti, çakışma korumalı tam kısayol özelleştirme ve gruplanmış tek ekran Kısayollar başvuru penceresi.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Dosya Menüsü" />
  <img src="screenshots/edit_menu.png" alt="Düzenle Menüsü" />
  <img src="screenshots/select_menu.png" alt="Seçim Menüsü" />
  <img src="screenshots/filters_menu.png" alt="Filtreler Menüsü" />
  <img src="screenshots/pen_menu.png" alt="Kalem Menüsü (Deneysel)" />
  <img src="screenshots/generate_menu.png" alt="Oluştur Menüsü" />
  <img src="screenshots/view_menu.png" alt="Görünüm Menüsü" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Komut Paleti" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Kısayolları Yapılandır" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Klavye Kısayolları Yardım Penceresi" />
</p>

<br/><br/>

### 15. 9 Noktalı Tuval Boyutlandırma (Çapa Sabitleme)
*Piksel içeriğini herhangi bir köşeye veya merkeze sabitleyerek tuval boyutlarını genişletmek veya kırpmak için etkileşimli 9 noktalı yönlü çapa ızgarası (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>).*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="9 Noktalı Tuval Boyutlandırma Penceresi" />
</p>

<br/><br/>

### 16. Animasyon Ara Kare Oluşturma ve Hareket Sentezi
*Canlı oynatma önizlemesi ile 4 özel hareket algoritması (Piksel Akışı vektör yer değiştirmesi, Uyumlu Hareket küme takibi, Dither Morph, Çapraz Çözünme) kullanarak ara kareler sentezleyin.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Ara Kare Oluşturucu Penceresi" />
</p>

</div>

---

## Kapsamlı Araç Referansı (18 Araç)

OniAnvil 18 hassas çizim, fırça, şekil, seçim ve meta veri aracı içerir. Simgeler açık kaynaklı **Font Awesome Free** simge paketi kullanılarak oluşturulur *(Simgeler: CC BY 4.0, Yazı Tipleri: SIL OFL 1.1)*.

| Araç | Simge | Kısayol | Fırça Boyutu | Piksel Kusursuz | Açıklama |
|:---|:---:|:---:|:---:|:---:|:---|
| **Kurşun Kalem** | ✏️ | <kbd>B</kbd> | 1..32 px | Evet | Artımlı **Piksel Kusursuz** köşe temizliği, özel seçim damga fırçaları (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) ve damga döndürme özellikli ana çizim aracı. |
| **Silgi** | 🧹 | <kbd>E</kbd> | 1..32 px | Evet | Pikselleri saydamlığa (`[0, 0, 0, 0]`) siler, 1px'de Piksel Kusursuz ve sağ tık renk değiştirmeyi destekler. |
| **Damlalık** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Hayır | Sol tık Birincil rengi; Sağ tık İkincil rengi tuvalden, katmanlardan veya referans eskizden örnekler. |
| **Boya Kovası** | 🪣 | <kbd>G</kbd> | Yok | Hayır | Yapılandırılabilir Renk Toleransı (`0..=255`) ve seçim sınırları ile kuyruk tabanlı BFS doldurma. |
| **Gradyan** | 🌈 | <kbd>G</kbd> *(geçiş)* | Yok | Hayır | Hazır ayarlar ve Bayer/noktalama seçenekleriyle Birincil ve İkincil renkler arasında Doğrusal, Dairesel ve Açısal gradyanlar. |
| **Çizgi** | 📏 | <kbd>L</kbd> | 1..16 px | Hayır | Canlı sürükleme önizlemeli ve <kbd>Shift</kbd> 45°/90° eksen kilitli Bresenham çizgi aracı. |
| **Eğri** | 〰️ | <kbd>C</kbd> | 1..16 px | Evet | 3 tıklamalı ikinci dereceden Bézier eğrisi (1px'de Piksel Kusursuz desteklenir). |
| **Dikdörtgen** | ⬜ | <kbd>U</kbd> | 1..16 px | Hayır | Dış çizgili veya Dolu dikdörtgenler. 1:1 kare için <kbd>Shift</kbd> tuşunu basılı tutun. |
| **Elips** | ⭕ | <kbd>O</kbd> | 1..16 px | Hayır | Orta nokta elips ve çemberleri. Tam çember için <kbd>Shift</kbd> tuşunu basılı tutun. |
| **Haleleme Fırçası** | 🏁 | <kbd>D</kbd> | 1..32 px | Hayır | Ön Plan ve Arka Plan renkleri arasında değişen dama tahtası noktalama desenleri boyar. |
| **Gölgelendirme** | 🌓 | <kbd>S</kbd> | 1..32 px | Hayır | Etkin palet renk geçişleri boyunca artımlı Aydınlatma (Dodge) ve Koyulaştırma (Burn) gölgelendirmesi. |
| **Sprey** | 💨 | <kbd>Y</kbd> | 1..32 px | Hayır | Ayarlanabilir yoğunluk/yarıçap ve döşeli sarma destekli rastgele piksel spreyi. |
| **Dağıtma (Smudge)** | 👆 | <kbd>K</kbd> | 1..32 px | Hayır | Koyu kenar haleleri olmadan ön çarpımlı alfa güvenli piksel karıştırma ve yayma. |
| **Saçma (Scatter)** | ✨ | <kbd>J</kbd> | 1..32 px | Hayır | Fırça darbelerini veya yakalanmış özel damgaları titreşim ve döndürme ile dağıtır. |
| **Dikdörtgen Seçim** | ⬚ | <kbd>M</kbd> | Yok | Hayır | Hareketli karınca çizgili dikdörtgen seçim alanı, Ekle/Çıkar/Kesiştir değiştiricileri ve sürükleyerek taşıma. |
| **Kement Seçimi** | ➰ | <kbd>Q</kbd> | Yok | Hayır | Kendi kendini kesen döngülerde kareye kırpılmış tarama çizgili sıfır olmayan sarım dolgulu serbest çokgen kement. |
| **Sihirli Değnek** | 🪄 | <kbd>W</kbd> | Yok | Hayır | Ayarlanabilir RGB toleransı ile bitişik veya genel eşleşen renk seçimi. |
| **Dayanak ve Eylem** | 🎯 | <kbd>P</kbd> | Yok | Hayır | Sprite Başlangıç Noktasının (`0..=fw`, `0..=fh`) ve adlandırılmış oynanış Eylem Noktalarının (`silah`, `baş`, `yayıcı` vb.) etkileşimli yerleşimi. |

---

## İşlevsel Dokümantasyon

### 1. Atlas Odaklı Mimari ve Kilitsiz Depolama

OniAnvil'de ana doku atlası (`atlas_rgba`), oyun motorunuz tarafından yüklenen gerçek sprite sayfası dokusunu temsil eder:
- **Kare Modu (`1`)**: Atlastaki hücresini anında güncellerken tek bir etkin animasyon karesine odaklanır.
- **Atlas Modu (`2`)**: Makro hizalama kontrolleri ve toplu düzenlemeler için tüm sprite sayfası ızgarasını görüntüler.
- **Çift Yardımcı Depolama**: Projeler standart kayıpsız bir `.png` sprite sayfası artı katman gruplarını, karıştırma modlarını, etiketleri, bekleme çarpanlarını, dayanak noktalarını, 9-slice kenar boşluklarını ve palet görünümlerini saklayan hafif bir `.onianvil.json` yan dosyası olarak kaydedilir.
- **9 Noktalı Tuval Boyutlandırma, Yeniden Izgaralama ve Otomatik Kırpma**: 9 kadrandan herhangi birine sabitlenmiş tuval boyutlarını genişletin veya kırpın (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), ızgara boyutlarını yeniden dilimleyin veya `Düzenle` menüsünden boş kenarları otomatik kırpın.

### 2. Katman Grupları, 16 Karıştırma Modu, Kırpma Maskeleri ve Zaman Çizelgesi

Alt zaman çizelgesi, NLE tarzı kare izlerini profesyonel birleştirme kontrolleriyle birleştirir:
- **Katman Grupları ve Hiyerarşi**: Katmanları girinti/çıkıntı kontrolleriyle daraltılabilir klasörler halinde düzenleyin.
- **16 Karıştırma Modu, Kırpma Maskeleri ve Hücre Opaklığı**: Normal, Çarpma, Ekran, Kaplama, Koyulaştır, Açıklaştır, Renk Soldurma, Renk Yakma, Sert Işık, Yumuşak Işık, Fark, Dışlama, Ton, Doygunluk, Renk ve Parlaklık ile birleştirin; katmanları alttaki katmana kırpın; ve izleri çoğaltmadan kare başına Hücre Opaklığını ayarlayın.
- **İz ve Kare Kontrolleri**: Görünürlük, düzenleme kilidi, aşağı birleştirme, bekleme çarpanları (`2×`, `3×`), bağlantılı kare hücreleri (`🔗`), renk kodlu animasyon etiketleri (`idle`, `walk`, `attack`) ve İleri / Geri / Pinpon oynatma (`1..=120` FPS).

### 3. Gerçek Zamanlı Canlı Animasyon ve Tam Ekran Önizleme

- **Canlı Önizleme Paneli**: Tuval yakınlaştırma/kaydırmasından bağımsız olarak etiket filtreleme, değişken hızlar, Yakınlaştırma/Kaydırma kontrolleri ve senkronize görünüm penceresi arka planlarıyla (Koyu/Açık Dama Tahtası, Özel Düz Renk veya Macenta `#FF00FF`) animasyonları oynatır.
- **Tam Ekran Sprite Önizleme**: Silueti ve animasyon zamanlamasını tam ekranda `Sığdır` / yakınlaştırma ölçeklendirmesiyle incelemek için dikkat dağıtmayan özel pencere.

### 4. Soğan Zarı (Onion Skin) ve Ara Kare Oluşturma

- **Gelişmiş Soğan Zarı**: Bağımsız önceki/sonraki kare renklendirmesi, yapılandırılabilir opaklık düşüş eğrileri, 1. kare ve son kare arasında döngü sarması ve <kbd>Space</kbd> hızlı bakış.
- **Ara Kare Oluşturma (Deneysel)**: İki ana poz arasında **4 hareket algoritması** kullanarak ara kareler sentezleyin:
  - **Piksel Akışı** (vektör yer değiştirme yörüngeleri),
  - **Uyumlu Hareket** (katı siluetleri koruyan rijit küme takibi),
  - **Dither Morph** (sıralı Bayer geçişi),
  - **Çapraz Çözünme** (pürüzsüz alfa karışımı),
  Çift Yönlü / İleri / Geri akış yönü modları, etkin katman veya tüm katmanlar kapsamı ve etkileşimli oynatma önizlemesi ile.

### 5. Eskiz Referansı ve Eskizi Piksellere Dönüştür

- **Referans Katmanı**: PNG, JPEG veya WebP referanslarını yakınlaştırma, kaydırma, döndürme, opaklık, `1:1 Pikseller` geçişi ve palete tutturmalı damlalık örneklemesiyle Alt Katman veya Üst Katman olarak yükleyin.
- **Eskizi Piksellere Dönüştür**: **7 örnekleme modu** (*Baskın*, *Medyan*, *Kontrast Önceliği*, *Maksimum Kroma*, *Gauss*, *Alan Ortalaması*, *Merkez Nokta*), dış çizgi kenar korumalı **10 noktalama algoritması** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Mavi Gürültü*, *Tarama Çizgileri*), Kroma Anahtarı arka plan kaldırma (orijinal veya pikselleştirilmiş kaynak üzerinde taşma doldurma veya genel) ve Kontrast/Doygunluk ayarı ile konsept sanatı veya yapay zeka görsellerini keskin piksel sprite'lara dönüştürün.

### 6. Prosedürel VFX ve Animasyon Üreteçleri

- **Ateş / VFX Oluşturucu**: Hazır ayarlar, noktalama, rüzgar/türbülans kaydırıcıları, `Eylem Noktası` yayıcı takibi ve yeni bir katmana tek tıkla işleme ile kesintisiz döngülü ateş, duman ve plazma.
- **Kumaş Fiziği FX**: 5 hazır ayar, doğrudan önizleme üzerinde etkileşimli iğne yerleştirme, rüzgar/dalga/esinti fiziği, dinamik kıvrım gölgelendirmesi, palete tutturma ve kesintisiz `4/6/8/12/16` karelik döngü işleme ile pelerin, bayrak, flama, saç ve etekleri canlandırın.
- **2.5D Işık ve Doku Motoru**: Otomatik eğimli ve boyanabilir derinlik/kabartma/eğim haritaları (`Yükseltilmiş`, `Düz`, `Derin`, `Parlama`, `Eğim`), etkin palete kesin olarak nicelenmiş **4 adede kadar sürüklenebilir renkli ışık**, 5 prosedürel mikro kabartma dokusu (`Taş`, `Metal`, `Ahşap`, `Tuğla`, `Pullar`) ve kesintisiz `Sabit / Yörünge / Tarama / Nabız` animasyonlu ışık döngüsü işleme.
- **Sprite ile Çarpışan Fizik Parçacıkları Üreteci**: 6 hazır ayar (`Kıvılcımlar`, `Yağmur`, `Kar`, `Toz`, `Balçık`, `Korlar`), 4 yayıcı (`Nokta`, `Çizgi`, `Daire`, `Sprite Kenarı`), opak sprite siluetlerine ve zemine karşı alt adımlı piksel çarpışması ve yüzey normali sekmesi, 3 renkli yaşam gradyanları, palete tutturma ve kesintisiz döngü işleme.
- **Stilli Piksel Metin**: 3 yerleşik saf Rust piksel kusursuz bit eşlem yazı tipi (tam Latin ve Kiril destekli `Classic 5×7`, `Compact 3×5`, `Bold 7×7`), 5 stil ön ayarı (`Arcade Gold`, `RPG Dialog`, `Cyber Neon`, `Damage Pop`, `Stone Carved`), Bayer 2×2 noktalamalı gradyanlar, dış çizgiler, alt gölgeler ve isteğe bağlı dalga animasyonu.
- **Prosedürel Animasyon Üreteçleri**: Doğrudan atlas içine *Vuruş Parlaması (Hit Flash)*, *Ardıl Görüntü (Afterimage)*, *Otomatik Boşta Kalma (Auto-Idle)*, *Renk Döngüsü* ve *Zemin Gölgesi* animasyonları oluşturun.
- **Darbe Yayı Üreteci**: Özelleştirilebilir tarama, kalınlık ve solma ile yakın dövüş silahı savurma yayları sentezleyin.
- **Sarma ile Kaydır**: Kesintisiz döşemeler oluşturmak için canlı önizleme ile tuval piksellerini yatay/dikey olarak sararak kaydırın.

### 7. Hassas Seçim, RotSprite ve Scale2x

- **Seçim Paketi**: Dikdörtgen seçim, tarama çizgili sıfır olmayan sarımlı Çokgen Kement, Sihirli Değnek, Genişlet / Daralt / Kenarlık (Daire, Kare, Elmas), Tersine Çevir, Sil ve kareler arası Pano Kopyala/Kes/Yapıştır.
- **Piksel Güvenli Dönüşümler**: **RotSprite** veya En Yakın Komşu (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) ile serbest açılı döndürme ve bulanıklaştırma olmadan **Scale2x** büyütme.
- **Tuval Ergonomisi**: Alfayı Kilitle, geçici yatay görünüm çevirme (<kbd>Alt</kbd>+<kbd>F</kbd>), cetveller ve kılavuzlar (<kbd>Ctrl</kbd>+<kbd>R</kbd>), ve `3×3`, Yatay ve Dikey döşeli sarma boyama ile birlikte **8 yönlü / çapraz simetri**.

### 8. Piksel Filtreleri, Canlı Efektler ve Deneysel Kalem Menüsü

- **Piksel Filtreleri**: Gerçek zamanlı tuval önizlemeli Eğriler (RGB + R/G/B kanalları), Posterleştir, Doygunluğu Azalt (Parlaklık Rec.709) ve Leke Temizle.
- **Canlı Efektler**: Tuval/palet damlalıklı Renk Değiştir (<kbd>Shift</kbd>+<kbd>R</kbd>), HSV Renk Ayarla (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Otomatik Dış Çizgi Oluşturucu (Dış/İç, Daire/Kare/Elmas birleşimler), 3×3 Evrişim Çekirdekleri (Bulanıklaştır, Keskinleştir, Kenar Algıla, Kabartma) ve tek tıkla Tekil Piksel Temizliği.
- **Kalem Menüsü (Deneysel)**: Tablet basınç dinamikleri (Boyut / Opaklık), fırça sabitleyici kaydırıcısı + sayısal giriş ve fırça ön ayarları için temiz şekilde ayrılmış üst menü.

### 9. Palet Yönetimi, Karakter Görünümleri ve Renk Geçişleri

- **25+ Yerleşik Palet**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 ve daha fazlası.
- **İçe ve Dışa Aktarma**: `.gpl`, `.pal`, `.hex`, Adobe Renk Tablosu (`.act`) ve `.png` renk örnekleri.
- **Karakter Görünümleri (Palet Değişimi) ve Renk Geçişleri**: Anında atlas çapında yeniden eşleme ile adlandırılmış görünümler (Varsayılan, Altın, Gölge vb.) tanımlayın, noktalama ile Palete Yeniden Eşle ve otomatik 2 noktalı Renk Geçişi (Ramp) oluşturma kullanın.

### 10. Akıllı Atlas Paketleme, .aseprite Dönüşümü ve Oyun Motoru Dışa Aktarımı

- **Akıllı Atlas Paketleyici**: Boş kenar boşluklarını kırpın, İkinin Kuvveti (POT) boyutlandırma, kenarlık uzatma (doku taşmasını önler), **boş kareleri atlama** ve etiketler ile dilimleri doğru şekilde yeniden eşlerken **özdeş kareleri bir kez saklama**.
- **İkili `.aseprite` / `.ase` İçe ve Dışa Aktarımı**: Katmanlar, gruplar, bağlantılı hücreler, karıştırma modları, kare süreleri, etiketler ve dilimlerle (8-bit dizinli ve RGBA) tam gidiş-dönüş uyumluluğu.
- **Motor ve Varlık Dışa Aktarımları**: Saf Rust **WebM Video Dışa Aktarımı** (kalite/ölçek/FPS ön ayarlı `.webm` VP8 kodlayıcı), Godot 4 `SpriteFrames` (`.tres`), standart Sprite Sayfası JSON, animasyonlu `GIF` (arka plan temizlemeli), animasyonlu `APNG`, Windows `.ico` / `.cur` (Dayanak noktası sıcak noktaları ile), PNG dizisi `.zip` ve animasyon etiketi, katman veya 9-slice parçalarına göre **Toplu Dışa Aktarım (.zip)**.
- **Sayfa Dilimleyici ve Etkileşimli 9-Slice**: Ham sayfalardan kare sınırlarını otomatik algılayın ve tek tıkla JSON dışa aktarımıyla ölçeklenebilir 9-slice UI kutularını test edin.

### 11. Klasik Ergonomi, 35 Tema, 37 Dil ve Çökme Kurtarma

- **Komut Paleti ve Özel Kısayollar**: Komut Paleti ile herhangi bir eylemi arayın, çakışma korumasıyla kısayolları yeniden atayın ve gruplanmış tek ekran Kısayollar penceresinde (<kbd>F1</kbd>) tüm tuş atamalarını görüntüleyin.
- **Odak Modu ve Çoklu Sekme**: <kbd>Tab</kbd> ile tüm panelleri gizleyin, sekmelerde birden fazla açık proje üzerinde çalışın ve Başlangıç Ekranından veya `Dosya → Son Kullanılanları Aç` menüsünden son dosyalara erişin.
- **35 Tema ve 37 Dil**: Stüdyo Koyu/Açık, Sistem (Açık zaman çizelgesini otomatik senkronize eder), CRT terminalleri ve retro konsol/PC temaları — tümü WCAG AA kontrast kontrollü — artı **37 dilde** tam yerel arayüz çevirileri.
- **Otomatik Kaydetme ve Görsel Geçmiş**: Çökme kurtarmalı 45 saniyelik kesintisiz arka plan otomatik kaydetme, atomik yardımcı yazımlar ve Görsel Geçmiş Geri Al/Yinele.

### 12. Karo Haritası ve Karo Seti Stüdyosu

- **Çift Yönlü Katman Dönüştürme**: Herhangi bir piksel katmanını `8×8`, `16×16`, `24×24` veya `32×32` karo haritasına dönüştürün ve tam Undo desteğiyle piksellere geri işleyin (etkin veya yeni katmana).
- **Canlı Senkronize `Karolar` ve `Pikseller` Modları**: `Karolar Modu`'nda `Yatay Çevir`, `Dikey Çevir` ve `90° Döndür` dönüşümleriyle karoları yerleştirin, silin ve seçin ya da `Pikseller Modu`'nda tekil karo piksellerini boyayarak tüm haritadaki her örneği anında güncelleyin.
- **Karo Seti Optimizasyonu ve Dışa Aktarım**: **Yinelemeleri Birleştir** ile karoları tekilleştirin (isteğe bağlı olarak çevrilmiş/döndürülmüş simetrileri eşleştirerek), **Kullanılmayanları Kaldır** ile kullanılmayan karoları temizleyin, kompakt **Karo Haritası JSON** kopyalayın veya optimize edilmiş **Karo Seti Sayfasını** yeni bir katmana işleyin.

### 13. Yerleşik Masaüstü MCP Sunucusu (40 Yapay Zeka Aracı ve PNG Görüşü)

OniAnvil, masaüstü sürümlerinde gömülü bir yerel **Model Context Protocol (MCP)** sunucusu (`Yardım → MCP Sunucusu (Yapay Zeka Ajanları)...`) ile birlikte gelir; böylece yapay zeka kodlama ve sanat ajanları (Claude, Cursor, Antigravity ve herhangi bir MCP istemcisi) açık sprite projelerini güvenle inceleyebilir, çizebilir, canlandırabilir, filtreleyebilir ve dışa aktarabilir.

- **Önce Yerel ve Güvenli**: Yalnızca `127.0.0.1:7842/mcp` adresine bağlanır (Streamable HTTP + JSON-RPC 2.0, `GET /health`), varsayılan olarak kapalıdır, isteğe bağlı **Bearer belirteci** kimlik doğrulamasını destekler, canlı **Son Ajan Etkinliği** denetim günlüğü gösterir, tek tıkla **MCP Yapılandırma JSON Kopyala** düğmesi içerir, pencere odakta olmasa bile ajanların çalışması için arka plan köprüsü çalıştırır ve her değiştirici aracı tam **Undo/Redo** ile sarmalar.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategori | Sayı | Uygulanan MCP Araçları |
|:---|:---:|:---|
| **Proje, Gezinme ve Geçmiş** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Görüş ve Piksel İnceleme** | 3 | `render_frame_png` *(base64 PNG görsel içeriği)*, `render_spritesheet_png` *(base64 PNG atlas)*, `get_frame_pixels` |
| **Çizim Temelleri ve Piksel Izgarası** | 6 | `set_pixels`, `draw_pixel_grid` *(ASCII palet sanatı)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Kare İşlemleri ve Dönüşümler** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Katmanlar ve Karıştırma** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(görünürlük, opaklık, karıştırma modu, kilit)*, `move_layer`, `merge_layer_down` |
| **Paletler** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtreler, Prosedürel FX ve Ara Kare** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Dayanak, Soketler ve Dışa Aktarım** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Kontroller ve Klavye Kısayolları

> [!NOTE]
> macOS'ta aşağıda **<kbd>Ctrl</kbd>** belirtilen her yerde **<kbd>Command (⌘)</kbd>** kullanın.

| Kısayol | Araç / Eylem | Açıklama |
|:---|:---|:---|
| <kbd>B</kbd> | **Kurşun Kalem** | İsteğe bağlı Piksel Kusursuz modu ile 1px hassas çizim |
| <kbd>E</kbd> | **Silgi** | Pikselleri saydamlığa siler |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Damlalık** | Tuval piksellerinden veya referans eskizden renk örnekler |
| <kbd>G</kbd> | **Boya Kovası / Gradyan** | Boya Kovası ve Noktalama Gradyan arasında geçiş yapar |
| <kbd>L</kbd> | **Çizgi** | Canlı önizleme ve Shift kilidi ile düz çizgiler çizer |
| <kbd>C</kbd> | **Eğri** | 3 tıklamalı ikinci dereceden Bézier eğrisi aracı |
| <kbd>U</kbd> | **Dikdörtgen** | Geometrik dikdörtgen ve kare dış çizgi/dolgu |
| <kbd>O</kbd> | **Elips** | Geometrik elips ve çember dış çizgi/dolgu |
| <kbd>D</kbd> | **Haleleme Fırçası** | Dama tahtası noktalama matrisi desenleri boyar |
| <kbd>S</kbd> | **Gölgelendirme** | Palet geçişi boyunca artımlı Aydınlatma / Koyulaştırma |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Sprey / Dağıtma / Saçma** | Doku spreyi, ön çarpımlı dağıtma ve özel damga saçma |
| <kbd>M</kbd> | **Dikdörtgen Seçim** | Hareketli karınca çizgili dikdörtgen alan seçimi |
| <kbd>Q</kbd> | **Kement Seçimi** | Serbest dolu çokgen seçimi |
| <kbd>W</kbd> | **Sihirli Değnek** | Bitişik renk bölgelerini seçer |
| <kbd>P</kbd> | **Dayanak Noktaları** | Sprite başlangıç ve eylem noktalarını konumlandırır |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Odak Modu / Görünümü Çevir** | Yan panelleri gizle (<kbd>Tab</kbd>) veya tuval görünümünü yansıt (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Renkleri Değiştir** | Birincil ve İkincil renkleri değiştirir |
| <kbd>[</kbd> / <kbd>]</kbd> | **Fırça Boyutu** | Fırça boyutunu küçült / büyüt (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopyala** | Seçili pikselleri sistem panosuna kopyalar |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Kes** | Seçili pikselleri sistem panosuna keser |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Yapıştır** | Pano piksellerini etkin kareye yapıştırır |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Sil** | Etkin seçim içindeki pikselleri temizler |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Tümünü Seç** | Etkin karedeki tüm pikselleri seçer |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Seçimi Kaldır** | Etkin seçim maskesini temizler |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Seçimi Tersine Çevir** | Etkin seçim maskesini tersine çevirir |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Kareyi Çoğalt** | Zaman çizelgesinde etkin kareyi çoğaltır |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Tuval Boyutu** | 9 Noktalı tuval boyutlandırma ve çapa sabitleme penceresini açar |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Space</kbd> | **Oynat / Duraklat** | Zaman çizelgesinde animasyon oynatmayı açar/kapatır |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Renk Değiştir** | Canlı önizlemeli Renk Değiştir penceresini açar |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Renk Ayarla** | HSV Ton / Doygunluk / Kontrast penceresini açar |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Serbest Döndür** | Serbest açılı döndürme penceresini açar (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Geri Al** | Son tuval fırça darbesini veya araç eylemini geri alır |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Yinele** | Daha önce geri alınan eylemi yineler |
| <kbd>Space</kbd> + Sürükle / Orta Tuş | **Tuvali Kaydır** | Tuval koordinatlarında akıcı sonsuz kaydırma |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Tekerlek / <kbd>+</kbd> / <kbd>-</kbd> | **Yakınlaştır** | Fare imleci merkezli piksel keskinliğinde yakınlaştırma |
| <kbd>1</kbd> / <kbd>2</kbd> | **Görünüm Modu** | Kare Görünümü (<kbd>1</kbd>) ve Atlas Görünümü (<kbd>2</kbd>) arasında geçiş yap |
| <kbd>F</kbd> | **Tuvale Sığdır** | Etkin kareyi çalışma alanı merkezine otomatik sığdırır |
| <kbd>F1</kbd> | **Yardım** | Klavye Kısayolları penceresini açar |

---

## Başlarken

### Hazır İkili Dosyalar

Önceden derlenmiş, bağımsız ikili dosyaları **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** üzerinden indirin veya **[itch.io](https://rbm13s.itch.io/onianvil)** aracılığıyla kurun:

- **Windows**: `OniAnvil-1.5.0-windows-x86_64.zip` dosyasını indirin, çıkartın ve `OniAnvil.exe` dosyasına çift tıklayın.
- **Linux**: `OniAnvil-1.5.0-linux-x86_64.tar.gz` (taşınabilir) dosyasını indirin veya `onianvil_1.5.0_amd64.deb` Debian/Ubuntu paketini kurun:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: `OniAnvil-1.5.0-macos-universal.zip` dosyasını indirin, çıkartın ve `OniAnvil.app` uygulamasını Uygulamalar klasörüne sürükleyin. Evrensel ikili dosya hem Apple Silicon (M1/M2/M3/M4) hem de Intel Mac'lerde yerel olarak çalışır.
- **Web**: Hiçbir şey kurmadan doğrudan tarayıcınızda çalıştırın: **[WebAssembly Uygulamasını Başlat](https://rbm13s.github.io/OniAnvil/app/?lang=tr)**.
  > [!WARNING]
  > WebAssembly (tarayıcı) sürümü **Deneysel** durumdadır. Tarayıcı korumalı alan kısıtlamaları, WebGL/WebGPU farklılıkları ve pano sınırlamaları nedeniyle yerel masaüstü sürümüne kıyasla küçük grafik aksaklıkları veya performans darboğazlarıyla karşılaşabilirsiniz. Üretim çalışmaları için yerel masaüstü sürümleri şiddetle önerilir.

---

### Kaynaktan Derleme

#### Ön Koşullar
- **Rust Araç Zinciri**: [rustup.rs](https://rustup.rs/) üzerinden Rust'ı (1.88+ önerilir) kurun:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Linux Derleme Bağımlılıkları** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Yerel Masaüstü Sürümünü Derleyin ve Çalıştırın
```bash
# Depoyu klonlayın
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Test paketini çalıştırın
cargo test

# Optimize edilmiş yayın ikili dosyasını derleyin ve çalıştırın
cargo run --release
```

#### 2. WebAssembly Sürümünü Derleyin (Trunk ile)
```bash
# wasm32 derleme hedefini ve Trunk oluşturucuyu kurun
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Anında yenilemeli yerel geliştirme sunucusunu çalıştırın
trunk serve

# Optimize edilmiş yayın dosyalarını docs/app/ içine derleyin
./build_wasm.sh        # Linux/macOS üzerinde
./build_wasm.ps1       # Windows PowerShell üzerinde
```

---

## Dosya Biçimi ve Yardımcı Mimari

OniAnvil özel ikili biçimlerden kaçınır. Her proje iki temiz, sürüm denetimi yapılabilir dosyadan oluşur:

```
my_character/
├── my_character.png            # Standart PNG sprite sayfası atlası (herhangi bir motorda veya görüntüleyicide açılabilir)
└── my_character.onianvil.json   # Yardımcı meta veri yan dosyası
```

`.onianvil.json` yan dosyası şunları saklar:
- Tuval ızgara yapılandırması: kare boyutları, sütun sayısı, kare sayısı.
- Katman hiyerarşileri: iz adları, opaklık düzeyleri, görünürlük bayrakları, kilitli durumlar.
- Animasyon etiketleri: ad, başlangıç/bitiş kare dizinleri, oynatma yönü (İleri, Geri, Pinpon), kare süreleri.
- Palet tanımları: etkin renk örnekleri, adlandırılmış görünüm varyasyonları, etkin görünüm dizini.
- Referans eskiz durumu: görsel yolu, ölçek, kaydırma konumu, döndürme, opaklık, katman modu.
- Dayanak noktaları: özel eylem noktaları, silah çapaları ve çarpışma merkezleri.

---

## Katkıda Bulunma ve Teşekkürler

Katkılar, hata bildirimleri ve özellik önerileri memnuniyetle karşılanır!
1. GitHub'da depoyu çatallayın (Fork).
2. Bir özellik dalı oluşturun: `git checkout -b feature/my-new-feature`.
3. Değişikliklerinizi işleyin: `git commit -am 'Add new pixel tool'`.
4. Dala gönderin: `git push origin feature/my-new-feature`.
5. Bir Pull Request açın.

### Teşekkürler
- Başlangıç demo sprite'ı **"Cat 2D Pixel Art"** **xzany** tarafından oluşturulmuştur ([itch.io proje sayfası](https://xzany.itch.io/cat-2d-pixel-art)).
- Harika **[egui](https://github.com/emilk/egui)** GUI kütüphanesi ve **[wgpu](https://wgpu.rs/)** grafik ekosistemi ile geliştirilmiştir.
- Kullanıcı arayüzü simgeleri @fontawesome tarafından sağlanan **[Font Awesome Free](https://fontawesome.com)** ile güçlendirilmiştir (Simgeler: CC BY 4.0, Yazı Tipleri: SIL OFL 1.1, Kod: MIT Lisansı).
- Seçkin retro paletler arasında **DawnBringer** (Richard Fhager) tarafından oluşturulan **DB8**, **DB16** ve **DB32** ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)) ve klasik **Windows 95 (256)** paleti yer alır.

---

## Lisans ve Sorumluluk Reddi

Bu proje **[MIT Lisansı](../LICENSE)** altında lisanslanmıştır. OniAnvil'i ticari ve kişisel oyun geliştirme süreçlerinde özgürce kullanabilir, değiştirebilir, dağıtabilir ve entegre edebilirsiniz.

### Garanti Reddi ve Sorumluluk Sınırlandırması
> [!IMPORTANT]
> **OniAnvil**, açık veya zımni hiçbir garanti veya koşul olmaksızın **"OLDUĞU GİBİ"** ve **"MEVCUT OLDUĞU ŞEKİLDE"** **ücretsiz** olarak dağıtılmaktadır.
> 
> Yazar(lar), telif hakkı sahipleri veya katkıda bulunanlar hiçbir koşulda bu yazılımın kullanımından veya kullanılamamasından kaynaklanan doğrudan, dolaylı, arızi, özel, emsal veya netice kabilinden doğan zararlardan (veri kaybı, dosya bozulması, donanım arızası, kâr kaybı veya iş kesintisi dahil ancak bunlarla sınırlı olmamak üzere) sorumlu tutulamaz. Bu programı kullanmanın tüm sorumluluğunu ve riskini siz üstlenirsiniz.
