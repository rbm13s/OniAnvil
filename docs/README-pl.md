<div align="center">

<img src="assets/icon_256x256.jpg" alt="OniAnvil Logo" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Studio pixel artu i animacji onion-skin zbudowane wokół atlasów gotowych do gier**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-klasyczna-ergonomia-35-motywów-37-języków-i-odzyskiwanie-po-awarii)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#pierwsze-kroki)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=pl)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Wypróbuj OniAnvil w przeglądarce (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=pl)** *(⚠️ Wersja eksperymentalna: może zawierać ograniczenia i błędy WebGL/WASM)* • **[🌐 Oficjalna strona dokumentacji](https://rbm13s.github.io/OniAnvil/pl.html)**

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
**Polski** •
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

## Spis treści

- [Wprowadzenie](#wprowadzenie)
- [Główne filary w skrócie](#główne-filary-w-skrócie)
- [Zrzuty ekranu i przegląd wizualny](#zrzuty-ekranu-i-przegląd-wizualny)
- [Pełny opis narzędzi (18 narzędzi)](#pełny-opis-narzędzi-18-narzędzi)
- [Dokumentacja funkcjonalna](#dokumentacja-funkcjonalna)
  - [1. Architektura oparta na atlasie i brak blokady formatu](#1-architektura-oparta-na-atlasie-i-brak-blokady-formatu)
  - [2. Grupy warstw, 16 trybów mieszania, maski przycinające i oś czasu](#2-grupy-warstw-16-trybów-mieszania-maski-przycinające-i-oś-czasu)
  - [3. Podgląd animacji na żywo i tryb pełnoekranowy](#3-podgląd-animacji-na-żywo-i-tryb-pełnoekranowy)
  - [4. Onion Skinning i interpolacja klatek pośrednich](#4-onion-skinning-i-interpolacja-klatek-pośrednich)
  - [5. Warstwa referencyjna i konwersja szkicu na sprite](#5-warstwa-referencyjna-i-konwersja-szkicu-na-sprite)
  - [6. Proceduralne generatory VFX i animacji](#6-proceduralne-generatory-vfx-i-animacji)
  - [7. Precyzyjne zaznaczanie, RotSprite i Scale2x](#7-precyzyjne-zaznaczanie-rotsprite-i-scale2x)
  - [8. Filtry pikseli, efekty na żywo i eksperymentalne menu Pióro](#8-filtry-pikseli-efekty-na-żywo-i-eksperymentalne-menu-pióro)
  - [9. Zarządzanie paletą, warianty postaci i gradienty barwne](#9-zarządzanie-paletą-warianty-postaci-i-gradienty-barwne)
  - [10. Inteligentne pakowanie atlasu, pełna obsługa .aseprite i eksport do silników](#10-inteligentne-pakowanie-atlasu-pełna-obsługa-aseprite-i-eksport-do-silników)
  - [11. Klasyczna ergonomia, 35 motywów, 37 języków i odzyskiwanie po awarii](#11-klasyczna-ergonomia-35-motywów-37-języków-i-odzyskiwanie-po-awarii)
  - [12. Studio Tilemap i Tilesetów](#12-studio-tilemap-i-tilesetów)
  - [13. Wbudowany desktopowy serwer MCP (40 narzędzi dla agentów AI i wizja PNG)](#13-wbudowany-desktopowy-serwer-mcp-40-narzędzi-dla-agentów-ai-i-wizja-png)
- [Sterowanie i skróty klawiszowe](#sterowanie-i-skróty-klawiszowe)
- [Pierwsze kroki](#pierwsze-kroki)
  - [Gotowe pliki binarne](#gotowe-pliki-binarne)
  - [Kompilacja ze źródeł](#kompilacja-ze-źródeł)
- [Format plików i architektura towarzysząca](#format-plików-i-architektura-towarzysząca)
- [Współpraca i podziękowania](#współpraca-i-podziękowania)
- [Licencja i wyłączenie odpowiedzialności](#licencja-i-wyłączenie-odpowiedzialności)

---

## Wprowadzenie

**OniAnvil** (*od **Oni**on-Skinning + **Anvil** Sprite Forge*) to szybkie, otwartoźródłowe studio do pixel artu i animacji sprite'ów napisane w języku Rust. Działa natywnie ze wsparciem akceleracji sprzętowej (`wgpu`) na systemach Windows, Linux i macOS Universal, a także bezpośrednio w nowoczesnych przeglądarkach przez WebAssembly (`glow`).

Większość edytorów sprite'ów traktuje animację jako odizolowane warstwy, które trzeba spłaszczyć, pociąć i ponownie spakować przed użyciem w silniku gry. **OniAnvil działa w modelu atlas-first:** tekstura arkusza sprite'ów (`atlas_rgba`) jest głównym źródłem prawdy. Klatki, grupy warstw, tryby mieszania, tagi animacji, marginesy 9-slice i punkty akcji pozostają stale zsynchronizowane z atlasem.

## Główne filary w skrócie

- **Klasyczny, niezakłócający interfejs**: Znany układ roboczy (18 narzędzi opartych na ikonach po lewej, płótno w centrum, podgląd na żywo i paleta po prawej, wielościeżkowa oś czasu na dole), tryb skupienia <kbd>Tab</kbd>, przeszukiwalna **Paleta poleceń** oraz pełne przemapowanie skrótów z wykrywaniem konfliktów.
- **Szybkość, lekkość i dostępność wszędzie**: Natychmiastowe uruchamianie natywnego kodu Rust, przyrostowe renderowanie Pixel-Perfect, **Windows / Linux (`.tar.gz` i `.deb`) / macOS Universal / Przeglądarka (WASM)**, **37 natywnych języków** oraz **35 motywów zgodnych z WCAG AA**.
- **Onion Skinning i klatki pośrednie**: Podgląd wielu sąsiednich klatek (barwienie poprzedniej/następnej, spadek krycia, zawijanie pętli) połączony z **4 trybami interpolacji klatek** (*Przepływ pikseli*, *Ruch spójny*, *Morfing ditheringu*, *Płynne przenikanie*).
- **Warstwa referencyjna i rasteryzator szkiców**: Odrysowuj referencje PNG/JPEG/WebP (`Piksele 1:1`, skala, obrót, krycie) lub zamieniaj szkice koncepcyjne i grafiki AI bezpośrednio w ostre sprite'y dzięki **7 trybom próbkowania**, **10 algorytmom ditheringu** oraz usuwaniu tła Chroma Key.
- **Proceduralne generatory VFX, oświetlenia 2.5D i fizyki**: Zapętlony **Generator ognia / VFX** (ze śledzeniem punktu akcji), **Fizyka tkanin FX**, **Silnik światła i tekstur 2.5D** (malowalne mapy głębi/blasku/nachylenia i do 4 kolorowych świateł dopasowanych do palety), **Fizyczne cząsteczki z kolizją ze sprite'ami**, **Stylizowany tekst pikselowy**, **Łuk cięcia**, *Błysk trafienia*, *Powidok*, *Auto-bezczynność*, *Cykl kolorów*, *Cień podłoża* oraz **Przesunięcie płótna z zawijaniem** z podglądem na żywo.
- **Studio Tilemap i Tilesetów**: Konwertuj warstwy pikselowe na mapy kafelków i z powrotem, przełączaj tryby `Kafelki` / `Piksele` (edycja pikseli kafelka natychmiast aktualizuje wszystkie jego wystąpienia), odbijaj i obracaj pędzle kafelków (`H`/`V`/`90°`), deduplikuj kafelki (`Scal duplikaty` z wykrywaniem symetrii, `Usuń nieużywane`) oraz eksportuj arkusze tilesetów lub JSON.
- **Zaawansowany stos warstw, wymiana `.aseprite` i eksport WebM**: Zagnieżdżone **grupy warstw**, **16 trybów mieszania**, **maski przycinające**, **krycie klatki (cel opacity)**, binarny **import i eksport** `.aseprite` / `.ase`, **eksport wideo WebM** w czystym Ruście, inteligentna deduplikacja atlasu, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` i eksport wsadowy `.zip`.
- **Wbudowany desktopowy serwer MCP (40 narzędzi AI)**: Lokalny serwer Model Context Protocol pod adresem `127.0.0.1:7842/mcp` z **40 narzędziami**, **wizją PNG**, mostem w tle, opcjonalnym uwierzytelnianiem tokenem Bearer oraz pełnym Cofnij/Ponów, dzięki czemu agenci AI (Claude, Cursor, Antigravity) mogą bezpiecznie podglądać, rysować, animować i eksportować sprite'y.
- **Wbudowane bezpieczeństwo**: Nieblokujący **autozapis w tle co 45 sekund** z odzyskiwaniem po awarii, atomowe zapisy `.png` + `.onianvil.json`, karty wielu dokumentów oraz **Historia wizualna** Cofnij/Ponów.

---

## Zrzuty ekranu i przegląd wizualny

> 🎬 **Obejrzyj demonstracje wideo online:** Interaktywne odtwarzacze HTML5 dla wszystkich 8 prezentacji przepływu pracy, narzędzi i generatorów są dostępne na stronie **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (lub bezpośrednio w [`docs/video/`](video)):
> [Przepływ pracy i Onion Skin](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Konwersja szkicu na sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Klatki pośrednie](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Ogień / VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Łuk cięcia](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Animacje proceduralne](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [Kafelki 3×3 i symetria](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Krzywa Béziera](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Główne płótno i przestrzeń robocza
*Wydajne środowisko pixel art z akcelerowanym sprzętowo widokiem, wielościeżkową osią czasu, podglądem na żywo, próbkami palety i precyzyjnymi paskami narzędzi.*

<p align="center">
  <img src="screenshots/main.png" alt="Główny obszar roboczy OniAnvil Ciemny" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="Główny obszar roboczy OniAnvil Jasny" width="950" />
</p>

<br/><br/>

### 2. Wielościeżkowa oś czasu animacji
*Nieliniowa wielościeżkowa oś czasu z ułożonymi warstwami (`V1, V2...`), połączonymi instancjami klatek (`🔗`), mnożnikami czasu trwania i kolorowymi tagami animacji.*

<p align="center">
  <img src="screenshots/timeline.png" alt="Wielościeżkowa oś czasu OniAnvil" width="950" />
</p>

<br/><br/>

### 3. Precyzyjne narzędzia i pasek akcji
*Pełny zestaw 18 narzędzi rysunkowych z dokiem 1- i 2-kolumnowym opartym na ikonach (`34×28` przyciski z podpowiedziami) oraz czystym paskiem kontekstowym dla rozmiaru pędzla, Pixel-Perfect, blokady alfa, symetrii (Pozioma, Pionowa, Poczwórna, Przekątna, 8×) i trybów widoku.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="Pasek akcji OniAnvil" /><br/><br/>
  <img src="screenshots/tools.png" alt="Narzędzia OniAnvil 2-kolumnowe" />
</p>

<br/><br/>

### 4. Podgląd animacji na żywo i tryb pełnoekranowy
*Dedykowany dok odtwarzania na żywo z filtrowaniem tagów, trybami Wstecz/Ping-Pong, zmiennym FPS, powiększeniem/przewijaniem oraz modalnym oknem Podglądu pełnoekranowego (`Dopasuj` / zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="Podgląd na żywo OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="Zoom w podglądzie na żywo" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Podgląd pełnoekranowy" />
</p>

<br/><br/>

### 5. Zarządzanie paletą, zamiana kolorów i gradienty barwne
*Kompleksowy silnik kolorów z próbkami Pierwszoplanowym/Tła, automatycznym generowaniem przejść między dwoma kolorami i nazwanymi wariantami palety.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="Paleta i zamiana kolorów OniAnvil" />
</p>

<br/><br/>

### 6. Odrysowywanie szkicu referencyjnego i zaawansowana konwersja „Szkic na sprite”
*Wczytuj szkice koncepcyjne lub zdjęcia jako podkład/nakładkę z kontrolą transformacji, inteligentnym próbkowaniem z przyciąganiem do palety i wieloklatkowym Onion Skinningiem.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="Szkic i Onion Skin OniAnvil" />
</p>

<br/>

#### Konwersja szkicu na sprite (Rasteryzator grafiki koncepcyjnej i AI)
*Konwertuj szkice referencyjne i grafiki AI bezpośrednio w ostre sprite'y za pomocą 7 algorytmów próbkowania (Dominujący, Mediana, Priorytet kontrastu, Maks. nasycenie, Gaussowski, Średnia obszaru, Punkt centralny), 10 trybów ditheringu (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Szum niebieski, Linie skanowania) z ochroną krawędzi konturu oraz usuwania tła Chroma Key (na spikselowanym sprite'cie lub oryginalnym szkicu).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Okno konwersji szkicu na sprite" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Podgląd konwersji szkicu na żywo" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Tryby próbkowania" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 trybów ditheringu" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Usuwanie tła i korekcja kolorów" />
</p>

<br/><br/>

### 7. Punkty obrotu i punkty akcji kolizji
*Definiuj środek obrotu sprite'a oraz nazwane punkty rozgrywki (uchwyty broni, emitery pocisków, głowa, kroki) z interaktywnymi uchwytami na płótnie.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="Punkty obrotu i akcji OniAnvil" />
</p>

<br/><br/>

### 8. Krajalnica arkusza, skalowanie 9-Grid i interaktywny podgląd 9-Slice
*Automatyczne cięcie granic sprite'ów przez autokorelację, konfiguracja marginesów 9-slice dla UI oraz interaktywny podgląd skalowania 9-Slice z kopiowaniem JSON jednym kliknięciem.*
<p align="center">
  <img src="screenshots/slicer.png" alt="Krajalnica arkusza OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="Skalowanie 9-Slice OniAnvil" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Interaktywny podgląd 9-Slice" />
</p>

<br/><br/>

### 9. Efekty obrazu w czasie rzeczywistym i filtry pikseli (z podglądem na żywo)
*Wszystkie okna efektów oferują podgląd na żywo na płótnie, interaktywne pipety, filtry pikseli Krzywe/Posteryzacja/Desaturacja/Odszumianie oraz bezpieczne anulowanie.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Filtry pikseli" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Generator obrysu" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Zamiana koloru" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Barwa, nasycenie i kontrast" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Filtr macierzowy" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Przemapuj do palety" />
</p>

<br/><br/>

### 10. Proceduralne generatory VFX i animacji
*Generuj bezszwowo zapętlony ogień/dym/plazmę ze śledzeniem punktu akcji, Błysk trafienia / Powidok / Auto-bezczynność / Cykl kolorów / Cień podłoża, Łuki cięcia oraz Przesunięcie płótna z zawijaniem.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Generator ognia / VFX" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Generatory animacji proceduralnych" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Generator łuku cięcia" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Przesunięcie płótna z zawijaniem" />
</p>

<br/><br/>

### 11. Siatka płótna i tryby tła
*Przełączaj płynnie między siatkami pikseli, siatkami kafelków, ciemną szachownicą, jasną szachownicą i własnymi jednolitymi kolorami tła.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Siatka i ciemna szachownica" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Jasna szachownica" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Własne jednolite tło" />
</p>

<br/><br/>

### 12. Kreator nowego projektu
*Skonfiguruj wymiary płótna, liczbę klatek, układ kolumn siatki i wybierz jedną z ponad 20 autentycznych palet retro przy starcie projektu.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Kreator nowego projektu" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Palety nowego projektu" />
</p>

<br/><br/>

### 13. 35 autentycznych motywów retro i nowoczesnych
*Zawiera podgląd kropek kolorów w stylu DaisyUI, kompaktowe przewijane menu, Studio Dark, Studio Light, terminale CRT Bursztynowy/Zielony/Cyjanowy, konsole retro (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) oraz motywy studyjne.*
<p align="center">
  <img src="screenshots/themes.png" alt="Menu motywów" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="Motyw CRT Bursztynowy" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="Motyw PSX" />
</p>

<br/><br/>

### 14. System menu, Paleta poleceń i konfigurowalne skróty
*Kompaktowe górne menu z wyrównanymi ikonami (`Plik`, `Edycja`, `Zaznaczenie`, `Filtry`, `Pióro`, `Generuj`, `Widok`, `Język`, `Pomoc`), przeszukiwalna Paleta poleceń, pełna konfiguracja skrótów z ochroną przed konfliktami i zgrupowana ściąga skrótów na jednym ekranie.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Menu Plik" />
  <img src="screenshots/edit_menu.png" alt="Menu Edycja" />
  <img src="screenshots/select_menu.png" alt="Menu Zaznaczenie" />
  <img src="screenshots/filters_menu.png" alt="Menu Filtry" />
  <img src="screenshots/pen_menu.png" alt="Menu Pióro (Eksperymentalne)" />
  <img src="screenshots/generate_menu.png" alt="Menu Generuj" />
  <img src="screenshots/view_menu.png" alt="Menu Widok" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Paleta poleceń" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Konfiguruj skróty klawiszowe" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Okno pomocy i skrótów" />
</p>

<br/><br/>

### 15. Zmiana rozmiaru płótna 9-Grid i interpolacja klatek
*Interaktywna 9-punktowa siatka kotwiczenia (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) do rozszerzania lub przycinania płótna z przypięciem zawartości do dowolnego narożnika lub środka oraz synteza klatek pośrednich z 4 algorytmami ruchu.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="Zmiana rozmiaru 9-Grid" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Generator klatek pośrednich" />
</p>

</div>

---

## Pełny opis narzędzi (18 narzędzi)

OniAnvil zawiera 18 precyzyjnych narzędzi do rysowania, malowania, kształtów, zaznaczania i metadanych. Ikony pochodzą z otwartoźródłowego zestawu **Font Awesome Free** *(Ikony: CC BY 4.0, Czcionki: SIL OFL 1.1)*.

| Narzędzie | Ikona | Skrót | Rozmiar pędzla | Pixel Perfect | Opis |
|:---|:---:|:---:|:---:|:---:|:---|
| **Ołówek** | ✏️ | <kbd>B</kbd> | 1..32 px | Tak | Podstawowe narzędzie rysowania z przyrostowym czyszczeniem narożników **Pixel-Perfect**, własnymi pieczątkami z zaznaczenia (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) i obrotem pieczątki. |
| **Gumka** | 🧹 | <kbd>E</kbd> | 1..32 px | Tak | Czyści piksele do pełnej przezroczystości (`[0, 0, 0, 0]`), wspiera Pixel-Perfect przy 1px oraz zamianę koloru prawym przyciskiem myszy. |
| **Pipeta** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | Nie | Lewy przycisk pobiera kolor Pierwszoplanowy; prawy przycisk pobiera kolor Tła z płótna, warstw lub szkicu referencyjnego. |
| **Wypełnienie** | 🪣 | <kbd>G</kbd> | Nd. | Nie | Kolejkowe wypełnianie BFS z konfigurowalną tolerancją koloru (`0..=255`) i poszanowaniem granic zaznaczenia. |
| **Gradient (przejście)** | 🌈 | <kbd>G</kbd> *(przełącz)* | Nd. | Nie | Gradienty Liniowe, Promieniowe i Kątowe między kolorem Pierwszoplanowym a Tła z presetami i opcjami ditheringu Bayera. |
| **Linia** | 📏 | <kbd>L</kbd> | 1..16 px | Nie | Narzędzie linii Bresenhama z podglądem na żywo i przyciąganiem kątów 45°/90° klawiszem <kbd>Shift</kbd>. |
| **Krzywa** | 〰️ | <kbd>C</kbd> | 1..16 px | Tak | 3-klikowa kwadratowa krzywa Béziera (obsługuje Pixel-Perfect przy 1px). |
| **Prostokąt** | ⬜ | <kbd>U</kbd> | 1..16 px | Nie | Prostokąty obrysowane lub wypełnione. Przytrzymaj <kbd>Shift</kbd>, aby uzyskać kwadrat 1:1. |
| **Elipsa** | ⭕ | <kbd>O</kbd> | 1..16 px | Nie | Elipsy i okręgi algorytmem punktu środkowego. Przytrzymaj <kbd>Shift</kbd>, aby uzyskać idealny okrąg. |
| **Pędzel ditheringu** | 🏁 | <kbd>D</kbd> | 1..32 px | Nie | Maluje naprzemienne wzory szachownicy ditheringu między kolorem Pierwszoplanowym a Tła. |
| **Narzędzie cieniowania** | 🌓 | <kbd>S</kbd> | 1..32 px | Nie | Przyrostowe rozjaśnianie (Dodge) i przyciemnianie (Burn) wzdłuż przejść barwnych aktywnej palety. |
| **Aerograf** | 💨 | <kbd>Y</kbd> | 1..32 px | Nie | Losowe rozpylanie pikseli z regulowaną gęstością/promieniem i obsługą zawijania kafelków. |
| **Rozmazywanie** | 👆 | <kbd>K</kbd> | 1..32 px | Nie | Rozmazywanie pikseli bezpieczne dla kanału alfa (premultiplied) bez ciemnych obwódek na krawędziach. |
| **Rozproszenie** | ✨ | <kbd>J</kbd> | 1..32 px | Nie | Rozrzuca ślady pędzla lub przechwycone pieczątki z losowym przesunięciem i obrotem. |
| **Zaznaczenie prostokątne** | ⬚ | <kbd>M</kbd> | Nd. | Nie | Prostokątne zaznaczenie z animowanymi mrówkami, modyfikatorami Dodaj/Odejmij/Przetnij i przesuwaniem. |
| **Lasso** | ➰ | <kbd>Q</kbd> | Nd. | Nie | Dowolne wielokątowe lasso z wypełnianiem skaningowym przyciętym do klatki nawet przy przecięciach. |
| **Magiczna różdżka** | 🪄 | <kbd>W</kbd> | Nd. | Nie | Zaznaczanie ciągłych lub globalnych obszarów o pasującym kolorze z regulowaną tolerancją RGB. |
| **Punkt obrotu** | 🎯 | <kbd>P</kbd> | Nd. | Nie | Interaktywne umieszczanie punktu początkowego sprite'a (`0..=fw`, `0..=fh`) oraz nazwanych punktów akcji (`weapon`, `head`, `emitter` itp.). |

---

## Dokumentacja funkcjonalna

### 1. Architektura oparta na atlasie i brak blokady formatu

W OniAnvil główny atlas tekstur (`atlas_rgba`) reprezentuje rzeczywisty arkusz sprite'ów wczytywany przez silnik gry:
- **Tryb Klatki (`1`)**: Skupia się na pojedynczej aktywnej klatce animacji, jednocześnie natychmiast aktualizując jej komórkę w atlasie.
- **Tryb Atlasu (`2`)**: Wyświetla całą siatkę arkusza sprite'ów do kontroli wyrównania i edycji wsadowych.
- **Podwójny zapis towarzyszący**: Projekty są zapisywane jako standardowy bezstratny plik `.png` oraz lekki plik pomocniczy `.onianvil.json` przechowujący grupy warstw, tryby mieszania, tagi, mnożniki czasu, punkty obrotu, marginesy 9-slice i warianty palety.
- **Zmiana rozmiaru 9-Grid, Re-Grid i Auto-Przycinanie**: Rozszerzaj lub przycinaj płótno zakotwiczone do jednego z 9 pól (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), zmieniaj podział siatki lub automatycznie przycinaj puste marginesy z menu `Edycja`.

### 2. Grupy warstw, 16 trybów mieszania, maski przycinające i oś czasu

Dolna oś czasu łączy ścieżki klatek w stylu NLE z profesjonalnym kompozytowaniem:
- **Grupy warstw i hierarchia**: Organizuj warstwy w zwijanych folderach z kontrolą wcięć.
- **16 trybów mieszania, maski przycinające i krycie klatki**: Kompozytuj za pomocą Normalny, Mnożenie, Ekran, Nakładka, Ciemniej, Jaśniej, Rozjaśnianie, Ściemnianie, Ostre światło, Łagodne światło, Różnica, Wykluczenie, Barwa, Nasycenie, Kolor i Jasność; przycinaj warstwy do warstwy poniżej; reguluj krycie pojedynczej klatki bez duplikowania ścieżek.
- **Kontrola ścieżek i klatek**: Widoczność, blokada edycji, scalanie w dół, mnożniki czasu (`2×`, `3×`), połączone klatki (`🔗`), kolorowe tagi animacji (`idle`, `walk`, `attack`) oraz odtwarzanie Przód / Wstecz / Ping-Pong (`1..=120` FPS).

### 3. Podgląd animacji na żywo i tryb pełnoekranowy

- **Dok podglądu na żywo**: Odtwarza animacje niezależnie od powiększenia i przesunięcia płótna, z filtrowaniem tagów, zmienną prędkością, powiększeniem/przewijaniem i zsynchronizowanym tłem (Ciemna/Jasna szachownica, Własny kolor jednolity lub Magenta `#FF00FF`).
- **Podgląd pełnoekranowy**: Dedykowane okno bez rozpraszaczy do sprawdzania sylwetki i wyczucia czasu na pełnym ekranie z opcją `Dopasuj` / zoom.

### 4. Onion Skinning i interpolacja klatek pośrednich

- **Zaawansowany Onion Skinning**: Niezależne barwienie poprzednich/następnych klatek, konfigurowalne krzywe zanikania krycia, zawijanie pętli między pierwszą a ostatnią klatką oraz szybki podgląd klawiszem <kbd>Spacja</kbd>.
- **Interpolacja klatek (Eksperymentalne)**: Twórz klatki pośrednie między dwiema pozami kluczowymi za pomocą **4 algorytmów ruchu**:
  - **Przepływ pikseli** (trajektorie przemieszczenia wektorowego),
  - **Ruch spójny** (śledzenie sztywnych klastrów zachowujące pełne sylwetki),
  - **Morfing ditheringu** (uporządkowane przejście Bayera),
  - **Płynne przenikanie** (gładkie mieszanie alfa),
  z trybami Dwukierunkowym / Do przodu / Wstecz, zakresem aktywnej lub wszystkich warstw oraz interaktywnym podglądem.

### 5. Warstwa referencyjna i konwersja szkicu na sprite

- **Warstwa referencyjna**: Wczytuj obrazy PNG, JPEG lub WebP jako Podkład lub Nakładkę z powiększeniem, przesunięciem, obrotem, kryciem, przełącznikiem `Piksele 1:1` i pipetą przyciągającą do palety.
- **Konwertuj szkic na sprite**: Zamieniaj szkice koncepcyjne lub grafiki AI w ostre sprite'y przy użyciu **7 trybów próbkowania** (*Dominujący*, *Mediana*, *Priorytet kontrastu*, *Maks. nasycenie*, *Gaussowski*, *Średnia obszaru*, *Punkt centralny*), **10 algorytmów ditheringu** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Szum niebieski*, *Linie skanowania*) z ochroną krawędzi konturu, usuwaniem tła Chroma Key (zalewanie lub globalne na oryginale lub spikselowanym obrazie) oraz korekcją Kontrastu/Nasycenia.

### 6. Proceduralne generatory VFX i animacji

- **Generator ognia / VFX**: Bezszwowo zapętlony ogień, dym i plazma z presetami, ditheringiem, suwakami wiatru/turbulencji, śledzeniem `Punktu akcji` emitera i wypalaniem jednym kliknięciem na nową warstwę.
- **Fizyka tkanin FX**: Animuj peleryny, flagi, sztandary, włosy i spódnice dzięki 5 presetom, interaktywnemu przypinaniu punktów bezpośrednio na podglądzie, fizyce wiatru/fal/podmuchów, dynamicznemu cieniowaniu fałd, przyciąganiu do palety i wypalaniu bezszwowych pętli `4/6/8/12/16`-klatkowych.
- **Silnik światła i tekstur 2.5D**: Automatycznie fazowane i malowalne mapy głębi/reliefu/nachylenia (`Wypukłe`, `Płaskie`, `Głębokie`, `Blask`, `Nachylenie`), do **4 przeciąganych kolorowych świateł** kwantyzowanych ściśle do aktywnej palety, 5 proceduralnych tekstur mikroreliefu (`Kamień`, `Metal`, `Drewno`, `Cegła`, `Łuski`) oraz bezszwowe wypalanie animowanych pętli światła `Statyczne / Orbita / Przejście / Puls`.
- **Generator fizycznych cząsteczek z kolizją ze sprite'ami**: 6 presetów (`Iskry`, `Deszcz`, `Śnieg`, `Pył`, `Szlam`, `Żar`), 4 emitery (`Punkt`, `Linia`, `Okrąg`, `Krawędź sprite'a`), podkrokowa kolizja pikselowa i odbicia według normalnej powierzchni od nieprzezroczystych sylwetek sprite'a i podłoża, 3-kolorowe gradienty życia, przyciąganie do palety i bezszwowe pętle.
- **Stylizowany tekst pikselowy**: 3 wbudowane czcionki bitmapowe pixel-perfect w czystym Ruście (`Klasyczna 5×7` z pełnym alfabetem łacińskim i cyrylicą, `Kompaktowa 3×5`, `Pogrubiona 7×7`), 5 presetów stylu (`Złoto Arcade`, `Dialog RPG`, `Cyber Neon`, `Obrażenia`, `Rzeźbiony kamień`), gradienty z ditheringiem Bayer 2×2, obrysy, cienie rzucane i opcjonalna animacja fali.
- **Generatory animacji proceduralnych**: Twórz animacje *Błysk trafienia*, *Powidok*, *Auto-bezczynność*, *Cykl kolorów* i *Cień podłoża* bezpośrednio w atlasie.
- **Generator łuku cięcia**: Generuj dynamiczne ślady broni białej z regulowanym kątem, grubością i zanikaniem.
- **Przesunięcie płótna z zawijaniem**: Przesuwaj piksele płótna w poziomie i pionie z zawijaniem i podglądem na żywo, aby tworzyć idealne bezszwowe kafelki.

### 7. Precyzyjne zaznaczanie, RotSprite i Scale2x

- **Zestaw zaznaczania**: Zaznaczenie prostokątne, wielokątne Lasso, Magiczna różdżka, Rozszerz / Zwęź / Obramowanie (Koło, Kwadrat, Diament), Odwróć, Usuń oraz Kopiuj/Wytnij/Wklej między klatkami.
- **Transformacje bezpieczne dla pikseli**: Obrót o dowolny kąt przez **RotSprite** lub Najbliższego sąsiada (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) oraz powiększanie **Scale2x** bez rozmycia.
- **Ergonomia płótna**: Blokada alfa, tymczasowe odbicie poziome widoku (<kbd>Alt</kbd>+<kbd>F</kbd>), linijki i prowadnice (<kbd>Ctrl</kbd>+<kbd>R</kbd>) oraz **symetria 8× / przekątna** wraz z malowaniem zawijanym `3×3`, Poziomym i Pionowym.

### 8. Filtry pikseli, efekty na żywo i eksperymentalne menu Pióro

- **Filtry pikseli**: Krzywe (RGB + kanały R/G/B), Posteryzacja, Desaturacja (Luminancja Rec.709) i Odszumianie z podglądem w czasie rzeczywistym.
- **Efekty na żywo**: Zamiana koloru (<kbd>Shift</kbd>+<kbd>R</kbd>) z pipetą płótna/palety, Korekcja kolorów HSV (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Automatyczny generator obrysu (Zewnętrzny/Wewnętrzny, łączenia Koło/Kwadrat/Diament), Filtry splotowe 3×3 (Rozmycie, Wyostrzenie, Wykrywanie krawędzi, Płaskorzeźba) oraz Czyszczenie pojedynczych pikseli jednym kliknięciem.
- **Menu Pióro (Eksperymentalne)**: Oddzielone górne menu dla dynamiki nacisku tabletu (Rozmiar / Krycie), stabilizatora pędzla i presetów pędzli.

### 9. Zarządzanie paletą, warianty postaci i gradienty barwne

- **Ponad 25 wbudowanych palet**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 i inne.
- **Import i eksport**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) oraz próbki `.png`.
- **Warianty postaci i przejścia**: Definiuj nazwane skórki (Domyślna, Złota, Cień itd.) z natychmiastowym przemapowaniem całego atlasu, Przemapuj do palety z ditheringiem oraz automatyczne tworzenie 2-punktowych przejść barwnych.

### 10. Inteligentne pakowanie atlasu, pełna obsługa .aseprite i eksport do silników

- **Inteligentny paker atlasu**: Przycinanie pustych marginesów, wymiary Potęgi Dwójki (POT), ekstruzja krawędzi (eliminująca prześwitywanie tekstur), **pomijanie pustych klatek** oraz **jednokrotne zapisywanie identycznych klatek** z dokładnym przemapowaniem tagów i wycinków.
- **Binarny import i eksport `.aseprite` / `.ase`**: Pełna wymiana warstw, grup, połączonych klatek, trybów mieszania, czasów trwania, tagów i wycinków (8-bit indeksowany i RGBA).
- **Eksport do silników i zasobów**: **Eksport wideo WebM** w czystym Ruście (koder `.webm` VP8 z presetami jakości/skali/FPS), Godot 4 `SpriteFrames` (`.tres`), standardowy JSON arkusza sprite'ów, animowany `GIF` (czyszczenie tła), animowany `APNG`, Windows `.ico` / `.cur` (z punktami aktywnymi z Pivota), sekwencja PNG `.zip` oraz **Eksport wsadowy (.zip)** według tagu animacji, warstwy lub części 9-slice.
- **Krajalnica arkusza i interaktywny 9-Slice**: Automatyczne wykrywanie granic sprite'ów z surowych arkuszy oraz testowanie skalowalnych elementów UI 9-slice z eksportem JSON jednym kliknięciem.

### 11. Klasyczna ergonomia, 35 motywów, 37 języków i odzyskiwanie po awarii

- **Paleta poleceń i własne skróty**: Wyszukaj dowolną akcję w Palecie poleceń, zmieniaj skróty z ochroną przed konfliktami i przeglądaj wszystkie przypisania na jednym ekranie pomocy (<kbd>F1</kbd>).
- **Tryb skupienia i wiele kart**: Ukryj wszystkie panele klawiszem <kbd>Tab</kbd>, pracuj na wielu otwartych projektach w kartach i otwieraj ostatnie pliki z ekranu startowego lub `Plik → Ostatnio otwierane`.
- **35 motywów i 37 języków**: Studio Dark/Light, Systemowy (automatycznie synchronizujący jasną oś czasu), terminale CRT i motywy konsol/PC retro — wszystkie sprawdzone pod kątem kontrastu WCAG AA — oraz pełne tłumaczenia interfejsu na **37 języków**.
- **Autozapis i historia wizualna**: Nieblokujący autozapis w tle co 45 sekund z odzyskiwaniem po awarii, atomowe zapisy plików towarzyszących oraz Wizualna historia Cofnij/Ponów.

### 12. Studio Tilemap i Tilesetów

- **Dwukierunkowa konwersja warstw**: Przekonwertuj dowolną warstwę pikselową na mapę kafelków `8×8`, `16×16`, `24×24` lub `32×32` i wypal ją z powrotem do pikseli (na aktywnej lub nowej warstwie) z pełnym Cofnij.
- **Zsynchronizowane na żywo tryby `Kafelki` i `Piksele`**: Układaj, usuwaj i pobieraj kafelki z transformacjami `Odbij poziomo`, `Odbij pionowo` i `Obróć 90°` w trybie `Kafelki`, lub maluj pojedyncze piksele kafelka w trybie `Piksele`, natychmiast aktualizując wszystkie jego wystąpienia na całej mapie.
- **Optymalizacja i eksport Tilesetu**: Deduplikuj kafelki funkcją **Scal duplikaty** (opcjonalnie z wykrywaniem odbitych i obróconych symetrii), usuwaj nieużywane kafelki przez **Usuń nieużywane**, kopiuj zwięzły **JSON Tilemapy** lub wypal zoptymalizowany **Arkusz Tilesetu** na nową warstwę.

### 13. Wbudowany desktopowy serwer MCP (40 narzędzi dla agentów AI i wizja PNG)

OniAnvil w wersjach desktopowych zawiera wbudowany lokalny serwer **Model Context Protocol (MCP)** (`Pomoc → Serwer MCP (Agenci AI)...`), pozwalający agentom AI do programowania i grafiki (Claude, Cursor, Antigravity i każdemu klientowi MCP) bezpiecznie podglądać, rysować, animować, filtrować i eksportować otwarte projekty sprite'ów.

- **Lokalnie i bezpiecznie**: Nasłuchuje wyłącznie na `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), domyślnie wyłączony, obsługuje opcjonalne uwierzytelnianie **tokenem Bearer**, wyświetla dziennik **Ostatniej aktywności agentów** na żywo, zawiera przycisk 1-kliknięcia **Kopiuj JSON konfiguracji MCP**, uruchamia most w tle (agenci działają nawet gdy okno jest w tle) i otacza każde narzędzie modyfikujące pełnym **Undo/Redo**.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Kategoria | Liczba | Zaimplementowane narzędzia MCP |
|:---|:---:|:---|
| **Projekt, nawigacja i historia** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Wizja i inspekcja pikseli** | 3 | `render_frame_png` *(obraz PNG w base64)*, `render_spritesheet_png` *(atlas PNG w base64)*, `get_frame_pixels` |
| **Prymitywy rysunkowe i siatka pikseli** | 6 | `set_pixels`, `draw_pixel_grid` *(grafika paletowa ASCII)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Operacje na klatkach i transformacje** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Warstwy i mieszanie** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(widoczność, krycie, tryb mieszania, blokada)*, `move_layer`, `merge_layer_down` |
| **Palety** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtry, efekty proceduralne i interpolacja** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Punkt obrotu, punkty akcji i eksport** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Sterowanie i skróty klawiszowe

> [!NOTE]
> W systemie macOS używaj **<kbd>Command (⌘)</kbd>** wszędzie tam, gdzie poniżej wskazano **<kbd>Ctrl</kbd>**.

| Skrót | Narzędzie / Akcja | Opis |
|:---|:---|:---|
| <kbd>B</kbd> | **Ołówek** | Precyzyjne rysowanie 1px z opcjonalnym trybem Pixel-Perfect |
| <kbd>E</kbd> | **Gumka** | Czyszczenie pikseli do przezroczystości |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Pipeta** | Pobranie koloru z pikseli płótna lub szkicu referencyjnego |
| <kbd>G</kbd> | **Wypełnienie / Gradient** | Przełączanie między wypełnieniem a gradientem z ditheringiem |
| <kbd>L</kbd> | **Linia** | Rysowanie linii prostych z podglądem na żywo i przyciąganiem Shift |
| <kbd>C</kbd> | **Krzywa** | 3-klikowa kwadratowa krzywa Béziera |
| <kbd>U</kbd> | **Prostokąt** | Geometryczny obrys lub wypełnienie prostokąta i kwadratu |
| <kbd>O</kbd> | **Elipsa** | Geometryczny obrys lub wypełnienie elipsy i okręgu |
| <kbd>D</kbd> | **Pędzel ditheringu** | Malowanie wzorów macierzy ditheringu w szachownicę |
| <kbd>S</kbd> | **Narzędzie cieniowania** | Przyrostowe rozjaśnianie / przyciemnianie wzdłuż palety |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Aerograf / Rozmazywanie / Rozproszenie** | Rozpylanie tekstury, rozmazywanie premultiplied i rozrzucanie pieczątek |
| <kbd>M</kbd> | **Zaznaczenie prostokątne** | Zaznaczanie prostokątnego obszaru z animowanymi mrówkami |
| <kbd>Q</kbd> | **Lasso** | Odręczne zaznaczanie wielokątne |
| <kbd>W</kbd> | **Magiczna różdżka** | Zaznaczanie ciągłych obszarów o pasującym kolorze |
| <kbd>P</kbd> | **Punkt obrotu** | Ustawianie punktu początkowego sprite'a i punktów akcji |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Tryb skupienia / Odbij widok** | Ukrycie paneli bocznych (<kbd>Tab</kbd>) lub odbicie widoku płótna (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Zamień kolory** | Zamiana koloru Pierwszoplanowego i Tła |
| <kbd>[</kbd> / <kbd>]</kbd> | **Rozmiar pędzla** | Zmniejszenie / Zwiększenie rozmiaru pędzla (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Kopiuj** | Kopiowanie zaznaczonych pikseli do schowka systemowego |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Wytnij** | Wycinanie zaznaczonych pikseli do schowka systemowego |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Wklej** | Wklejanie pikseli ze schowka do aktywnej klatki |
| <kbd>Delete</kbd> / <kbd>Backspace</kbd> | **Usuń** | Czyszczenie pikseli wewnątrz aktywnego zaznaczenia |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Zaznacz wszystko** | Zaznaczenie wszystkich pikseli w aktywnej klatce |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Odznacz** | Wyczyszczenie aktywnej maski zaznaczenia |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Odwróć zaznaczenie** | Odwrócenie aktywnej maski zaznaczenia |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Duplikuj klatkę** | Zduplikowanie aktywnej klatki na osi czasu |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Rozmiar płótna** | Otwarcie okna zmiany rozmiaru 9-Grid z kotwiczeniem |
| <kbd>Enter</kbd> / <kbd>Ctrl</kbd>+<kbd>Spacja</kbd> | **Odtwórz / Pauza** | Przełączenie odtwarzania animacji na osi czasu |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Zamień kolor** | Otwarcie okna zamiany kolorów z podglądem na żywo |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Korekcja kolorów** | Otwarcie okna Barwy / Nasycenia / Kontrastu HSV |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Swobodny obrót** | Otwarcie okna obrotu o dowolny kąt (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Cofnij** | Cofnięcie ostatniego pociągnięcia lub akcji narzędzia |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Ponów** | Ponowienie wcześniej cofniętej akcji |
| <kbd>Spacja</kbd> + Przeciągnięcie / ŚPM | **Przesuń płótno** | Płynne nieskończone przesuwanie po płótnie |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Kółko / <kbd>+</kbd> / <kbd>-</kbd> | **Powiększenie** | Ostre pikselowo powiększanie względem kursora myszy |
| <kbd>1</kbd> / <kbd>2</kbd> | **Tryb widoku** | Przełączanie między Widokiem Klatki (<kbd>1</kbd>) a Widokiem Atlasu (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Dopasuj płótno** | Automatyczne wyśrodkowanie aktywnej klatki w obszarze roboczym |
| <kbd>F1</kbd> | **Pomoc** | Otwarcie okna skrótów klawiszowych |

---

## Pierwsze kroki

### Gotowe pliki binarne

Pobierz gotowe, samodzielne pliki binarne z **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** lub zainstaluj przez **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Pobierz `OniAnvil-1.5.0-windows-x86_64.zip`, rozpakuj i kliknij dwukrotnie `OniAnvil.exe`.
- **Linux**: Pobierz `OniAnvil-1.5.0-linux-x86_64.tar.gz` (wersja przenośna) lub zainstaluj pakiet Debian/Ubuntu `onianvil_1.5.0_amd64.deb`:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Pobierz `OniAnvil-1.5.0-macos-universal.zip`, rozpakuj i przeciągnij `OniAnvil.app` do folderu Aplikacje. Uniwersalny plik binarny działa natywnie zarówno na Apple Silicon (M1/M2/M3/M4), jak i na Macach Intel.
- **Web**: Uruchom bezpośrednio w przeglądarce bez instalacji: **[Uruchom aplikację WebAssembly](https://rbm13s.github.io/OniAnvil/app/?lang=pl)**.
  > [!WARNING]
  > Kompilacja WebAssembly (przeglądarkowa) ma status **Eksperymentalny**. Ze względu na ograniczenia piaskownicy przeglądarki, różnice WebGL/WebGPU oraz ograniczenia schowka mogą wystąpić drobne błędy graficzne lub spadki wydajności w porównaniu z wersją natywną. Do pracy produkcyjnej zdecydowanie zalecamy kompilacje natywne.

---

### Kompilacja ze źródeł

#### Wymagania wstępne
- **Narzędzia Rust**: Zainstaluj Rust (zalecana wersja 1.88+) przez [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Zależności budowania w systemie Linux** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Kompilacja i uruchomienie wersji natywnej
```bash
# Sklonuj repozytorium
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Uruchom zestaw testów
cargo test

# Zbuduj i uruchom zoptymalizowaną wersję release
cargo run --release
```

#### 2. Kompilacja wersji WebAssembly (przez Trunk)
```bash
# Zainstaluj cel wasm32 oraz narzędzie Trunk
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Uruchom lokalny serwer deweloperski z przeładowaniem na żywo
trunk serve

# Zbuduj zoptymalizowane pliki do katalogu docs/app/
./build_wasm.sh        # Na Linux/macOS
./build_wasm.ps1       # W Windows PowerShell
```

---

## Format plików i architektura towarzysząca

OniAnvil unika zamkniętych formatów binarnych. Każdy projekt składa się z dwóch przejrzystych plików łatwych do kontroli wersji:

```
moja_postac/
├── moja_postac.png            # Standardowy arkusz sprite'ów PNG (otwierany w każdym silniku lub przeglądarce)
└── moja_postac.onianvil.json  # Towarzyszący plik metadanych
```

Plik `.onianvil.json` przechowuje:
- Konfigurację siatki płótna: wymiary klatki, liczbę kolumn, liczbę klatek.
- Hierarchię warstw: grupy, nazwy ścieżek, tryby mieszania, maski przycinające, krycie, widoczność, blokadę.
- Tagi animacji: nazwę, indeksy początkowej/końcowej klatki, kierunek odtwarzania (Przód, Wstecz, Ping-Pong), czasy trwania klatek.
- Definicje palety: aktywne próbki kolorów, nazwane warianty skórek, indeks aktywnej skórki.
- Stan szkicu referencyjnego: ścieżkę obrazu, skalę, przesunięcie, obrót, krycie, tryb warstwy.
- Punkty obrotu: niestandardowe punkty akcji, uchwyty broni i środki kolizji.

---

## Współpraca i podziękowania

Wkład w kod, zgłoszenia błędów i propozycje funkcji są mile widziane!
1. Sforkuj repozytorium na GitHubie.
2. Utwórz gałąź funkcji: `git checkout -b feature/moje-nowe-narzedzie`.
3. Zatwierdź zmiany: `git commit -am 'Dodaj nowe narzędzie pikselowe'`.
4. Wypchnij gałąź: `git push origin feature/moje-nowe-narzedzie`.
5. Otwórz Pull Request.

### Podziękowania
- Startowy sprite demonstracyjny **"Cat 2D Pixel Art"** autorstwa **xzany** ([strona na itch.io](https://xzany.itch.io/cat-2d-pixel-art)).
- Zbudowano z użyciem świetnej biblioteki GUI **[egui](https://github.com/emilk/egui)** oraz ekosystemu graficznego **[wgpu](https://wgpu.rs/)**.
- Ikony interfejsu zapewnia **[Font Awesome Free](https://fontawesome.com)** autorstwa @fontawesome (Ikony: CC BY 4.0, Czcionki: SIL OFL 1.1, Kod: Licencja MIT).
- Wbudowane palety retro obejmują **DB8**, **DB16** i **DB32** autorstwa **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)) oraz klasyczną paletę **Windows 95 (256)**.

---

## Licencja i wyłączenie odpowiedzialności

Projekt jest udostępniany na **[Licencji MIT](../LICENSE)**. Możesz swobodnie używać, modyfikować, rozpowszechniać i integrować OniAnvil w komercyjnych oraz prywatnych projektach gier.

### Wyłączenie rękojmi i ograniczenie odpowiedzialności
> [!IMPORTANT]
> **OniAnvil** jest udostępniany **bezpłatnie**, w stanie **„TAK JAK JEST”** i **„W MIARĘ DOSTĘPNOŚCI”**, bez jakichkolwiek gwarancji lub warunków, wyraźnych czy dorozumianych.
>
> W żadnym wypadku autorzy, właściciele praw autorskich ani współtwórcy nie ponoszą odpowiedzialności za jakiekolwiek bezpośrednie, pośrednie, przypadkowe, szczególne, przykładowe lub wynikowe szkody (w tym między innymi utratę danych, uszkodzenie plików, awarię sprzętu, utratę zysków lub przerwę w działalności) wynikające z korzystania lub niemożności korzystania z tego oprogramowania, nawet jeśli zostali poinformowani o możliwości ich wystąpienia. Użytkownik ponosi pełną odpowiedzialność i ryzyko związane z używaniem programu.
