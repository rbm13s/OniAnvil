<div align="center">

<img src="assets/icon_256x256.jpg" alt="Logo OniAnvil" width="128" height="128" style="border-radius: 24px;" />

# OniAnvil

**Studio di Pixel Art e Animazione Onion-Skin basato su Atlanti pronti per il gioco**

[![Build & Release](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml/badge.svg)](https://github.com/rbm13s/OniAnvil/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/rbm13s/OniAnvil/total?logo=github&color=blue)](https://github.com/rbm13s/OniAnvil/releases)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-egui_%2F_eframe_0.37-blue)](https://github.com/emilk/egui)
[![Renderer](https://img.shields.io/badge/Renderer-wgpu-green)](https://wgpu.rs/)
[![Languages](https://img.shields.io/badge/Languages-37_Locales-purple)](#11-ergonomia-classica-35-temi-37-lingue-e-ripristino-da-crash)
[![Platform](https://img.shields.io/badge/Platform-Windows_%7C_Linux_%7C_macOS_%7C_Web-0078D6)](#per-iniziare)
[![Web Demo](https://img.shields.io/badge/Online_App-Try_in_Browser_(Experimental)-yellow?logo=webassembly)](https://rbm13s.github.io/OniAnvil/app/?lang=it)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](../LICENSE)

<br/>

👉 **[🚀 Prova OniAnvil nel browser (WebAssembly)](https://rbm13s.github.io/OniAnvil/app/?lang=it)** *(⚠️ Build sperimentale: può presentare limitazioni WebGL/WASM e bug)* • **[🌐 Sito Ufficiale della Documentazione](https://rbm13s.github.io/OniAnvil/it.html)**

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
**Italiano** •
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

## Indice

- [Introduzione](#introduzione)
- [Pilastri principali in sintesi](#pilastri-principali-in-sintesi)
- [Screenshot e tour visivo](#screenshot-e-tour-visivo)
- [Riferimento completo degli strumenti (18 strumenti)](#riferimento-completo-degli-strumenti-18-strumenti)
- [Documentazione funzionale](#documentazione-funzionale)
  - [1. Architettura Atlas-First e archiviazione aperta](#1-architettura-atlas-first-e-archiviazione-aperta)
  - [2. Gruppi di livelli, 16 metodi di fusione, maschere di ritaglio e timeline](#2-gruppi-di-livelli-16-metodi-di-fusione-maschere-di-ritaglio-e-timeline)
  - [3. Anteprima live in tempo reale e modalità schermo intero](#3-anteprima-live-in-tempo-reale-e-modalità-schermo-intero)
  - [4. Onion Skinning e interpolazione dei fotogrammi](#4-onion-skinning-e-interpolazione-dei-fotogrammi)
  - [5. Livello di riferimento e rasterizzazione da bozzetto a sprite](#5-livello-di-riferimento-e-rasterizzazione-da-bozzetto-a-sprite)
  - [6. Generatori procedurali di VFX e animazioni](#6-generatori-procedurali-di-vfx-e-animazioni)
  - [7. Selezione di precisione, RotSprite e Scale2x](#7-selezione-di-precisione-rotsprite-e-scale2x)
  - [8. Filtri pixel, effetti live e menu Penna sperimentale](#8-filtri-pixel-effetti-live-e-menu-penna-sperimentale)
  - [9. Gestione tavolozze, skin dei personaggi e sfumature di colore](#9-gestione-tavolozze-skin-dei-personaggi-e-sfumature-di-colore)
  - [10. Impacchettamento intelligente dell'atlante, scambio .aseprite ed export per motori](#10-impacchettamento-intelligente-dellatlante-scambio-aseprite-ed-export-per-motori)
  - [11. Ergonomia classica, 35 temi, 37 lingue e ripristino da crash](#11-ergonomia-classica-35-temi-37-lingue-e-ripristino-da-crash)
  - [12. Studio Tilemap e Tileset](#12-studio-tilemap-e-tileset)
  - [13. Server MCP desktop integrato (40 strumenti IA e visione PNG)](#13-server-mcp-desktop-integrato-40-strumenti-ia-e-visione-png)
- [Controlli e scorciatoie da tastiera](#controlli-e-scorciatoie-da-tastiera)
- [Per iniziare](#per-iniziare)
  - [Eseguibili autonomi](#eseguibili-autonomi)
  - [Compilazione dai sorgenti](#compilazione-dai-sorgenti)
- [Formato file e architettura companion](#formato-file-e-architettura-companion)
- [Contribuire e ringraziamenti](#contribuire-e-ringraziamenti)
- [Licenza ed esclusione di responsabilità](#licenza-ed-esclusione-di-responsabilità)

---

## Introduzione

**OniAnvil** (*da **Oni**on-Skinning + **Anvil** Sprite Forge*) è uno studio veloce e open-source per pixel art e animazione di sprite scritto in Rust. Funziona nativamente con accelerazione hardware (`wgpu`) su Windows, Linux e macOS Universal, oltre che senza installazione nei browser moderni tramite WebAssembly (`glow`).

La maggior parte degli editor di sprite tratta l'animazione come livelli isolati da appiattire, ritagliare e reimpacchettare prima che raggiungano un motore di gioco. **OniAnvil lavora atlas-first:** la texture dello sprite sheet (`atlas_rgba`) è la fonte principale di verità. Fotogrammi, gruppi di livelli, metodi di fusione, tag di animazione, margini 9-slice e punti di azione restano sempre sincronizzati con l'atlante.

## Pilastri principali in sintesi

- **Interfaccia classica e priva di distrazioni**: Layout familiare (18 strumenti a icona a sinistra, area di disegno al centro, anteprima live e tavolozza a destra, timeline multitraccia in basso), Modalità Focus <kbd>Tab</kbd>, **Palette comandi** ricercabile e personalizzazione completa delle scorciatoie con rilevamento dei conflitti.
- **Veloce, leggero e ovunque**: Avvio nativo istantaneo in Rust, rendering incrementale Pixel-Perfect, **Windows / Linux (`.tar.gz` e `.deb`) / macOS Universal / Browser (WASM)**, **37 lingue native** e **35 temi verificati WCAG AA**.
- **Onion Skinning e interpolazione**: Effetto fantasma multifotogramma (tinta precedente/successiva, attenuazione opacità, avvolgimento in loop) abbinato a **4 modalità di interpolazione** (*Pixel Flow*, *Coherent Motion*, *Dither Morph*, *Cross Dissolve*).
- **Livello di riferimento e rasterizzatore flessibile di bozzetti**: Ricalca riferimenti PNG/JPEG/WebP (`Pixel 1:1`, scala, rotazione, opacità) o converti concept art/immagini IA direttamente in sprite nitidi usando **7 modalità di campionamento**, **10 algoritmi di dithering** e rimozione sfondo Chroma Key.
- **Generatori procedurali di VFX, illuminazione 2.5D e fisica**: **Generatore Fuoco / VFX** in loop continuo (con tracciamento dei Punti di Azione), **Fisica dei tessuti FX**, **Motore luce e texture 2.5D** (mappe dipingibili di profondità/bagliore/inclinazione e fino a 4 luci colorate agganciate alla tavolozza), **Particelle fisiche con collisione sprite**, **Testo pixel stilizzato**, **Arco di taglio**, *Lampo d'impatto*, *Immagine residua*, *Auto-Idle*, *Ciclo colori*, *Ombra a terra* e **Spostamento con avvolgimento** con anteprima live.
- **Studio Tilemap e Tileset**: Converti livelli pixel in tilemap e viceversa, alterna le modalità `Tile` / `Pixel` (modificare i pixel di un tile aggiorna tutte le istanze in tempo reale), capovolgi/ruota i pennelli tile (`O`/`V`/`90°`), deduplica i tile (`Unisci duplicati` con rilevamento simmetria, `Rimuovi inutilizzati`) ed esporta fogli tileset o JSON.
- **Stack livelli pro, scambio `.aseprite` ed export WebM**: **Gruppi di livelli** nidificati, **16 metodi di fusione**, **maschere di ritaglio**, **opacità cella** per fotogramma, **importazione ed esportazione** binaria `.aseprite` / `.ase`, **export video WebM** in puro Rust, deduplicazione intelligente dell'atlante, Godot `.tres`, `APNG`, `GIF`, `.ico`/`.cur` ed esportazione in batch `.zip`.
- **Server MCP desktop integrato (40 strumenti IA)**: Server locale Model Context Protocol `127.0.0.1:7842/mcp` con **40 strumenti**, **visione PNG**, bridge in background, autenticazione opzionale con token Bearer e Annulla/Ripeti completo per consentire agli agenti IA (Claude, Cursor, Antigravity) di ispezionare, disegnare, animare ed esportare sprite in sicurezza.
- **Sicurezza integrata**: **Salvataggio automatico in background ogni 45 s** non bloccante con ripristino da crash, scritture atomiche `.png` + `.onianvil.json`, documenti a schede e **Cronologia visiva** Annulla/Ripeti.

---

## Screenshot e tour visivo

> 🎬 **Guarda le demo video online:** I player HTML5 interattivi per tutte le 8 demo di flusso di lavoro, strumenti e generatori sono disponibili su **[rbm13s.github.io/OniAnvil/#videos](https://rbm13s.github.io/OniAnvil/#videos)** (o direttamente in [`video/`](video)):
> [Flusso e Onion Skin](https://rbm13s.github.io/OniAnvil/video/demo_workflow.mp4) • [Converti bozzetto in sprite](https://rbm13s.github.io/OniAnvil/video/demo_bake_sketch.mp4) • [Interpolazione](https://rbm13s.github.io/OniAnvil/video/demo_inbetween.mp4) • [Fuoco VFX](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_fire.mp4) • [Arco di taglio](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_arc.mp4) • [Animazioni procedurali](https://rbm13s.github.io/OniAnvil/video/demo_vfx_generate_procedural.mp4) • [Mosaico 3×3 e Simmetria](https://rbm13s.github.io/OniAnvil/video/demo_tiled_symmetry.mp4) • [Curva di Bézier](https://rbm13s.github.io/OniAnvil/video/demo_curve.mp4)

<div align="center">

### 1. Area di disegno principale e spazio di lavoro Studio
*Spazio di lavoro pixel ad alte prestazioni con viewport accelerato via hardware, timeline multitraccia, anteprima live in tempo reale, campioni della tavolozza e barre degli strumenti di precisione.*

<p align="center">
  <img src="screenshots/main.png" alt="OniAnvil Spazio di lavoro Scuro" width="950" /><br/><br/>
<img src="screenshots/main_light.png" alt="OniAnvil Spazio di lavoro Chiaro" width="950" />
</p>

<br/><br/>

### 2. Timeline di animazione multitraccia
*Timeline multitraccia non lineare con righe di livelli impilate (`V1, V2...`), istanze di celle collegate (`🔗`), moltiplicatori di durata e tag di animazione codificati per colore.*

<p align="center">
  <img src="screenshots/timeline.png" alt="OniAnvil Timeline Multitraccia" width="950" />
</p>

<br/><br/>

### 3. Strumenti di precisione e barra delle azioni
*Suite completa di 18 strumenti di disegno con modalità dock a 1 e 2 colonne (`34×28` pulsanti icona con tooltip), abbinata a una barra contestuale pulita per dimensione pennello, Pixel-Perfect, blocca alfa, simmetria (Orizz., Vert., Quad, Diagonale, 8×) e opzioni di vista.*
<p align="center">
  <img src="screenshots/toolbar.png" alt="OniAnvil Barra delle azioni" /><br/><br/>
  <img src="screenshots/tools.png" alt="OniAnvil Strumenti a 2 colonne" />
</p>

<br/><br/>

### 4. Animazione live in tempo reale e anteprima a schermo intero
*Pannello dedicato alla riproduzione live con filtro tag, modalità Inverso/Ping-Pong, FPS variabili, controlli zoom/scorrimento e modale Anteprima a schermo intero (`Adatta` / zoom).*
<p align="center">
  <img src="screenshots/live_preview.png" alt="OniAnvil Anteprima Live" />
  &nbsp;&nbsp;
  <img src="screenshots/live_preview_scroll_test.png" alt="OniAnvil Zoom Anteprima Live" />
  &nbsp;&nbsp;
  <img src="screenshots/fullscreen_preview.png" alt="Anteprima sprite a schermo intero" />
</p>

<br/><br/>

### 5. Gestione tavolozze, scambi e sfumature di colore
*Motore colore completo con riquadri Primo piano/Sfondo, generazione automatica di sfumature a due punti e skin di tavolozza con nome.*

<p align="center">
  <img src="screenshots/palette_and_swaps.png" alt="OniAnvil Tavolozza e Scambi" />
</p>

<br/><br/>

### 6. Ricalco bozzetto di riferimento e «Converti bozzetto in sprite» avanzato
*Carica bozzetti o fotografie come livello sottostante/soprastante con controlli di trasformazione, campionamento intelligente con aggancio alla tavolozza e onion skinning multifotogramma.*

<p align="center">
  <img src="screenshots/sketch_and_onion_skin.png" alt="OniAnvil Bozzetto e Onion Skin" />
</p>

<br/>

#### Converti bozzetto in sprite (Rasterizzatore Concept & Arte IA)
*Converti bozzetti di riferimento e immagini IA direttamente in sprite nitidi con 7 algoritmi di campionamento (Dominante, Mediana, Priorità contrasto, Croma max, Gaussiano, Media d'area, Punto centrale), 10 modalità di dithering (Bayer 2×2/4×4/8×8, Floyd-Steinberg, Atkinson, Burkes, Sierra Lite, Stucki, Rumore blu, Scanline) con protezione dei bordi, e rimozione sfondo Chroma Key (campionamento sia su sprite pixelato che su bozzetto originale).*

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_1.png" alt="Finestra Converti bozzetto in sprite" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_2.png" alt="Anteprima live conversione bozzetto" />
</p>

<p align="center">
  <img src="screenshots/Bake_sketch_to_sprite_sampling.png" alt="Modalità di campionamento" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_dithering.png" alt="10 Modalità di dithering" />
  &nbsp;&nbsp;
  <img src="screenshots/Bake_sketch_to_sprite_background_removal_and_clolor_tuning.png" alt="Rimozione sfondo e regolazione colore" />
</p>

<br/><br/>

### 7. Punti di ancoraggio (Pivot) e punti di azione collisione
*Definisci l'origine dello sprite e punti di gioco personalizzati con nome (ancoraggio arma, emettitore proiettili, testa, passo) tramite gizmo interattivi.*

<p align="center">
  <img src="screenshots/pivot_and_action_points.png" alt="OniAnvil Pivot e Punti di azione" />
</p>

<br/><br/>

### 8. Taglierina fogli, scalatore 9-Grid e anteprima 9-Slice interattiva
*Rilevamento automatico dei bordi degli sprite, configurazione dei margini UI 9-slice e anteprima interattiva di ridimensionamento 9-Slice con copia JSON in un clic.*
<p align="center">
  <img src="screenshots/slicer.png" alt="OniAnvil Taglierina fogli" />
  &nbsp;&nbsp;
  <img src="screenshots/3x3.png" alt="OniAnvil Editor 9-Slice" />
  &nbsp;&nbsp;
  <img src="screenshots/nine_slice_preview.png" alt="Anteprima 9-Slice interattiva" />
</p>

<br/><br/>

### 9. Effetti live e filtri pixel (con anteprima in tempo reale)
*Tutte le finestre degli effetti offrono anteprima live sull'area di disegno, contagocce interattivi, Filtri Pixel (Curve/Posterizza/Desatura/Rimuovi macchie) e annullamento non distruttivo.*
<p align="center">
  <img src="screenshots/pixel_filters.png" alt="Filtri pixel" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/outline_generator.png" alt="Generatore di contorno" />
</p>
<p align="center">
  <img src="screenshots/replace_color.png" alt="Sostituisci colore" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/hue_saturation_contrast.png" alt="Tonalità Saturazione Contrasto" />
</p>
<p align="center">
  <img src="screenshots/matrix_filter.png" alt="Filtro matrice" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/remap_to_palette.png" alt="Rimappa su tavolozza" />
</p>

<br/><br/>

### 10. Generatori procedurali di VFX e animazioni
*Genera fuoco/fumo/plasma in loop continuo con tracciamento Punto di Azione, Lampo d'impatto / Immagine residua / Auto-Idle / Ciclo colori / Ombra a terra, Archi di taglio e Spostamento con avvolgimento in anteprima live.*
<p align="center">
  <img src="screenshots/fire_generator.png" alt="Generatore Fuoco / VFX" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/proc_anim.png" alt="Generatori di animazioni procedurali" />
</p>
<p align="center">
  <img src="screenshots/slash_arc.png" alt="Generatore Arco di taglio" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/offset_wrap.png" alt="Spostamento con avvolgimento" />
</p>

<br/><br/>

### 11. Griglie e modalità sfondo dell'area di disegno
*Passa agevolmente tra griglie pixel, griglie tile, scacchiera scura, scacchiera chiara e colori solidi personalizzati.*
<p align="center">
  <img src="screenshots/grid_and_dark_checkerboard.png" alt="Griglia e scacchiera scura" />
  &nbsp;&nbsp;
  <img src="screenshots/no_grid_light_checkerboard.png" alt="Scacchiera chiara" />
  &nbsp;&nbsp;
  <img src="screenshots/custom_solid_background.png" alt="Sfondo solido personalizzato" />
</p>

<br/><br/>

### 12. Procedura guidata Nuovo Progetto
*Configura dimensioni del quadro, fotogrammi, layout a colonne e scegli tra oltre 20 tavolozze retrò autentiche all'avvio.*
<p align="center">
  <img src="screenshots/new_project.png" alt="Procedura Nuovo Progetto" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/new_project_palettes.png" alt="Tavolozze Nuovo Progetto" />
</p>

<br/><br/>

### 13. 35 Temi retrò e moderni autentici
*Include campioni colore in stile DaisyUI, menu a discesa compatto, Studio Scuro, Studio Chiaro, fosfori CRT Ambra/Verde/Ciano, console retrò (PlayStation 1, Game Boy, SNES, Dreamcast, Genesis) e temi di design.*
<p align="center">
  <img src="screenshots/themes.png" alt="Menu Temi" />
  &nbsp;&nbsp;
  <img src="screenshots/crt_orange_theme.png" alt="Tema CRT Ambra" />
  &nbsp;&nbsp;
  <img src="screenshots/psx_theme.png" alt="Tema PSX" />
</p>

<br/><br/>

### 14. Sistema di menu, Palette comandi e Scorciatoie configurabili
*Menu superiori compatti allineati con icone (`File`, `Modifica`, `Seleziona`, `Filtri`, `Penna`, `Genera`, `Visualizza`, `Lingua`, `Aiuto`), Palette comandi ricercabile, personalizzazione completa delle scorciatoie con protezione dai conflitti e guida raggruppata.*
<p align="center">
  <img src="screenshots/file_menu.png" alt="Menu File" />
  <img src="screenshots/edit_menu.png" alt="Menu Modifica" />
  <img src="screenshots/select_menu.png" alt="Menu Seleziona" />
  <img src="screenshots/filters_menu.png" alt="Menu Filtri" />
  <img src="screenshots/pen_menu.png" alt="Menu Penna (Sperimentale)" />
  <img src="screenshots/generate_menu.png" alt="Menu Genera" />
  <img src="screenshots/view_menu.png" alt="Menu Visualizza" />
</p>
<p align="center">
  <img src="screenshots/command_palette.png" alt="Palette comandi" />
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="screenshots/configure_hotkeys.png" alt="Configura scorciatoie" />
</p>
<p align="center">
  <img src="screenshots/help.png" alt="Finestra Aiuto scorciatoie da tastiera" />
</p>

<br/><br/>

### 15. Ridimensionamento 9-Grid (Ancoraggio)
*Griglia direzionale interattiva a 9 punti (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd>) per espandere o ritagliare le dimensioni dell'area di disegno fissando i pixel a qualsiasi quadrante o al centro.*
<p align="center">
  <img src="screenshots/canvas_size.png" alt="Ridimensionamento 9-Grid" />
</p>

<br/><br/>

### 16. Interpolazione fotogrammi e sintesi del movimento
*Sintetizza fotogrammi intermedi con 4 algoritmi di movimento specializzati (spostamento vettoriale Pixel Flow, tracciamento cluster Coherent Motion, Dither Morphing, Cross Dissolve) con anteprima live.*
<p align="center">
  <img src="screenshots/Generate_Inbetween_Frames_experimental.png" alt="Finestra interpolazione fotogrammi" />
</p>

</div>

---

## Riferimento completo degli strumenti (18 strumenti)

OniAnvil include 18 strumenti di precisione per disegno, pennelli, forme, selezione e metadati. Le icone usano la suite open-source **Font Awesome Free** *(Icone: CC BY 4.0, Font: SIL OFL 1.1)*.

| Strumento | Icona | Scorciatoia | Dimensione | Pixel-Perfect | Descrizione |
|:---|:---:|:---:|:---:|:---:|:---|
| **Matita** | ✏️ | <kbd>B</kbd> | 1..32 px | Sì | Strumento principale con pulizia incrementale degli angoli **Pixel-Perfect**, timbri personalizzati da selezione (<kbd>Ctrl</kbd>/<kbd>Cmd</kbd>+<kbd>B</kbd>) e rotazione timbro. |
| **Gomma** | 🧹 | <kbd>E</kbd> | 1..32 px | Sì | Cancella i pixel riportandoli alla trasparenza (`[0, 0, 0, 0]`), supporta Pixel-Perfect a 1px e sostituzione colore con clic destro. |
| **Contagocce** | 💉 | <kbd>I</kbd> / <kbd>Alt</kbd> | 1 px | No | Clic sinistro campiona il colore primario; clic destro campiona il secondario da area di disegno, livelli o bozzetto. |
| **Secchiello** | 🪣 | <kbd>G</kbd> | N/D | No | Riempimento BFS basato su coda con tolleranza colore configurabile (`0..=255`) e limiti di selezione. |
| **Sfumatura** | 🌈 | <kbd>G</kbd> *(alterna)* | N/D | No | Sfumature Lineare, Radiale e Angolare tra colore primario e secondario con preset e opzioni di dithering Bayer. |
| **Linea** | 📏 | <kbd>L</kbd> | 1..16 px | No | Strumento linea di Bresenham con anteprima live e blocco assi a 45°/90° con <kbd>Shift</kbd>. |
| **Curva** | 〰️ | <kbd>C</kbd> | 1..16 px | Sì | Curva di Bézier quadratica in 3 clic (supporta Pixel-Perfect a 1px). |
| **Rettangolo** | ⬜ | <kbd>U</kbd> | 1..16 px | No | Rettangoli profilati o pieni. Tieni premuto <kbd>Shift</kbd> per un quadrato 1:1. |
| **Ellisse** | ⭕ | <kbd>O</kbd> | 1..16 px | No | Ellissi e cerchi con algoritmo del punto medio. Tieni premuto <kbd>Shift</kbd> per un cerchio perfetto. |
| **Pennello dithering** | 🏁 | <kbd>D</kbd> | 1..32 px | No | Dipinge retini di dithering a scacchiera alternando i colori di primo piano e sfondo. |
| **Strumento ombreggiatura** | 🌓 | <kbd>S</kbd> | 1..32 px | No | Schiaritura (Dodge) e scurimento (Burn) incrementali lungo le sfumature della tavolozza attiva. |
| **Aerografo** | 💨 | <kbd>Y</kbd> | 1..32 px | No | Spruzzo casuale di pixel con densità/raggio regolabili e supporto per avvolgimento in modalità mosaico. |
| **Sfumino** | 👆 | <kbd>K</kbd> | 1..32 px | No | Sfumatura di pixel sicura con alfa premoltiplicato, senza aloni scuri sui bordi. |
| **Dispersione** | ✨ | <kbd>J</kbd> | 1..32 px | No | Disperde tocchi di pennello o timbri personalizzati catturati con variazione e rotazione. |
| **Selezione rettangolare** | ⬚ | <kbd>M</kbd> | N/D | No | Riquadro di selezione con formiche in marcia, modificatori Aggiungi/Sottrai/Interseca e spostamento. |
| **Lazo** | ➰ | <kbd>Q</kbd> | N/D | No | Lazo poligonale a mano libera con riempimento a scansione sui loop auto-intersecanti. |
| **Bacchetta magica** | 🪄 | <kbd>W</kbd> | N/D | No | Selezione di colori contigui o globali con tolleranza RGB regolabile. |
| **Punto di ancoraggio (Pivot)** | 🎯 | <kbd>P</kbd> | N/D | No | Posizionamento interattivo dell'origine dello sprite (`0..=fw`, `0..=fh`) e dei punti di azione (`weapon`, `head`, `emitter`, ecc.). |

---

## Documentazione funzionale

### 1. Architettura Atlas-First e archiviazione aperta

In OniAnvil, l'atlante texture principale (`atlas_rgba`) rappresenta la vera texture dello sprite sheet caricata dal tuo motore di gioco:
- **Modalità Fotogramma (`1`)**: Si concentra su un singolo fotogramma attivo aggiornando subito la sua cella nell'atlante.
- **Modalità Atlante (`2`)**: Mostra l'intera griglia dello sprite sheet per controlli di allineamento e modifiche in batch.
- **Doppia archiviazione companion**: I progetti vengono salvati come `.png` standard senza perdita più un file leggero `.onianvil.json` con gruppi di livelli, metodi di fusione, tag, moltiplicatori, pivot, margini 9-slice e skin di tavolozza.
- **Ridimensionamento 9-Grid, Rigriglia e Ritaglio auto**: Espandi o ritaglia l'area di disegno ancorata a 9 quadranti (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>), ridividi la griglia o rimuovi i bordi vuoti da `Modifica`.

### 2. Gruppi di livelli, 16 metodi di fusione, maschere di ritaglio e timeline

La timeline inferiore unisce tracce in stile NLE a controlli professionali di compositing:
- **Gruppi di livelli e gerarchia**: Organizza i livelli in cartelle comprimibili con controlli di rientro.
- **16 metodi di fusione, maschere di ritaglio e opacità cella**: Componi con Normale, Moltiplica, Scolora, Sovrapponi, Scurisci, Schiarisci, Scherma colore, Brucia colore, Luce intensa, Luce soffusa, Differenza, Esclusione, Tonalità, Saturazione, Colore e Luminosità; ritaglia i livelli sul livello sottostante; regola l'opacità cella per fotogramma senza duplicare tracce.
- **Controlli traccia e fotogramma**: Visibilità, blocco modifica, unisci sotto, moltiplicatori di durata (`2×`, `3×`), celle collegate (`🔗`), tag colorati (`idle`, `walk`, `attack`) e riproduzione Avanti / Indietro / Ping-Pong (`1..=120` FPS).

### 3. Anteprima live in tempo reale e modalità schermo intero

- **Pannello Anteprima Live**: Riproduce animazioni indipendentemente da zoom/pan dell'area di disegno, con filtro tag, velocità variabile, zoom/scorrimento e sfondi sincronizzati (Scacchiera scura/chiara, Colore solido o Magenta `#FF00FF`).
- **Anteprima sprite a schermo intero**: Finestra modale priva di distrazioni per verificare silhouette e tempi di animazione a schermo intero con `Adatta` / zoom.

### 4. Onion Skinning e interpolazione dei fotogrammi

- **Onion Skinning avanzato**: Tinta indipendente per fotogrammi precedenti/successivi, curve di attenuazione opacità configurabili, avvolgimento in loop tra primo e ultimo fotogramma e sbirciata rapida con <kbd>Spazio</kbd>.
- **Inserisci fotogrammi intermedi (Sperimentale)**: Sintetizza fotogrammi intermedi tra due pose chiave usando **4 algoritmi di movimento**:
  - **Pixel Flow** (traiettorie a vettori di spostamento),
  - **Coherent Motion** (tracciamento rigido di cluster per preservare silhouette solide),
  - **Dither Morph** (transizione ordinata di Bayer),
  - **Cross Dissolve** (fusione alfa morbida),
  con modalità Bidirezionale / Avanti / Indietro, ambito livello attivo o tutti i livelli e anteprima interattiva.

### 5. Livello di riferimento e rasterizzazione da bozzetto a sprite

- **Livello di riferimento**: Carica riferimenti PNG, JPEG o WebP sotto o sopra i livelli con zoom, spostamento, rotazione, opacità, interruttore `Pixel 1:1` e campionamento contagocce con aggancio alla tavolozza.
- **Converti bozzetto in sprite**: Converti concept art o immagini IA in sprite nitidi usando **7 modalità di campionamento** (*Dominante*, *Mediana*, *Priorità contrasto*, *Croma max*, *Gaussiano*, *Media d'area*, *Punto centrale*), **10 algoritmi di dithering** (*Bayer 2×2/4×4/8×8*, *Floyd-Steinberg*, *Atkinson*, *Burkes*, *Sierra Lite*, *Stucki*, *Rumore blu*, *Scanline*) con protezione dei bordi, rimozione sfondo Chroma Key (riempimento o globale su sorgente pixelata o originale) e regolazione Contrasto/Saturazione.

### 6. Generatori procedurali di VFX e animazioni

- **Generatore Fuoco / VFX**: Fuoco, fumo e plasma in loop continuo con preset, dithering, cursori vento/turbolenza, tracciamento emettitore su `Punto di Azione` e cottura in un clic su un nuovo livello.
- **Fisica dei tessuti FX**: Anima mantelli, bandiere, stendardi, capelli e gonne con 5 preset, posizionamento interattivo dei perni direttamente sull'anteprima, fisica di vento/onda/raffica, ombreggiatura dinamica delle pieghe, aggancio alla tavolozza e cottura in loop continuo di `4/6/8/12/16` fotogrammi.
- **Motore luce e texture 2.5D**: Mappe di profondità/rilievo/inclinazione auto-smussate e dipingibili (`Rialzato`, `Piatto`, `Profondo`, `Bagliore`, `Inclinazione`), fino a **4 luci colorate trascinabili** quantizzate rigidamente sulla tavolozza attiva, 5 texture procedurali di microrilievo (`Pietra`, `Metallo`, `Legno`, `Mattoni`, `Squame`) e cottura di loop luminosi animati `Statico / Orbita / Scansione / Impulso`.
- **Generatore di particelle fisiche con collisione sprite**: 6 preset (`Scintille`, `Pioggia`, `Neve`, `Polvere`, `Slime`, `Braci`), 4 emettitori (`Punto`, `Linea`, `Cerchio`, `Bordo sprite`), collisione pixel a sottopassi e rimbalzo sulla normale di superficie contro sagome opache e pavimento, sfumature di vita a 3 colori, aggancio alla tavolozza e cottura in loop continuo.
- **Testo pixel stilizzato**: 3 font bitmap integrati in puro Rust (`Classico 5×7` con alfabeto latino e cirillico completo, `Compatto 3×5`, `Grassetto 7×7`), 5 preset di stile (`Oro Arcade`, `Dialogo RPG`, `Cyber Neon`, `Danno Pop`, `Pietra Incisa`), sfumature con dithering Bayer 2×2, contorni, ombre portate e animazione a onda opzionale.
- **Generatori di animazioni procedurali**: Crea animazioni *Lampo d'impatto*, *Immagine residua*, *Auto-Idle*, *Ciclo colori* e *Ombra a terra* direttamente nell'atlante.
- **Generatore Arco di taglio**: Sintetizza archi per armi da mischia con ampiezza, spessore e dissolvenza personalizzabili.
- **Spostamento con avvolgimento**: Sposta i pixel orizzontalmente/verticalmente con avvolgimento e anteprima live per creare tile ripetibili senza cuciture.

### 7. Selezione di precisione, RotSprite e Scale2x

- **Suite di selezione**: Selezione rettangolare, Lazo poligonale a scansione, Bacchetta magica, Espandi / Contrai / Bordo (Cerchio, Quadrato, Rombo), Inverti, Elimina e Copia/Taglia/Incolla tra fotogrammi.
- **Trasformazioni pixel-safe**: Rotazione ad angolo arbitrario tramite **RotSprite** o Vicino più prossimo (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>) più ingrandimento **Scale2x** senza sfocatura.
- **Ergonomia dell'area di disegno**: Blocca alfa, capovolgimento orizzontale temporaneo della vista (<kbd>Alt</kbd>+<kbd>F</kbd>), righelli e guide (<kbd>Ctrl</kbd>+<kbd>R</kbd>) e **simmetria 8 vie / diagonale** insieme all'avvolgimento in mosaico `3×3`, Orizzontale e Verticale.

### 8. Filtri pixel, effetti live e menu Penna sperimentale

- **Filtri pixel**: Curve (RGB + canali R/G/B), Posterizza, Desatura (Luminanza Rec.709) e Rimuovi macchie con anteprima live.
- **Effetti live**: Sostituisci colore (<kbd>Shift</kbd>+<kbd>R</kbd>) con contagocce area di disegno/tavolozza, Regolazione colore HSV (<kbd>Ctrl</kbd>+<kbd>U</kbd>), Generatore contorno automatico (Esterno/Interno, giunzioni Cerchio/Quadrato/Rombo), Matrici di convoluzione 3×3 (Sfoca, Nitidezza, Rileva bordi, Rilievo) e Pulizia pixel isolati in 1 clic.
- **Menu Penna (Sperimentale)**: Menu superiore separato per dinamica di pressione tavoletta (Dimensione / Opacità), cursore + campo numerico stabilizzatore pennello e preset pennello.

### 9. Gestione tavolozze, skin dei personaggi e sfumature di colore

- **25+ Tavolozze integrate**: DawnBringer (DB8, DB16, DB32), Windows 95, Game Boy, PICO-8, C64, NES, Endesga 32, Solarized, Sweetie 16 e altre.
- **Importazione ed Esportazione**: `.gpl`, `.pal`, `.hex`, Adobe Color Table (`.act`) e campioni `.png`.
- **Skin dei personaggi (Scambi) e Sfumature**: Definisci skin con nome (Predefinita, Oro, Ombra, ecc.) con rimappatura istantanea dell'atlante, Rimappa su tavolozza con dithering e generazione automatica di sfumature a 2 punti.

### 10. Impacchettamento intelligente dell'atlante, scambio .aseprite ed export per motori

- **Impacchettatore intelligente dell'atlante**: Ritaglia margini vuoti, dimensioni Potenza di Due (POT), estrusione bordi (elimina il bleeding delle texture), **salta fotogrammi vuoti** e **salva una sola volta i fotogrammi identici** rimappando con precisione tag e slice.
- **Importazione ed Esportazione binaria `.aseprite` / `.ase`**: Scambio completo di livelli, gruppi, celle collegate, metodi di fusione, durate fotogrammi, tag e slice (8-bit indicizzato e RGBA).
- **Esportazioni per motori e risorse**: **Export video WebM** in puro Rust (codificatore VP8 `.webm` con preset di qualità/scala/FPS), Godot 4 `SpriteFrames` (`.tres`), JSON standard sprite sheet, `GIF` animata (con gestione pulizia sfondo), `APNG` animato, `.ico` / `.cur` Windows (con hotspot Pivot), sequenza PNG `.zip` ed **Esportazione in batch (.zip)** per tag di animazione, livello o parti 9-slice.
- **Taglierina fogli e 9-Slice interattivo**: Rileva automaticamente i bordi dei fotogrammi e testa riquadri UI scalabili 9-slice con export JSON in 1 clic.

### 11. Ergonomia classica, 35 temi, 37 lingue e ripristino da crash

- **Palette comandi e Scorciatoie personalizzate**: Cerca qualsiasi azione tramite la Palette comandi, riassegna scorciatoie con protezione dai conflitti e consulta tutti i tasti nella finestra raggruppata (<kbd>F1</kbd>).
- **Modalità Focus e Multi-scheda**: Nascondi tutti i pannelli con <kbd>Tab</kbd>, lavora su più progetti aperti in schede e accedi ai file recenti dalla schermata iniziale o da `File → Apri recenti`.
- **35 Temi e 37 Lingue**: Studio Scuro/Chiaro, Sistema (sincronizzazione automatica timeline chiara), terminali CRT e temi console/PC retrò — tutti verificati WCAG AA — oltre a traduzioni UI native complete in **37 lingue**.
- **Salvataggio automatico e Cronologia visiva**: Salvataggio automatico in background ogni 45 secondi non bloccante con ripristino da crash, scritture atomiche companion e Cronologia visiva Annulla/Ripeti.

### 12. Studio Tilemap e Tileset

- **Conversione bidirezionale dei livelli**: Converti qualsiasi livello pixel in una tilemap `8×8`, `16×16`, `24×24` o `32×32` e riconvertila in pixel (livello attivo o nuovo livello) con Annulla completo.
- **Modalità `Tile` e `Pixel` sincronizzate in tempo reale**: Posiziona, cancella e preleva tile con trasformazioni `Capovolgi O`, `Capovolgi V` e `Ruota 90°` in `Modalità Tile`, oppure dipingi i singoli pixel di un tile in `Modalità Pixel` per aggiornare istantaneamente tutte le istanze sull'intera mappa.
- **Ottimizzazione ed export tileset**: Deduplica i tile con **Unisci duplicati** (rilevando opzionalmente simmetrie capovolte/ruotate), elimina i tile superflui con **Rimuovi inutilizzati**, copia un **JSON Tilemap** compatto oppure cuoci il **Foglio Tileset** ottimizzato su un nuovo livello.

### 13. Server MCP desktop integrato (40 strumenti IA e visione PNG)

OniAnvil integra un server locale **Model Context Protocol (MCP)** (`Aiuto → Server MCP (Agenti IA)...`) nelle build desktop, consentendo agli agenti IA di sviluppo e grafica (Claude, Cursor, Antigravity e qualsiasi client MCP) di ispezionare, disegnare, animare, filtrare ed esportare in sicurezza i progetti sprite aperti.

- **Locale e sicuro**: Si lega strettamente a `127.0.0.1:7842/mcp` (Streamable HTTP + JSON-RPC 2.0, `GET /health`), disabilitato per impostazione predefinita, supporta l'autenticazione opzionale con **token Bearer**, mostra un registro di controllo live **Attività recente degli agenti**, include un pulsante **Copia JSON configurazione MCP** in un clic, esegue un bridge in background per operare anche quando la finestra non è attiva e racchiude ogni strumento di modifica in un **Undo/Redo** completo.

```json
{
  "mcpServers": {
    "onianvil": {
      "url": "http://127.0.0.1:7842/mcp"
    }
  }
}
```

| Categoria | N. | Strumenti MCP implementati |
|:---|:---:|:---|
| **Progetto, navigazione e cronologia** | 8 | `new_project`, `get_project_info`, `select_frame`, `select_layer`, `set_fps`, `set_animation_tag`, `undo`, `redo` |
| **Visione e ispezione pixel** | 3 | `render_frame_png` *(immagine PNG base64)*, `render_spritesheet_png` *(atlante PNG base64)*, `get_frame_pixels` |
| **Primitive di disegno e griglia pixel** | 6 | `set_pixels`, `draw_pixel_grid` *(arte ASCII con tavolozza)*, `draw_line`, `draw_rect`, `draw_ellipse`, `flood_fill` |
| **Operazioni sui fotogrammi e trasformazioni** | 7 | `add_frame`, `duplicate_frame`, `copy_frame`, `delete_frame`, `clear_frame`, `flip_frame`, `shift_frame` |
| **Livelli e fusione** | 6 | `add_layer`, `delete_layer`, `rename_layer`, `set_layer_props` *(visibilità, opacità, metodo di fusione, blocco)*, `move_layer`, `merge_layer_down` |
| **Tavolozze** | 4 | `get_palette`, `set_palette`, `list_palettes`, `apply_builtin_palette` |
| **Filtri, FX procedurali e interpolazione** | 3 | `apply_filter` *(outline, hsv, blur, sharpen, emboss, edge_detect, despeckle, posterize, desaturate, clean_stray)*, `run_proc_anim` *(hit_flash, auto_idle, afterimage, ground_shadow, colour_cycling)*, `generate_inbetween` |
| **Pivot, socket ed export** | 3 | `set_pivot`, `set_action_point`, `export_asset` *(png, gif, apng, webm, aseprite, godot_tres, json)* |

---

## Controlli e scorciatoie da tastiera

> [!NOTE]
> Su macOS, usa **<kbd>Command (⌘)</kbd>** ovunque sia indicato **<kbd>Ctrl</kbd>** qui sotto.

| Scorciatoia | Strumento / Azione | Descrizione |
|:---|:---|:---|
| <kbd>B</kbd> | **Matita** | Disegno di precisione da 1px con modalità Pixel-Perfect opzionale |
| <kbd>E</kbd> | **Gomma** | Cancella i pixel riportandoli alla trasparenza |
| <kbd>I</kbd> / <kbd>Alt</kbd> | **Contagocce** | Campiona un colore dall'area di disegno o dal bozzetto |
| <kbd>G</kbd> | **Secchiello / Sfumatura** | Alterna tra Secchiello e Sfumatura con dithering |
| <kbd>L</kbd> | **Linea** | Disegna linee rette con anteprima live e aggancio Shift |
| <kbd>C</kbd> | **Curva** | Strumento curva di Bézier quadratica in 3 clic |
| <kbd>U</kbd> | **Rettangolo** | Rettangolo e quadrato geometrico (contorno/pieno) |
| <kbd>O</kbd> | **Ellisse** | Ellisse e cerchio geometrico (contorno/pieno) |
| <kbd>D</kbd> | **Pennello dithering** | Dipinge retini a matrice di dithering a scacchiera |
| <kbd>S</kbd> | **Strumento ombreggiatura** | Schiaritura / Scurimento incrementale sulla rampa della tavolozza |
| <kbd>Y</kbd> / <kbd>K</kbd> / <kbd>J</kbd> | **Aerografo / Sfumino / Dispersione** | Spruzzo texturizzato, sfumatura alfa-sicura e dispersione timbri |
| <kbd>M</kbd> | **Selezione rettangolare** | Selezione d'area rettangolare con formiche in marcia |
| <kbd>Q</kbd> | **Lazo** | Selezione poligonale piena a mano libera |
| <kbd>W</kbd> | **Bacchetta magica** | Seleziona regioni contigue dello stesso colore |
| <kbd>P</kbd> | **Punto di ancoraggio (Pivot)** | Posiziona origine dello sprite e punti di azione |
| <kbd>Tab</kbd> / <kbd>Alt</kbd>+<kbd>F</kbd> | **Modalità Focus / Capovolgi vista** | Nasconde i pannelli laterali (<kbd>Tab</kbd>) o capovolge la vista (<kbd>Alt</kbd>+<kbd>F</kbd>) |
| <kbd>X</kbd> | **Scambia colori** | Scambia colore primario e secondario |
| <kbd>[</kbd> / <kbd>]</kbd> | **Dimensione pennello** | Riduce / Aumenta la dimensione del pennello (`1..=32`) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>C</kbd> | **Copia** | Copia i pixel selezionati negli appunti |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>X</kbd> | **Taglia** | Taglia i pixel selezionati negli appunti |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>V</kbd> | **Incolla** | Incolla i pixel dagli appunti nel fotogramma attivo |
| <kbd>Canc</kbd> / <kbd>Backspace</kbd> | **Elimina** | Pulisce i pixel all'interno della selezione attiva |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>A</kbd> | **Seleziona tutto** | Seleziona tutti i pixel nel fotogramma attivo |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>D</kbd> / <kbd>Esc</kbd> | **Deseleziona** | Cancella la maschera di selezione attiva |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>I</kbd> | **Inverti selezione** | Inverte la maschera di selezione attiva |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>D</kbd> | **Duplica fotogramma** | Duplica il fotogramma attivo nella timeline |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Alt</kbd> + <kbd>C</kbd> | **Dimensione quadro** | Apre la finestra 9-Grid di ridimensionamento e ancoraggio |
| <kbd>Invio</kbd> / <kbd>Ctrl</kbd>+<kbd>Spazio</kbd> | **Riproduci / Pausa** | Attiva/disattiva la riproduzione dell'animazione nella timeline |
| <kbd>Shift</kbd> + <kbd>R</kbd> | **Sostituisci colore** | Apre la finestra Sostituisci colore con anteprima live |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>U</kbd> | **Regola colori** | Apre la finestra HSV Tonalità / Saturazione / Contrasto |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | **Rotazione libera** | Apre la finestra di rotazione ad angolo arbitrario (RotSprite) |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Z</kbd> | **Annulla** | Annulla l'ultimo tratto o azione dello strumento |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + <kbd>Y</kbd> / <kbd>Ctrl</kbd>/<kbd>Command (⌘)</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | **Ripeti** | Ripete l'azione precedentemente annullata |
| <kbd>Spazio</kbd> + Trascina / Tasto centrale | **Sposta vista** | Scorrimento fluido e infinito sull'area di disegno |
| <kbd>Ctrl</kbd> / <kbd>Command (⌘)</kbd> + Rotella / <kbd>+</kbd> / <kbd>-</kbd> | **Zoom** | Zoom nitido centrato sul cursore del mouse |
| <kbd>1</kbd> / <kbd>2</kbd> | **Modalità vista** | Alterna tra Vista Fotogramma (<kbd>1</kbd>) e Vista Atlante (<kbd>2</kbd>) |
| <kbd>F</kbd> | **Adatta quadro** | Centra automaticamente il fotogramma attivo nell'area di lavoro |
| <kbd>F1</kbd> | **Aiuto** | Apre la finestra delle Scorciatoie da tastiera |

---

## Per iniziare

### Eseguibili autonomi

Scarica gli eseguibili precompilati autonomi da **[GitHub Releases](https://github.com/rbm13s/OniAnvil/releases/latest)** oppure installa tramite **[itch.io](https://rbm13s.itch.io/onianvil)**:

- **Windows**: Scarica `OniAnvil-1.5.0-windows-x86_64.zip`, estrai e fai doppio clic su `OniAnvil.exe`.
- **Linux**: Scarica `OniAnvil-1.5.0-linux-x86_64.tar.gz` (portatile) o installa il pacchetto Debian/Ubuntu `onianvil_1.5.0_amd64.deb`:
  ```bash
  sudo dpkg -i onianvil_1.5.0_amd64.deb
  ```
- **macOS**: Scarica `OniAnvil-1.5.0-macos-universal.zip`, estrai e trascina `OniAnvil.app` nella cartella Applicazioni. Il binario universale gira nativamente su Apple Silicon (M1/M2/M3/M4) e Intel Mac.
- **Web**: Esegui direttamente nel browser senza installare nulla: **[Avvia App WebAssembly](https://rbm13s.github.io/OniAnvil/app/?lang=it)**.
  > [!WARNING]
  > La build WebAssembly (browser) ha stato **Sperimentale**. A causa delle restrizioni della sandbox del browser, delle differenze WebGL/WebGPU e dei limiti degli appunti, potrebbero verificarsi lievi anomalie grafiche o cali di prestazioni rispetto alla versione desktop nativa. Per lavori in produzione si consigliano vivamente le build desktop native.

---

### Compilazione dai sorgenti

#### Prerequisiti
- **Toolchain Rust**: Installa Rust (consigliato 1.88+) tramite [rustup.rs](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Dipendenze di compilazione Linux** (Debian/Ubuntu):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libssl-dev libgtk-3-dev libgl1-mesa-dev
  ```

#### 1. Compilare ed eseguire la versione desktop nativa
```bash
# Clona il repository
git clone https://github.com/rbm13s/OniAnvil.git
cd OniAnvil

# Esegui la suite di test
cargo test

# Compila ed esegui il binario release ottimizzato
cargo run --release
```

#### 2. Compilare la versione WebAssembly (tramite Trunk)
```bash
# Installa il target wasm32 e il builder Trunk
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Avvia il server di sviluppo locale con hot-reload
trunk serve

# Genera i file release ottimizzati in docs/app/
./build_wasm.sh        # Su Linux/macOS
./build_wasm.ps1       # Su Windows PowerShell
```

---

## Formato file e architettura companion

OniAnvil evita formati binari proprietari. Ogni progetto consiste in due file puliti e facili da gestire con il controllo di versione:

```
my_character/
├── my_character.png            # Sprite sheet PNG standard (apribile in qualsiasi motore)
└── my_character.onianvil.json  # File companion di metadati
```

Il file companion `.onianvil.json` memorizza:
- Configurazione griglia quadro: dimensioni fotogramma, numero di colonne, numero di fotogrammi.
- Gerarchie dei livelli: nomi tracce, livelli di opacità, visibilità, stati di blocco.
- Tag di animazione: nome, indici fotogramma inizio/fine, direzione riproduzione (Avanti, Indietro, Ping-Pong), durate.
- Definizioni tavolozza: campioni attivi, varianti skin con nome, indice skin attivo.
- Stato del bozzetto di riferimento: percorso immagine, scala, scostamento, rotazione, opacità, modalità livello.
- Punti di ancoraggio (Pivot): punti di azione personalizzati, ancoraggi armi e centri di collisione.

---

## Contribuire e ringraziamenti

Contributi, segnalazioni di bug e proposte di funzionalità sono i benvenuti!
1. Fai un Fork del repository su GitHub.
2. Crea un branch per la funzionalità: `git checkout -b feature/my-new-feature`.
3. Esegui il commit delle modifiche: `git commit -am 'Add new pixel tool'`.
4. Esegui il push del branch: `git push origin feature/my-new-feature`.
5. Apri una Pull Request.

### Ringraziamenti
- Sprite demo iniziale **"Cat 2D Pixel Art"** creato da **xzany** ([pagina progetto itch.io](https://xzany.itch.io/cat-2d-pixel-art)).
- Realizzato con la fantastica libreria GUI **[egui](https://github.com/emilk/egui)** e l'ecosistema grafico **[wgpu](https://wgpu.rs/)**.
- Iconografia UI fornita da **[Font Awesome Free](https://fontawesome.com)** di @fontawesome (Icone: CC BY 4.0, Font: SIL OFL 1.1, Codice: Licenza MIT).
- Le tavolozze retrò selezionate includono **DB8**, **DB16** e **DB32** create da **DawnBringer** (Richard Fhager) ([DawnBringer Palettes](https://github.com/geoffb/dawnbringer-palettes)), e la classica tavolozza **Windows 95 (256)**.

---

## Licenza ed esclusione di responsabilità

Questo progetto è distribuito sotto la **[Licenza MIT](../LICENSE)**. Sei libero di utilizzare, modificare, distribuire e integrare OniAnvil in pipeline di sviluppo giochi commerciali e personali.

### Esclusione di garanzia e limitazione di responsabilità
> [!IMPORTANT]
> **OniAnvil** è distribuito **gratuitamente** **"COSÌ COM'È"** e **"COME DISPONIBILE"**, senza garanzie o condizioni di alcun tipo, espresse o implicite.
> 
> In nessun caso l'autore/gli autori, i titolari del copyright o i collaboratori saranno responsabili per eventuali danni diretti, indiretti, incidentali, speciali, esemplari o consequenziali (inclusi, a titolo esemplificativo, perdita di dati, corruzione di file, guasti hardware, mancato guadagno o interruzione dell'attività) derivanti in qualsiasi modo dall'uso o dall'impossibilità di utilizzare questo software. L'utente si assume ogni responsabilità e rischio derivante dall'uso del programma.
